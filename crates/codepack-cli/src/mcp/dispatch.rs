use serde_json::{Value, json};

use super::incoming::{Incoming, POLL_INTERVAL};
use super::protocol::{
    INVALID_PARAMS, INVALID_REQUEST, METHOD_NOT_FOUND, PARSE_ERROR, PROTOCOL_VERSION, Request,
    Response, SERVER_NAME,
};
use super::{resources, tools};

/// A `tools/call` request this loop should run on a worker thread.
pub(super) struct ToolCall {
    pub(super) id: Value,
    pub(super) name: String,
    pub(super) arguments: Value,
}

/// Recognises a well-formed `tools/call`, and nothing else.
///
/// A malformed one falls through to [`handle_line`], which already knows how to say what
/// is wrong with it. This function's only job is deciding what needs a worker thread.
pub(super) fn pending_tool_call(line: &str) -> Option<ToolCall> {
    let request: Request = serde_json::from_str(line).ok()?;
    if !request.is_valid_envelope() || request.is_notification() || request.method != "tools/call" {
        return None;
    }
    let params = request.params.as_ref()?;
    let name = params.get("name").and_then(Value::as_str)?.to_string();
    Some(ToolCall {
        id: request.id.clone().unwrap_or(Value::Null),
        name,
        arguments: tool_arguments(params),
    })
}

/// Runs one tool call while staying able to hear the client.
///
/// Everything arriving meanwhile is queued, except a cancellation naming *this* request,
/// which trips the token the tool is holding. A cancelled tool still answers: the
/// pipeline returns what it managed to do and says it was cancelled, which is more use
/// to a client than silence and is what the contract already promises.
pub(super) fn run_tool_call(call: ToolCall, incoming: &mut Incoming<'_>) -> Response {
    let cancel = codepack_core::CancellationToken::new();
    let name = call.name.clone();
    let arguments = call.arguments.clone();
    let worker = {
        let cancel = cancel.clone();
        std::thread::spawn(move || tools::call_with_cancel(&name, &arguments, &cancel))
    };

    // Lines that are not this call's cancellation are held aside rather than put back
    // into `queued`: `poll` answers from `queued` first, so returning them there would
    // hand the same line out again on the next turn of this loop, forever.
    let mut deferred: Vec<String> = Vec::new();
    while !worker.is_finished() {
        match incoming.poll() {
            Some(line) if cancels(&line, &call.id) => cancel.cancel(),
            Some(line) => deferred.push(line),
            // Nothing arrived. When input is still open the poll already waited; once it
            // has closed there is nothing left to wait on, so wait deliberately rather
            // than spinning a core until the worker finishes.
            None => {
                if incoming.closed {
                    std::thread::sleep(POLL_INTERVAL);
                }
            }
        }
    }
    // Back at the front, in arrival order, so the session handles them before anything
    // that arrives after this call.
    for line in deferred.into_iter().rev() {
        incoming.queued.push_front(line);
    }

    let result = match worker.join() {
        Ok(outcome) => outcome_to_result(outcome),
        // A panicking tool is a defect in this binary, not a protocol fault, so it comes
        // back the way any other tool failure does: a successful result carrying a
        // message the model can read.
        Err(_) => json!({
            "content": [{
                "type": "text",
                "text": "the tool panicked; this is a bug in codepack, not in the request"
            }],
            "isError": true
        }),
    };
    Response::success(call.id, result)
}

/// Whether `line` is `notifications/cancelled` naming `id`.
///
/// A cancellation for some other request is not this call's business and is queued like
/// anything else; acting on it here would stop work the client still wants.
pub(super) fn cancels(line: &str, id: &Value) -> bool {
    let Ok(request) = serde_json::from_str::<Request>(line) else {
        return false;
    };
    if request.method != "notifications/cancelled" {
        return false;
    }
    request
        .params
        .as_ref()
        .and_then(|params| params.get("requestId"))
        .is_some_and(|requested| requested == id)
}

