//! Joins a LAN lobby as a scripted guest (screenshots of the lobby):
//! `cargo run --release --example lobbyguest <port> <code> [colour]`.
//! Picks the colour, presses Ready and stays until killed.
use faultline_core::LanClient;
use std::net::SocketAddr;
use std::time::Duration;

fn main() {
    let a: Vec<String> = std::env::args().collect();
    let port: u16 = a.get(1).and_then(|v| v.parse().ok()).expect("port");
    let code = a.get(2).expect("code");
    let colour: Option<u8> = a.get(3).and_then(|v| v.parse().ok());
    let mut c = LanClient::connect(
        SocketAddr::from(([127, 0, 0, 1], port)),
        code,
        "Sam",
        None,
        Duration::from_secs(4),
    )
    .expect("join");
    println!("joined as seat {} colours {:?}", c.player, c.colors());
    let mut asked = false;
    loop {
        c.poll();
        if !asked {
            if let Some(k) = colour {
                c.pick_color(k).unwrap();
            }
            c.set_ready(true).unwrap();
            asked = true;
        }
        std::thread::sleep(Duration::from_millis(50));
    }
}
