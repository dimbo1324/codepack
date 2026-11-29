use std::collections::HashMap;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::parse::{parse_net_table, parse_socket_inode, parse_stat, parse_vm_rss};
use crate::join::RawSocket;
use crate::model::{ProcessInfo, Protocol, SystemError};

const PROC_ROOT: &str = "/proc";
const NET_TABLES: [(&str, Protocol); 4] = [
    ("/proc/net/tcp", Protocol::Tcp),
    ("/proc/net/tcp6", Protocol::Tcp),
    ("/proc/net/udp", Protocol::Udp),
    ("/proc/net/udp6", Protocol::Udp),
];

fn io_error(path: &Path, source: io::Error) -> SystemError {
    SystemError::Io {
        path: path.display().to_string(),
        source,
    }
}

/// Every numeric entry of `/proc`. Reading `/proc` itself must succeed; an entry that
/// vanishes mid-walk is simply skipped.
fn pid_dirs() -> Result<Vec<(u32, PathBuf)>, SystemError> {
    let root = Path::new(PROC_ROOT);
    let entries = fs::read_dir(root).map_err(|source| io_error(root, source))?;
    Ok(entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let pid = entry.file_name().to_str()?.parse::<u32>().ok()?;
            Some((pid, entry.path()))
        })
        .collect())
}

pub(crate) fn processes() -> Result<Vec<ProcessInfo>, SystemError> {
    Ok(pid_dirs()?
        .into_iter()
        .filter_map(|(pid, dir)| read_process(pid, &dir))
        .collect())
}

fn read_process(pid: u32, dir: &Path) -> Option<ProcessInfo> {
    let stat = parse_stat(&fs::read_to_string(dir.join("stat")).ok()?)?;
    let memory_bytes = fs::read_to_string(dir.join("status"))
        .ok()
        .as_deref()
        .and_then(parse_vm_rss);
    let exe_path = fs::read_link(dir.join("exe"))
        .ok()
        .map(|path| path.to_string_lossy().into_owned());
    Some(ProcessInfo {
        pid,
        parent_pid: stat.parent_pid,
        name: stat.name,
        exe_path,
        memory_bytes,
        threads: stat.threads,
    })
}

/// Socket inode to owning pid, from the `socket:[inode]` links under each
/// `/proc/[pid]/fd`. Directories the current user may not read are skipped, which is
/// what leaves other users' sockets without a pid rather than failing the call.
fn socket_owners() -> Result<HashMap<u64, u32>, SystemError> {
    let mut owners = HashMap::new();
    for (pid, dir) in pid_dirs()? {
        let Ok(fds) = fs::read_dir(dir.join("fd")) else {
            continue;
        };
        for fd in fds.filter_map(Result::ok) {
            let Ok(target) = fs::read_link(fd.path()) else {
                continue;
            };
            if let Some(inode) = target.to_str().and_then(parse_socket_inode) {
                owners.entry(inode).or_insert(pid);
            }
        }
    }
    Ok(owners)
}

pub(crate) fn sockets() -> Result<Vec<RawSocket>, SystemError> {
    let mut rows = Vec::new();
    for (path, protocol) in NET_TABLES {
        match fs::read_to_string(path) {
            Ok(text) => rows.extend(parse_net_table(&text, protocol)),
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(source) => return Err(io_error(Path::new(path), source)),
        }
    }
    let owners = socket_owners()?;
    Ok(rows
        .into_iter()
        .map(|(mut socket, inode)| {
            socket.pid = owners.get(&inode).copied();
            socket
        })
        .collect())
}
