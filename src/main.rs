#![forbid(unsafe_code)]
// SPDX-License-Identifier: GPL-3.0-or-later
//! sigmaos-mimeapps — default application manager CLI.
//!
//! Usage:
//!   sigmaos-mimeapps resolve <mimetype>
//!   sigmaos-mimeapps list             # all defaults
//!   sigmaos-mimeapps apps-for <desktop-file>
//!
//! Env XDG_CONFIG_HOME/XDG_DATA_HOME/XDG_CONFIG_DIRS/XDG_DATA_DIRS honored.

use default_application_manager as lib;
use std::path::PathBuf;
use std::process::ExitCode;

fn env_paths() -> Vec<PathBuf> {
    let home = std::env::var("HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/"));
    let ch = std::env::var("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(".config"));
    let dh = std::env::var("XDG_DATA_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home.join(".local/share"));
    let cd: Vec<PathBuf> = std::env::var("XDG_CONFIG_DIRS")
        .unwrap_or_else(|_| "/etc/xdg".into())
        .split(':')
        .map(PathBuf::from)
        .collect();
    let dd: Vec<PathBuf> = std::env::var("XDG_DATA_DIRS")
        .unwrap_or_else(|_| "/usr/local/share:/usr/share".into())
        .split(':')
        .map(PathBuf::from)
        .collect();
    lib::mimeapps_paths(&ch, &dh, &cd, &dd)
}

fn load() -> lib::MimeApps {
    lib::load_all(&env_paths()).0
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().collect();
    if args.len() < 2 {
        eprintln!("usage: sigmaos-mimeapps <resolve|list|apps-for> ...");
        return ExitCode::from(2);
    }
    match args[1].as_str() {
        "resolve" => {
            let Some(mt) = args.get(2) else {
                eprintln!("usage: sigmaos-mimeapps resolve <mimetype>");
                return ExitCode::from(2);
            };
            let m = load();
            match lib::resolve(&m, mt) {
                Some(app) => {
                    println!("{app}");
                    ExitCode::SUCCESS
                }
                None => {
                    println!("no default for {mt}");
                    ExitCode::FAILURE
                }
            }
        }
        "list" => {
            let m = load();
            for (mt, app) in &m.defaults {
                println!("{mt} → {app}");
            }
            println!("{} default(s)", m.defaults.len());
            ExitCode::SUCCESS
        }
        "apps-for" => {
            let Some(f) = args.get(2) else {
                eprintln!("usage: sigmaos-mimeapps apps-for <file.desktop>");
                return ExitCode::from(2);
            };
            match std::fs::read_to_string(f) {
                Ok(t) => {
                    for mt in lib::desktop_mimetypes(&t) {
                        println!("{mt}");
                    }
                    ExitCode::SUCCESS
                }
                Err(e) => {
                    eprintln!("{f}: {e}");
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: sigmaos-mimeapps <resolve|list|apps-for> ...");
            ExitCode::from(2)
        }
    }
}
