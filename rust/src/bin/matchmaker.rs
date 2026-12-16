//! Small self-hosted UDP session directory. It stores public lobby metadata
//! only; invite codes and game traffic never pass through this service.
use serde_json::{json, Value};
use std::collections::HashMap;
use std::net::{IpAddr, UdpSocket};
use std::time::{Duration, Instant};

const PROTOCOL: u64 = faultline_core::LAN_PROTOCOL as u64;
const DEFAULT_PORT: u16 = 20302;
const ENTRY_TTL: Duration = Duration::from_secs(45);
const MAX_SESSIONS: usize = 2048;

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
    let mut buffer = [0u8; 4096];
    loop {
        let (length, source) = match socket.recv_from(&mut buffer) {
            Ok(value) => value,
            Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
            Err(error) => return Err(error.into()),
        };
        sessions.retain(|_, entry| entry.refreshed.elapsed() < ENTRY_TTL);
        last_query.retain(|_, at| at.elapsed() < Duration::from_secs(60));
        if last_query.len() > 4096 {
            last_query.clear();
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
                    .is_some_and(|at| at.elapsed() < Duration::from_millis(500))
                {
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
                let entries: Vec<_> = ordered
                    .iter()
                    .skip(offset)
                    .take(16)
                    .map(|(_, value)| value.clone())
                    .collect();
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
