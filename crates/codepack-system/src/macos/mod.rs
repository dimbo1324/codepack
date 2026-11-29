//! libproc: `proc_listallpids` for the pid list, `proc_pidinfo` for BSD and task info and
//! for each process's descriptor list, `proc_pidfdinfo` for socket descriptors.
//!
//! `unsafe` is confined to the FFI calls and the reads of the kernel's tagged union;
//! everything is copied into safe Rust values immediately.
#![allow(unsafe_code)]

mod sockinfo;

use std::ffi::{CStr, c_int, c_void};
use std::mem::size_of;
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use libc::{
    PROC_PIDLISTFDS, PROC_PIDPATHINFO_MAXSIZE, PROC_PIDTASKINFO, PROC_PIDTBSDINFO,
    PROX_FDTYPE_SOCKET, proc_bsdinfo, proc_fdinfo, proc_listallpids, proc_pidfdinfo, proc_pidinfo,
    proc_pidpath, proc_taskinfo,
};

use self::sockinfo::{
    AF_INET, AF_INET6, INI_IPV4, IPPROTO_TCP, IPPROTO_UDP, InSockInfo, PROC_PIDFDSOCKETINFO,
    SOCKINFO_IN, SOCKINFO_TCP, SocketFdInfo,
};
use crate::join::RawSocket;
use crate::model::{
    ProcessInfo, Protocol, STATE_CLOSE_WAIT, STATE_CLOSED, STATE_CLOSING, STATE_ESTABLISHED,
    STATE_FIN_WAIT_1, STATE_FIN_WAIT_2, STATE_LAST_ACK, STATE_LISTEN, STATE_SYN_RECEIVED,
    STATE_SYN_SENT, STATE_TIME_WAIT, SystemError,
};

/// Room for processes started between the size query and the fetch.
const PID_SLACK: usize = 64;
/// Room for descriptors opened between the size query and the fetch.
const FD_SLACK: usize = 16;
const IPV4_OFFSET_IN_46: usize = 12;

fn c_size<T>() -> c_int {
    // Every libproc structure used here is well under 2 GiB.
    c_int::try_from(size_of::<T>()).unwrap_or(c_int::MAX)
}

fn byte_len<T>(items: &[T]) -> c_int {
    c_int::try_from(std::mem::size_of_val(items)).unwrap_or(c_int::MAX)
}

/// `proc_pidinfo` for a fixed-size flavor: `Some` only when the kernel filled the whole
/// structure, which is how it reports success.
fn pid_info<T: Copy>(pid: c_int, flavor: c_int, mut value: T) -> Option<T> {
    // SAFETY: `value` is a plain-old-data libc structure of exactly `c_size::<T>()`
    // writable bytes, and `flavor` is the libproc flavor whose output is that structure.
    let written = unsafe {
        proc_pidinfo(
            pid,
            flavor,
            0,
            (&raw mut value).cast::<c_void>(),
            c_size::<T>(),
        )
    };
    (written == c_size::<T>()).then_some(value)
}

fn all_pids() -> Result<Vec<c_int>, SystemError> {
    // SAFETY: a null buffer with zero size asks only for the current process count.
    let count = unsafe { proc_listallpids(std::ptr::null_mut(), 0) };
    let count = usize::try_from(count).map_err(|_| SystemError::Os {
        call: "proc_listallpids",
        source: std::io::Error::last_os_error(),
    })?;
    let mut pids: Vec<c_int> = vec![0; count + PID_SLACK];
    // SAFETY: `pids` holds `byte_len(&pids)` writable bytes of `c_int`s.
    let filled = unsafe { proc_listallpids(pids.as_mut_ptr().cast(), byte_len(&pids)) };
    let filled = usize::try_from(filled).map_err(|_| SystemError::Os {
        call: "proc_listallpids",
        source: std::io::Error::last_os_error(),
    })?;
    pids.truncate(filled.min(pids.len()));
    Ok(pids)
}

fn c_chars_to_string(chars: &[libc::c_char]) -> String {
    let bytes: Vec<u8> = chars
        .iter()
        .map(|&c| c as u8)
        .take_while(|&b| b != 0)
        .collect();
    String::from_utf8_lossy(&bytes).into_owned()
}

