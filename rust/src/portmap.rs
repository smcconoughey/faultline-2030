//! Ask the home router to forward the game's TCP port, so guests can connect
//! straight to the host without a manual port forward. Tries, in order, PCP
//! (RFC 6887), NAT-PMP (RFC 6886) and UPnP IGD (v1/v2, WANIPConnection or
//! WANPPPConnection). The mapping is renewed while the game is open and
//! removed when it closes.
//!
//! Many routers have all three switched off, and carrier-grade NAT can't be
//! mapped at all; the rendezvous and relay cover those cases. A mapping whose
//! "external" address is itself private (a router behind another router or
//! behind CGNAT) is reported but not advertised.
use std::io::{self, Read, Write};
use std::net::{IpAddr, Ipv4Addr, SocketAddr, SocketAddrV4, TcpStream, UdpSocket};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

const LEASE_SECS: u32 = 3600;
const DESCRIPTION: &str = "Faultline 2030";

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum MapState {
    Trying,
    Mapped {
        method: &'static str,
        external_ip: Option<Ipv4Addr>,
        external_port: u16,
        /// The router's own outside address is private: it sits behind
        /// another NAT (often the ISP's), so the mapping doesn't reach the
        /// internet.
        double_nat: bool,
    },
    Unavailable(String),
}

impl MapState {
    /// The port to advertise to guests, if the mapping is useful.
    pub fn public_port(&self) -> Option<u16> {
        match self {
            MapState::Mapped {
                external_port,
                double_nat: false,
                ..
            } => Some(*external_port),
            _ => None,
        }
    }
    pub fn describe(&self) -> String {
        match self {
            MapState::Trying => "asking the router to open the port…".into(),
            MapState::Mapped {
                method,
                external_port,
                double_nat: false,
                ..
            } => {
                format!("router opened port {external_port} ({method})")
            }
            MapState::Mapped { method, .. } => {
                format!("router port opened ({method}) but there is another NAT upstream")
            }
            MapState::Unavailable(why) => format!("no router port mapping ({why})"),
        }
    }
}

/// Keeps a router port mapping alive in the background.
pub struct PortMapper {
    state: Arc<Mutex<MapState>>,
    stop: Arc<AtomicBool>,
}

impl PortMapper {
    /// Map TCP `port` on this machine (same number outside if possible).
    pub fn start(port: u16) -> Self {
        let state = Arc::new(Mutex::new(MapState::Trying));
        let stop = Arc::new(AtomicBool::new(false));
        let (s, st) = (state.clone(), stop.clone());
        let _ = thread::Builder::new()
            .name("portmap".into())
            .spawn(move || keep_mapped(port, &s, &st));
        Self { state, stop }
    }
    pub fn state(&self) -> MapState {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).clone()
    }
}

impl Drop for PortMapper {
    fn drop(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
    }
}

enum Method {
    Pcp { gateway: Ipv4Addr, nonce: [u8; 12] },
    NatPmp { gateway: Ipv4Addr },
    Upnp { control: String, service: String },
}

