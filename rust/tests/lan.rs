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
    // HQs, builders and each nation's opening force.
    let before = host.game.entities.len();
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
            if line.trim().is_empty() {
                line.clear();
                continue;
            }
            let v: serde_json::Value = serde_json::from_str(&line).unwrap();
            if v["type"] == "error" {
                errors.push(v["reason"].as_str().unwrap_or("").to_owned());
            }
            line.clear();
        }
        errors
    });
    assert_eq!(replies, vec!["invalid-command", "invalid-command"]);
    assert_eq!(host.game.entities.len(), before);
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
    let rules = MatchRules {
        fog: false,
        drops: true,
        vp: true,
        sky: true,
    };
    host.set_rules(rules).unwrap();
    let client = connect(&mut host, addr);
    assert!(!client.game.fog);
    assert!(client.game.drops.on && client.game.vp.on);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn lobby_rule_changes_reach_guests_before_the_start() {
    let (mut host, addr) = host();
    host.set_manual_start(true);
    let on = MatchRules {
        fog: true,
        drops: false,
        vp: true,
        sky: true,
    };
    host.set_rules(on).unwrap();
    let mut client = connect(&mut host, addr);
    assert!(client.game.vp.on && client.rules().vp);
    // The host turns strategic victory off in the lobby.
    host.set_rules(MatchRules { vp: false, ..on }).unwrap();
    assert!(!host.game.vp.on);
    run_until(&mut host, &mut client, |_, c| !c.rules().vp);
    assert!(!client.game.vp.on);
    assert!(!client.is_started());
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    // And back on.
    host.set_rules(on).unwrap();
    run_until(&mut host, &mut client, |_, c| c.rules().vp);
    assert!(client.game.vp.on);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}

// ---------------------------------------------------------------------------
// Fault recovery

fn three_players() -> Vec<PlayerConfig> {
    let mut p = players();
    p.push(PlayerConfig {
        faction: Faction::Ashfall,
        team: 1,
        starting_credits: 6000,
    });
    p
}

/// Step host and clients on a loose 30 Hz-ish clock until `done`.
fn run_all(
    host: &mut LanHost,
    clients: &mut [&mut LanClient],
    secs: u64,
    done: impl Fn(&LanHost, &[&mut LanClient]) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(secs);
    while !done(host, clients) {
        if Instant::now() >= deadline {
            let ev: Vec<_> = clients.iter_mut().map(|c| c.drain_events()).collect();
            panic!(
                "timed out: host tick {} running {} waiting {:?}; clients {:?}; events {:?}",
                host.game.tick,
                host.is_started(),
                host.waiting_for(),
                clients
                    .iter()
                    .map(|c| (c.game.tick, c.is_started(), c.is_reconnecting()))
                    .collect::<Vec<_>>(),
                ev
            );
        }
        host.step();
        for c in clients.iter_mut() {
            c.poll();
            c.step();
        }
        thread::sleep(Duration::from_millis(1));
    }
}

/// Let every client reach the host's tick with the host's clock stopped.
fn settle(host: &mut LanHost, clients: &mut [&mut LanClient]) {
    let deadline = Instant::now() + Duration::from_secs(10);
    while clients.iter().any(|c| c.game.tick < host.game.tick) {
        assert!(Instant::now() < deadline, "clients never caught up");
        host.poll();
        for c in clients.iter_mut() {
            c.poll();
            c.step();
        }
        thread::sleep(Duration::from_millis(1));
    }
}

fn first_unit(g: &Game, owner: usize) -> EntityId {
    g.entities
        .values()
        .find(|e| e.owner == owner && e.kind == EntityKind::Unit)
        .unwrap()
        .id
}

#[test]
fn snapshots_round_trip_exactly_and_stay_in_step() {
    let mut a = Game::new_on_map(
        Config {
            seed: 9,
            half_extent_milli: 120_000,
            players: three_players(),
        },
        "dustdevil",
    )
    .unwrap();
    for _ in 0..30 * 90 {
        for p in 0..3 {
            a.ai_step(p, 2).unwrap();
        }
        a.step();
    }
    let bytes = serde_json::to_vec(&a).unwrap();
    let mut b: Game = serde_json::from_slice(&bytes).unwrap();
    assert_eq!(
        a.fingerprint(),
        b.fingerprint(),
        "a snapshot must restore the same state"
    );
    for _ in 0..30 * 30 {
        for p in 0..3 {
            a.ai_step(p, 2).unwrap();
            b.ai_step(p, 2).unwrap();
        }
        a.step();
        b.step();
    }
    assert_eq!(
        a.fingerprint(),
        b.fingerprint(),
        "restored games must keep stepping alike"
    );
    assert_eq!(
        serde_json::to_vec(&a).unwrap(),
        serde_json::to_vec(&b).unwrap()
    );
}

#[test]
fn a_desynced_client_resyncs_once_and_stays_in_sync() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    let target = host.game.tick + 30;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    client.drain_events();
    // Corrupt the client's state.
    client.game.players[0].credits += 1234;
    let target = host.game.tick + 120;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target && h.is_started() && c.is_started()
    });
    settle(&mut host, &mut [&mut client]);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    let events = client.drain_events();
    let resyncs = events
        .iter()
        .filter(|e| matches!(e, LanEvent::Resynced))
        .count();
    assert_eq!(resyncs, 1, "{events:?}");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, LanEvent::Disconnected(_))),
        "{events:?}"
    );
}

