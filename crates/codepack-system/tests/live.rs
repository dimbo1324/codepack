//! Smoke tests against the host OS's real tables.

use std::net::{TcpListener, UdpSocket};

use codepack_system::{PortInfo, Protocol, list_ports, list_processes, snapshot};

fn own_entries(ports: &[PortInfo], protocol: Protocol, port: u16) -> Vec<&PortInfo> {
    ports
        .iter()
        .filter(|entry| entry.protocol == protocol && entry.local_port == port)
        .filter(|entry| entry.local_address == "127.0.0.1")
        .collect()
}

#[test]
fn the_current_process_is_listed_with_a_name() {
    let processes = list_processes().unwrap();
    let me = processes
        .iter()
        .find(|process| process.pid == std::process::id())
        .expect("current process missing from the list");
    assert!(!me.name.is_empty());
    assert!(me.threads.is_some_and(|threads| threads >= 1));
    assert!(me.memory_bytes.is_some_and(|bytes| bytes > 0));
    assert!(me.exe_path.is_some());
}

#[test]
fn processes_are_sorted_by_pid() {
    let processes = list_processes().unwrap();
    assert!(processes.windows(2).all(|pair| pair[0].pid < pair[1].pid));
}

#[test]
fn a_bound_tcp_listener_is_seen_as_listen_with_our_pid() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let ports = list_ports().unwrap();
    let mine = own_entries(&ports, Protocol::Tcp, port);
    let entry = mine
        .iter()
        .find(|entry| entry.state.as_deref() == Some("LISTEN"))
        .unwrap_or_else(|| panic!("listener on {port} not found: {mine:?}"));
    assert_eq!(entry.pid, Some(std::process::id()));
    assert_eq!(entry.ip_version, 4);
    assert_eq!(entry.remote_address, None);
    assert!(
        entry
            .process_name
            .as_deref()
            .is_some_and(|name| !name.is_empty())
    );
}

#[test]
fn a_connected_tcp_pair_is_established() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let server_port = listener.local_addr().unwrap().port();
    let client = std::net::TcpStream::connect(("127.0.0.1", server_port)).unwrap();
    let (_accepted, _) = listener.accept().unwrap();
    let client_port = client.local_addr().unwrap().port();
    let ports = list_ports().unwrap();
    let entry = own_entries(&ports, Protocol::Tcp, client_port)
        .into_iter()
        .find(|entry| entry.remote_port == Some(server_port))
        .expect("client side of the loopback connection not found");
    assert_eq!(entry.state.as_deref(), Some("ESTABLISHED"));
    assert_eq!(entry.remote_address.as_deref(), Some("127.0.0.1"));
    assert_eq!(entry.pid, Some(std::process::id()));
}

#[test]
fn a_bound_udp_socket_is_seen_with_our_pid() {
    let socket = UdpSocket::bind("127.0.0.1:0").unwrap();
    let port = socket.local_addr().unwrap().port();
    let ports = list_ports().unwrap();
    let mine = own_entries(&ports, Protocol::Udp, port);
    let entry = mine
        .first()
        .unwrap_or_else(|| panic!("udp socket on {port} not found"));
    assert_eq!(entry.pid, Some(std::process::id()));
    assert_eq!(entry.state, None);
    assert_eq!(entry.remote_address, None);
}

#[test]
fn ports_are_sorted_by_protocol_port_and_address() {
    let _listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let ports = list_ports().unwrap();
    let rank = |protocol: Protocol| u8::from(protocol == Protocol::Udp);
    assert!(ports.windows(2).all(|pair| {
        let left = (
            rank(pair[0].protocol),
            pair[0].local_port,
            &pair[0].local_address,
        );
        let right = (
            rank(pair[1].protocol),
            pair[1].local_port,
            &pair[1].local_address,
        );
        left <= right
    }));
}

#[test]
fn a_snapshot_carries_both_lists_and_a_timestamp() {
    let snapshot = snapshot().unwrap();
    assert!(!snapshot.processes.is_empty());
    assert!(snapshot.taken_at_unix > 1_700_000_000);
    let json = serde_json::to_value(&snapshot).unwrap();
    assert!(json["processes"].is_array());
    assert!(json["ports"].is_array());
}
