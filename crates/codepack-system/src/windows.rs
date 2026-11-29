//! Toolhelp32 for the process list, the process query calls for path and memory, and IP
//! Helper's owner-PID tables for sockets.
//!
//! `unsafe` is confined to the FFI calls themselves. Every table is fetched into a
//! `Vec<u32>` and decoded with safe indexing, word offsets derived from the
//! `windows-sys` row types so a layout change cannot drift silently.
#![allow(unsafe_code)]

use std::ffi::c_void;
use std::io;
use std::mem::{offset_of, size_of};
use std::net::{IpAddr, Ipv4Addr, Ipv6Addr};

use windows_sys::Win32::Foundation::{
    CloseHandle, ERROR_INSUFFICIENT_BUFFER, FALSE, HANDLE, INVALID_HANDLE_VALUE, NO_ERROR,
};
use windows_sys::Win32::NetworkManagement::IpHelper::{
    GetExtendedTcpTable, GetExtendedUdpTable, MIB_TCP_STATE_CLOSE_WAIT, MIB_TCP_STATE_CLOSED,
    MIB_TCP_STATE_CLOSING, MIB_TCP_STATE_DELETE_TCB, MIB_TCP_STATE_ESTAB, MIB_TCP_STATE_FIN_WAIT1,
    MIB_TCP_STATE_FIN_WAIT2, MIB_TCP_STATE_LAST_ACK, MIB_TCP_STATE_LISTEN, MIB_TCP_STATE_SYN_RCVD,
    MIB_TCP_STATE_SYN_SENT, MIB_TCP_STATE_TIME_WAIT, MIB_TCP6ROW_OWNER_PID, MIB_TCPROW_OWNER_PID,
    MIB_TCPTABLE_OWNER_PID, MIB_UDP6ROW_OWNER_PID, MIB_UDPROW_OWNER_PID, TCP_TABLE_OWNER_PID_ALL,
    UDP_TABLE_OWNER_PID,
};
use windows_sys::Win32::Networking::WinSock::{AF_INET, AF_INET6};
use windows_sys::Win32::System::Diagnostics::ToolHelp::{
    CreateToolhelp32Snapshot, PROCESSENTRY32W, Process32FirstW, Process32NextW, TH32CS_SNAPPROCESS,
};
use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
use windows_sys::Win32::System::Threading::{
    OpenProcess, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION, QueryFullProcessImageNameW,
};

use crate::join::RawSocket;
use crate::model::{
    ProcessInfo, Protocol, STATE_CLOSE_WAIT, STATE_CLOSED, STATE_CLOSING, STATE_ESTABLISHED,
    STATE_FIN_WAIT_1, STATE_FIN_WAIT_2, STATE_LAST_ACK, STATE_LISTEN, STATE_SYN_RECEIVED,
    STATE_SYN_SENT, STATE_TIME_WAIT, SystemError,
};

/// The longest path `QueryFullProcessImageNameW` can return (the `\\?\` limit, in UTF-16
/// units).
const IMAGE_PATH_CAPACITY: usize = 32_768;
const INITIAL_TABLE_BYTES: u32 = 16 * 1024;
/// The table can grow between the size query and the fetch; a handful of retries
/// absorbs that without looping forever on a pathological system.
const TABLE_ATTEMPTS: u32 = 8;
const WORD: usize = size_of::<u32>();
const PORT_MASK: u32 = 0xFFFF;

/// Owns a kernel handle and closes it exactly once.
struct OwnedHandle(HANDLE);

impl OwnedHandle {
    fn new(handle: HANDLE) -> Option<Self> {
        (!handle.is_null() && handle != INVALID_HANDLE_VALUE).then_some(Self(handle))
    }
}

impl Drop for OwnedHandle {
    fn drop(&mut self) {
        // SAFETY: `self.0` is a valid handle (checked in `new`) that this guard owns
        // exclusively and has not closed before.
        unsafe {
            CloseHandle(self.0);
        }
    }
}

fn last_os_error(call: &'static str) -> SystemError {
    SystemError::Os {
        call,
        source: io::Error::last_os_error(),
    }
}

fn utf16_until_nul(units: &[u16]) -> String {
    let end = units
        .iter()
        .position(|&unit| unit == 0)
        .unwrap_or(units.len());
    String::from_utf16_lossy(&units[..end])
}