#[test]
fn a_dropped_client_reconnects_by_itself_from_a_snapshot() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    let d1 = first_unit(&client.game, 1);
    client
        .submit(Command::Move {
            ids: vec![d1],
            x: 0,
            z: 0,
        })
        .unwrap();
    let target = host.game.tick + 90;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    client.drain_events();
    let token = client.resume_token.clone();

    client.debug_cut_connection();
    assert!(client.is_reconnecting());
    // The host stops the clock for the missing player, then carries on.
    let paused_at = host.game.tick;
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started() && h.game.tick > paused_at + 60
    });
    settle(&mut host, &mut [&mut client]);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
    assert!(host.ai_seats().is_empty(), "the player came back in time");
    let events = client.drain_events();
    assert!(events.contains(&LanEvent::Reconnected), "{events:?}");
    assert!(events.contains(&LanEvent::Resynced), "{events:?}");
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, LanEvent::Disconnected(_))),
        "{events:?}"
    );
    assert_eq!(client.resume_token, token, "the seat keeps its token");
    // Orders still work after the reconnect.
    let d1 = first_unit(&client.game, 1);
    client.submit(Command::Stop { ids: vec![d1] }).unwrap();
    let target = host.game.tick + 30;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    settle(&mut host, &mut [&mut client]);
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn a_player_who_leaves_is_replaced_by_a_computer_on_every_peer() {
    let mut host = LanHost::bind("dustdevil", 31, three_players(), 0, 0).unwrap();
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut a = connect(&mut host, addr);
    let mut b = connect(&mut host, addr);
    assert_eq!((a.player, b.player), (1, 2));
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| {
        h.is_started() && c.iter().all(|c| c.is_started())
    });
    let target = host.game.tick + 30;
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| {
        h.game.tick >= target && c.iter().all(|c| c.game.tick >= target)
    });
    drop(b); // leaves on purpose
    let units_before = host.game.entities.values().filter(|e| e.owner == 2).count();
    // The computer player builds up the abandoned seat while the match runs.
    let target = host.game.tick + 30 * 60;
    run_all(&mut host, &mut [&mut a], 60, |h, c| {
        h.game.tick >= target && c[0].game.tick >= target
    });
    settle(&mut host, &mut [&mut a]);
    assert_eq!(host.ai_seats(), vec![2]);
    assert_eq!(a.ai_seats(), vec![2]);
    assert_eq!(
        a.game.fingerprint(),
        host.game.fingerprint(),
        "computer seats must not desync"
    );
    let units_after = host.game.entities.values().filter(|e| e.owner == 2).count();
    assert!(
        units_after > units_before,
        "the computer should play the seat"
    );
    let events = a.drain_events();
    assert!(
        events.contains(&LanEvent::SeatToAi { player: 2 }),
        "{events:?}"
    );
    assert!(
        !events
            .iter()
            .any(|e| matches!(e, LanEvent::Resyncing | LanEvent::Desync { .. })),
        "{events:?}"
    );
}

#[test]
fn a_seat_whose_player_never_returns_goes_to_a_computer() {
    let mut host = LanHost::bind("dustdevil", 32, three_players(), 0, 0).unwrap();
    host.set_seat_hold(Duration::from_millis(400));
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut a = connect(&mut host, addr);
    let mut b = connect(&mut host, addr);
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| {
        h.is_started() && c.iter().all(|c| c.is_started())
    });
    // A crash: the connection dies and the client never comes back.
    b.debug_cut_connection();
    drop(b);
    let paused = host.game.tick;
    run_all(&mut host, &mut [&mut a], 10, |h, _| {
        !h.waiting_for().is_empty() || h.game.tick > paused + 5
    });
    let target = host.game.tick + 90;
    run_all(&mut host, &mut [&mut a], 20, |h, c| {
        h.game.tick >= target && c[0].game.tick >= target
    });
    settle(&mut host, &mut [&mut a]);
    assert_eq!(host.ai_seats(), vec![2]);
    assert_eq!(a.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn a_client_that_fell_behind_catches_up_quickly() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    // The client's window hitched for three seconds.
    for _ in 0..90 {
        host.step();
    }
    thread::sleep(Duration::from_millis(50));
    let mut calls = 0;
    while client.game.tick < host.game.tick {
        client.poll();
        client.step();
        calls += 1;
        assert!(calls < 60, "catching up took {calls} steps");
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn oversized_orders_are_refused_where_they_are_made() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    let d0 = first_unit(&host.game, 0);
    let d1 = first_unit(&client.game, 1);
    let mut ids0 = vec![d0; 1];
    ids0.extend(1_000_000..1_004_000);
    let mut ids1 = vec![d1; 1];
    ids1.extend(1_000_000..1_004_000);
    assert!(host.submit_local(Command::Stop { ids: ids0 }).is_err());
    assert!(client.submit(Command::Stop { ids: ids1 }).is_err());
    // And nobody lost their connection over it.
    let target = host.game.tick + 30;
    run_until(&mut host, &mut client, |h, c| {
        h.game.tick >= target && c.game.tick >= target
    });
    assert!(!client
        .drain_events()
        .iter()
        .any(|e| matches!(e, LanEvent::Disconnected(_))));
}

#[test]
fn a_command_flood_is_rate_limited() {
    let (mut host, addr) = host();
    let code = host.join_code().to_owned();
    let limited = with_host(&mut host, move || {
        let mut s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_secs(5))).unwrap();
        let hello = serde_json::json!({"type":"hello","protocol":LAN_PROTOCOL,"code":code,"name":"Spammer","resume":""});
        let mut out = format!("{hello}\n");
        for i in 0..200 {
            let c = serde_json::json!({"type":"command","protocol":LAN_PROTOCOL,"tick":1,"sequence":i,
                "command":{"k":"stop","ids":[]}});
            out.push_str(&format!("{c}\n"));
        }
        s.write_all(out.as_bytes()).unwrap();
        let mut reader = BufReader::new(s);
        let mut line = String::new();
        let mut limited = 0;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(3)
            && reader.read_line(&mut line).unwrap_or(0) > 0
        {
            if line.contains("rate-limited") {
                limited += 1;
            }
            if limited > 100 {
                break;
            }
            line.clear();
        }
        limited
    });
    assert!(limited > 100, "only {limited} refused");
}

