//! One end of a NAT traversal check (run each end in its own network
//! namespace, see tools/natlab.sh):
//!   natlab host <service ip:port> <out file>     opens a game, writes "room code"
//!   natlab guest <service ip:port> <room> <code> joins, plays, prints the path
//!   natlab boards <ip>                             stand-in public board (TCP 80) and STUN (UDP 3478)
//!   natlab host-invite <out file>                  opens a game with no service, writes the invite
//!   natlab guest-invite <invite>                   joins from the invite
use faultline_core::*;
use std::net::SocketAddr;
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

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args[0].as_str() {
        "boards" => {
            let ip = &args[1];
            let tcp = std::net::TcpListener::bind(format!("{ip}:80")).unwrap();
            let udp = std::net::UdpSocket::bind(format!("{ip}:3478")).unwrap();
            faultline_core::signal::lab::serve(tcp, udp);
            thread::sleep(Duration::from_secs(120));
            return;
        }
        "host-invite" => {
            let mut host = LanHost::bind("dustdevil", 9, players(), DEFAULT_TCP_PORT, 0).unwrap();
            host.open_router_port();
            host.open_internet();
            let start = Instant::now();
            let mut written = false;
            while start.elapsed() < Duration::from_secs(60) {
                let router_settled = !matches!(host.router_port(), Some(MapState::Trying))
                    || start.elapsed() > Duration::from_secs(6);
                if !written && router_settled && (host.public_ip().is_some() || start.elapsed() > Duration::from_secs(4)) {
                    std::fs::write(&args[1], host.invite().encode()).unwrap();
                    eprintln!("host: invite {:?} router {:?}", host.invite(), host.router_port());
                    written = true;
                }
                host.step();
                if host.game.tick > 600 {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
            return;
        }
        "guest-invite" => {
            let invite = Invite::parse(&args[1]).expect("invite");
            match LanClient::connect_invite(&invite, None, "Guest", Duration::from_secs(10)) {
                Ok(c) => finish(c),
                Err(e) => {
                    println!("FAILED {e}");
                    std::process::exit(1);
                }
            }
            return;
        }
        _ => {}
    }
    let service: SocketAddr = args[1].parse().expect("service address");
    match args[0].as_str() {
        "host" => {
            let mut host = LanHost::bind("dustdevil", 9, players(), DEFAULT_TCP_PORT, 0).unwrap();
            host.listed = false;
            host.open_router_port();
            host.publish_to_directory(service).unwrap();
            let start = Instant::now();
            let mut written = false;
            while start.elapsed() < Duration::from_secs(60) {
                let router_settled = !matches!(host.router_port(), Some(MapState::Trying))
                    || start.elapsed() > Duration::from_secs(6);
                if !written && router_settled && host.public_address().is_some() {
                    std::fs::write(&args[2], format!("{} {}", host.room(), host.join_code()))
                        .unwrap();
                    eprintln!(
                        "host: room {} public {:?}",
                        host.room(),
                        host.public_address()
                    );
                    written = true;
                }
                host.step();
                if host.game.tick > 600 {
                    break;
                }
                thread::sleep(Duration::from_millis(2));
            }
            eprintln!("host: router {:?}", host.router_port());
            eprintln!(
                "host: done at tick {} hash {}",
                host.game.tick,
                host.game.fingerprint()
            );
        }
        "guest" => {
            let route = Route::room(service, &args[2]);
            let client = match LanClient::connect_route(
                route,
                &args[3],
                "Guest",
                None,
                Duration::from_secs(10),
            ) {
                Ok(c) => c,
                Err(e) => {
                    println!("FAILED {e}");
                    std::process::exit(1);
                }
            };
            finish(client);
        }
        _ => panic!("host or guest"),
    }
}

fn finish(mut client: LanClient) {
    let start = Instant::now();
    while client.game.tick < 400 {
        if start.elapsed() > Duration::from_secs(40) {
            println!("FAILED stalled at tick {}", client.game.tick);
            std::process::exit(1);
        }
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(2));
    }
    let bad: Vec<_> = client
        .drain_events()
        .into_iter()
        .filter(|e| matches!(e, LanEvent::Desync { .. } | LanEvent::Disconnected(_)))
        .collect();
    if bad.is_empty() {
        println!("OK path={} tick={}", client.path.label(), client.game.tick);
    } else {
        println!("FAILED {bad:?}");
        std::process::exit(1);
    }
}
