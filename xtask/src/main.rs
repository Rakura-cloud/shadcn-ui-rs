//! This repo's tooling, run as `cargo xtask <command>` (the alias is in `.cargo/config.toml`).

mod gen_docs;
mod gen_presets;
mod probes;
mod serve;

use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use regex::Regex;

type Result<T = ()> = std::result::Result<T, Box<dyn std::error::Error>>;

const USAGE: &str = "usage: cargo xtask <command>

  gen-docs                                    regenerate docs/, the site's pages.rs and the snippet test from docs/src and the components
  gen-presets                                 regenerate crates/shadcn-ui-rs/src/create/presets.rs from ref/ui's registry
  a11y-audit BINARY SCENE...                  unnamed controls and misplaced states in the accessibility tree of headless scenes
  motion-probe SCENE open=X,Y|label:L [...]   how long an open and close animation runs in the native site
  colour-probe SCENE ROLE LABEL ACTION [...]  one element's fill over time after an input
  serve DIR PORT                              serve DIR's files on 127.0.0.1:PORT (the comparison's preview server)
  slow-server                                 /slow.png after 1 s on 127.0.0.1:8002 (scripts/compare.sh)
  rune-dir                                    where Cargo fetched Rune (scripts/web-build.sh runs its build script)";

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let Some((command, rest)) = args.split_first() else {
        println!("{USAGE}");
        return ExitCode::SUCCESS;
    };
    let result = match command.as_str() {
        "gen-docs" => at_root().and_then(|()| gen_docs::run()),
        "gen-presets" => at_root().and_then(|()| gen_presets::run()),
        "a11y-audit" => probes::a11y_audit(rest),
        "motion-probe" => probes::motion_probe(rest),
        "colour-probe" => probes::colour_probe(rest),
        "serve" => serve::serve(rest),
        "slow-server" => serve::slow_server(),
        "rune-dir" => rune_dir(),
        _ => Err(format!("unknown command `{command}`\n\n{USAGE}").into()),
    };
    match result {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("xtask {command}: {e}");
            ExitCode::FAILURE
        }
    }
}

/// The repository's root folder.
fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().map_or_else(|| PathBuf::from("."), Path::to_path_buf)
}

/// The generators read and write paths relative to the root, wherever they are run from.
fn at_root() -> Result {
    Ok(std::env::set_current_dir(root())?)
}

/// A regex from a pattern written in this crate: a bad one is a bug, found the first time its command runs.
#[allow(clippy::expect_used)]
fn re(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a valid pattern")
}

/// Prints the folder of the Rune checkout Cargo fetched (the revision `Cargo.toml` pins).
fn rune_dir() -> Result {
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".into());
    let out = Command::new(cargo).args(["metadata", "--format-version", "1"]).current_dir(root()).output()?;
    if !out.status.success() {
        return Err(format!("cargo metadata failed: {}", String::from_utf8_lossy(&out.stderr)).into());
    }
    let meta: serde_json::Value = serde_json::from_slice(&out.stdout)?;
    let manifest = meta["packages"]
        .as_array()
        .and_then(|packages| packages.iter().find(|p| p["name"] == "rune"))
        .and_then(|p| p["manifest_path"].as_str())
        .ok_or("no `rune` package in cargo metadata")?;
    // <rune>/crates/rune/Cargo.toml
    let dir = Path::new(manifest).ancestors().nth(3).ok_or("an unexpected path for Rune's manifest")?;
    println!("{}", dir.display());
    Ok(())
}
