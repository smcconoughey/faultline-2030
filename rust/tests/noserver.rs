//! Internet joins with no match service: guests reach the host from an
//! invite, directly or by trading addresses on public message boards and
//! punching (here a local stand-in board and STUN server). This file is
//! its own process, so the FL_SIGNAL / FL_STUN settings stay here.
use faultline_core::*;
use std::net::{SocketAddr, TcpListener, UdpSocket};
use std::sync::Once;
use std::thread;
use std::time::{Duration, Instant};

fn boards() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let tcp = TcpListener::bind("127.0.0.1:0").unwrap();
        let udp = UdpSocket::bind("127.0.0.1:0").unwrap();
        let dead = TcpListener::bind("127.0.0.1:0").unwrap().local_addr().unwrap().port();
        // One board works; the other is down, as public ones sometimes are.
        std::env::set_var("FL_SIGNAL", format!("mqtt:127.0.0.1:{dead},ntfy:{}", tcp.local_addr().unwrap()));
        std::env::set_var("FL_STUN", udp.local_addr().unwrap().to_string());
        faultline_core::signal::lab::serve(tcp, udp);
    });
}

fn players() -> Vec<PlayerConfig> {
    vec![
        PlayerConfig { faction: Faction::Coalition, team: 0, starting_credits: 6000 },
        PlayerConfig { faction: Faction::Meridian, team: 1, starting_credits: 6000 },
    ]
}

fn join(host: &mut LanHost, invite: Invite) -> LanClient {
    let handle = thread::spawn(move || LanClient::connect_invite(&invite, None, "Remote", Duration::from_secs(8)));
    while !handle.is_finished() {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    handle.join().unwrap().expect("guest joins")
}

fn play(host: &mut LanHost, client: &mut LanClient) {
    let deadline = Instant::now() + Duration::from_secs(20);
    while client.game.tick < 300 {
        assert!(Instant::now() < deadline, "stalled: host {} guest {}", host.game.tick, client.game.tick);
        host.step();
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(1));
    }
    while client.game.tick < host.game.tick {
        host.poll();
        client.poll();
        client.step();
        thread::sleep(Duration::from_millis(1));
    }
    assert_eq!(client.game.fingerprint(), host.game.fingerprint());
}

#[test]
fn invites_survive_copying_and_pasting() {
    let invite = Invite {
        room: "K7QM2XPA".into(),
        code: "AF8ZUQYN".into(),
        addresses: vec!["192.168.1.20:20300".parse().unwrap(), "203.0.113.7:41000".parse().unwrap(), "[2001:db8::7]:20300".parse().unwrap()],
        service: Some("play.example.com".into()),
    };
    let text = invite.encode();
    assert!(text.starts_with("FLK7QM2XPAAF8ZUQYN"), "{text}");
    assert_eq!(Invite::parse(&text), Some(invite.clone()));
    // Lower case, wrapped lines, stray dashes.
    let (a, b) = text.split_at(20);
    assert_eq!(Invite::parse(&format!("  {}-\n{} ", a.to_lowercase(), b)), Some(invite));
    assert_eq!(Invite::parse("192.168.1.20 ABCD2345"), None);
}

#[test]
fn a_guest_punches_through_with_no_server() {
    boards();
    let mut host = LanHost::bind("dustdevil", 31, players(), 0, 0).unwrap();
    host.open_internet();
    let mut invite = host.invite();
    // No direct address: only the boards and punching can get them in.
    invite.addresses.clear();
    let invite = Invite::parse(&invite.encode()).unwrap();
    let mut client = join(&mut host, invite);
    assert_eq!(client.path, PathKind::Punched);
    play(&mut host, &mut client);
}

#[test]
fn a_direct_address_in_the_invite_wins_when_it_works() {
    boards();
    let mut host = LanHost::bind("dustdevil", 32, players(), 0, 0).unwrap();
    host.open_internet();
    let mut invite = host.invite();
    invite.addresses = vec![SocketAddr::from(([127, 0, 0, 1], host.tcp_port))];
    let mut client = join(&mut host, invite);
    assert_eq!(client.path, PathKind::Direct);
    play(&mut host, &mut client);
}

#[test]
fn a_wrong_invite_is_refused() {
    boards();
    let mut host = LanHost::bind("dustdevil", 33, players(), 0, 0).unwrap();
    host.open_internet();
    let mut invite = host.invite();
    invite.addresses.clear();
    invite.code = "WRONGCDE".into();
    let handle = thread::spawn(move || LanClient::connect_invite(&invite, None, "Remote", Duration::from_secs(4)));
    while !handle.is_finished() {
        host.poll();
        thread::sleep(Duration::from_millis(2));
    }
    assert!(handle.join().unwrap().is_err());
}
