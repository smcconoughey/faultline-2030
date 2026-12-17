//! Internet joins through the match service: every path (direct, hole
//! punched UDP, relay) gets a guest into the game and keeps it in sync.
use faultline_core::*;
use std::net::{SocketAddr, UdpSocket};
use std::process::{Child, Command as Process};
use std::thread;
use std::time::{Duration, Instant};

struct Service(Child, SocketAddr);
impl Drop for Service {
    fn drop(&mut self) {
        let _ = self.0.kill();
    }
}

fn service() -> Service {
    let port = {
        let probe = UdpSocket::bind(("127.0.0.1", 0)).unwrap();
        probe.local_addr().unwrap().port()
    };
    let relay = {
        let probe = std::net::TcpListener::bind(("127.0.0.1", 0)).unwrap();
        probe.local_addr().unwrap().port()
    };
    let child = Process::new(env!("CARGO_BIN_EXE_matchmaker"))
        .args([port.to_string(), relay.to_string()])
        .spawn()
        .expect("matchmaker runs");
    thread::sleep(Duration::from_millis(300));
    Service(child, SocketAddr::from(([127, 0, 0, 1], port)))
}

fn players() -> Vec<PlayerConfig> {
    vec![
        PlayerConfig {
            faction: Faction::Coalition,
            team: 0,
            starting_credits: 6000,
        },
        PlayerConfig {
            faction: Faction::Meridian,
            team: 1,
            starting_credits: 6000,
        },
    ]
}

fn registered_host(svc: &Service, seed: u32) -> LanHost {
    let mut host = LanHost::bind("dustdevil", seed, players(), 0, 0).unwrap();
    host.listed = false;
    host.publish_to_directory(svc.1).unwrap();
    let start = Instant::now();
    while host.public_address().is_none() {
        assert!(
            start.elapsed() < Duration::from_secs(3),
            "service never confirmed the room"
        );
        host.poll();
        thread::sleep(Duration::from_millis(5));
    }
    host
}

fn join(host: &mut LanHost, svc: &Service, paths: Paths) -> LanClient {
    let route = Route {
        paths,
        ..Route::room(svc.1, &host.room())
    };
    let code = host.join_code().to_owned();
    let handle = thread::spawn(move || {
        LanClient::connect_route(route, &code, "Remote", None, Duration::from_secs(8))
    });
    while !handle.is_finished() {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    handle.join().unwrap().expect("join through the service")
}

fn play_in_sync(host: &mut LanHost, client: &mut LanClient) {
    let deadline = Instant::now() + Duration::from_secs(15);
    while !(host.is_started() && client.is_started()) {
        assert!(Instant::now() < deadline, "never started");
        host.step();
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(1));
    }
    let id = client
        .game
        .entities
        .values()
        .find(|e| e.owner == 1 && e.kind == EntityKind::Unit)
        .unwrap()
        .id;
    client
        .submit(Command::Move {
            ids: vec![id],
            x: 0,
            z: 0,
        })
        .unwrap();
    let target = host.game.tick + 90;
    while host.game.tick < target || client.game.tick < host.game.tick {
        assert!(
            Instant::now() < deadline,
            "stalled: host {} client {}",
            host.game.tick,
            client.game.tick
        );
        if host.game.tick < target {
            host.step();
        } else {
            host.poll();
        }
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(client.game.tick, host.game.tick);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    assert!(host.game.entities[&id].order != Order::Idle || host.game.entities[&id].x.abs() < 2000);
}

#[test]
fn a_room_join_goes_direct_when_it_can() {
    let svc = service();
    let mut host = registered_host(&svc, 3);
    let mut client = join(&mut host, &svc, Paths::default());
    assert_eq!(client.path, PathKind::Direct);
    play_in_sync(&mut host, &mut client);
}

#[test]
fn a_room_join_can_hole_punch_over_udp() {
    let svc = service();
    let mut host = registered_host(&svc, 4);
    let mut client = join(
        &mut host,
        &svc,
        Paths {
            direct: false,
            punch: true,
            relay: false,
        },
    );
    assert_eq!(client.path, PathKind::Punched);
    play_in_sync(&mut host, &mut client);
}

#[test]
fn a_room_join_falls_back_to_the_relay() {
    let svc = service();
    let mut host = registered_host(&svc, 5);
    let mut client = join(
        &mut host,
        &svc,
        Paths {
            direct: false,
            punch: false,
            relay: true,
        },
    );
    assert_eq!(client.path, PathKind::Relayed);
    play_in_sync(&mut host, &mut client);
}

#[test]
fn a_relayed_guest_reconnects_after_a_drop() {
    let svc = service();
    let mut host = registered_host(&svc, 6);
    let mut client = join(
        &mut host,
        &svc,
        Paths {
            direct: false,
            punch: false,
            relay: true,
        },
    );
    play_in_sync(&mut host, &mut client);
    client.debug_cut_connection();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        assert!(
            Instant::now() < deadline,
            "never came back: {:?}",
            client.drain_events()
        );
        host.step();
        client.poll();
        client.step();
        if client
            .drain_events()
            .iter()
            .any(|e| matches!(e, LanEvent::Reconnected))
        {
            break;
        }
        thread::sleep(Duration::from_millis(2));
    }
    assert_eq!(client.path, PathKind::Relayed);
}

#[test]
fn a_wrong_room_is_reported_and_a_wrong_code_is_refused() {
    let svc = service();
    let mut host = registered_host(&svc, 7);
    let err = LanClient::connect_room(svc.1, "ZZZZ-ZZZZ", "whatever", "x", Duration::from_secs(4))
        .err()
        .unwrap();
    assert!(err.contains("No game"), "{err}");
    let room = host.room();
    let svc_addr = svc.1;
    let handle = thread::spawn(move || {
        LanClient::connect_route(
            Route {
                paths: Paths {
                    direct: false,
                    punch: false,
                    relay: true,
                },
                ..Route::room(svc_addr, &room)
            },
            "WRONGCODE",
            "x",
            None,
            Duration::from_secs(8),
        )
    });
    while !handle.is_finished() {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    assert!(handle.join().unwrap().is_err());
    assert_eq!(host.connected_players(), 1);
}

#[test]
fn a_guessed_relay_ticket_is_refused() {
    use std::io::{BufRead, BufReader, Write};
    let svc = service();
    let _host = registered_host(&svc, 8);
    // A made-up ticket gets nothing: the relay just hangs up.
    let relay_port = {
        let s = UdpSocket::bind("127.0.0.1:0").unwrap();
        s.set_read_timeout(Some(Duration::from_secs(2))).unwrap();
        let req = serde_json::json!({"type":"meet","protocol":LAN_PROTOCOL,"room":_host.room(),"pad":"0".repeat(700)});
        s.send_to(req.to_string().as_bytes(), svc.1).unwrap();
        let mut buf = [0u8; 2048];
        let (n, _) = s.recv_from(&mut buf).unwrap();
        let v: serde_json::Value = serde_json::from_slice(&buf[..n]).unwrap();
        assert!(n <= 800, "answer bigger than the request");
        v["relay"].as_u64().unwrap() as u16
    };
    let mut leg = std::net::TcpStream::connect(("127.0.0.1", relay_port)).unwrap();
    leg.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
    leg.write_all(b"{\"type\":\"relay\",\"protocol\":7,\"ticket\":\"0123456789abcdef0123456789abcdef\",\"role\":\"guest\"}\n").unwrap();
    let mut line = String::new();
    let n = BufReader::new(leg).read_line(&mut line).unwrap_or(0);
    assert_eq!(n, 0, "a guessed ticket must not be relayed: {line}");
}