#[test]
fn closing_the_host_ends_the_match_for_clients() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| {
        h.is_started() && c.is_started()
    });
    drop(host);
    let deadline = Instant::now() + Duration::from_secs(5);
    while !client.is_disconnected() {
        assert!(Instant::now() < deadline, "client never noticed");
        client.poll();
        thread::sleep(Duration::from_millis(5));
    }
    let events = client.drain_events();
    assert!(events.contains(&LanEvent::HostLeft), "{events:?}");
    assert!(!client.is_reconnecting());
}

#[test]
fn the_lan_browser_finds_a_local_game_without_blocking() {
    let (mut host, _addr) = host();
    assert_ne!(host.discovery_port, 0);
    let mut scanner = LanScanner::new(host.discovery_port);
    let deadline = Instant::now() + Duration::from_secs(5);
    loop {
        let t = Instant::now();
        let games = scanner.poll();
        assert!(t.elapsed() < Duration::from_millis(20), "poll blocked");
        if let Some(g) = games.iter().find(|g| g.tcp_port == host.tcp_port) {
            assert_eq!(g.code, host.join_code());
            assert_eq!(g.capacity, 2);
            break;
        }
        assert!(Instant::now() < deadline, "game not found");
        host.poll();
        thread::sleep(Duration::from_millis(5));
    }
}

#[test]
fn a_busy_port_falls_back_instead_of_failing() {
    let first = LanHost::bind("dustdevil", 1, players(), 0, 0).unwrap();
    let second = LanHost::bind(
        "dustdevil",
        2,
        players(),
        first.tcp_port,
        first.discovery_port,
    )
    .expect("second host on the same computer");
    assert_ne!(second.tcp_port, first.tcp_port);
}

