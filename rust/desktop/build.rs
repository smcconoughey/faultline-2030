//! Embeds the portrait photos from the repository's `art/` folder, so the
//! desktop binary shows the same unit, building and power pictures as the
//! browser game without shipping loose files.
use std::{env, fs, path::PathBuf, process::Command};

fn git(args: &[&str]) -> Option<String> {
    let out = Command::new("git").args(args).output().ok()?;
    let s = String::from_utf8(out.stdout).ok()?.trim().to_string();
    (out.status.success() && !s.is_empty()).then_some(s)
}

/// The commit this binary is built from, for the in-game updater.
fn build_id() {
    println!("cargo:rerun-if-env-changed=GITHUB_SHA");
    let ci = env::var("GITHUB_SHA").ok().filter(|s| !s.trim().is_empty());
    let sha = ci.clone().or_else(|| git(&["rev-parse", "HEAD"])).unwrap_or_default();
    let sha = sha.trim();
    let ok = sha.len() >= 7 && sha.bytes().all(|b| b.is_ascii_hexdigit());
    println!("cargo:rustc-env=FL_BUILD={}", if ok { sha } else { "" });
    println!("cargo:rustc-env=FL_BUILD_CI={}", if ci.is_some() && ok { "1" } else { "" });
    if ci.is_none() {
        let log = git(&["rev-parse", "--path-format=absolute", "--git-path", "logs/HEAD"]);
        if let Some(log) = log.filter(|l| PathBuf::from(l).is_file()) {
            println!("cargo:rerun-if-changed={log}");
        }
    }
}

/// A hash of everything that decides how a match plays out. Saved games
/// carry it, and only open in a build with the same one.
fn rules_id() {
    let core = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("..");
    let mut dirs = vec![core.join("src"), core.join("data")];
    let mut files = Vec::new();
    while let Some(d) = dirs.pop() {
        println!("cargo:rerun-if-changed={}", d.display());
        for e in fs::read_dir(&d).into_iter().flatten().flatten() {
            let p = e.path();
            if p.is_dir() { dirs.push(p) } else { files.push(p) }
        }
    }
    files.sort();
    let mut h = 0xcbf29ce484222325u64;
    for f in &files {
        // Line endings differ between checkouts.
        for b in fs::read(f).unwrap_or_default().into_iter().filter(|b| *b != b'\r') {
            h = (h ^ u64::from(b)).wrapping_mul(0x100000001b3);
        }
    }
    println!("cargo:rustc-env=FL_RULES={h:016x}");
}

fn main() {
    build_id();
    rules_id();
    // FL_STEAM=1 builds the Steam depot copy (no in-game updater).
    println!("cargo:rerun-if-env-changed=FL_STEAM");
    let root = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../art");
    println!("cargo:rerun-if-changed={}", root.display());
    let mut names: Vec<String> = fs::read_dir(&root)
        .map(|dir| {
            dir.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".jpg"))
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let mut out = String::from("pub static ART: &[(&str, &[u8])] = &[\n");
    for n in &names {
        let path = root.join(n).canonicalize().unwrap();
        out += &format!(
            "    ({:?}, include_bytes!({:?})),\n",
            n.trim_end_matches(".jpg"),
            path.display().to_string()
        );
    }
    // Model portraits rendered by tools/portraits.cjs for slots with no
    // photo (the browser draws the same R.cameo fallback at runtime).
    let gen = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/portraits");
    println!("cargo:rerun-if-changed={}", gen.display());
    let mut gn: Vec<String> = fs::read_dir(&gen)
        .map(|dir| {
            dir.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".jpg") && !names.contains(n))
                .collect()
        })
        .unwrap_or_default();
    gn.sort();
    for n in &gn {
        let path = gen.join(n).canonicalize().unwrap();
        out += &format!(
            "    ({:?}, include_bytes!({:?})),\n",
            n.trim_end_matches(".jpg"),
            path.display().to_string()
        );
    }
    out += "];\n";
    let credits = root.join("credits.json");
    out += &if credits.exists() {
        format!(
            "pub static CREDITS: &str = include_str!({:?});\n",
            credits.canonicalize().unwrap().display().to_string()
        )
    } else {
        "pub static CREDITS: &str = \"[]\";\n".into()
    };
    // Photo-scanned ground and surface textures (tex/<id>_a.jpg, tex/<id>_n.jpg).
    let tex = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../tex");
    println!("cargo:rerun-if-changed={}", tex.display());
    let mut tn: Vec<String> = fs::read_dir(&tex)
        .map(|dir| {
            dir.filter_map(|e| e.ok())
                .map(|e| e.file_name().to_string_lossy().into_owned())
                .filter(|n| n.ends_with(".jpg"))
                .collect()
        })
        .unwrap_or_default();
    tn.sort();
    out += "pub static TEX: &[(&str, &[u8])] = &[\n";
    for n in &tn {
        let path = tex.join(n).canonicalize().unwrap();
        out += &format!("    ({:?}, include_bytes!({:?})),\n", n.trim_end_matches(".jpg"), path.display().to_string());
    }
    out += "];\n";
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("art.rs"), out).unwrap();

    // The consoles of the nations (assets/skins/<name>.*, painted by tools/skins).
    let skins = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("assets/skins");
    println!("cargo:rerun-if-changed={}", skins.display());
    let mut kits: Vec<PathBuf> = fs::read_dir(&skins).into_iter().flatten().filter_map(|e| Some(e.ok()?.path())).filter(|p| p.extension().is_some_and(|e| e == "jpg")).collect();
    kits.sort();
    let mut out = String::from("pub static KITS: &[Kit] = &[\n");
    for p in kits {
        let p = p.canonicalize().unwrap();
        let file = |ext: &str| p.with_extension(ext).display().to_string();
        out += &format!(
            "    Kit {{ name: {:?}, rgb: Cow::Borrowed(include_bytes!({:?})), cover: Cow::Borrowed(include_bytes!({:?})), parts: Cow::Borrowed(include_str!({:?})), style: Cow::Borrowed(include_str!({:?})) }},\n",
            p.file_stem().unwrap().to_string_lossy(),
            file("jpg"),
            file("a.gz"),
            file("txt"),
            file("style")
        );
    }
    out += "];\n";
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("kits.rs"), out).unwrap();

    // The music (audio/<name>.ogg and audio/music) and the sound effects
    // (audio/fx/<name>_<n>.ogg, built by tools/sfxbuild.py). The .wav files are the old effects, kept for the browser.
    let snd = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap()).join("../../audio");
    println!("cargo:rerun-if-changed={}", snd.display());
    let list = |dirs: &[PathBuf], name: &str| {
        let mut v: Vec<PathBuf> = dirs.iter().filter_map(|d| fs::read_dir(d).ok()).flat_map(|d| d.filter_map(|e| Some(e.ok()?.path()))).collect();
        v.retain(|p| p.extension().is_some_and(|e| e == "ogg"));
        v.sort();
        let mut out = format!("pub static {name}: &[(&str, &[u8])] = &[\n");
        for p in v {
            let stem = p.file_stem().unwrap().to_string_lossy().into_owned();
            out += &format!("    ({stem:?}, include_bytes!({:?})),\n", p.canonicalize().unwrap().display().to_string());
        }
        out + "];\n"
    };
    let out = list(&[snd.clone(), snd.join("music")], "MUSIC") + &list(&[snd.join("fx")], "EFFECTS");
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("sounds.rs"), out).unwrap();
    voices(&snd.join("voice"));
}