/// One incoming line to at most one outgoing response. `None` means silence is the
/// correct answer, which is the case for every notification.
pub(super) fn handle_line(line: &str) -> Option<Response> {
    let request: Request = match serde_json::from_str(line) {
        Ok(request) => request,
        Err(error) => {
            // The id is unknown for unparseable input, and the specification says to
            // answer with a null id rather than to stay silent — otherwise a client
            // that mis-sent one message waits forever.
            return Some(Response::failure(
                Value::Null,
                PARSE_ERROR,
                format!("could not parse the message: {error}"),
            ));
        }
    };

    if !request.is_valid_envelope() {
        let id = request.id.clone().unwrap_or(Value::Null);
        return Some(Response::failure(
            id,
            INVALID_REQUEST,
            "this transport speaks JSON-RPC 2.0",
        ));
    }

    if request.is_notification() {
        // `notifications/initialized`, a cancellation for a call that is no longer
        // running (a running one is caught by `run_tool_call`), and anything else a
        // client announces.
        return None;
    }

    let id = request.id.clone().unwrap_or(Value::Null);
    Some(match request.method.as_str() {
        "initialize" => Response::success(id, initialize_result()),
        "ping" => Response::success(id, json!({})),
        "tools/list" => Response::success(id, json!({"tools": tools::catalogue()})),
        "resources/list" => Response::success(id, json!({"resources": resources::list()})),
        "resources/read" => match read_resource(request.params.as_ref()) {
            Ok(result) => Response::success(id, result),
            Err(message) => Response::failure(id, INVALID_PARAMS, message),
        },
        "tools/call" => match call_result(request.params.as_ref()) {
            Ok(result) => Response::success(id, result),
            Err(message) => Response::failure(id, INVALID_PARAMS, message),
        },
        other => Response::failure(
            id,
            METHOD_NOT_FOUND,
            format!("this server does not implement {other:?}"),
        ),
    })
}

/// Turns `resources/read` parameters into contents.
///
/// A URI this session did not produce is an `Err`, which the caller turns into a
/// JSON-RPC error rather than an empty success — asking for something that is not there
/// is a mistake in the request, and answering it with silence would leave a model
/// believing the file was empty.
fn read_resource(params: Option<&Value>) -> std::result::Result<Value, String> {
    let uri = params
        .and_then(|params| params.get("uri"))
        .and_then(Value::as_str)
        .ok_or("resources/read needs a `uri`")?;
    resources::read(uri)
}

fn initialize_result() -> Value {
    json!({
        "protocolVersion": PROTOCOL_VERSION,
        // Tools and resources. Still no prompts and no sampling: declaring a
        // capability this build does not implement would have clients calling into
        // nothing.
        //
        // `subscribe` is false and `listChanged` is false because the list only ever
        // changes as the direct result of a `codepack_export` the client itself asked
        // for — it already knows.
        "capabilities": {
            "tools": {"listChanged": false},
            "resources": {"subscribe": false, "listChanged": false}
        },
        "serverInfo": {
            "name": SERVER_NAME,
            "version": env!("CARGO_PKG_VERSION")
        },
        "instructions": "Ask codepack_preview what an export would contain before \
                         asking for one, and codepack_explain when a file you expected \
                         is missing from a bundle. After codepack_export, that bundle's \
                         reports are readable through resources/list and \
                         resources/read. Everything runs locally; nothing is uploaded."
    })
}

/// Turns `tools/call` parameters into a result.
///
/// `Err` here is a **protocol** failure — the parameters were not shaped like a tool
/// call at all. A tool that ran and failed comes back as `Ok` carrying `isError`, so
/// the model sees the message and can correct itself.
fn call_result(params: Option<&Value>) -> std::result::Result<Value, String> {
    let params = params.ok_or("tools/call needs params")?;
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or("tools/call needs a tool `name`")?;
    Ok(outcome_to_result(tools::call(
        name,
        &tool_arguments(params),
    )))
}

/// A `tools/call`'s `arguments`, an empty object when absent.
fn tool_arguments(params: &Value) -> Value {
    params
        .get("arguments")
        .cloned()
        .unwrap_or_else(|| json!({}))
}

/// One tool outcome in `tools/call` result shape.
fn outcome_to_result(outcome: tools::ToolOutcome) -> Value {
    let mut result = json!({
        "content": [{"type": "text", "text": outcome.text}],
        "isError": outcome.is_error
    });
    if let Some(structured) = outcome.structured
        && let Some(object) = result.as_object_mut()
    {
        object.insert("structuredContent".to_string(), structured);
    }
    result
}