fn keep_mapped(port: u16, state: &Mutex<MapState>, stop: &AtomicBool) {
    let set = |s: MapState| *state.lock().unwrap_or_else(|e| e.into_inner()) = s;
    let Some(local) = local_ipv4() else {
        set(MapState::Unavailable("no IPv4 network".into()));
        return;
    };
    let mut gateways = default_gateways();
    if gateways.is_empty() {
        let o = local.octets();
        gateways.push(Ipv4Addr::new(o[0], o[1], o[2], 1));
    }
    let mut found: Option<(Method, Ipv4Addr, u16, u32)> = None;
    let mut errors = Vec::new();
    for gw in &gateways {
        let nonce = nonce();
        match pcp_map(*gw, local, port, port, LEASE_SECS, nonce) {
            Ok((ip, ext, life)) => {
                found = Some((
                    Method::Pcp {
                        gateway: *gw,
                        nonce,
                    },
                    ip,
                    ext,
                    life,
                ));
                break;
            }
            Err(e) => errors.push(format!("PCP: {e}")),
        }
        match natpmp_map(*gw, port, port, LEASE_SECS) {
            Ok((ext, life)) => {
                let ip = natpmp_external(*gw).unwrap_or(Ipv4Addr::UNSPECIFIED);
                found = Some((Method::NatPmp { gateway: *gw }, ip, ext, life));
                break;
            }
            Err(e) => errors.push(format!("NAT-PMP: {e}")),
        }
    }
    if found.is_none() && !stop.load(Ordering::Relaxed) {
        match upnp_discover(Duration::from_millis(1500)) {
            Ok(services) => {
                for (control, service) in services {
                    match upnp_add(&control, &service, local, port) {
                        Ok((ext, life)) => {
                            let ip =
                                upnp_external(&control, &service).unwrap_or(Ipv4Addr::UNSPECIFIED);
                            found = Some((Method::Upnp { control, service }, ip, ext, life));
                            break;
                        }
                        Err(e) => errors.push(format!("UPnP: {e}")),
                    }
                }
            }
            Err(e) => errors.push(format!("UPnP: {e}")),
        }
    }
    let Some((method, ip, ext, mut life)) = found else {
        set(MapState::Unavailable(if errors.is_empty() {
            "router did not answer".into()
        } else {
            short(&errors)
        }));
        return;
    };
    let name = match method {
        Method::Pcp { .. } => "PCP",
        Method::NatPmp { .. } => "NAT-PMP",
        Method::Upnp { .. } => "UPnP",
    };
    let external_ip = (!ip.is_unspecified()).then_some(ip);
    set(MapState::Mapped {
        method: name,
        external_ip,
        external_port: ext,
        double_nat: external_ip.is_some_and(|ip| is_private_v4(ip)),
    });
    // Renew at half the lease until the game closes, then remove it.
    let mut renew_at = Instant::now() + Duration::from_secs(u64::from(life.max(60)) / 2);
    while !stop.load(Ordering::Relaxed) {
        thread::sleep(Duration::from_millis(250));
        if Instant::now() < renew_at {
            continue;
        }
        let again = match &method {
            Method::Pcp { gateway, nonce } => {
                pcp_map(*gateway, local, port, ext, LEASE_SECS, *nonce).map(|r| r.2)
            }
            Method::NatPmp { gateway } => natpmp_map(*gateway, port, ext, LEASE_SECS).map(|r| r.1),
            Method::Upnp { control, service } => {
                upnp_add(control, service, local, port).map(|r| r.1)
            }
        };
        life = again.unwrap_or(120);
        renew_at = Instant::now() + Duration::from_secs(u64::from(life.max(60)) / 2);
    }
    match &method {
        Method::Pcp { gateway, nonce } => {
            let _ = pcp_map(*gateway, local, port, ext, 0, *nonce);
        }
        Method::NatPmp { gateway } => {
            let _ = natpmp_map(*gateway, port, 0, 0);
        }
        Method::Upnp { control, service } => {
            let _ = upnp_delete(control, service, ext);
        }
    }
}

fn short(errors: &[String]) -> String {
    let mut s = errors.join("; ");
    if s.len() > 160 {
        s.truncate(160);
        s.push('…');
    }
    s
}

fn nonce() -> [u8; 12] {
    let a = crate::lan::random_u64().to_le_bytes();
    let b = crate::lan::random_u64().to_le_bytes();
    let mut n = [0u8; 12];
    n[..8].copy_from_slice(&a);
    n[8..].copy_from_slice(&b[..4]);
    n
}

pub(crate) fn is_private_v4(ip: Ipv4Addr) -> bool {
    let o = ip.octets();
    ip.is_private()
        || ip.is_loopback()
        || ip.is_link_local()
        || (o[0] == 100 && (o[1] & 0xc0) == 64)
}

/// The address this machine uses to reach the internet (no packet is sent).
pub fn local_ipv4() -> Option<Ipv4Addr> {
    let s = UdpSocket::bind(("0.0.0.0", 0)).ok()?;
    s.connect(("192.0.2.1", 9))
        .or_else(|_| s.connect(("8.8.8.8", 53)))
        .ok()?;
    match s.local_addr().ok()?.ip() {
        IpAddr::V4(v4) if !v4.is_unspecified() => Some(v4),
        _ => None,
    }
}