fn exe_path(pid: c_int) -> Option<String> {
    let mut buffer = vec![0u8; PROC_PIDPATHINFO_MAXSIZE as usize];
    let capacity = u32::try_from(buffer.len()).unwrap_or(u32::MAX);
    // SAFETY: `buffer` holds `capacity` writable bytes; on success the call writes a
    // NUL-terminated path into it.
    let written = unsafe { proc_pidpath(pid, buffer.as_mut_ptr().cast(), capacity) };
    if written <= 0 {
        return None;
    }
    CStr::from_bytes_until_nul(&buffer)
        .ok()
        .map(|path| path.to_string_lossy().into_owned())
}

fn zeroed_bsdinfo() -> proc_bsdinfo {
    // SAFETY: proc_bsdinfo consists solely of integers and integer arrays, for which
    // all-zero bytes are a valid value.
    unsafe { std::mem::zeroed() }
}

fn zeroed_taskinfo() -> proc_taskinfo {
    // SAFETY: proc_taskinfo consists solely of integers, for which all-zero bytes are a
    // valid value.
    unsafe { std::mem::zeroed() }
}

pub(crate) fn processes() -> Result<Vec<ProcessInfo>, SystemError> {
    let mut processes = Vec::new();
    for pid in all_pids()? {
        let Ok(pid_u32) = u32::try_from(pid) else {
            continue;
        };
        let bsd = pid_info(pid, PROC_PIDTBSDINFO, zeroed_bsdinfo());
        let task = pid_info(pid, PROC_PIDTASKINFO, zeroed_taskinfo());
        let path = exe_path(pid);
        if bsd.is_none() && task.is_none() && path.is_none() && pid != 0 {
            // Exited between the listing and the query.
            continue;
        }
        let name = bsd
            .as_ref()
            .map(|info| {
                let long = c_chars_to_string(&info.pbi_name);
                if long.is_empty() {
                    c_chars_to_string(&info.pbi_comm)
                } else {
                    long
                }
            })
            .filter(|name| !name.is_empty())
            .or_else(|| {
                path.as_deref()
                    .and_then(|p| p.rsplit('/').next())
                    .map(str::to_owned)
            })
            .unwrap_or_default();
        processes.push(ProcessInfo {
            pid: pid_u32,
            parent_pid: bsd.map(|info| info.pbi_ppid).filter(|&ppid| ppid != 0),
            name,
            exe_path: path,
            memory_bytes: task.map(|info| info.pti_resident_size),
            threads: task.and_then(|info| u32::try_from(info.pti_threadnum).ok()),
        });
    }
    Ok(processes)
}

fn socket_fds(pid: c_int) -> Vec<c_int> {
    // SAFETY: a null buffer with zero size asks only for the byte size of the list.
    let needed = unsafe { proc_pidinfo(pid, PROC_PIDLISTFDS, 0, std::ptr::null_mut(), 0) };
    let Ok(needed) = usize::try_from(needed) else {
        return Vec::new();
    };
    let count = needed / size_of::<proc_fdinfo>() + FD_SLACK;
    let mut fds = vec![
        proc_fdinfo {
            proc_fd: 0,
            proc_fdtype: 0,
        };
        count
    ];
    // SAFETY: `fds` holds `byte_len(&fds)` writable bytes of `proc_fdinfo`s, the
    // output type of PROC_PIDLISTFDS.
    let written = unsafe {
        proc_pidinfo(
            pid,
            PROC_PIDLISTFDS,
            0,
            fds.as_mut_ptr().cast(),
            byte_len(&fds),
        )
    };
    let Ok(written) = usize::try_from(written) else {
        return Vec::new();
    };
    fds.truncate((written / size_of::<proc_fdinfo>()).min(fds.len()));
    fds.into_iter()
        .filter(|fd| i64::from(fd.proc_fdtype) == i64::from(PROX_FDTYPE_SOCKET))
        .map(|fd| fd.proc_fd)
        .collect()
}