#[test]
fn a_player_spamming_resync_cannot_hold_the_match_and_loses_the_seat() {
    let mut host = LanHost::bind("dustdevil", 41, three_players(), 0, 0).unwrap();
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut good = connect(&mut host, addr);
    let code = host.join_code().to_owned();
    // A raw peer that joins properly, then asks for the state over and over.
    let (tx, rx) = std::sync::mpsc::channel::<()>();
    let griefer = thread::spawn(move || {
        let s = TcpStream::connect(addr).unwrap();
        s.set_read_timeout(Some(Duration::from_millis(50))).unwrap();
        let mut w = s.try_clone().unwrap();
        let mut send = move |v: serde_json::Value| {
            let _ = w.write_all(format!("{v}\n").as_bytes());
        };
        send(serde_json::json!({"type":"hello","protocol":LAN_PROTOCOL,"code":code,"name":"Griefer","resume":""}));
        let mut reader = BufReader::new(s.try_clone().unwrap());
        // Join properly and wait for the match to start.
        let joined = Instant::now();
        loop {
            assert!(joined.elapsed() < Duration::from_secs(10), "never started");
            let mut line = String::new();
            if reader.read_line(&mut line).is_err() || line.trim().is_empty() {
                continue;
            }
            let v: serde_json::Value = serde_json::from_str(&line).unwrap();
            if v["type"] == "replay-end" {
                send(serde_json::json!({"type":"ready","protocol":LAN_PROTOCOL,"tick":v["tick"],"hash":v["hash"]}));
            }
            if v["type"] == "start" {
                break;
            }
        }
        let mut kicked = false;
        let start = Instant::now();
        while start.elapsed() < Duration::from_secs(25) && !kicked {
            send(serde_json::json!({"type":"resync","protocol":LAN_PROTOCOL}));
            let until = Instant::now() + Duration::from_millis(2100);
            while Instant::now() < until {
                let mut line = String::new();
                match reader.read_line(&mut line) {
                    Ok(0) => {
                        kicked = true;
                        break;
                    }
                    Ok(_) => {
                        if line.contains("too-many-resyncs") {
                            kicked = true;
                            break;
                        }
                        // Answer each snapshot with a bad ready, as a broken
                        // client would.
                        if line.contains("snapshot-end") {
                            send(serde_json::json!({"type":"ready","protocol":LAN_PROTOCOL,"tick":0,"hash":1}));
                        }
                    }
                    Err(_) => {}
                }
            }
        }
        let _ = tx.send(());
        kicked
    });
    let deadline = Instant::now() + Duration::from_secs(30);
    while rx.try_recv().is_err() {
        assert!(Instant::now() < deadline, "griefer thread hung");
        host.step();
        good.poll();
        good.step();
        thread::sleep(Duration::from_millis(5));
    }
    assert!(griefer.join().unwrap(), "the griefer was never cut off");
    // Their seat went to the computer and the match runs again.
    run_all(&mut host, &mut [&mut good], 15, |h, c| h.is_started() && c[0].is_started());
    assert!(host.ai_seats().contains(&2), "seats {:?}", host.ai_seats());
    let t = host.game.tick + 60;
    run_all(&mut host, &mut [&mut good], 15, |h, _| h.game.tick >= t);
    settle(&mut host, &mut [&mut good]);
    assert_eq!(good.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn guests_pick_their_own_faction_and_general_in_the_lobby() {
    let seats = vec![
        SeatSetup::human(Faction::Coalition, 1, 6000),
        SeatSetup::human(Faction::Meridian, 2, 6000),
        SeatSetup { ai: Some(1), ..SeatSetup::human(Faction::Ashfall, 2, 6000) },
    ];
    let mut host = LanHost::open("dustdevil", 52, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    host.set_host_name("Alice");
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    // The computer seat is not open to people: one guest fills the match.
    assert_eq!(host.player_capacity(), 2);
    let mut guest = connect(&mut host, addr);
    assert_eq!(guest.player, 1);
    let uk_general = Game::generals_of(Faction::Uk)[1].clone();
    guest.pick(Some(Faction::Uk), Some(&uk_general)).unwrap();
    host.configure_seat(0, Faction::Russia, None, 1).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| {
        h.everyone_ready()
            && c[0].game.players[1].faction == Faction::Uk
            && c[0].game.players[0].faction == Faction::Russia
    });
    assert_eq!(guest.names().get(&0).map(String::as_str), Some("Alice"));
    // Nothing starts until the host says so.
    for _ in 0..20 {
        host.step();
        guest.poll();
        guest.step();
    }
    assert!(!host.has_started());
    host.start();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.is_started() && c[0].is_started());
    assert_eq!(host.game.players[1].general, uk_general);
    assert_eq!(guest.game.players[1].general, uk_general);
    // The computer seat plays on both peers from the first tick.
    let t = host.game.tick + 900;
    run_all(&mut host, &mut [&mut guest], 20, |h, _| h.game.tick >= t);
    settle(&mut host, &mut [&mut guest]);
    assert_eq!(guest.game.fingerprint(), host.game.fingerprint());
    assert!(host.game.entities.values().filter(|e| e.owner == 2).count() > 4, "the AI seat never built");
    // Too late to change seats now.
    assert!(guest.pick(Some(Faction::Korea), None).is_err());
}

#[test]
fn strangers_cannot_fill_the_host_with_idle_connections() {
    use std::io::Read;
    let (mut host, addr) = host();
    let mut idle: Vec<TcpStream> = (0..10).filter_map(|_| TcpStream::connect(addr).ok()).collect();
    for _ in 0..50 {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    // Only a few silent sockets from one address are kept; the rest are cut at once.
    let cut = idle
        .iter_mut()
        .filter(|s| {
            s.set_read_timeout(Some(Duration::from_millis(100))).unwrap();
            let mut b = [0u8; 16];
            match (&**s).read(&mut b) {
                Ok(0) => true,
                Err(e) => e.kind() == std::io::ErrorKind::ConnectionReset,
                Ok(_) => false,
            }
        })
        .count();
    assert!(cut >= 6, "only {cut} of 10 idle sockets were refused");
    // The kept ones time out without a hello, and a real player gets in.
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(6) {
        host.poll();
        thread::sleep(Duration::from_millis(5));
    }
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| h.is_started() && c.is_started());
    drop(idle);
}

#[test]
fn seats_start_where_the_host_put_them() {
    // Host on map start 3, guest on start 1, start 2 left empty.
    let seats = vec![
        SeatSetup { start: Some(2), ..SeatSetup::human(Faction::Coalition, 1, 6000) },
        SeatSetup { start: Some(0), ..SeatSetup::human(Faction::Meridian, 2, 6000) },
    ];
    let mut host = LanHost::open("tripoint", 61, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    let layout = GameCatalog::embedded().map_layout("tripoint").unwrap();
    let at = |i: usize| ((layout.starts[i].x * 1000.0).round() as i32, (layout.starts[i].z * 1000.0).round() as i32);
    let near = |got: (i32, i32), want: (i32, i32)| (got.0 - want.0).abs() < 2000 && (got.1 - want.1).abs() < 2000;
    assert!(near(host.game.starts[0], at(2)), "host at {:?}, start 3 is {:?}", host.game.starts[0], at(2));
    assert!(near(host.game.starts[1], at(0)), "guest at {:?}, start 1 is {:?}", host.game.starts[1], at(0));
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut guest = connect(&mut host, addr);
    assert_eq!(guest.game.starts, host.game.starts);
    // Still true after the lobby changes a seat.
    host.configure_seat(0, Faction::Russia, None, 1).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.everyone_ready() && c[0].game.players[0].faction == Faction::Russia);
    assert!(near(host.game.starts[0], at(2)));
    assert_eq!(guest.game.starts, host.game.starts);
    host.start();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.is_started() && c[0].is_started());
    let t = host.game.tick + 120;
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.game.tick >= t);
    settle(&mut host, &mut [&mut guest]);
    assert_eq!(guest.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn unassigned_players_take_the_free_starts_and_clashes_are_refused() {
    let cfg = |n: usize| Config {
        seed: 3,
        half_extent_milli: 1,
        players: (0..n)
            .map(|i| PlayerConfig { faction: Faction::Coalition, team: i as u8, starting_credits: 5000 })
            .collect(),
    };
    let plain = Game::new_on_map(cfg(3), "tripoint").unwrap();
    let moved = Game::new_on_map_at(cfg(3), "tripoint", &[None, Some(0), None]).unwrap();
    // Player 1 asked for start 1, so player 0 takes start 2 and player 2 start 3.
    assert_eq!(moved.starts, vec![plain.starts[1], plain.starts[0], plain.starts[2]]);
    assert!(Game::new_on_map_at(cfg(2), "tripoint", &[Some(1), Some(1)]).is_err());
}

#[test]
fn guests_pick_a_start_and_say_ready_before_the_host_starts() {
    let seats = vec![
        SeatSetup::human(Faction::Coalition, 1, 6000),
        SeatSetup::human(Faction::Meridian, 2, 6000),
        SeatSetup { ai: Some(1), ..SeatSetup::human(Faction::Ashfall, 3, 6000) },
    ];
    let mut host = LanHost::open("tripoint", 71, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    assert_eq!(host.seat_setups().iter().map(|s| s.start).collect::<Vec<_>>(), vec![Some(0), Some(1), Some(2)]);
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut guest = connect(&mut host, addr);
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.everyone_ready());
    // In sync is not enough: the guest hasn't said ready yet.
    assert!(!host.all_ready());
    assert_eq!(host.lobby_ready(), vec![true, false, false]);
    // The guest takes the computer's start (they swap) but not the host's.
    guest.pick_start(0).unwrap();
    guest.pick_start(2).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.seat_setups()[1].start == Some(2) && c[0].game.starts == h.game.starts && h.everyone_ready());
    assert_eq!(host.seat_setups()[0].start, Some(0));
    assert_eq!(host.seat_setups()[2].start, Some(1));
    guest.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.all_ready() && c[0].is_ready(1));
    // A change to the setup asks everyone again.
    host.configure_seat(0, Faction::Russia, None, 1).unwrap();
    assert!(!host.all_ready());
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.everyone_ready() && !c[0].is_ready(1));
    guest.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.all_ready());
    // The host moves a seat too.
    host.set_seat_start(0, 1, None).unwrap();
    assert_eq!(host.seat_setups()[2].start, Some(0));
    guest.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.all_ready());
    host.start();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.is_started() && c[0].is_started());
    let t = host.game.tick + 60;
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.game.tick >= t);
    settle(&mut host, &mut [&mut guest]);
    assert_eq!(guest.game.fingerprint(), host.game.fingerprint());
    let layout = GameCatalog::embedded().map_layout("tripoint").unwrap();
    let at = |i: usize| ((layout.starts[i].x * 1000.0).round() as i32, (layout.starts[i].z * 1000.0).round() as i32);
    let near = |got: (i32, i32), want: (i32, i32)| (got.0 - want.0).abs() < 2000 && (got.1 - want.1).abs() < 2000;
    assert!(near(guest.game.starts[1], at(2)) && near(guest.game.starts[0], at(1)));
}