pub(crate) fn processes() -> Result<Vec<ProcessInfo>, SystemError> {
    // SAFETY: no pointer arguments; the returned handle is checked and owned below.
    let raw = unsafe { CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0) };
    let snapshot =
        OwnedHandle::new(raw).ok_or_else(|| last_os_error("CreateToolhelp32Snapshot"))?;
    let mut entry = PROCESSENTRY32W {
        dwSize: entry_size(),
        ..Default::default()
    };
    let mut image_buffer = vec![0u16; IMAGE_PATH_CAPACITY];
    let mut processes = Vec::new();
    // SAFETY: `snapshot.0` is a live Toolhelp snapshot handle, and `entry` is a valid
    // PROCESSENTRY32W whose `dwSize` is set as the call requires.
    let mut more = unsafe { Process32FirstW(snapshot.0, &mut entry) } != FALSE;
    while more {
        let pid = entry.th32ProcessID;
        let (exe_path, memory_bytes) = query_process(pid, &mut image_buffer);
        processes.push(ProcessInfo {
            pid,
            parent_pid: Some(entry.th32ParentProcessID).filter(|&parent| parent != 0),
            name: utf16_until_nul(&entry.szExeFile),
            exe_path,
            memory_bytes,
            threads: Some(entry.cntThreads),
        });
        // SAFETY: same handle and entry as above; the entry was fully written by the
        // previous successful call.
        more = unsafe { Process32NextW(snapshot.0, &mut entry) } != FALSE;
    }
    Ok(processes)
}

fn entry_size() -> u32 {
    // PROCESSENTRY32W is a few hundred bytes, so it always fits a u32.
    u32::try_from(size_of::<PROCESSENTRY32W>()).unwrap_or(u32::MAX)
}

/// Path and resident memory for one process; `None` where access is denied, which is
/// normal for protected and other users' processes.
fn query_process(pid: u32, image_buffer: &mut [u16]) -> (Option<String>, Option<u64>) {
    // SAFETY: no pointer arguments; the returned handle is checked and owned below.
    let raw = unsafe { OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, FALSE, pid) };
    let Some(process) = OwnedHandle::new(raw) else {
        return (None, None);
    };
    let mut length = u32::try_from(image_buffer.len()).unwrap_or(u32::MAX);
    // SAFETY: `image_buffer` holds `length` writable UTF-16 units and `length` is a
    // valid in/out pointer; on success the call stores the written length (without the
    // terminator) back into it.
    let named = unsafe {
        QueryFullProcessImageNameW(
            process.0,
            PROCESS_NAME_WIN32,
            image_buffer.as_mut_ptr(),
            &mut length,
        )
    } != FALSE;
    let exe_path = named
        .then(|| image_buffer.get(..length as usize))
        .flatten()
        .map(String::from_utf16_lossy);

    let mut counters = PROCESS_MEMORY_COUNTERS::default();
    let counters_size = u32::try_from(size_of::<PROCESS_MEMORY_COUNTERS>()).unwrap_or(u32::MAX);
    // SAFETY: `counters` is a valid, writable PROCESS_MEMORY_COUNTERS of exactly
    // `counters_size` bytes.
    let measured =
        unsafe { K32GetProcessMemoryInfo(process.0, &mut counters, counters_size) } != FALSE;
    let memory_bytes = measured.then_some(counters.WorkingSetSize as u64);
    (exe_path, memory_bytes)
}

#[derive(Clone, Copy)]
enum Table {
    Tcp(u16),
    Udp(u16),
}

impl Table {
    fn call(self) -> &'static str {
        match self {
            Self::Tcp(_) => "GetExtendedTcpTable",
            Self::Udp(_) => "GetExtendedUdpTable",
        }
    }
}

