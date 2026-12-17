//! Small self-hosted UDP session directory. It stores public lobby metadata
//! only; invite codes and game traffic never pass through this service.
//!
//! Abuse resistance:
//! - a host is listed only after it echoes a token sent to its address, so a
//!   spoofed source address can't list fake games pointing at someone else;
//! - a "list" answer is never larger than the request (clients pad it), so the
//!   directory can't amplify traffic at a spoofed address;
//! - each address may ask at most twice a second.
use serde_json::{json, Value};
use std::collections::hash_map::RandomState;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hash, Hasher};
use std::net::{IpAddr, UdpSocket};
use std::time::{Duration, Instant};

const PROTOCOL: u64 = faultline_core::LAN_PROTOCOL as u64;
const DEFAULT_PORT: u16 = 20302;
const ENTRY_TTL: Duration = Duration::from_secs(45);
const MAX_SESSIONS: usize = 2048;
const MAX_TRACKED: usize = 65_536;
const QUERY_GAP: Duration = Duration::from_millis(500);

#[derive(Clone)]
struct Session {
    name: String,
    map: String,
    players: usize,
    capacity: usize,
    started: bool,
    refreshed: Instant,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let port = std::env::args()
        .nth(1)
        .and_then(|value| value.parse::<u16>().ok())
        .unwrap_or(DEFAULT_PORT);
    let socket = UdpSocket::bind(("0.0.0.0", port))?;
    eprintln!("Faultline match directory listening on UDP {port}");
    let mut sessions: HashMap<(IpAddr, u16), Session> = HashMap::new();
    let mut last_query: HashMap<IpAddr, Instant> = HashMap::new();
    // Keyed per run: tokens can't be computed without receiving them.
    let secret = RandomState::new();
    let token_for = |ip: IpAddr, port: u16| {
        let mut h = secret.build_hasher();
        (ip, port).hash(&mut h);
        format!("{:016x}", h.finish())
    };
    let mut buffer = [0u8; 4096];
    loop {
        let (length, source) = match socket.recv_from(&mut buffer) {
            Ok(value) => value,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        sessions.retain(|_, entry| entry.refreshed.elapsed() < ENTRY_TTL);
        // Only the last half second matters for the rate limit.
        if last_query.len() > 1024 {
            last_query.retain(|_, at| at.elapsed() < QUERY_GAP);
        }
        let Ok(message) = serde_json::from_slice::<Value>(&buffer[..length]) else {
            continue;
        };
        if message["protocol"].as_u64() != Some(PROTOCOL) {
            continue;
        }
        match message["type"].as_str() {
            Some("publish") => {
                let Some(port) = message["tcp_port"]
                    .as_u64()
                    .and_then(|p| u16::try_from(p).ok())
                    .filter(|p| *p != 0)
                else {
                    continue;
                };
                let capacity = message["capacity"].as_u64().unwrap_or(0) as usize;
                let players = message["players"].as_u64().unwrap_or(0) as usize;
                if !(2..=16).contains(&capacity) || players == 0 || players > capacity {
                    continue;
                }
                if sessions.len() >= MAX_SESSIONS && !sessions.contains_key(&(source.ip(), port)) {
                    continue;
                }
                let token = token_for(source.ip(), port);
                if message["token"].as_str() != Some(token.as_str()) {
                    // Prove you receive at this address first. The challenge
                    // is smaller than the publish, so no amplification.
                    let reply = json!({"type":"challenge","protocol":PROTOCOL,"token":token});
                    let _ = socket.send_to(reply.to_string().as_bytes(), source);
                    continue;
                }
                sessions.insert(
                    (source.ip(), port),
                    Session {
                        name: clean_text(message["name"].as_str().unwrap_or("Faultline match"), 48),
                        map: clean_text(message["map"].as_str().unwrap_or(""), 32),
                        players,
                        capacity,
                        started: message["started"].as_bool().unwrap_or(false),
                        refreshed: Instant::now(),
                    },
                );
            }
            Some("list") => {
                if last_query
                    .get(&source.ip())
                    .is_some_and(|at| at.elapsed() < QUERY_GAP)
                {
                    continue;
                }
                if last_query.len() >= MAX_TRACKED && !last_query.contains_key(&source.ip()) {
                    continue;
                }
                last_query.insert(source.ip(), Instant::now());
                let mut ordered: Vec<_> = sessions
                    .iter()
                    .filter(|(_, session)| {
                        !session.started
                            && session.players < session.capacity
                            && session.refreshed.elapsed() < ENTRY_TTL
                    })
                    .map(|((ip, port), session)| {
                        (
                            (ip.to_string(), *port),
                            json!({
                                "name": session.name,
                                "map": session.map,
                                "players": session.players,
                                "capacity": session.capacity,
                                "started": session.started,
                                "host": ip.to_string(),
                                "tcp_port": port,
                            }),
                        )
                    })
                    .collect();
                ordered.sort_by(|a, b| a.0.cmp(&b.0));
                let offset = message["offset"]
                    .as_u64()
                    .and_then(|n| usize::try_from(n).ok())
                    .unwrap_or(0);
                // Fill the answer up to the size of the request, no further.
                let budget = length.saturating_sub(120);
                let mut used = 0usize;
                let entries: Vec<_> = ordered
                    .iter()
                    .skip(offset)
                    .take(16)
                    .map(|(_, value)| value.clone())
                    .take_while(|value| {
                        used += value.to_string().len() + 1;
                        used <= budget
                    })
                    .collect();
                if entries.is_empty() && offset < ordered.len() {
                    // Too small a request to carry even one entry.
                    continue;
                }
                let next_offset = if offset.saturating_add(entries.len()) < ordered.len() {
                    offset + entries.len()
                } else {
                    0
                };
                let response = json!({"type":"sessions","protocol":PROTOCOL,"sessions":entries,"next_offset":next_offset});
                let _ = socket.send_to(response.to_string().as_bytes(), source);
            }
            _ => {}
        }
    }
}

fn clean_text(input: &str, max_chars: usize) -> String {
    input
        .chars()
        .filter(|c| !c.is_control())
        .take(max_chars)
        .collect()
}