#[test]
fn players_pick_colours_in_the_lobby_without_clearing_ready() {
    use faultline_core::lan::assign_colors;
    // Asked-for colours stick, repeats and the rest take the lowest free.
    assert_eq!(assign_colors(&[Some(3), None, Some(3), Some(0)]), vec![3, 1, 2, 0]);
    let seats = vec![
        SeatSetup { color: Some(5), ..SeatSetup::human(Faction::Coalition, 1, 6000) },
        SeatSetup::human(Faction::Meridian, 2, 6000),
        SeatSetup { ai: Some(1), ..SeatSetup::human(Faction::Ashfall, 3, 6000) },
    ];
    let mut host = LanHost::open("tripoint", 81, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    assert_eq!(host.colors(), &[5, 0, 1]);
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut guest = connect(&mut host, addr);
    // The guest hears the colours in the welcome.
    assert_eq!(guest.colors(), &[5, 0, 1]);
    run_all(&mut host, &mut [&mut guest], 10, |h, _| h.everyone_ready());
    guest.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.all_ready() && c[0].is_ready(1));
    let fingerprint = host.game.fingerprint();
    // A guest can't take the host's colour, but swaps with the computer.
    guest.pick_color(5).unwrap();
    guest.pick_color(1).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.colors() == [5, 1, 0] && c[0].colors() == [5, 1, 0]);
    // A free colour just moves; colours are cosmetic, so nobody is asked
    // to press Ready again and the game is unchanged.
    guest.pick_color(7).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| c[0].colors() == [5, 7, 0] && h.colors() == [5, 7, 0]);
    assert!(host.all_ready());
    assert_eq!(host.game.fingerprint(), fingerprint);
    // The host may give anyone any colour (swapping).
    host.set_seat_color(0, 7, None).unwrap();
    run_all(&mut host, &mut [&mut guest], 10, |_, c| c[0].colors() == [7, 5, 0]);
    assert!(host.set_seat_color(0, faultline_core::MAX_COLORS, None).is_err());
    host.start();
    run_all(&mut host, &mut [&mut guest], 10, |h, c| h.is_started() && c[0].is_started());
    assert_eq!(guest.colors(), host.colors());
}

