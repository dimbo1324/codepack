//! libproc for processes, their descriptors and sockets, `sysctl` and the Mach host
//! calls for memory, `getfsstat` for volumes. Each submodule that calls into the OS
//! opts into `unsafe` by itself.

mod actions;
mod host;
mod processes;
mod sockets;
mod sockinfo;

pub(crate) use actions::{Pinned, is_running, pin};
pub(crate) use host::{host, volumes};
pub(crate) use processes::processes;
pub(crate) use sockets::sockets;

use std::ffi::{c_char, c_int};
use std::mem::size_of;

pub(crate) fn autostart() -> Result<Vec<crate::autostart::AutostartEntry>, crate::model::SystemError>
{
    use std::path::PathBuf;

    use crate::autostart::launchd::{list, standard_directories};

    let home = std::env::var_os("HOME").map(PathBuf::from);
    list(&standard_directories(home.as_deref()))
}

fn c_size<T>() -> c_int {
    // Every libproc structure used here is well under 2 GiB.
    c_int::try_from(size_of::<T>()).unwrap_or(c_int::MAX)
}

fn byte_len<T>(items: &[T]) -> c_int {
    c_int::try_from(std::mem::size_of_val(items)).unwrap_or(c_int::MAX)
}

/// The text of a fixed-size C character array, up to its terminator.
fn c_chars_to_string(chars: &[c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}
