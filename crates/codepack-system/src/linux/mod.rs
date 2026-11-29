pub(crate) mod parse;

#[cfg(target_os = "linux")]
mod live;

#[cfg(target_os = "linux")]
pub(crate) use live::{processes, sockets};