#[test]
fn players_change_their_names_in_the_lobby_without_clearing_ready() {
    let seats = vec![SeatSetup::human(Faction::Coalition, 1, 6000), SeatSetup::human(Faction::Meridian, 2, 6000), SeatSetup::human(Faction::Ashfall, 3, 6000)];
    let mut host = LanHost::open("tripoint", 81, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut a = connect(&mut host, addr);
    let mut b = connect(&mut host, addr);
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, _| h.everyone_ready());
    a.set_ready(true).unwrap();
    b.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, _| h.all_ready());
    // A guest's new name, tidied up, reaches the host and the other guest.
    a.set_name("  Red\nFox ").unwrap();
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| h.names()[&1] == "RedFox" && c.iter().all(|c| c.names()[&1] == "RedFox"));
    // So does the host's.
    host.set_host_name("Boss");
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| h.names()[&0] == "Boss" && c.iter().all(|c| c.names()[&0] == "Boss"));
    assert!(host.all_ready());
    host.start();
    run_all(&mut host, &mut [&mut a, &mut b], 10, |h, c| h.is_started() && c.iter().all(|c| c.is_started()));
    // Names are settled once the match is on, and a reconnect keeps them.
    assert!(a.set_name("Late").is_err());
    assert_eq!(a.name, "RedFox");
}

#[test]
fn an_observer_joins_mid_match_follows_it_and_cannot_order() {
    let (mut host, addr) = host();
    let mut client = connect(&mut host, addr);
    run_until(&mut host, &mut client, |h, c| h.is_started() && c.is_started() && h.game.tick > 60);
    let d1 = client.game.entities.values().find(|e| e.owner == 1 && e.kind == EntityKind::Unit).unwrap().id;
    client.submit(Command::Move { ids: vec![d1], x: 0, z: 0 }).expect("client order");
    let code = host.join_code().to_owned();
    let mut watcher = with_host(&mut host, move || {
        LanClient::watch_route(Route::direct(addr), &code, "Watcher", Duration::from_secs(5)).expect("watch")
    });
    assert!(watcher.observer);
    assert!(host.drain_events().iter().any(|e| matches!(e, LanEvent::ObserverJoined { name } if name == "Watcher")));
    assert_eq!(host.observers(), vec!["Watcher".to_owned()]);
    assert!(watcher.submit(Command::Stop { ids: vec![d1] }).is_err(), "observers give no orders");
    // The match keeps running while the observer loads the state.
    let target = host.game.tick + 150;
    let deadline = Instant::now() + Duration::from_secs(20);
    while !(host.game.tick >= target && client.game.tick >= target && watcher.game.tick >= target) {
        assert!(Instant::now() < deadline, "observer never caught up: host {} watcher {}", host.game.tick, watcher.game.tick);
        host.step();
        for c in [&mut client, &mut watcher] {
            c.poll();
            c.step();
        }
        thread::sleep(Duration::from_millis(1));
    }
    // Let both catch up with the host, then compare.
    let deadline = Instant::now() + Duration::from_secs(10);
    while client.game.tick < host.game.tick || watcher.game.tick < host.game.tick {
        assert!(Instant::now() < deadline, "peers never caught up");
        host.poll();
        for c in [&mut client, &mut watcher] {
            c.poll();
            c.step();
        }
    }
    assert_eq!(watcher.game.tick, host.game.tick);
    assert_eq!(watcher.game.fingerprint(), host.game.fingerprint());
    assert!(watcher.drain_events().iter().all(|e| !matches!(e, LanEvent::Desync { .. } | LanEvent::Disconnected(_))));
    // Every peer recorded the match; each recording replays to its state.
    for (rec, g) in [(host.recording().unwrap(), &host.game), (client.recording().unwrap(), &client.game), (watcher.recording().unwrap(), &watcher.game)] {
        let r = rec.snapshot(ReplayInfo::default(), g);
        let r = Replay::from_json(&r.to_json().unwrap()).unwrap();
        let mut pb = Playback::new(r);
        while pb.step() {}
        assert_eq!(pb.desync, None);
        assert_eq!(pb.game.tick, g.tick);
        assert_eq!(pb.game.fingerprint(), g.fingerprint());
    }
}

