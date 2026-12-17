//! Faultline match service: directory, rendezvous for UDP hole punching and
//! a TCP relay fallback. See `faultline_core::matchmaker` for the details.
//!
//! Usage: `matchmaker [udp_port] [relay_tcp_port]` (both default to 20302;
//! UDP and TCP can share the number). Open both on the server's firewall.
//! For players behind strict corporate firewalls, run the relay on 443.
use faultline_core::matchmaker;
use std::net::{IpAddr, Ipv4Addr};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let port = args
        .next()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(matchmaker::DEFAULT_SERVICE_PORT);
    let relay_port = args
        .next()
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(port);
    let (socket, relay) = matchmaker::bind(IpAddr::V4(Ipv4Addr::UNSPECIFIED), port, relay_port)?;
    eprintln!(
        "Faultline match service: directory + rendezvous on UDP {port}, relay on TCP {}",
        relay.local_addr()?.port()
    );
    matchmaker::serve(socket, relay)?;
    Ok(())
}