/// Fetches one owner-PID table into 4-byte-aligned storage, growing the buffer while
/// the API reports it too small.
fn fetch_table(table: Table) -> Result<Vec<u32>, SystemError> {
    let mut size = INITIAL_TABLE_BYTES;
    for _ in 0..TABLE_ATTEMPTS {
        let mut buffer = vec![0u32; (size as usize).div_ceil(WORD)];
        let mut capacity = u32::try_from(buffer.len() * WORD).unwrap_or(u32::MAX);
        let pointer = buffer.as_mut_ptr().cast::<c_void>();
        let status = match table {
            // SAFETY: `pointer` addresses `capacity` writable bytes owned by `buffer`,
            // which outlives the call; `capacity` is a valid in/out pointer.
            Table::Tcp(family) => unsafe {
                GetExtendedTcpTable(
                    pointer,
                    &mut capacity,
                    FALSE,
                    u32::from(family),
                    TCP_TABLE_OWNER_PID_ALL,
                    0,
                )
            },
            // SAFETY: as above.
            Table::Udp(family) => unsafe {
                GetExtendedUdpTable(
                    pointer,
                    &mut capacity,
                    FALSE,
                    u32::from(family),
                    UDP_TABLE_OWNER_PID,
                    0,
                )
            },
        };
        match status {
            NO_ERROR => return Ok(buffer),
            ERROR_INSUFFICIENT_BUFFER => size = capacity.max(size.saturating_mul(2)),
            code => {
                return Err(SystemError::Os {
                    call: table.call(),
                    source: io::Error::from_raw_os_error(code as i32),
                });
            }
        }
    }
    Err(SystemError::BufferRace {
        call: table.call(),
        attempts: TABLE_ATTEMPTS,
    })
}

/// Rows of a fetched table: `dwNumEntries` first, then the row array at the offset
/// `windows-sys` gives for `table` (the same in all four table types).
fn rows(words: &[u32], row_bytes: usize) -> impl Iterator<Item = &[u32]> {
    let first_row = offset_of!(MIB_TCPTABLE_OWNER_PID, table) / WORD;
    let count = words.first().copied().unwrap_or(0) as usize;
    words
        .get(first_row..)
        .unwrap_or_default()
        .chunks_exact(row_bytes / WORD)
        .take(count)
}

fn word(row: &[u32], byte_offset: usize) -> u32 {
    row.get(byte_offset / WORD).copied().unwrap_or(0)
}

fn ipv6(row: &[u32], byte_offset: usize) -> Ipv6Addr {
    let mut bytes = [0u8; 16];
    for (index, chunk) in bytes.chunks_exact_mut(WORD).enumerate() {
        chunk.copy_from_slice(&word(row, byte_offset + index * WORD).to_ne_bytes());
    }
    Ipv6Addr::from(bytes)
}

fn ipv4(value: u32) -> Ipv4Addr {
    Ipv4Addr::from(value.to_ne_bytes())
}

/// The port sits in the low 16 bits of the DWORD, in network byte order.
fn port(value: u32) -> u16 {
    u16::from_be((value & PORT_MASK) as u16)
}

fn tcp_state_name(code: u32) -> Option<&'static str> {
    match i32::try_from(code).ok()? {
        MIB_TCP_STATE_CLOSED | MIB_TCP_STATE_DELETE_TCB => Some(STATE_CLOSED),
        MIB_TCP_STATE_LISTEN => Some(STATE_LISTEN),
        MIB_TCP_STATE_SYN_SENT => Some(STATE_SYN_SENT),
        MIB_TCP_STATE_SYN_RCVD => Some(STATE_SYN_RECEIVED),
        MIB_TCP_STATE_ESTAB => Some(STATE_ESTABLISHED),
        MIB_TCP_STATE_FIN_WAIT1 => Some(STATE_FIN_WAIT_1),
        MIB_TCP_STATE_FIN_WAIT2 => Some(STATE_FIN_WAIT_2),
        MIB_TCP_STATE_CLOSE_WAIT => Some(STATE_CLOSE_WAIT),
        MIB_TCP_STATE_CLOSING => Some(STATE_CLOSING),
        MIB_TCP_STATE_LAST_ACK => Some(STATE_LAST_ACK),
        MIB_TCP_STATE_TIME_WAIT => Some(STATE_TIME_WAIT),
        _ => None,
    }
}

fn owner(pid: u32) -> Option<u32> {
    Some(pid).filter(|&pid| pid != 0)
}