/// Default IPv4 gateways, from the routing table where we can read it.
fn default_gateways() -> Vec<Ipv4Addr> {
    let mut out = Vec::new();
    #[cfg(target_os = "linux")]
    if let Ok(table) = std::fs::read_to_string("/proc/net/route") {
        for line in table.lines().skip(1) {
            let f: Vec<&str> = line.split_whitespace().collect();
            if f.len() > 2 && f[1] == "00000000" {
                if let Ok(gw) = u32::from_str_radix(f[2], 16) {
                    let ip = Ipv4Addr::from(gw.to_le_bytes());
                    if !ip.is_unspecified() {
                        out.push(ip);
                    }
                }
            }
        }
    }
    #[cfg(any(target_os = "macos", windows))]
    {
        let mut cmd;
        #[cfg(target_os = "macos")]
        {
            cmd = std::process::Command::new("/sbin/route");
            cmd.args(["-n", "get", "default"]);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd = std::process::Command::new("route");
            cmd.args(["print", "-4", "0.0.0.0"]);
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        if let Ok(output) = cmd.output() {
            let text = String::from_utf8_lossy(&output.stdout);
            for line in text.lines() {
                let f: Vec<&str> = line.split_whitespace().collect();
                // macOS: "gateway: 192.168.1.1"; Windows: "0.0.0.0 0.0.0.0 <gw> <if> <metric>"
                let candidate = if f.first() == Some(&"gateway:") {
                    f.get(1).copied()
                } else if f.len() >= 3 && f[0] == "0.0.0.0" && f[1] == "0.0.0.0" {
                    Some(f[2])
                } else {
                    None
                };
                if let Some(ip) = candidate.and_then(|s| s.parse::<Ipv4Addr>().ok()) {
                    if !out.contains(&ip) {
                        out.push(ip);
                    }
                }
            }
        }
    }
    out
}

fn udp_exchange(
    gateway: Ipv4Addr,
    port: u16,
    request: &[u8],
    min_len: usize,
    check: impl Fn(&[u8]) -> bool,
) -> io::Result<Vec<u8>> {
    let socket = UdpSocket::bind(("0.0.0.0", 0))?;
    socket.connect((gateway, port))?;
    let mut wait = Duration::from_millis(250);
    let mut buf = [0u8; 1100];
    for _ in 0..3 {
        socket.send(request)?;
        socket.set_read_timeout(Some(wait))?;
        let until = Instant::now() + wait;
        while Instant::now() < until {
            match socket.recv(&mut buf) {
                Ok(n) if n >= min_len && check(&buf[..n]) => return Ok(buf[..n].to_vec()),
                Ok(_) => continue,
                Err(e)
                    if matches!(
                        e.kind(),
                        io::ErrorKind::WouldBlock | io::ErrorKind::TimedOut
                    ) =>
                {
                    break
                }
                Err(e) => return Err(e),
            }
        }
        wait *= 2;
    }
    Err(io::Error::new(io::ErrorKind::TimedOut, "no answer"))
}

// ---------------------------------------------------------------------------
// PCP

fn pcp_request(
    local: Ipv4Addr,
    internal: u16,
    external: u16,
    lifetime: u32,
    nonce: [u8; 12],
) -> [u8; 60] {
    let mut r = [0u8; 60];
    r[0] = 2;
    r[1] = 1; // MAP
    r[4..8].copy_from_slice(&lifetime.to_be_bytes());
    r[8..24].copy_from_slice(&local.to_ipv6_mapped().octets());
    r[24..36].copy_from_slice(&nonce);
    r[36] = 6; // TCP
    r[40..42].copy_from_slice(&internal.to_be_bytes());
    r[42..44].copy_from_slice(&external.to_be_bytes());
    // Suggested external address: any IPv4 (::ffff:0.0.0.0).
    r[44..60].copy_from_slice(&Ipv4Addr::UNSPECIFIED.to_ipv6_mapped().octets());
    r
}

/// (external ip, external port, lifetime)
pub(crate) fn pcp_map_at(
    server: SocketAddr,
    local: Ipv4Addr,
    internal: u16,
    external: u16,
    lifetime: u32,
    nonce: [u8; 12],
) -> io::Result<(Ipv4Addr, u16, u32)> {
    let IpAddr::V4(gw) = server.ip() else {
        return Err(io::Error::other("IPv4 only"));
    };
    let req = pcp_request(local, internal, external, lifetime, nonce);
    let resp = udp_exchange(gw, server.port(), &req, 60, |b| {
        b[0] == 2 && b[1] == 0x81 && b[24..36] == nonce
    })?;
    if resp[3] != 0 {
        return Err(io::Error::other(format!("result {}", resp[3])));
    }
    let life = u32::from_be_bytes(resp[4..8].try_into().unwrap());
    let port = u16::from_be_bytes([resp[42], resp[43]]);
    let mut v6 = [0u8; 16];
    v6.copy_from_slice(&resp[44..60]);
    let ip = std::net::Ipv6Addr::from(v6)
        .to_ipv4_mapped()
        .unwrap_or(Ipv4Addr::UNSPECIFIED);
    Ok((ip, port, life))
}

fn pcp_map(
    gw: Ipv4Addr,
    local: Ipv4Addr,
    internal: u16,
    external: u16,
    lifetime: u32,
    nonce: [u8; 12],
) -> io::Result<(Ipv4Addr, u16, u32)> {
    pcp_map_at(
        SocketAddr::V4(SocketAddrV4::new(gw, 5351)),
        local,
        internal,
        external,
        lifetime,
        nonce,
    )
}

// ---------------------------------------------------------------------------
// NAT-PMP

/// (external port, lifetime)
pub(crate) fn natpmp_map_at(
    server: SocketAddr,
    internal: u16,
    external: u16,
    lifetime: u32,
) -> io::Result<(u16, u32)> {
    let IpAddr::V4(gw) = server.ip() else {
        return Err(io::Error::other("IPv4 only"));
    };
    let mut req = [0u8; 12];
    req[1] = 2; // map TCP
    req[4..6].copy_from_slice(&internal.to_be_bytes());
    req[6..8].copy_from_slice(&external.to_be_bytes());
    req[8..12].copy_from_slice(&lifetime.to_be_bytes());
    let resp = udp_exchange(gw, server.port(), &req, 16, |b| b[0] == 0 && b[1] == 130)?;
    let code = u16::from_be_bytes([resp[2], resp[3]]);
    if code != 0 {
        return Err(io::Error::other(format!("result {code}")));
    }
    Ok((
        u16::from_be_bytes([resp[10], resp[11]]),
        u32::from_be_bytes(resp[12..16].try_into().unwrap()),
    ))
}

fn natpmp_map(gw: Ipv4Addr, internal: u16, external: u16, lifetime: u32) -> io::Result<(u16, u32)> {
    natpmp_map_at(
        SocketAddr::V4(SocketAddrV4::new(gw, 5351)),
        internal,
        external,
        lifetime,
    )
}

fn natpmp_external(gw: Ipv4Addr) -> io::Result<Ipv4Addr> {
    let resp = udp_exchange(gw, 5351, &[0, 0], 12, |b| b[0] == 0 && b[1] == 128)?;
    if resp[2] != 0 || resp[3] != 0 {
        return Err(io::Error::other("refused"));
    }
    Ok(Ipv4Addr::new(resp[8], resp[9], resp[10], resp[11]))
}

// ---------------------------------------------------------------------------
// UPnP IGD

const SERVICES: [&str; 3] = [
    "urn:schemas-upnp-org:service:WANIPConnection:2",
    "urn:schemas-upnp-org:service:WANIPConnection:1",
    "urn:schemas-upnp-org:service:WANPPPConnection:1",
];

/// (control URL, service type) of every port-mapping service that answered.
fn upnp_discover(wait: Duration) -> io::Result<Vec<(String, String)>> {
    let socket = UdpSocket::bind(("0.0.0.0", 0))?;
    socket.set_read_timeout(Some(Duration::from_millis(100)))?;
    let targets = [
        "urn:schemas-upnp-org:device:InternetGatewayDevice:1",
        "urn:schemas-upnp-org:device:InternetGatewayDevice:2",
        SERVICES[1],
    ];
    for st in targets {
        let msg = format!(
            "M-SEARCH * HTTP/1.1\r\nHOST: 239.255.255.250:1900\r\nMAN: \"ssdp:discover\"\r\nMX: 1\r\nST: {st}\r\n\r\n"
        );
        let _ = socket.send_to(msg.as_bytes(), ("239.255.255.250", 1900));
    }
    let mut locations: Vec<String> = Vec::new();
    let until = Instant::now() + wait;
    let mut buf = [0u8; 2048];
    while Instant::now() < until {
        if let Ok((n, _)) = socket.recv_from(&mut buf) {
            let text = String::from_utf8_lossy(&buf[..n]);
            if let Some(loc) = header_value(&text, "location") {
                if !locations.contains(&loc) {
                    locations.push(loc);
                }
            }
        }
    }
    if locations.is_empty() {
        return Err(io::Error::new(
            io::ErrorKind::TimedOut,
            "no gateway answered",
        ));
    }
    let mut out = Vec::new();
    for loc in locations {
        if let Ok(xml) = http_get(&loc) {
            out.extend(control_urls(&loc, &xml));
        }
    }
    if out.is_empty() {
        return Err(io::Error::other("gateway has no port mapping service"));
    }
    Ok(out)
}

fn header_value(text: &str, name: &str) -> Option<String> {
    text.lines().find_map(|line| {
        let (k, v) = line.split_once(':')?;
        k.trim()
            .eq_ignore_ascii_case(name)
            .then(|| v.trim().to_owned())
    })
}

/// Pull port-mapping services out of a device description.
pub(crate) fn control_urls(location: &str, xml: &str) -> Vec<(String, String)> {
    let base = tag(xml, "URLBase").unwrap_or_else(|| {
        let after = location.find("://").map(|i| i + 3).unwrap_or(0);
        let end = location[after..]
            .find('/')
            .map(|i| after + i)
            .unwrap_or(location.len());
        location[..end].to_owned()
    });
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(start) = rest.find("<service>") {
        let Some(len) = rest[start..].find("</service>") else {
            break;
        };
        let block = &rest[start..start + len];
        rest = &rest[start + len..];
        let (Some(kind), Some(control)) = (tag(block, "serviceType"), tag(block, "controlURL"))
        else {
            continue;
        };
        if let Some(rank) = SERVICES.iter().position(|s| *s == kind) {
            let url = if control.starts_with("http://") {
                control
            } else {
                format!(
                    "{}/{}",
                    base.trim_end_matches('/'),
                    control.trim_start_matches('/')
                )
            };
            found.push((rank, url, kind));
        }
    }
    found.sort_by_key(|f| f.0);
    found.into_iter().map(|(_, u, k)| (u, k)).collect()
}

fn tag(xml: &str, name: &str) -> Option<String> {
    let open = format!("<{name}>");
    let close = format!("</{name}>");
    let s = xml.find(&open)? + open.len();
    let e = xml[s..].find(&close)? + s;
    Some(xml[s..e].trim().to_owned())
}

/// (host:port, path)
fn split_url(url: &str) -> io::Result<(String, String)> {
    let rest = url
        .strip_prefix("http://")
        .ok_or_else(|| io::Error::other("only http gateways are supported"))?;
    let (host, path) = match rest.find('/') {
        Some(i) => (&rest[..i], &rest[i..]),
        None => (rest, "/"),
    };
    let host = if host.contains(':') {
        host.to_owned()
    } else {
        format!("{host}:80")
    };
    Ok((host, path.to_owned()))
}

fn http(url: &str, method: &str, headers: &str, body: &str) -> io::Result<(u16, String)> {
    let (host, path) = split_url(url)?;
    let addr: SocketAddr = host
        .parse()
        .map_err(|_| io::Error::other("gateway address is not an IP"))?;
    let mut s = TcpStream::connect_timeout(&addr, Duration::from_secs(2))?;
    s.set_read_timeout(Some(Duration::from_secs(3)))?;
    s.set_write_timeout(Some(Duration::from_secs(3)))?;
    let req = format!(
        "{method} {path} HTTP/1.1\r\nHost: {host}\r\nConnection: close\r\nContent-Length: {}\r\n{headers}\r\n{body}",
        body.len()
    );
    s.write_all(req.as_bytes())?;
    let mut raw = Vec::new();
    let mut chunk = [0u8; 8192];
    loop {
        match s.read(&mut chunk) {
            Ok(0) => break,
            Ok(n) => {
                raw.extend_from_slice(&chunk[..n]);
                if raw.len() > 512 * 1024 {
                    break;
                }
            }
            Err(e) if raw.is_empty() => return Err(e),
            Err(_) => break,
        }
    }
    parse_http(&raw)
}

pub(crate) fn parse_http(raw: &[u8]) -> io::Result<(u16, String)> {
    let split = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or_else(|| io::Error::other("bad HTTP answer"))?;
    let head = String::from_utf8_lossy(&raw[..split]).to_string();
    let mut body = raw[split + 4..].to_vec();
    let status = head
        .split_whitespace()
        .nth(1)
        .and_then(|s| s.parse::<u16>().ok())
        .ok_or_else(|| io::Error::other("bad HTTP status"))?;
    if header_value(&head, "transfer-encoding").is_some_and(|v| v.eq_ignore_ascii_case("chunked")) {
        let mut out = Vec::new();
        let mut rest = &body[..];
        while let Some(eol) = rest.windows(2).position(|w| w == b"\r\n") {
            let size_text = String::from_utf8_lossy(&rest[..eol]);
            let size = usize::from_str_radix(size_text.split(';').next().unwrap_or("").trim(), 16)
                .unwrap_or(0);
            rest = &rest[eol + 2..];
            if size == 0 || rest.len() < size {
                out.extend_from_slice(&rest[..size.min(rest.len())]);
                break;
            }
            out.extend_from_slice(&rest[..size]);
            rest = &rest[(size + 2).min(rest.len())..];
        }
        body = out;
    }
    Ok((status, String::from_utf8_lossy(&body).to_string()))
}

fn http_get(url: &str) -> io::Result<String> {
    let (status, body) = http(url, "GET", "", "")?;
    if status != 200 {
        return Err(io::Error::other(format!("HTTP {status}")));
    }
    Ok(body)
}

fn soap(control: &str, service: &str, action: &str, args: &str) -> io::Result<String> {
    let body = format!(
        "<?xml version=\"1.0\"?>\r\n<s:Envelope xmlns:s=\"http://schemas.xmlsoap.org/soap/envelope/\" s:encodingStyle=\"http://schemas.xmlsoap.org/soap/encoding/\"><s:Body><u:{action} xmlns:u=\"{service}\">{args}</u:{action}></s:Body></s:Envelope>"
    );
    let headers = format!(
        "Content-Type: text/xml; charset=\"utf-8\"\r\nSOAPAction: \"{service}#{action}\"\r\n"
    );
    let (status, text) = http(control, "POST", &headers, &body)?;
    if status != 200 {
        let code = tag(&text, "errorCode").unwrap_or_else(|| format!("HTTP {status}"));
        return Err(io::Error::other(code));
    }
    Ok(text)
}

fn upnp_add_one(
    control: &str,
    service: &str,
    local: Ipv4Addr,
    internal: u16,
    external: u16,
    lease: u32,
) -> io::Result<()> {
    let args = format!(
        "<NewRemoteHost></NewRemoteHost><NewExternalPort>{external}</NewExternalPort><NewProtocol>TCP</NewProtocol><NewInternalPort>{internal}</NewInternalPort><NewInternalClient>{local}</NewInternalClient><NewEnabled>1</NewEnabled><NewPortMappingDescription>{DESCRIPTION}</NewPortMappingDescription><NewLeaseDuration>{lease}</NewLeaseDuration>"
    );
    soap(control, service, "AddPortMapping", &args).map(|_| ())
}

/// (external port, lease)
fn upnp_add(control: &str, service: &str, local: Ipv4Addr, port: u16) -> io::Result<(u16, u32)> {
    let mut last = io::Error::other("refused");
    // The same port outside if free, else a few neighbours.
    for external in (0..8u16)
        .map(|i| port.wrapping_add(i))
        .filter(|p| *p >= 1024)
    {
        for lease in [LEASE_SECS, 0] {
            match upnp_add_one(control, service, local, port, external, lease) {
                Ok(()) => return Ok((external, if lease == 0 { 1800 } else { lease })),
                // 725: only permanent leases supported; try lease 0.
                Err(e) if e.to_string() == "725" => {
                    last = e;
                    continue;
                }
                Err(e) => {
                    last = e;
                    break;
                }
            }
        }
        // 718: port in use by another mapping. Anything else won't change.
        if last.to_string() != "718" && last.to_string() != "725" {
            break;
        }
    }
    Err(last)
}

fn upnp_external(control: &str, service: &str) -> io::Result<Ipv4Addr> {
    let text = soap(control, service, "GetExternalIPAddress", "")?;
    tag(&text, "NewExternalIPAddress")
        .and_then(|s| s.parse().ok())
        .ok_or_else(|| io::Error::other("no external address"))
}

fn upnp_delete(control: &str, service: &str, external: u16) -> io::Result<()> {
    let args = format!("<NewRemoteHost></NewRemoteHost><NewExternalPort>{external}</NewExternalPort><NewProtocol>TCP</NewProtocol>");
    soap(control, service, "DeletePortMapping", &args).map(|_| ())
}

/// Test hook: run the UPnP SOAP calls against a known control URL.
#[doc(hidden)]
pub fn upnp_map_for_test(
    control: &str,
    service: &str,
    local: Ipv4Addr,
    port: u16,
) -> io::Result<(u16, Ipv4Addr)> {
    let (ext, _) = upnp_add(control, service, local, port)?;
    let ip = upnp_external(control, service)?;
    upnp_delete(control, service, ext)?;
    Ok((ext, ip))
}

#[doc(hidden)]
pub fn natpmp_map_for_test(server: SocketAddr, port: u16) -> io::Result<(u16, u32)> {
    natpmp_map_at(server, port, port, LEASE_SECS)
}

#[doc(hidden)]
pub fn pcp_map_for_test(
    server: SocketAddr,
    local: Ipv4Addr,
    port: u16,
) -> io::Result<(Ipv4Addr, u16, u32)> {
    pcp_map_at(server, local, port, port, LEASE_SECS, nonce())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn device_descriptions_yield_the_best_control_url() {
        let xml = "<root><device><serviceList>\
            <service><serviceType>urn:schemas-upnp-org:service:WANPPPConnection:1</serviceType><controlURL>/ppp</controlURL></service>\
            <service><serviceType>urn:schemas-upnp-org:service:Layer3Forwarding:1</serviceType><controlURL>/l3f</controlURL></service>\
            <service><serviceType>urn:schemas-upnp-org:service:WANIPConnection:1</serviceType><controlURL>/ctl/IPConn</controlURL></service>\
            </serviceList></device></root>";
        let found = control_urls("http://192.168.1.1:5000/rootDesc.xml", xml);
        assert_eq!(found[0].0, "http://192.168.1.1:5000/ctl/IPConn");
        assert_eq!(found[1].0, "http://192.168.1.1:5000/ppp");
        assert_eq!(found.len(), 2);
    }

    #[test]
    fn chunked_http_bodies_are_joined() {
        let raw = b"HTTP/1.1 200 OK\r\nTransfer-Encoding: chunked\r\n\r\n5\r\nhello\r\n6\r\n world\r\n0\r\n\r\n";
        let (status, body) = parse_http(raw).unwrap();
        assert_eq!(status, 200);
        assert_eq!(body, "hello world");
    }

    #[test]
    fn carrier_grade_nat_counts_as_private() {
        assert!(is_private_v4(Ipv4Addr::new(100, 72, 1, 2)));
        assert!(!is_private_v4(Ipv4Addr::new(100, 128, 1, 2)));
        assert!(!is_private_v4(Ipv4Addr::new(81, 2, 3, 4)));
    }
}
