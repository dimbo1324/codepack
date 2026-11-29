use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ProcessInfo {
    pub pid: u32,
    pub parent_pid: Option<u32>,
    pub name: String,
    pub exe_path: Option<String>,
    pub memory_bytes: Option<u64>,
    pub threads: Option<u32>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Protocol {
    Tcp,
    Udp,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PortInfo {
    pub protocol: Protocol,
    pub ip_version: u8,
    pub local_address: String,
    pub local_port: u16,
    pub remote_address: Option<String>,
    pub remote_port: Option<u16>,
    pub state: Option<String>,
    pub pid: Option<u32>,
    pub process_name: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct SystemSnapshot {
    pub processes: Vec<ProcessInfo>,
    pub ports: Vec<PortInfo>,
    pub taken_at_unix: i64,
}

#[derive(Debug, thiserror::Error)]
pub enum SystemError {
    #[error("cannot read {path}: {source}")]
    Io {
        path: String,
        #[source]
        source: std::io::Error,
    },
    #[error("{call} failed: {source}")]
    Os {
        call: &'static str,
        #[source]
        source: std::io::Error,
    },
    #[error("{call} did not settle on a buffer size after {attempts} attempts")]
    BufferRace { call: &'static str, attempts: u32 },
    #[error("process and port inspection is not supported on this operating system")]
    Unsupported,
}

pub(crate) const IPV4: u8 = 4;
pub(crate) const IPV6: u8 = 6;

pub(crate) const STATE_LISTEN: &str = "LISTEN";
pub(crate) const STATE_ESTABLISHED: &str = "ESTABLISHED";
pub(crate) const STATE_TIME_WAIT: &str = "TIME_WAIT";
pub(crate) const STATE_CLOSE_WAIT: &str = "CLOSE_WAIT";
pub(crate) const STATE_SYN_SENT: &str = "SYN_SENT";
pub(crate) const STATE_SYN_RECEIVED: &str = "SYN_RECEIVED";
pub(crate) const STATE_FIN_WAIT_1: &str = "FIN_WAIT_1";
pub(crate) const STATE_FIN_WAIT_2: &str = "FIN_WAIT_2";
pub(crate) const STATE_CLOSING: &str = "CLOSING";
pub(crate) const STATE_LAST_ACK: &str = "LAST_ACK";
pub(crate) const STATE_CLOSED: &str = "CLOSED";