#[test]
fn the_host_changes_the_map_and_seats_with_guests_in_the_lobby() {
    let seats = vec![
        SeatSetup::human(Faction::Coalition, NO_TEAM, 6000),
        SeatSetup::human(Faction::Meridian, NO_TEAM + 1, 6000),
        SeatSetup::human(Faction::Ashfall, NO_TEAM + 2, 6000),
    ];
    let mut host = LanHost::open("tripoint", 91, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    assert!(host.start_problem().is_some(), "nobody to play against yet");
    let mut a = connect(&mut host, addr);
    let mut b = connect(&mut host, addr);
    assert_eq!((a.player, b.player), (1, 2));
    host.set_seat_color(2, 9, None).unwrap();
    // Three people don't fit a two-player map, and nothing changes.
    let small = GameCatalog::embedded().raw()["maps"].as_array().unwrap().iter().find(|d| d["players"] == 2).unwrap()["id"].as_str().unwrap().to_owned();
    assert!(host.set_map(&small).is_err());
    assert_eq!(host.map_id, "tripoint");
    // The first guest leaves; their start closes, so the second one's seat moves up.
    a.leave();
    run_all(&mut host, &mut [&mut b], 10, |h, _| h.connected_players() == 2);
    assert!(host.set_start_kind(2, StartKind::Closed).is_err(), "someone is there");
    host.set_start_kind(1, StartKind::Closed).unwrap();
    run_all(&mut host, &mut [&mut b], 10, |h, c| c[0].player == 1 && h.everyone_ready() && c[0].game.players.len() == 2);
    assert_eq!(b.game.starts, host.game.starts);
    assert_eq!(b.colors()[1], 9);
    // A bigger map: seats keep their starts and the new ones are open.
    host.set_map("crossroads").unwrap();
    assert_eq!(host.open_seats(), host.start_count() - 2);
    run_all(&mut host, &mut [&mut b], 10, |h, c| c[0].map_id == "crossroads" && c[0].game.fingerprint() == h.game.fingerprint());
    host.set_credits(12000).unwrap();
    // Flipping through maps quickly never costs the guest its seat.
    for map in ["tripoint", "dustdevil", "crossroads", "tripoint", "dustdevil", "tripoint", "crossroads", "dustdevil", "crossroads"] {
        host.set_map(map).unwrap();
        host.poll();
        b.poll();
        b.step();
    }
    run_all(&mut host, &mut [&mut b], 10, |h, c| c[0].map_id == "crossroads" && c[0].game.fingerprint() == h.game.fingerprint());
    let free: Vec<u8> = (0..4).filter(|k| !host.seat_setups()[..2].iter().any(|s| s.start == Some(*k))).collect();
    host.set_start_kind(free[0], StartKind::Ai(1)).unwrap();
    assert_eq!(host.ai_seats().len(), 1);
    assert!(host.start_lobby().is_err(), "the guest is not ready");
    b.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut b], 10, |h, _| h.start_problem().is_none());
    // Any change to the seats asks everyone again.
    host.set_start_kind(free[1], StartKind::Closed).unwrap();
    host.set_start_kind(free[1], StartKind::Open).unwrap();
    assert!(host.start_problem().is_some());
    b.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut b], 10, |h, _| h.start_problem().is_none());
    // Starting leaves the open seats out and keeps the AI.
    assert!(host.open_seats() > 0);
    host.start_lobby().unwrap();
    run_all(&mut host, &mut [&mut b], 20, |h, c| h.is_started() && c[0].is_started());
    assert_eq!(host.game.players.len(), 3);
    assert!(b.game.players[b.player].credits >= 12000);
    let t = host.game.tick + 300;
    run_all(&mut host, &mut [&mut b], 20, |h, _| h.game.tick >= t);
    settle(&mut host, &mut [&mut b]);
    assert_eq!(b.game.fingerprint(), host.game.fingerprint());
    assert!(host.set_map("tripoint").is_err(), "too late");
}