pub(crate) fn sockets() -> Result<Vec<RawSocket>, SystemError> {
    let mut sockets = Vec::new();

    let tcp4 = fetch_table(Table::Tcp(AF_INET))?;
    sockets.extend(
        rows(&tcp4, size_of::<MIB_TCPROW_OWNER_PID>()).map(|row| RawSocket {
            protocol: Protocol::Tcp,
            local: IpAddr::V4(ipv4(word(
                row,
                offset_of!(MIB_TCPROW_OWNER_PID, dwLocalAddr),
            ))),
            local_port: port(word(row, offset_of!(MIB_TCPROW_OWNER_PID, dwLocalPort))),
            remote: IpAddr::V4(ipv4(word(
                row,
                offset_of!(MIB_TCPROW_OWNER_PID, dwRemoteAddr),
            ))),
            remote_port: port(word(row, offset_of!(MIB_TCPROW_OWNER_PID, dwRemotePort))),
            state: tcp_state_name(word(row, offset_of!(MIB_TCPROW_OWNER_PID, dwState))),
            pid: owner(word(row, offset_of!(MIB_TCPROW_OWNER_PID, dwOwningPid))),
        }),
    );

    let tcp6 = fetch_table(Table::Tcp(AF_INET6))?;
    sockets.extend(
        rows(&tcp6, size_of::<MIB_TCP6ROW_OWNER_PID>()).map(|row| RawSocket {
            protocol: Protocol::Tcp,
            local: IpAddr::V6(ipv6(row, offset_of!(MIB_TCP6ROW_OWNER_PID, ucLocalAddr))),
            local_port: port(word(row, offset_of!(MIB_TCP6ROW_OWNER_PID, dwLocalPort))),
            remote: IpAddr::V6(ipv6(row, offset_of!(MIB_TCP6ROW_OWNER_PID, ucRemoteAddr))),
            remote_port: port(word(row, offset_of!(MIB_TCP6ROW_OWNER_PID, dwRemotePort))),
            state: tcp_state_name(word(row, offset_of!(MIB_TCP6ROW_OWNER_PID, dwState))),
            pid: owner(word(row, offset_of!(MIB_TCP6ROW_OWNER_PID, dwOwningPid))),
        }),
    );

    let udp4 = fetch_table(Table::Udp(AF_INET))?;
    sockets.extend(
        rows(&udp4, size_of::<MIB_UDPROW_OWNER_PID>()).map(|row| RawSocket {
            protocol: Protocol::Udp,
            local: IpAddr::V4(ipv4(word(
                row,
                offset_of!(MIB_UDPROW_OWNER_PID, dwLocalAddr),
            ))),
            local_port: port(word(row, offset_of!(MIB_UDPROW_OWNER_PID, dwLocalPort))),
            remote: IpAddr::V4(Ipv4Addr::UNSPECIFIED),
            remote_port: 0,
            state: None,
            pid: owner(word(row, offset_of!(MIB_UDPROW_OWNER_PID, dwOwningPid))),
        }),
    );

    let udp6 = fetch_table(Table::Udp(AF_INET6))?;
    sockets.extend(
        rows(&udp6, size_of::<MIB_UDP6ROW_OWNER_PID>()).map(|row| RawSocket {
            protocol: Protocol::Udp,
            local: IpAddr::V6(ipv6(row, offset_of!(MIB_UDP6ROW_OWNER_PID, ucLocalAddr))),
            local_port: port(word(row, offset_of!(MIB_UDP6ROW_OWNER_PID, dwLocalPort))),
            remote: IpAddr::V6(Ipv6Addr::UNSPECIFIED),
            remote_port: 0,
            state: None,
            pid: owner(word(row, offset_of!(MIB_UDP6ROW_OWNER_PID, dwOwningPid))),
        }),
    );

    Ok(sockets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn row_layouts_are_whole_words() {
        for size in [
            size_of::<MIB_TCPROW_OWNER_PID>(),
            size_of::<MIB_TCP6ROW_OWNER_PID>(),
            size_of::<MIB_UDPROW_OWNER_PID>(),
            size_of::<MIB_UDP6ROW_OWNER_PID>(),
        ] {
            assert_eq!(size % WORD, 0);
        }
        assert_eq!(offset_of!(MIB_TCPTABLE_OWNER_PID, table), WORD);
    }

    #[test]
    fn ports_are_network_order_in_the_low_half() {
        let wire = u32::from(u16::to_be(8080)) | 0xABCD_0000;
        assert_eq!(port(wire), 8080);
    }

    #[test]
    fn rows_stop_at_the_reported_count() {
        let words = [2, 1, 2, 3, 4, 5, 6, 9, 9, 9];
        let decoded: Vec<_> = rows(&words, 3 * WORD).collect();
        assert_eq!(decoded, [&[1, 2, 3][..], &[4, 5, 6][..]]);
    }

    #[test]
    fn delete_tcb_reads_as_closed() {
        assert_eq!(tcp_state_name(12), Some("CLOSED"));
        assert_eq!(tcp_state_name(2), Some("LISTEN"));
        assert_eq!(tcp_state_name(99), None);
    }
}
