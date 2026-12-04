use std::error::Error;
use std::path::Path;
use vergen_gitcl::{Emitter, Gitcl};

fn main() -> Result<(), Box<dyn Error>> {
    println!("cargo:rerun-if-changed=src");

    // A packaged crate (from crates.io, or vendored) builds outside the repository
    // it was published from, where git finds no repository or the consumer's.
    if let Some(sha) = packaged_sha() {
        println!("cargo:rustc-env=VERGEN_GIT_SHA={sha}");
        return Ok(());
    }

    println!("cargo:rustc-env=VERGEN_GIT_SHA=unknown");

    let git = Gitcl::builder().sha(true).build();

    Emitter::default().add_instructions(&git)?.emit()?;

    Ok(())
}

/// The commit `cargo package` recorded in `.cargo_vcs_info.json`.
fn packaged_sha() -> Option<String> {
    let dir = std::env::var_os("CARGO_MANIFEST_DIR")?;
    let info = std::fs::read_to_string(Path::new(&dir).join(".cargo_vcs_info.json")).ok()?;
    let rest = &info[info.find("\"sha1\"")? + "\"sha1\"".len()..];
    let rest = &rest[rest.find('"')? + 1..];
    let sha = &rest[..rest.find('"')?];
    (sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit())).then(|| sha.to_owned())
}