#[test]
fn a_host_alone_can_start_against_the_computer() {
    let seats = vec![SeatSetup::human(Faction::Coalition, NO_TEAM, 6000), SeatSetup::human(Faction::Meridian, NO_TEAM, 6000)];
    let mut host = LanHost::open("dustdevil", 92, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    host.set_start_kind(1, StartKind::Ai(2)).unwrap();
    // A map change keeps the computer player.
    host.set_map("tripoint").unwrap();
    assert_eq!(host.ai_seats().len(), 1);
    // A map made for teams puts each start on its side.
    host.set_map("whiteout").unwrap();
    assert_eq!(host.seat_setups().iter().map(|s| s.team).collect::<Vec<_>>(), [1, 1, 2, 2]);
    host.fill_open_seats(Some(0)).unwrap();
    assert_eq!((host.ai_seats().len(), host.open_seats()), (3, 0));
    host.set_map("dustdevil").unwrap();
    assert_eq!(host.start_problem(), Some("Everyone is on the same team."));
    host.configure_seat(1, Faction::Uk, None, 2).unwrap();
    host.start_lobby().unwrap();
    for _ in 0..5 {
        host.step();
    }
    assert!(host.is_started());
    assert_eq!(host.game.players.len(), 2);
}

/// What was said and marked, as this end heard it.
fn heard(events: Vec<LanEvent>) -> Vec<String> {
    events
        .into_iter()
        .filter_map(|e| match e {
            LanEvent::Chat { from, allies, text, .. } => Some(format!("{}{}: {text}", from.map_or("watcher".into(), |p| p.to_string()), if allies { " (allies)" } else { "" })),
            LanEvent::MapPing { player, x, z } => Some(format!("{player} at {x},{z}")),
            _ => None,
        })
        .collect()
}

#[test]
fn chat_and_pings_reach_only_those_they_are_for() {
    // The host and the first guest against the second guest, and an observer.
    let seats = vec![SeatSetup::human(Faction::Coalition, 1, 6000), SeatSetup::human(Faction::Uk, 1, 6000), SeatSetup::human(Faction::Russia, 2, 6000)];
    let mut host = LanHost::open("tripoint", 5, seats, 0, 0).unwrap();
    host.set_manual_start(true);
    host.set_host_name("Host");
    let addr = SocketAddr::from(([127, 0, 0, 1], host.tcp_port));
    let mut ally = connect(&mut host, addr);
    let mut foe = connect(&mut host, addr);
    let code = host.join_code().to_owned();
    let mut watcher = with_host(&mut host, move || {
        LanClient::watch_route(faultline_core::Route::direct(addr), &code, "Watcher", Duration::from_secs(5)).expect("watch")
    });
    fn settle(host: &mut LanHost, all: &mut [&mut LanClient]) -> [Vec<String>; 4] {
        let until = Instant::now() + Duration::from_millis(400);
        while Instant::now() < until {
            host.step();
            for c in all.iter_mut() {
                c.poll();
                c.step();
            }
            thread::sleep(Duration::from_millis(2));
        }
        let mut out = [heard(host.drain_events()), Vec::new(), Vec::new(), Vec::new()];
        for (o, c) in out[1..].iter_mut().zip(all.iter_mut()) {
            *o = heard(c.drain_events());
        }
        out
    }
    // In the lobby everyone reads everything, and nobody can mark the map.
    watcher.chat("good luck", false).unwrap();
    foe.chat("  hi\nall\u{202e} ", false).unwrap();
    foe.chat(" \n ", false).unwrap();
    ally.map_ping(1, 2).unwrap();
    for got in settle(&mut host, &mut [&mut ally, &mut foe, &mut watcher]) {
        assert!(got.contains(&"watcher: good luck".into()) && got.contains(&"2: hi all".into()), "{got:?}");
        assert_eq!(got.len(), 2, "{got:?}");
    }
    ally.set_ready(true).unwrap();
    foe.set_ready(true).unwrap();
    run_all(&mut host, &mut [&mut ally, &mut foe, &mut watcher], 10, |h, _| h.start_problem().is_none());
    host.start_lobby().unwrap();
    run_all(&mut host, &mut [&mut ally, &mut foe, &mut watcher], 10, |h, c| h.is_started() && c.iter().all(|c| c.is_started()));

    let says = |v: &[&str]| v.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
    ally.chat("flank left", true).unwrap();
    let all = [&mut ally, &mut foe, &mut watcher];
    let [h, a, f, w] = settle(&mut host, &mut { all });
    assert_eq!((h, a), (says(&["1 (allies): flank left"]), says(&["1 (allies): flank left"])));
    assert_eq!((f, w), (vec![], vec![]));

    host.map_ping(-5000, 7000).unwrap();
    ally.map_ping(i32::MAX, 0).unwrap();
    let [h, a, f, w] = settle(&mut host, &mut [&mut ally, &mut foe, &mut watcher]);
    assert_eq!((h, a), (says(&["0 at -5000,7000"]), says(&["0 at -5000,7000"])), "a place off the map is dropped");
    assert_eq!((f, w), (vec![], vec![]));

    // An observer sees the whole map: players don't hear from one.
    watcher.chat("they are behind you", false).unwrap();
    assert!(watcher.map_ping(0, 0).is_err());
    foe.chat("gg", false).unwrap();
    let [h, a, f, w] = settle(&mut host, &mut [&mut ally, &mut foe, &mut watcher]);
    assert_eq!((h, a, f), (says(&["2: gg"]), says(&["2: gg"]), says(&["2: gg"])));
    assert_eq!(w.len(), 2, "{w:?}");

    // Nobody can flood the others, and none of it touches the match.
    let sent = (0..50).filter(|i| foe.chat(&format!("spam {i}"), false).is_ok()).count();
    assert!((1..=7).contains(&sent), "{sent}");
    settle(&mut host, &mut [&mut ally, &mut foe, &mut watcher]);
    let tick = host.game.tick;
    run_all(&mut host, &mut [&mut ally, &mut foe, &mut watcher], 10, |h, c| h.game.tick > tick + 30 && c.iter().all(|c| c.game.tick > tick));
}
