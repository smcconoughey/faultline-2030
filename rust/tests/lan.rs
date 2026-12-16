//! Loopback tests for the LAN host and client.
use faultline_core::*;
use std::io::{BufRead, BufReader, Write};
use std::net::{SocketAddr, TcpStream};
use std::thread;
use std::time::{Duration, Instant};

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

fn host() -> (LanHost, SocketAddr) {
    let host = LanHost::bind("dustdevil", 77, players(), 0, 0).expect("host binds");
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    (host, addr)
}

/// Keep the host polling until `f` running on another thread finishes.
fn with_host<T: Send + 'static>(host: &mut LanHost, f: impl FnOnce() -> T + Send + 'static) -> T {
    let handle = thread::spawn(f);
    while !handle.is_finished() {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    handle.join().expect("client thread")
}

fn connect(host: &mut LanHost, addr: SocketAddr) -> LanClient {
    let code = host.join_code().to_owned();
    with_host(host, move || {
        LanClient::connect(addr, &code, "Tester", None, Duration::from_secs(5)).expect("join")
    })
}

fn run_until(
    host: &mut LanHost,
    client: &mut LanClient,
    done: impl Fn(&LanHost, &LanClient) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while !done(host, client) {
        if Instant::now() >= deadline {
            let ev = client.drain_events();
            panic!(
                "timed out: host {} client {} started {} {} events {:?}",
                host.game.tick,
                client.game.tick,
                host.is_started(),
                client.is_started(),
                ev
            );
        }
        host.step();
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(1));
    }
}

#[test]
fn host_and_client_stay_in_sync_through_commands() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    assert_eq!(client.player, 1);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });

    let dozer = |g: &Game, owner| {
        g.entities
            .values()
            .find(|e| e.owner == owner && e.kind == EntityKind::Unit)
            .unwrap()
            .id
    };
    let d1 = dozer(&client.game, 1);
    let d0 = dozer(&host.game, 0);
    client
        .submit(Command::Move {
            ids: vec![d1],
            x: 0,
            z: 0,
        })
        .expect("client order");
    host.submit_local(Command::Move {
        ids: vec![d0],
        x: 0,
        z: 0,
    })
    .expect("host order");
    // Orders for units the sender does not own are refused locally.
    assert!(client.submit(Command::Stop { ids: vec![d0] }).is_err());

    let target = host.game.tick + 120;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    // Let the client catch up with the paused host.
    let deadline = Instant::now() + Duration::from_secs(10);
    while client.game.tick < host.game.tick {
        assert!(Instant::now() < deadline, "client never caught up");
        host.poll();
        client.poll();
        client.step();
    }
    assert_eq!(client.game.tick, host.game.tick);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    let moved =
        |g: &Game, id| g.entities[&id].order != Order::Idle || g.entities[&id].x.abs() < 2000;
    assert!(
        moved(&host.game, d1),
        "the client's order should reach the host"
    );
    assert!(client
        .drain_events()
        .iter()
        .all(|e| !matches!(e, LanEvent::Desync { .. } | LanEvent::Disconnected(_))));
}

#[test]
fn debug_spawns_are_refused_locally() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    let credits = host.game.players[0].credits;
    let entities = host.game.entities.len();
    let spawn = Command::SpawnCatalogUnit {
        unit_id: "c_ranger".into(),
        x: 0,
        z: 0,
    };
    assert_eq!(
        host.submit_local(spawn.clone()),
        Err(GameError::InvalidCommand)
    );
    assert_eq!(client.submit(spawn), Err(GameError::InvalidCommand));
    let raw = Command::Spawn {
        x: 0,
        z: 0,
        spec: UnitSpec::tank(),
    };
    assert_eq!(client.submit(raw), Err(GameError::InvalidCommand));
    for _ in 0..20 {
        host.step();
    }
    assert_eq!(host.game.players[0].credits, credits);
    assert_eq!(host.game.entities.len(), entities);
}

#[test]
fn host_rejects_spawn_commands_sent_over_the_wire() {
    let (mut host, addr) = host();
    let code = host.join_code().to_owned();
    let replies = with_host(&mut host, move || {
        let mut s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let mut send = |v: serde_json::Value| s.write_all(format!("{v}\n").as_bytes()).unwrap();
        send(
            serde_json::json!({"type":"hello","protocol":LAN_PROTOCOL,"code":code,"name":"Cheater","resume":""}),
        );
        let cmds = [
            serde_json::json!({"k":"spawn-catalog","unit_id":"c_ranger","x":0,"z":0}),
            serde_json::json!({"k":"spawn","x":0,"z":0,"spec":{"hp":99999,"speed":9000,"damage":9999,
                "range":99999,"reload":1,"cost":0,"class":2,"damage_kind":0}}),
        ];
        for (i, c) in cmds.iter().enumerate() {
            send(
                serde_json::json!({"type":"command","protocol":LAN_PROTOCOL,"tick":1,"sequence":i,"command":c}),
            );
        }
        let mut reader = BufReader::new(s.try_clone().unwrap());
        let mut errors = Vec::new();
        let mut line = String::new();
        while errors.len() < 2 && reader.read_line(&mut line).unwrap_or(0) > 0 {
            let v: serde_json::Value = serde_json::from_str(&line).unwrap();
            if v["type"] == "error" {
                errors.push(v["reason"].as_str().unwrap_or("").to_owned());
            }
            line.clear();
        }
        errors
    });
    assert_eq!(replies, vec!["invalid-command", "invalid-command"]);
    assert_eq!(host.game.entities.len(), 4);
}

#[test]
fn late_client_orders_are_rescheduled_not_rejected() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    // The host runs ahead, as it does when the client has network delay.
    for _ in 0..5 {
        host.step();
    }
    let d1 = client
        .game
        .entities
        .values()
        .find(|e| e.owner == 1 && e.kind == EntityKind::Unit)
        .unwrap()
        .id;
    client
        .submit(Command::Move {
            ids: vec![d1],
            x: 0,
            z: 0,
        })
        .expect("client order");
    let target = host.game.tick + 60;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    while client.game.tick < host.game.tick {
        host.poll();
        client.poll();
        client.step();
    }
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    assert_ne!(host.game.entities[&d1].order, Order::Idle);
    let events = client.drain_events();
    assert!(
        events.iter().all(|e| !matches!(
            e,
            LanEvent::CommandRejected(_)
                | LanEvent::Resyncing
                | LanEvent::Desync { .. }
                | LanEvent::Disconnected(_)
        )),
        "{events:?}"
    );
}

#[test]
fn joining_players_get_the_hosts_match_rules() {
    let (mut host, addr) = host();
    let rules = MatchRules { fog: false, drops: true, vp: true };
    host.set_rules(rules).unwrap();
    let client = connect(&mut host, addr);
    assert!(!client.game.fog);
    assert!(client.game.drops.on && client.game.vp.on);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}