fn socket_info(pid: c_int, fd: c_int) -> Option<SocketFdInfo> {
    let mut info = SocketFdInfo::zeroed();
    // SAFETY: `info` is a `#[repr(C)]` mirror of XNU's `struct socket_fdinfo`, exactly
    // `c_size::<SocketFdInfo>()` writable bytes (size asserted at compile time), the
    // output type of PROC_PIDFDSOCKETINFO.
    let written = unsafe {
        proc_pidfdinfo(
            pid,
            fd,
            PROC_PIDFDSOCKETINFO,
            (&raw mut info).cast::<c_void>(),
            c_size::<SocketFdInfo>(),
        )
    };
    (written == c_size::<SocketFdInfo>()).then_some(info)
}

/// `netinet/tcp_fsm.h`.
fn tcp_state_name(code: c_int) -> Option<&'static str> {
    match code {
        0 => Some(STATE_CLOSED),
        1 => Some(STATE_LISTEN),
        2 => Some(STATE_SYN_SENT),
        3 => Some(STATE_SYN_RECEIVED),
        4 => Some(STATE_ESTABLISHED),
        5 => Some(STATE_CLOSE_WAIT),
        6 => Some(STATE_FIN_WAIT_1),
        7 => Some(STATE_CLOSING),
        8 => Some(STATE_LAST_ACK),
        9 => Some(STATE_FIN_WAIT_2),
        10 => Some(STATE_TIME_WAIT),
        _ => None,
    }
}

fn address(bytes: [u8; 16], ipv4: bool) -> IpAddr {
    if ipv4 {
        let mut v4 = [0u8; 4];
        v4.copy_from_slice(&bytes[IPV4_OFFSET_IN_46..]);
        IpAddr::V4(Ipv4Addr::from(v4))
    } else {
        IpAddr::V6(Ipv6Addr::from(bytes))
    }
}

/// Ports are stored as an `int` holding a network-order `u_short`.
fn port(value: c_int) -> u16 {
    u16::from_be(value as u16)
}

fn decode_socket(pid: u32, info: &SocketFdInfo) -> Option<RawSocket> {
    let psi = &info.psi;
    if psi.soi_family != AF_INET && psi.soi_family != AF_INET6 {
        return None;
    }
    let (protocol, inet, state): (Protocol, InSockInfo, Option<&'static str>) =
        match (psi.soi_protocol, psi.soi_kind) {
            (IPPROTO_TCP, SOCKINFO_TCP) => {
                // SAFETY: `soi_kind == SOCKINFO_TCP` is the kernel's tag saying the
                // `pri_tcp` member of the union is the one it filled.
                let tcp = unsafe { psi.soi_proto.pri_tcp };
                (
                    Protocol::Tcp,
                    tcp.tcpsi_ini,
                    tcp_state_name(tcp.tcpsi_state),
                )
            }
            (IPPROTO_UDP, SOCKINFO_IN) => {
                // SAFETY: `soi_kind == SOCKINFO_IN` is the kernel's tag saying the
                // `pri_in` member of the union is the one it filled.
                let inet = unsafe { psi.soi_proto.pri_in };
                (Protocol::Udp, inet, None)
            }
            _ => return None,
        };
    let ipv4 = inet.insi_vflag & INI_IPV4 != 0;
    Some(RawSocket {
        protocol,
        local: address(inet.insi_laddr.bytes, ipv4),
        local_port: port(inet.insi_lport),
        remote: address(inet.insi_faddr.bytes, ipv4),
        remote_port: port(inet.insi_fport),
        state,
        pid: Some(pid),
    })
}

pub(crate) fn sockets() -> Result<Vec<RawSocket>, SystemError> {
    let mut sockets = Vec::new();
    for pid in all_pids()? {
        let Ok(pid_u32) = u32::try_from(pid) else {
            continue;
        };
        for fd in socket_fds(pid) {
            if let Some(socket) =
                socket_info(pid, fd).and_then(|info| decode_socket(pid_u32, &info))
            {
                sockets.push(socket);
            }
        }
    }
    Ok(sockets)
}
