//! Embeds the portrait photos from the repository's `art/` folder, so the
//! desktop binary shows the same unit, building and power pictures as the
//! browser game without shipping loose files.
use std::{env, fs, path::PathBuf};

fn main() {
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
    fs::write(PathBuf::from(env::var("OUT_DIR").unwrap()).join("art.rs"), out).unwrap();
}
