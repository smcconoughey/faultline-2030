//! The UDP match directory (src/bin/matchmaker.rs): hosts are listed only
//! after proving their address, and answers never outgrow requests.
use faultline_core::*;
use std::net::{SocketAddr, UdpSocket};
use std::process::{Child, Command};
use std::thread;
use std::time::{Duration, Instant};

struct Directory(Child, SocketAddr);
impl Drop for Directory {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn directory() -> Directory {
    let port = {
        let probe = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        probe.local_addr().unwrap().port()
    };
    let child = Command::new(env!("CARGO_BIN_EXE_matchmaker"))
        .arg(port.to_string())
        .spawn()
        .expect("matchmaker runs");
    thread::sleep(Duration::from_millis(300));
    Directory(child, SocketAddr::from(([127, 0, 0, 1], port)))
}

fn players() -> Vec<PlayerConfig> {
    vec![
        PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
        PlayerConfig { faction: Faction::Meridian, team: 1, starting_credits: 6000 },
    ]
}

#[test]
fn a_host_is_listed_after_answering_the_challenge() {
    let dir = directory();
    let mut host = LanHost::bind("dustdevil", 5, players(), 0, 0).unwrap();
    host.publish_to_directory(dir.1).unwrap();
    let start = Instant::now();
    while start.elapsed() < Duration::from_millis(800) {
        host.poll();
        thread::sleep(Duration::from_millis(10));
    }
    let found = LanClient::discover_directory(dir.1, Duration::from_secs(2)).unwrap();
    assert!(found.iter().any(|a| a.tcp_port == host.tcp_port), "{found:?}");
}

#[test]
fn an_unproven_publish_is_not_listed_and_small_requests_get_nothing_big() {
    let dir = directory();
    let s = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
    s.set_read_timeout(Some(Duration::from_millis(300))).unwrap();
    let publish = serde_json::json!({"type":"publish","protocol":LAN_PROTOCOL,"name":"Fake","map":"dustdevil",
        "players":1,"capacity":2,"started":false,"tcp_port":4444,"token":"guess"});
    s.send_to(publish.to_string().as_bytes(), dir.1).unwrap();
    let mut buf = [0u8; 4096];
    let (n, _) = s.recv_from(&mut buf).expect("a challenge comes back");
    let reply: serde_json::Value = serde_json::from_slice(&buf[..n]).unwrap();
    assert_eq!(reply["type"], "challenge");
    assert!(n <= publish.to_string().len(), "challenge {n} bytes is larger than the publish");
    // Never echoed, so never listed.
    let found = LanClient::discover_directory(dir.1, Duration::from_secs(1)).unwrap();
    assert!(found.iter().all(|a| a.tcp_port != 4444), "{found:?}");
    // An unpadded list request is too small to carry an answer.
    thread::sleep(Duration::from_millis(600));
    s.send_to(serde_json::json!({"type":"list","protocol":LAN_PROTOCOL,"offset":0}).to_string().as_bytes(), dir.1).unwrap();
    if let Ok((n, _)) = s.recv_from(&mut buf) {
        assert!(n <= 120, "a {n}-byte answer to a tiny request");
    }
}
