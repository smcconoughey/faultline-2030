//! In-game updater: looks up the `desktop-latest` release, downloads and
//! verifies the build for this platform, swaps it in and restarts the game.
//! Network and archive work is done by tools the OS ships (curl, ditto,
//! tar), so the game needs no HTTP or zip library.

use crate::theme::{self, font, txt, W};
use eframe::egui::{self, pos2, Align2, Rect, Sense, Vec2};
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard};
use std::time::Duration;

/// Commit this binary was built from; empty when unknown.
pub const BUILD: &str = env!("FL_BUILD");
/// Set for builds made by the release workflow.
const CI: bool = !env!("FL_BUILD_CI").is_empty();
const API: &str = "https://api.github.com/repos/smcconoughey/faultline-2030/releases/tags/desktop-latest";
const DL_PREFIX: &str = "https://github.com/smcconoughey/faultline-2030/releases/download/";
const AGENT: &str = "Faultline2030-updater";

#[derive(Clone, Copy, PartialEq)]
enum Os {
    Mac,
    Win,
    Other,
}
const OS: Os = if cfg!(target_os = "macos") {
    Os::Mac
} else if cfg!(windows) {
    Os::Win
} else {
    Os::Other
};

/// Release asset and the single item it must contain, for this platform.
fn platform() -> Option<(&'static str, &'static str)> {
    if cfg!(all(target_os = "macos", target_arch = "aarch64")) {
        Some(("Faultline2030-macos-arm64.zip", "Faultline 2030.app"))
    } else if cfg!(all(windows, target_arch = "x86_64")) {
        Some(("Faultline2030-windows-x64.zip", "Faultline2030.exe"))
    } else {
        None
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Latest {
    /// Commit the published build was made from; empty when not stated.
    build: String,
    date: String,
    url: String,
    size: u64,
    /// Lower-case hex SHA-256 of the zip, when GitHub reports one.
    digest: Option<String>,
}

#[derive(Clone, Debug, PartialEq)]
enum Phase {
    Idle,
    Download(u64, u64),
    Verify,
    Unpack,
    Swap,
    /// Installed; restart from this path.
    Restart(PathBuf),
    Closing,
    /// Downloaded to this folder for the player to install by hand.
    Manual(PathBuf),
    Failed(String),
}

#[derive(Clone)]
struct State {
    checking: bool,
    latest: Option<Latest>,
    check_err: Option<String>,
    phase: Phase,
    open: bool,
    confirm: bool,
    /// Why the game cannot replace itself where it is.
    blocked: Option<String>,
    /// Digest of the zip this very build was installed from.
    installed: Option<String>,
    /// One-time notice and the seconds it has been on screen.
    toast: Option<(String, f32)>,
}

static ST: Mutex<State> = Mutex::new(State {
    checking: false,
    latest: None,
    check_err: None,
    phase: Phase::Idle,
    open: false,
    confirm: false,
    blocked: None,
    installed: None,
    toast: None,
});
static CANCEL: AtomicBool = AtomicBool::new(false);

fn st() -> MutexGuard<'static, State> {
    ST.lock().unwrap_or_else(|e| e.into_inner())
}

impl State {
    fn busy(&self) -> bool {
        matches!(self.phase, Phase::Download(..) | Phase::Verify | Phase::Unpack | Phase::Swap | Phase::Restart(_) | Phase::Closing)
    }
}

/* ---------- pure parts ---------- */

fn short(sha: &str) -> &str {
    &sha[..sha.len().min(7)]
}

fn is_hex(s: &str) -> bool {
    !s.is_empty() && s.bytes().all(|b| b.is_ascii_hexdigit())
}

/// Two commit ids name the same build when one is a prefix of the other.
fn same_build(a: &str, b: &str) -> bool {
    let (a, b) = (a.to_ascii_lowercase(), b.to_ascii_lowercase());
    a.len() >= 7 && b.len() >= 7 && (a.starts_with(&b) || b.starts_with(&a))
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Status {
    Current,
    Newer,
    Unknown,
}

fn compare(mine: &str, l: &Latest, installed: Option<&str>) -> Status {
    if same_build(mine, &l.build) || (l.digest.is_some() && l.digest.as_deref() == installed) {
        Status::Current
    } else if mine.is_empty() || l.build.is_empty() {
        Status::Unknown
    } else {
        Status::Newer
    }
}

/// Read the release JSON for the named asset. The build commit comes from
/// the asset label the workflow writes (uploaded together with the file),
/// else from the "Built from <sha>" release notes; `target_commitish` is
/// left alone because GitHub keeps it at the commit the release was first
/// created on.
fn parse_release(json: &str, asset: &str) -> Result<Latest, String> {
    let v: serde_json::Value = serde_json::from_str(json).map_err(|_| "GitHub sent an answer the game could not read".to_string())?;
    let a = v["assets"]
        .as_array()
        .and_then(|list| list.iter().find(|a| a["name"] == asset))
        .ok_or("the release has no build for this platform")?;
    let url = a["browser_download_url"].as_str().unwrap_or_default();
    if !url.starts_with(DL_PREFIX) || !url.ends_with(&format!("/{asset}")) || url.contains("..") {
        return Err("the release points at an unexpected download address".into());
    }
    let size = a["size"].as_u64().filter(|n| (1..1 << 31).contains(n)).ok_or("the release lists no file size")?;
    let digest = a["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .filter(|h| h.len() == 64 && is_hex(h))
        .map(str::to_ascii_lowercase);
    let from_label = a["label"]
        .as_str()
        .and_then(|l| l.split(|c: char| !c.is_ascii_alphanumeric()).find(|t| t.len() == 40 && is_hex(t)));
    let from_body = v["body"].as_str().and_then(|b| b.split("Built from ").nth(1)).and_then(|rest| {
        let end = rest.find(|c: char| !c.is_ascii_hexdigit()).unwrap_or(rest.len());
        (7..=40).contains(&end).then(|| &rest[..end])
    });
    Ok(Latest {
        build: from_label.or(from_body).unwrap_or_default().to_ascii_lowercase(),
        date: a["updated_at"].as_str().unwrap_or_default().to_string(),
        url: url.to_string(),
        size,
        digest,
    })
}

/// "2026-12-18T03:46:47Z" as "2026-12-18 03:46 UTC".
fn nice_date(iso: &str) -> String {
    match (iso.get(..10), iso.get(11..16)) {
        (Some(d), Some(t)) if iso.as_bytes()[10] == b'T' => format!("{d} {t} UTC"),
        _ => iso.to_string(),
    }
}

fn mb(n: u64) -> String {
    format!("{:.1} MB", n as f64 / 1_048_576.0)
}

pub struct Sha256 {
    h: [u32; 8],
    buf: [u8; 64],
    fill: usize,
    len: u64,
}

impl Sha256 {
    const K: [u32; 64] = [
        0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be,
        0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174, 0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa,
        0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967, 0x27b70a85,
        0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3,
        0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070, 0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f,
        0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
    ];

    pub fn new() -> Self {
        Sha256 {
            h: [0x6a09e667, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19],
            buf: [0; 64],
            fill: 0,
            len: 0,
        }
    }

    fn block(h: &mut [u32; 8], b: &[u8]) {
        let mut w = [0u32; 64];
        for (i, c) in b.chunks_exact(4).enumerate() {
            w[i] = u32::from_be_bytes([c[0], c[1], c[2], c[3]]);
        }
        for i in 16..64 {
            let s0 = w[i - 15].rotate_right(7) ^ w[i - 15].rotate_right(18) ^ (w[i - 15] >> 3);
            let s1 = w[i - 2].rotate_right(17) ^ w[i - 2].rotate_right(19) ^ (w[i - 2] >> 10);
            w[i] = w[i - 16].wrapping_add(s0).wrapping_add(w[i - 7]).wrapping_add(s1);
        }
        let mut v = *h;
        for i in 0..64 {
            let s1 = v[4].rotate_right(6) ^ v[4].rotate_right(11) ^ v[4].rotate_right(25);
            let ch = (v[4] & v[5]) ^ (!v[4] & v[6]);
            let t1 = v[7].wrapping_add(s1).wrapping_add(ch).wrapping_add(Self::K[i]).wrapping_add(w[i]);
            let s0 = v[0].rotate_right(2) ^ v[0].rotate_right(13) ^ v[0].rotate_right(22);
            let maj = (v[0] & v[1]) ^ (v[0] & v[2]) ^ (v[1] & v[2]);
            let t2 = s0.wrapping_add(maj);
            v = [t1.wrapping_add(t2), v[0], v[1], v[2], v[3].wrapping_add(t1), v[4], v[5], v[6]];
        }
        for (a, b) in h.iter_mut().zip(v) {
            *a = a.wrapping_add(b);
        }
    }

    pub fn update(&mut self, mut data: &[u8]) {
        self.len += data.len() as u64;
        while !data.is_empty() {
            let n = (64 - self.fill).min(data.len());
            self.buf[self.fill..self.fill + n].copy_from_slice(&data[..n]);
            self.fill += n;
            data = &data[n..];
            if self.fill == 64 {
                Self::block(&mut self.h, &self.buf);
                self.fill = 0;
            }
        }
    }

    pub fn hex(mut self) -> String {
        let bits = self.len * 8;
        self.update(&[0x80]);
        while self.fill != 56 {
            self.update(&[0]);
        }
        self.update(&bits.to_be_bytes());
        self.h.iter().map(|w| format!("{w:08x}")).collect()
    }
}

fn file_sha256(path: &Path) -> std::io::Result<String> {
    let mut f = fs::File::open(path)?;
    let mut sha = Sha256::new();
    let mut buf = vec![0u8; 1 << 16];
    loop {
        let n = f.read(&mut buf)?;
        if n == 0 {
            return Ok(sha.hex());
        }
        sha.update(&buf[..n]);
    }
}

/// Entry names from a zip's central directory, with a flag for symlinks.
fn zip_entries(path: &Path) -> Result<Vec<(String, bool)>, String> {
    let bad = || "the download is not a readable zip file".to_string();
    let u16_at = |b: &[u8], i: usize| b.get(i..i + 2).map(|s| u16::from_le_bytes([s[0], s[1]]) as usize);
    let u32_at = |b: &[u8], i: usize| b.get(i..i + 4).map(|s| u32::from_le_bytes([s[0], s[1], s[2], s[3]]));
    let mut f = fs::File::open(path).map_err(|_| bad())?;
    let len = f.metadata().map_err(|_| bad())?.len();
    let tail_len = len.min(66_000);
    let mut tail = vec![0u8; tail_len as usize];
    f.seek(SeekFrom::Start(len - tail_len)).map_err(|_| bad())?;
    f.read_exact(&mut tail).map_err(|_| bad())?;
    let end = (0..tail.len().saturating_sub(21)).rev().find(|&i| tail[i..i + 4] == [0x50, 0x4b, 0x05, 0x06]).ok_or_else(bad)?;
    let count = u16_at(&tail, end + 10).ok_or_else(bad)?;
    let (cd_len, cd_at) = (u32_at(&tail, end + 12).ok_or_else(bad)? as u64, u32_at(&tail, end + 16).ok_or_else(bad)? as u64);
    if count == 0xffff || cd_at == 0xffff_ffff || cd_at + cd_len > len {
        return Err(bad());
    }
    let mut cd = vec![0u8; cd_len as usize];
    f.seek(SeekFrom::Start(cd_at)).map_err(|_| bad())?;
    f.read_exact(&mut cd).map_err(|_| bad())?;
    let mut out = Vec::with_capacity(count);
    let mut at = 0;
    for _ in 0..count {
        if u32_at(&cd, at) != Some(0x0201_4b50) {
            return Err(bad());
        }
        let (n, extra, comment) = (u16_at(&cd, at + 28).ok_or_else(bad)?, u16_at(&cd, at + 30).ok_or_else(bad)?, u16_at(&cd, at + 32).ok_or_else(bad)?);
        let unix = cd.get(at + 5) == Some(&3);
        let mode = u32_at(&cd, at + 38).ok_or_else(bad)? >> 16;
        let name = cd.get(at + 46..at + 46 + n).ok_or_else(bad)?;
        out.push((String::from_utf8(name.to_vec()).map_err(|_| bad())?, unix && mode & 0o170000 == 0o120000));
        at += 46 + n + extra + comment;
    }
    Ok(out)
}

/// The archive may hold only the expected app bundle (or the one exe).
fn check_names(entries: &[(String, bool)], payload: &str) -> Result<(), String> {
    let dir = payload.ends_with(".app");
    let ok = !entries.is_empty()
        && entries.iter().all(|(name, link)| {
            let inside = if dir { name.strip_prefix(payload).is_some_and(|r| r.starts_with('/')) } else { name == payload };
            inside && !link && !name.contains('\\') && !name.contains('\0') && !name.trim_end_matches('/').split('/').any(|c| c.is_empty() || c == "." || c == "..")
        });
    if ok {
        Ok(())
    } else {
        Err("the download holds files other than the game; nothing was installed".into())
    }
}

/* ---------- tools ---------- */

fn tool(name: &str) -> Command {
    let mut c = match OS {
        Os::Mac => Command::new(Path::new("/usr/bin").join(name)),
        Os::Win => {
            let sys = std::env::var_os("SystemRoot").map(|r| PathBuf::from(r).join("System32").join(format!("{name}.exe")));
            match sys {
                Some(p) if p.is_file() => Command::new(p),
                _ => Command::new(Path::new(name).file_name().unwrap_or_default()),
            }
        }
        Os::Other => Command::new(name),
    };
    c.stdin(Stdio::null());
    #[cfg(windows)]
    std::os::windows::process::CommandExt::creation_flags(&mut c, 0x0800_0000); // CREATE_NO_WINDOW
    c
}

fn run(mut c: Command, what: &str) -> Result<Vec<u8>, String> {
    let out = c.output().map_err(|e| format!("could not run {what}: {e}"))?;
    if out.status.success() {
        Ok(out.stdout)
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        Err(format!("{what} failed: {}", err.lines().last().unwrap_or("no details").trim()))
    }
}

fn curl() -> Command {
    let mut c = tool("curl");
    c.args(["-sS", "-f", "-L", "--proto", "=https", "--proto-redir", "=https", "-A", AGENT]);
    c
}

fn fetch_release() -> Result<String, String> {
    let mut c = curl();
    c.args(["--connect-timeout", "6", "--max-time", "15", "-H", "Accept: application/vnd.github+json", API]);
    let body = run(c, "curl").map_err(|e| format!("Could not reach GitHub ({e})."))?;
    String::from_utf8(body).map_err(|_| "GitHub sent an answer the game could not read.".into())
}

fn download(l: &Latest, to: &Path, cancel: &AtomicBool, progress: &dyn Fn(u64)) -> Result<(), String> {
    if !l.url.starts_with(DL_PREFIX) {
        return Err("the release points at an unexpected download address".into());
    }
    let mut c = curl();
    c.args(["--connect-timeout", "10", "--speed-limit", "2048", "--speed-time", "30", "--retry", "2", "-o"]).arg(to).arg(&l.url);
    let mut child = c.stdout(Stdio::null()).stderr(Stdio::piped()).spawn().map_err(|e| format!("could not run curl: {e}"))?;
    let status = loop {
        match child.try_wait() {
            Ok(Some(s)) => break s,
            Ok(None) => {}
            Err(e) => return Err(format!("download failed: {e}")),
        }
        if cancel.load(Ordering::Relaxed) {
            let _ = child.kill();
            let _ = child.wait();
            return Err("Download cancelled.".into());
        }
        progress(fs::metadata(to).map(|m| m.len()).unwrap_or(0));
        std::thread::sleep(Duration::from_millis(120));
    };
    if status.success() {
        return Ok(());
    }
    let mut err = String::new();
    if let Some(mut e) = child.stderr.take() {
        let _ = e.read_to_string(&mut err);
    }
    Err(format!("Download failed: {}", err.lines().last().unwrap_or("no details").trim()))
}

fn verify(zip: &Path, l: &Latest) -> Result<(), String> {
    let len = fs::metadata(zip).map(|m| m.len()).unwrap_or(0);
    if len != l.size {
        return Err(format!("The download is incomplete ({len} of {} bytes).", l.size));
    }
    if let Some(want) = &l.digest {
        let got = file_sha256(zip).map_err(|e| format!("could not read the download: {e}"))?;
        if &got != want {
            return Err("The download does not match the checksum GitHub published; nothing was installed.".into());
        }
    }
    Ok(())
}

fn unpack(zip: &Path, into: &Path) -> Result<(), String> {
    let (mut c, what) = match OS {
        Os::Mac => (tool("ditto"), "ditto"),
        Os::Win => (tool("tar"), "tar"),
        Os::Other => (tool("unzip"), "unzip"),
    };
    match OS {
        Os::Mac => c.args(["-x", "-k"]).arg(zip).arg(into),
        Os::Win => c.arg("-xf").arg(zip).arg("-C").arg(into),
        Os::Other => c.arg("-q").arg(zip).arg("-d").arg(into),
    };
    run(c, what).map(|_| ())
}

/// Download, verify and unpack into `dir`; returns the unpacked app.
fn fetch(l: &Latest, asset: &str, payload: &str, dir: &Path, cancel: &AtomicBool, set: &dyn Fn(Phase)) -> Result<PathBuf, String> {
    let zip = dir.join(asset);
    download(l, &zip, cancel, &|n| set(Phase::Download(n, l.size)))?;
    set(Phase::Verify);
    verify(&zip, l)?;
    check_names(&zip_entries(&zip)?, payload)?;
    set(Phase::Unpack);
    let stage = dir.join("app");
    fs::create_dir(&stage).map_err(|e| format!("could not create {}: {e}", stage.display()))?;
    unpack(&zip, &stage)?;
    let _ = fs::remove_file(&zip);
    let names: Vec<_> = fs::read_dir(&stage).map_err(|e| e.to_string())?.filter_map(|e| e.ok()).map(|e| e.file_name()).collect();
    let item = stage.join(payload);
    let whole = if payload.ends_with(".app") {
        item.join("Contents/Info.plist").is_file() && item.join("Contents/MacOS").is_dir()
    } else {
        item.is_file()
    };
    if names.len() == 1 && names[0] == std::ffi::OsStr::new(payload) && whole {
        Ok(item)
    } else {
        Err("the download did not unpack to the game; nothing was installed".into())
    }
}

/* ---------- install ---------- */

/// What gets replaced: the running `.app` bundle on macOS, the exe on Windows.
fn target() -> Result<PathBuf, String> {
    let exe = std::env::current_exe().map_err(|e| format!("could not find the running game: {e}"))?;
    let live = match OS {
        Os::Mac => {
            let exe = fs::canonicalize(&exe).unwrap_or(exe);
            let named = |p: Option<&Path>, n: &str| p.and_then(Path::file_name).is_some_and(|f| f == n);
            let (macos, contents) = (exe.parent(), exe.parent().and_then(Path::parent));
            let bundle = contents.and_then(Path::parent).filter(|b| named(macos, "MacOS") && named(contents, "Contents") && b.extension().is_some_and(|e| e == "app"));
            let bundle = bundle.ok_or("The game is not running from an app bundle, so it cannot replace itself.")?;
            if bundle.components().any(|c| c.as_os_str() == "AppTranslocation") {
                return Err("macOS is running the game from a read-only temporary copy. Move Faultline 2030 to Applications and open it from there to update in place.".into());
            }
            bundle.to_path_buf()
        }
        Os::Win => exe,
        Os::Other => return Err("Updates from inside the game are not available on this platform.".into()),
    };
    let parent = live.parent().ok_or("could not find the folder the game is in")?;
    let probe = parent.join(format!(".faultline-update-{}.tmp", std::process::id()));
    if fs::OpenOptions::new().write(true).create_new(true).open(&probe).is_err() {
        return Err(format!("The folder the game is in ({}) is not writable, so it cannot replace itself.", parent.display()));
    }
    let _ = fs::remove_file(&probe);
    Ok(live)
}

/// Sibling of the installed app used during the swap, e.g.
/// `.Faultline 2030.app.old` or `Faultline2030.exe.old`.
fn aside(live: &Path, tag: &str) -> PathBuf {
    let name = live.file_name().unwrap_or_default().to_string_lossy();
    live.with_file_name(if OS == Os::Mac { format!(".{name}.{tag}") } else { format!("{name}.{tag}") })
}

/// Delete one of the updater's own files or folders. Only ever called on
/// `aside` paths and on download folders under the data dir.
fn discard(p: &Path) {
    match fs::symlink_metadata(p) {
        Ok(m) if m.is_dir() => drop(fs::remove_dir_all(p)),
        Ok(_) => drop(fs::remove_file(p)),
        Err(_) => {}
    }
}

fn signature_ok(app: &Path) -> Result<(), String> {
    if OS != Os::Mac {
        return Ok(());
    }
    let mut c = tool("codesign");
    c.arg("--verify").arg(app);
    run(c, "codesign").map(|_| ())
}

/// Put `staged` where `live` is, keeping `live` until the new one is in
/// place and restoring it if anything fails.
fn swap(staged: &Path, live: &Path) -> Result<(), String> {
    let (old, new) = (aside(live, "old"), aside(live, "new"));
    discard(&old);
    discard(&new);
    if fs::rename(staged, &new).is_err() {
        // Another volume: copy next to the installed app first.
        let copied = if OS == Os::Mac {
            let mut c = tool("ditto");
            c.arg(staged).arg(&new);
            run(c, "ditto").map(|_| ())
        } else if staged.is_file() {
            fs::copy(staged, &new).map(|_| ()).map_err(|e| e.to_string())
        } else {
            Err("the download is on another disk".into())
        };
        if let Err(e) = copied {
            discard(&new);
            return Err(format!("Could not copy the new version next to the game: {e}"));
        }
    }
    if let Err(e) = fs::rename(live, &old) {
        discard(&new);
        return Err(format!("Could not move the current version aside: {e}"));
    }
    let placed = fs::rename(&new, live).map_err(|e| e.to_string()).and_then(|_| signature_ok(live));
    let Err(e) = placed else { return Ok(()) };
    if fs::symlink_metadata(live).is_ok() {
        let _ = fs::rename(live, &new);
    }
    let back = fs::rename(&old, live);
    discard(&new);
    Err(match back {
        Ok(()) => format!("Could not put the new version in place ({e}). The current version was kept."),
        Err(b) => format!("Could not put the new version in place ({e}), and the previous one could not be restored ({b}); it is at {}.", old.display()),
    })
}

fn update_dir() -> Option<PathBuf> {
    crate::career::data_dir().map(|d| d.join("update"))
}

fn marker() -> Option<PathBuf> {
    update_dir().map(|d| d.join("installed.json"))
}

fn write_marker(from: &str, build: &str, digest: Option<&str>, pending: bool) {
    if let Some(path) = marker() {
        let v = serde_json::json!({ "from": from, "build": build, "digest": digest, "pending": pending });
        let _ = fs::write(path, v.to_string());
    }
}

/// On launch: the one-time "updated" notice and the digest this build
/// was installed from.
fn read_marker() -> (Option<String>, Option<String>) {
    let Some(v) = marker().and_then(|p| fs::read_to_string(p).ok()).and_then(|s| serde_json::from_str::<serde_json::Value>(&s).ok()) else {
        return (None, None);
    };
    let digest = v["digest"].as_str().map(str::to_string);
    if v["pending"] == true {
        write_marker("", BUILD, digest.as_deref(), false);
        let changed = BUILD.is_empty() || v["from"] != BUILD;
        let text = if BUILD.is_empty() { "Updated to the latest build".to_string() } else { format!("Updated to build {}", short(BUILD)) };
        (changed.then_some(text), digest)
    } else if !BUILD.is_empty() && v["build"] == BUILD {
        (None, digest)
    } else {
        (None, None)
    }
}

fn install(l: &Latest, manual: bool) -> Result<Phase, String> {
    let (asset, payload) = platform().ok_or("There is no published build for this platform.")?;
    let live = if manual { None } else { Some(target()?) };
    let root = update_dir().ok_or("could not find the game's data folder")?;
    for e in fs::read_dir(&root).into_iter().flatten().flatten() {
        if e.file_name().to_string_lossy().starts_with("dl-") {
            discard(&e.path());
        }
    }
    let secs = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let dir = root.join(format!("dl-{secs}"));
    fs::create_dir_all(&dir).map_err(|e| format!("could not create {}: {e}", dir.display()))?;
    let staged = fetch(l, asset, payload, &dir, &CANCEL, &|p| st().phase = p).inspect_err(|_| discard(&dir))?;
    let Some(live) = live else {
        let folder = dir.join("app");
        let _ = open_folder(&folder);
        return Ok(Phase::Manual(folder));
    };
    st().phase = Phase::Swap;
    if OS == Os::Mac {
        let mut c = tool("xattr");
        c.args(["-dr", "com.apple.quarantine"]).arg(&staged);
        let _ = c.output();
    }
    let done = signature_ok(&staged).map_err(|e| format!("The downloaded app failed its signature check ({e}); nothing was installed.")).and_then(|_| {
        swap(&staged, &live).inspect_err(|e| st().blocked = Some(e.clone()))
    });
    if done.is_ok() {
        write_marker(BUILD, &l.build, l.digest.as_deref(), true);
    }
    discard(&dir);
    done.map(|_| Phase::Restart(live))
}

/// Start the installed app once this process has exited (the crash guard
/// in prefs.rs must see a clean exit first).
fn relaunch(live: &Path) -> Result<(), String> {
    let pid = std::process::id().to_string();
    let mut c = match OS {
        Os::Mac => {
            let mut c = Command::new("/bin/sh");
            c.arg("-c")
                .arg(r#"i=0; while kill -0 "$1" 2>/dev/null && [ "$i" -lt 100 ]; do sleep 0.1; i=$((i+1)); done; exec /usr/bin/open -n "$0""#)
                .arg(live)
                .arg(&pid);
            c
        }
        Os::Win => {
            let mut c = tool("WindowsPowerShell\\v1.0\\powershell");
            c.args(["-NoProfile", "-NonInteractive", "-WindowStyle", "Hidden", "-Command"])
                .arg("Wait-Process -Id $env:FL_OLD_PID -Timeout 20 -ErrorAction SilentlyContinue; Start-Process -FilePath $env:FL_NEW_EXE")
                .env("FL_OLD_PID", &pid)
                .env("FL_NEW_EXE", live);
            c
        }
        Os::Other => return Err("restart is not available on this platform".into()),
    };
    c.stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    #[cfg(unix)]
    std::os::unix::process::CommandExt::process_group(&mut c, 0);
    c.spawn().map(|_| ()).map_err(|e| e.to_string())
}

pub fn open_folder(dir: &Path) -> std::io::Result<()> {
    let mut c = match OS {
        Os::Mac => tool("open"),
        Os::Win => Command::new("explorer"),
        Os::Other => Command::new("xdg-open"),
    };
    c.arg(dir).spawn().map(|_| ())
}

/// Earlier copies of the game left by installing builds by hand: folders
/// such as `~/Downloads/faultline-desktop-<build>` or `/tmp/fl2030-<build>`
/// holding the downloaded zip, the unpacked app and the replaced one.
/// A folder is removed only if everything in it is one of those.
fn stale_copies(live: &Path) {
    let Some(home) = std::env::var_os("HOME").map(PathBuf::from) else { return };
    let live = fs::canonicalize(live).unwrap_or(live.to_path_buf());
    let roots = [(home.join("Downloads"), "faultline-desktop-"), (PathBuf::from("/private/tmp"), "fl2030-")];
    for (root, prefix) in roots {
        for e in fs::read_dir(&root).into_iter().flatten().flatten() {
            let p = e.path();
            let named = e.file_name().to_string_lossy().starts_with(prefix);
            let is_dir = fs::symlink_metadata(&p).is_ok_and(|m| m.is_dir());
            if named && is_dir && !live.starts_with(&p) && only_game_files(&p, true) {
                discard(&p);
            }
        }
    }
}

fn is_game_app(name: &str) -> bool {
    name.ends_with(".app") && (name.starts_with("Faultline 2030") || name == "previous.app")
}

fn only_game_files(dir: &Path, top: bool) -> bool {
    let Ok(rd) = fs::read_dir(dir) else { return false };
    rd.flatten().all(|e| {
        let name = e.file_name().to_string_lossy().into_owned();
        let Ok(m) = fs::symlink_metadata(e.path()) else { return false };
        if m.is_dir() {
            is_game_app(&name) || (top && (name == "app" || name == "extracted") && only_game_files(&e.path(), false))
        } else {
            m.is_file() && (name == ".DS_Store" || top && ((name.starts_with("Faultline2030-") && name.ends_with(".zip")) || name == "perf.log"))
        }
    })
}

/// Leftovers of the last update: the previous version kept for rollback.
fn cleanup() {
    let Ok(exe) = std::env::current_exe() else { return };
    let live = match OS {
        Os::Mac => fs::canonicalize(&exe).ok().and_then(|e| e.ancestors().nth(3).map(Path::to_path_buf)).filter(|b| b.extension().is_some_and(|e| e == "app")),
        Os::Win => Some(exe),
        Os::Other => None,
    };
    let Some(live) = live else { return };
    if OS == Os::Mac {
        stale_copies(&live);
    }
    for tag in ["old", "new"] {
        let p = aside(&live, tag);
        // The previous process may still be closing on Windows.
        for _ in 0..10 {
            discard(&p);
            if fs::symlink_metadata(&p).is_err() {
                break;
            }
            std::thread::sleep(Duration::from_millis(400));
        }
    }
}

/* ---------- threads ---------- */

/// A copy that Steam installs and updates: built for the Steam depot
/// (`FL_STEAM=1` at build time) or started by the Steam client, which sets
/// `SteamAppId`. Such a copy never looks for or installs builds itself.
pub fn steam() -> bool {
    const BUILT_FOR_STEAM: bool = match option_env!("FL_STEAM") {
        Some(v) => !v.is_empty() && !matches!(v.as_bytes(), b"0"),
        None => false,
    };
    BUILT_FOR_STEAM || std::env::var_os("SteamAppId").is_some() || std::env::var_os("SteamGameId").is_some()
}

/// Once per launch: tidy up after an update and look for a newer build.
pub fn start() {
    if steam() {
        return;
    }
    let (toast, installed) = read_marker();
    {
        let mut s = st();
        s.toast = toast.map(|t| (t, 0.0));
        s.installed = installed;
        s.checking = platform().is_some();
    }
    std::thread::spawn(|| {
        cleanup();
        if platform().is_some() {
            run_check();
        }
    });
}

fn run_check() {
    let r = fetch_release().and_then(|json| parse_release(&json, platform().map_or("", |p| p.0)).map_err(|e| format!("Could not read the release: {e}.")));
    let mut s = st();
    s.checking = false;
    match r {
        Ok(l) => {
            s.latest = Some(l);
            s.check_err = None;
        }
        Err(e) => s.check_err = Some(e),
    }
}

fn check_now() {
    let mut s = st();
    if !s.checking && !s.busy() && platform().is_some() {
        s.checking = true;
        std::thread::spawn(run_check);
    }
}

fn start_install(manual: bool) {
    let l = {
        let mut s = st();
        let Some(l) = s.latest.clone().filter(|_| !s.busy()) else { return };
        s.phase = Phase::Download(0, l.size);
        s.confirm = false;
        l
    };
    CANCEL.store(false, Ordering::Relaxed);
    std::thread::spawn(move || {
        // The release may have moved on since the check.
        let fresh = platform().and_then(|p| fetch_release().ok().and_then(|json| parse_release(&json, p.0).ok()));
        let l = fresh.unwrap_or(l);
        st().latest = Some(l.clone());
        let r = install(&l, manual);
        st().phase = r.unwrap_or_else(Phase::Failed);
    });
}

/* ---------- GUI ---------- */

pub fn open() {
    if steam() {
        return;
    }
    let blocked = if platform().is_some() { target().err() } else { None };
    let mut s = st();
    s.open = true;
    s.confirm = false;
    if !s.busy() {
        s.blocked = blocked;
    }
}

fn build_label() -> String {
    if steam() {
        let v = env!("CARGO_PKG_VERSION");
        return if BUILD.is_empty() { format!("Version {v}") } else { format!("Version {v} · {}", short(BUILD)) };
    }
    match (BUILD.is_empty(), CI) {
        (true, _) => "Development build".into(),
        (false, true) => format!("Build {}", short(BUILD)),
        (false, false) => format!("Build {} (local)", short(BUILD)),
    }
}

/// Main menu, bottom left: the build label and, when a newer build is
/// published, the button that opens the Updates box.
pub fn menu_badge(ui: &mut egui::Ui, p: &egui::Painter, screen: Rect) {
    let newer = {
        let s = st();
        CI && s.latest.as_ref().is_some_and(|l| compare(BUILD, l, s.installed.as_deref()) == Status::Newer)
    };
    let at = pos2(screen.left() + 34.0, screen.bottom() - 28.0);
    let label = txt(&build_label(), font(W::Regular, 11.0), theme::DIM).spaced(0.1);
    let r = Align2::LEFT_BOTTOM.anchor_size(at, label.size(ui.ctx()));
    let resp = ui.interact(r.expand(6.0), ui.scope_id().with("build"), if steam() { Sense::hover() } else { Sense::click() });
    if resp.hovered() && !steam() {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    }
    txt(&label.text, label.font.clone(), if resp.hovered() { theme::TX } else { theme::DIM }).spaced(0.1).paint(p, at, Align2::LEFT_BOTTOM);
    let button = Rect::from_min_size(pos2(at.x, r.top() - 12.0 - 44.0), Vec2::new(260.0, 44.0));
    if resp.clicked() || (newer && theme::big_button(ui, button, "Update available", true)) {
        open();
    }
}

enum Act {
    Close,
    Check,
    Install,
    Manual,
    Cancel,
    Folder(PathBuf),
}

/// About to start again as the new build.
pub fn closing() -> bool {
    matches!(st().phase, Phase::Closing)
}

/// Every frame, before the screens: the Updates box, the restart after an
/// install and the "updated" notice. Drawn above everything else.
pub fn overlay(ctx: &egui::Context, in_match: bool) {
    let s = st().clone();
    if let Phase::Restart(live) = &s.phase {
        st().phase = match relaunch(live) {
            Ok(()) => {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                Phase::Closing
            }
            Err(e) => Phase::Failed(format!("The new build is installed, but the game could not restart itself ({e}). Quit and open it again.")),
        };
    }
    let screen = ctx.content_rect();
    if let Some((text, age)) = &s.toast {
        // Counted in drawn frames, so a slow first frame does not use it up.
        let age = age + ctx.input(|i| i.stable_dt).min(0.5);
        st().toast = (age < 9.0).then(|| (text.clone(), age));
        {
            let a = (9.0 - age).clamp(0.0, 1.0);
            let p = ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::unique("fl-update-toast")));
            let t = txt(text, font(W::Regular, 13.0), theme::alpha(theme::TX, a)).spaced(0.1);
            let r = Rect::from_center_size(pos2(screen.center().x, screen.top() + 40.0), t.size(ctx) + Vec2::new(44.0, 22.0));
            p.rect_filled(r, 0.0, theme::alpha(theme::PAN, a));
            theme::ring(&p, r, 0.0, 1.0, theme::alpha(theme::OK, a));
            t.paint(&p, r.center(), Align2::CENTER_CENTER);
        }
    }
    if !s.open {
        return;
    }
    let esc = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    let mut act = None;
    egui::Area::new(egui::Id::unique("fl-update"))
        .order(egui::Order::Foreground)
        .fixed_pos(screen.min)
        .show(ctx, |ui| {
            ui.set_clip_rect(screen);
            ui.allocate_rect(screen, Sense::hover());
            ui.interact(screen, ui.scope_id().with("block"), Sense::click_and_drag());
            act = dialog(ui, screen, &s);
        });
    if esc && act.is_none() && !s.busy() {
        act = Some(if s.confirm { Act::Cancel } else { Act::Close });
    }
    match act {
        Some(Act::Close) => st().open = false,
        Some(Act::Check) => check_now(),
        Some(Act::Install) if in_match && !s.confirm => st().confirm = true,
        Some(Act::Install) => start_install(false),
        Some(Act::Manual) => start_install(true),
        Some(Act::Cancel) if s.confirm => st().confirm = false,
        Some(Act::Cancel) => CANCEL.store(true, Ordering::Relaxed),
        Some(Act::Folder(dir)) => {
            let _ = open_folder(&dir);
        }
        None => {}
    }
}

fn dialog(ui: &mut egui::Ui, screen: Rect, s: &State) -> Option<Act> {
    let p = ui.painter().clone();
    p.rect_filled(screen, 0.0, theme::hexa(0x05080bd9));
    let r = Rect::from_center_size(screen.center(), Vec2::new(640.0f32.min(screen.width() - 40.0), 430.0));
    p.rect_filled(r, 0.0, theme::PAN);
    theme::ring(&p, r, 0.0, 1.0, theme::ACC);
    let (left, w) = (r.left() + 30.0, r.width() - 60.0);
    txt("Updates", font(W::Heavy, 24.0), theme::TX).spaced(0.18).upper().paint(&p, pos2(left, r.top() + 24.0), Align2::LEFT_TOP);

    let latest = match (&s.latest, s.checking) {
        (_, true) => "Checking…".to_string(),
        (Some(l), _) => {
            let build = if l.build.is_empty() { "Latest".to_string() } else { short(&l.build).to_string() };
            format!("{build}  ·  {}  ·  {}", nice_date(&l.date), mb(l.size))
        }
        (None, _) => "Not known yet".into(),
    };
    let mut y = r.top() + 76.0;
    for (k, v) in [("This build", build_label().trim_start_matches("Build ").to_string()), ("Latest build", latest)] {
        txt(k, font(W::Regular, 13.0), theme::DIM).paint(&p, pos2(left, y), Align2::LEFT_TOP);
        txt(&v, font(W::Regular, 13.0), theme::TX).width(w - 130.0).paint(&p, pos2(left + 130.0, y), Align2::LEFT_TOP);
        y += 26.0;
    }
    y += 8.0;
    let mut para = |text: &str, color| {
        let rect = txt(text, font(W::Regular, 13.0), color).width(w).rows(4).paint(&p, pos2(left, y), Align2::LEFT_TOP);
        y = rect.bottom() + 10.0;
    };

    let status = s.latest.as_ref().map(|l| compare(BUILD, l, s.installed.as_deref()));
    let supported = platform().is_some();
    let manual_only = s.blocked.is_some();
    if !supported {
        para("Updates from inside the game are not available on this platform.", theme::DIM);
    } else if s.confirm {
        para("A match is in progress. Installing restarts the game and the match will be lost.", theme::GOLD);
    } else {
        match (&s.phase, status) {
            (Phase::Manual(dir), _) => para(&format!("The new build is unpacked in {}. Quit the game and replace your copy with it.", dir.display()), theme::OK),
            (Phase::Restart(_) | Phase::Closing, _) => para("Installed. Restarting…", theme::OK),
            (_, Some(Status::Current)) => para("You have the latest build.", theme::OK),
            (_, Some(Status::Newer)) if CI => para("A newer build is available.", theme::GOLD),
            (_, Some(_)) => para("This is a development build. Installing replaces it with the latest published build.", theme::DIM),
            (_, None) => {}
        }
        if let (Some(e), false) = (&s.check_err, s.checking) {
            para(e, theme::BAD);
        }
        if let Phase::Failed(e) = &s.phase {
            para(e, theme::BAD);
        } else if let (Some(why), false) = (&s.blocked, matches!(s.phase, Phase::Manual(_)) || status == Some(Status::Current)) {
            para(&format!("{why} You can download the new build and replace the game by hand."), theme::MID);
        }
    }
    let progress = match &s.phase {
        Phase::Download(done, total) => Some((*done as f32 / (*total).max(1) as f32, format!("Downloading  {} of {}", mb(*done), mb(*total)))),
        Phase::Verify => Some((1.0, "Verifying the download…".to_string())),
        Phase::Unpack => Some((1.0, "Unpacking…".to_string())),
        Phase::Swap => Some((1.0, "Installing…".to_string())),
        _ => None,
    };
    if let Some((k, label)) = progress {
        let bar = Rect::from_min_size(pos2(left, y + 4.0), Vec2::new(w, 10.0));
        p.rect_filled(bar, 0.0, theme::PAN2);
        p.rect_filled(Rect::from_min_size(bar.min, Vec2::new(w * k.clamp(0.0, 1.0), 10.0)), 0.0, theme::ACC);
        theme::ring(&p, bar, 0.0, 1.0, theme::LINE);
        txt(&label, font(W::Regular, 12.0), theme::DIM).paint(&p, pos2(left, bar.bottom() + 8.0), Align2::LEFT_TOP);
    }

    let (bw, bh) = ((w - 20.0) / 2.0, 44.0);
    let row = |i: usize, n: usize| Rect::from_min_size(pos2(left + i as f32 * (bw + 20.0), r.bottom() - 24.0 - bh - n as f32 * (bh + 14.0)), Vec2::new(bw, bh));
    let wide = Rect::from_min_size(pos2(r.center().x - bw / 2.0, r.bottom() - 24.0 - bh), Vec2::new(bw, bh));
    let mut act = None;
    if s.confirm {
        if theme::big_button(ui, row(0, 0), "Install anyway", true) {
            act = Some(Act::Install);
        }
        if theme::big_button(ui, row(1, 0), "Cancel", false) {
            act = Some(Act::Cancel);
        }
        return act;
    }
    if s.busy() {
        if matches!(s.phase, Phase::Download(..)) && theme::big_button(ui, wide, "Cancel", false) {
            act = Some(Act::Cancel);
        }
        return act;
    }
    if supported {
        if theme::big_button(ui, row(0, 1), if s.checking { "Checking…" } else { "Check now" }, false) {
            act = Some(Act::Check);
        }
        if let Phase::Manual(dir) = &s.phase {
            if theme::big_button(ui, row(1, 1), "Open folder", true) {
                act = Some(Act::Folder(dir.clone()));
            }
        } else if s.latest.is_some() && !s.checking {
            let fresh = status != Some(Status::Current);
            if manual_only {
                if theme::big_button(ui, row(1, 1), "Download only", fresh) {
                    act = Some(Act::Manual);
                }
            } else if theme::big_button(ui, row(1, 1), if fresh { "Install and restart" } else { "Reinstall" }, fresh) {
                act = Some(Act::Install);
            }
        }
    }
    if theme::big_button(ui, wide, "Close", false) {
        act = Some(Act::Close);
    }
    act
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sha(data: &[u8], chunk: usize) -> String {
        let mut s = Sha256::new();
        for c in data.chunks(chunk) {
            s.update(c);
        }
        s.hex()
    }

    #[test]
    fn sha256_vectors() {
        assert_eq!(sha(b"", 1), "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855");
        assert_eq!(sha(b"abc", 3), "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad");
        assert_eq!(
            sha(b"abcdbcdecdefdefgefghfghighijhijkijkljklmklmnlmnomnopnopq", 5),
            "248d6a61d20638b8e5c026930c3e6039a33ce45964ff2167f6ecedd419db06c1"
        );
        assert_eq!(sha(&vec![b'a'; 1_000_000], 977), "cdc76e5c9914fb9281a1c7e284d73e67f1809a48a497200e046d39ccc7112cd0");
    }

    const SHA: &str = "6f6aa11d14b767f4f70d08d9af453c8436e4f8f0";

    fn release(label: &str, url: &str) -> String {
        serde_json::json!({
            "target_commitish": "01c90fe3d14b767f4f70d08d9af453c8436e4f8f",
            "body": "Built from 1dcc20e on rust-rewrite. Unsigned test builds.",
            "assets": [
                { "name": "other.zip", "browser_download_url": "https://example.com/other.zip", "size": 1 },
                {
                    "name": "Faultline2030-macos-arm64.zip", "label": label, "size": 65539707,
                    "digest": "sha256:7055A0881c75e81d57a4dacd19741ffb79deea8fef3e2f445d6c4e4671163fe8",
                    "updated_at": "2026-12-18T03:46:47Z", "browser_download_url": url
                }
            ]
        })
        .to_string()
    }

    #[test]
    fn release_parsing() {
        let asset = "Faultline2030-macos-arm64.zip";
        let url = format!("{DL_PREFIX}desktop-latest/{asset}");
        let l = parse_release(&release(&format!("{asset} (build {SHA})"), &url), asset).unwrap();
        assert_eq!(l.build, SHA);
        assert_eq!(l.size, 65539707);
        assert_eq!(l.digest.as_deref(), Some("7055a0881c75e81d57a4dacd19741ffb79deea8fef3e2f445d6c4e4671163fe8"));
        assert_eq!(nice_date(&l.date), "2026-12-18 03:46 UTC");
        // Without a label the release notes name the build.
        assert_eq!(parse_release(&release("", &url), asset).unwrap().build, "1dcc20e");
        assert!(parse_release(&release("", &format!("https://evil.example/{asset}")), asset).is_err());
        assert!(parse_release(&release("", &format!("{DL_PREFIX}x/other.zip")), asset).is_err());
        assert!(parse_release(&release("", &url), "Faultline2030-windows-x64.zip").is_err());
        assert!(parse_release("<html>rate limited</html>", asset).is_err());
    }

    #[test]
    fn build_comparison() {
        let mut l = Latest { build: SHA.into(), date: String::new(), url: String::new(), size: 1, digest: Some("ab".into()) };
        assert_eq!(compare(SHA, &l, None), Status::Current);
        assert_eq!(compare(&SHA[..7].to_uppercase(), &l, None), Status::Current);
        assert_eq!(compare("1dcc20e0000000000000000000000000000000ff", &l, None), Status::Newer);
        assert_eq!(compare("1dcc20e0000000000000000000000000000000ff", &l, Some("ab")), Status::Current);
        assert_eq!(compare("", &l, None), Status::Unknown);
        assert_eq!(compare("6f6", &l, None), Status::Newer);
        l.build.clear();
        assert_eq!(compare(SHA, &l, None), Status::Unknown);
    }

    /// A zip that is only a central directory, which is all `zip_entries` reads.
    fn zip_of(names: &[(&str, u32)]) -> Vec<u8> {
        let mut cd = Vec::new();
        for (name, mode) in names {
            let mut h = vec![0u8; 46];
            h[..4].copy_from_slice(&0x0201_4b50u32.to_le_bytes());
            h[5] = 3;
            h[28..30].copy_from_slice(&(name.len() as u16).to_le_bytes());
            h[38..42].copy_from_slice(&(mode << 16).to_le_bytes());
            cd.extend(h);
            cd.extend(name.as_bytes());
        }
        let mut out = cd.clone();
        out.extend(0x0605_4b50u32.to_le_bytes());
        out.extend([0u8; 4]);
        out.extend((names.len() as u16).to_le_bytes());
        out.extend((names.len() as u16).to_le_bytes());
        out.extend((cd.len() as u32).to_le_bytes());
        out.extend(0u32.to_le_bytes());
        out.extend(0u16.to_le_bytes());
        out
    }

    fn scratch(tag: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!("fl-update-test-{tag}-{}", std::process::id()));
        discard(&d);
        fs::create_dir_all(&d).unwrap();
        d
    }

    #[test]
    fn archive_contents() {
        let dir = scratch("zip");
        let listed = |names: &[(&str, u32)]| {
            let z = dir.join("t.zip");
            fs::write(&z, zip_of(names)).unwrap();
            zip_entries(&z).unwrap()
        };
        let app = "Faultline 2030.app";
        let good = listed(&[("Faultline 2030.app/", 0o040755), ("Faultline 2030.app/Contents/MacOS/faultline-desktop", 0o100755)]);
        assert_eq!(good.len(), 2);
        assert!(check_names(&good, app).is_ok());
        assert!(check_names(&listed(&[("Faultline2030.exe", 0)]), "Faultline2030.exe").is_ok());
        for bad in [
            &[("Faultline 2030.app/Contents/x", 0o100644), ("evil.sh", 0o100755)][..],
            &[("Faultline 2030.app/../../x", 0o100644)],
            &[("Faultline 2030.app.evil/x", 0o100644)],
            &[("/Faultline 2030.app/x", 0o100644)],
            &[("Faultline 2030.app/link", 0o120777)],
            &[],
        ] {
            assert!(check_names(&listed(bad), app).is_err(), "{bad:?}");
        }
        assert!(check_names(&listed(&[("Faultline2030.exe", 0), ("other.dll", 0)]), "Faultline2030.exe").is_err());
        fs::write(dir.join("t.zip"), b"not a zip").unwrap();
        assert!(zip_entries(&dir.join("t.zip")).is_err());
        discard(&dir);
    }

    #[test]
    fn swap_and_rollback() {
        let dir = scratch("swap");
        let (live, staged) = (dir.join("Game.app"), dir.join("stage/Game.app"));
        fs::create_dir_all(&live).unwrap();
        fs::write(live.join("v"), "old").unwrap();
        fs::create_dir_all(&staged).unwrap();
        fs::write(staged.join("v"), "new").unwrap();
        swap(&staged, &live).unwrap();
        assert_eq!(fs::read_to_string(live.join("v")).unwrap(), "new");
        assert_eq!(fs::read_to_string(aside(&live, "old").join("v")).unwrap(), "old");
        assert!(!staged.exists() && !aside(&live, "new").exists());

        // Nothing installed where the swap expects it: the new copy is discarded.
        fs::create_dir_all(&staged).unwrap();
        let missing = dir.join("Missing.app");
        assert!(swap(&staged, &missing).is_err());
        assert!(!missing.exists() && !aside(&missing, "new").exists() && !aside(&missing, "old").exists());
        assert_eq!(fs::read_to_string(live.join("v")).unwrap(), "new");
        discard(&dir);
    }

    #[test]
    fn stale_copy_matching() {
        let dir = scratch("stale");
        let mk = |rel: &str| {
            let p = dir.join(rel);
            fs::create_dir_all(p.parent().unwrap()).unwrap();
            if rel.ends_with(".app") { fs::create_dir_all(p.join("Contents")).unwrap() } else { fs::write(p, "x").unwrap() }
        };
        for f in ["a/Faultline2030-macos-arm64.zip", "a/app/Faultline 2030.app", "a/previous.app", "a/perf.log",
                  "b/Faultline 2030 (previous).app", "b/extracted/Faultline 2030.app",
                  "c/Faultline 2030.app", "c/notes.txt", "d/app/Other.app"] {
            mk(f);
        }
        assert!(only_game_files(&dir.join("a"), true));
        assert!(only_game_files(&dir.join("b"), true));
        assert!(!only_game_files(&dir.join("c"), true));
        assert!(!only_game_files(&dir.join("d"), true));
        discard(&dir);
    }

    /// The real thing against GitHub, minus the swap and restart:
    /// `cargo test -- --ignored live_download`.
    #[test]
    #[ignore]
    fn live_download() {
        let json = fetch_release().unwrap();
        for (asset, payload) in [("Faultline2030-macos-arm64.zip", "Faultline 2030.app"), ("Faultline2030-windows-x64.zip", "Faultline2030.exe")] {
            let l = parse_release(&json, asset).unwrap();
            println!("{asset}: build {:?}, {}, {}, digest {:?}", l.build, nice_date(&l.date), mb(l.size), l.digest);
            let dir = scratch(asset);
            let item = fetch(&l, asset, payload, &dir, &AtomicBool::new(false), &|_| {}).unwrap();
            println!("unpacked {}", item.display());
            discard(&dir);
        }
    }
}