/// Length of an Ogg Vorbis file's headers: the pages before any sound.
fn ogg_head(b: &[u8]) -> usize {
    let mut at = 0;
    while b.len() >= at + 27 && &b[at..at + 4] == b"OggS" && b[at + 6..at + 14] == [0; 8] {
        let n = usize::from(b[at + 26]);
        let Some(lace) = b.get(at + 27..at + 27 + n) else { break };
        at += 27 + n + lace.iter().map(|v| usize::from(*v)).sum::<usize>();
    }
    at.min(b.len())
}

/// The spoken lines (audio/voice/<who>-<when>-<n>.ogg) in one blob. Half of
/// such a short file is the codec's headers, the same in every one of them,
/// so each distinct set is kept once.
fn voices(dir: &std::path::Path) {
    let mut names: Vec<(String, u32)> = fs::read_dir(dir)
        .map(|d| {
            d.filter_map(|e| e.ok())
                .filter_map(|e| {
                    let n = e.file_name().to_string_lossy().strip_suffix(".ogg")?.to_owned();
                    let take = n.rsplit_once('-')?.1.parse().ok()?;
                    Some((n, take))
                })
                .collect()
        })
        .unwrap_or_default();
    names.sort();
    let mut blob: Vec<u8> = Vec::new();
    let mut heads: Vec<Vec<u8>> = Vec::new();
    let mut out = String::from("/// Name, headers (in HEADS), where the rest starts, and its length.\npub static VOICES: &[(&str, usize, usize, usize)] = &[\n");
    for (n, _) in &names {
        let b = fs::read(dir.join(format!("{n}.ogg"))).unwrap();
        let (head, body) = b.split_at(ogg_head(&b));
        let h = heads.iter().position(|x| x == head).unwrap_or_else(|| {
            heads.push(head.to_vec());
            heads.len() - 1
        });
        out += &format!("    ({n:?}, {h}, {}, {}),\n", blob.len(), body.len());
        blob.extend_from_slice(body);
    }
    // The number of the first clip that says the same words, for each.
    let notes = dir.join("../../tools/voices/clips.json");
    println!("cargo:rerun-if-changed={}", notes.display());
    let notes = fs::read_to_string(notes).unwrap_or_default();
    let words: std::collections::HashMap<&str, String> = notes
        .lines()
        .filter_map(|l| {
            let (name, note) = l.strip_prefix('"')?.split_once("\": {\"text\": \"")?;
            Some((name, note.split('"').next()?.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase()))
        })
        .collect();
    let mut first = std::collections::HashMap::new();
    out += "];\npub static WORDS: &[u32] = &[";
    for (i, (n, _)) in names.iter().enumerate() {
        let same = words.get(n.as_str()).map_or(i, |w| *first.entry(w).or_insert(i));
        out += &format!("{same},");
    }
    out += "];\npub static HEADS: &[(usize, usize)] = &[\n";
    for h in &heads {
        out += &format!("    ({}, {}),\n", blob.len(), h.len());
        blob.extend_from_slice(h);
    }
    out += "];\npub static BLOB: &[u8] = include_bytes!(concat!(env!(\"OUT_DIR\"), \"/voices.bin\"));\n";
    let to = PathBuf::from(env::var("OUT_DIR").unwrap());
    fs::write(to.join("voices.bin"), blob).unwrap();
    fs::write(to.join("voices.rs"), out).unwrap();
}
