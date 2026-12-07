//! sigmaos-notify — SigmaOS notification daemon CLI
#![forbid(unsafe_code)]
//! Backed by `sigmaos_notifications::NotificationDaemon`.
//! State persists as JSON under `$XDG_STATE_HOME/sigmaos/notifications.json`.

use serde::{Deserialize, Serialize};
use sigmaos_notifications::{NotificationDaemon, Priority};
use std::env;
use std::fs;
use std::path::PathBuf;
use std::process::exit;

#[derive(Serialize, Deserialize, Default)]
struct State {
    active: Vec<sigmaos_notifications::Notification>,
    history: Vec<sigmaos_notifications::Notification>,
    next_id: u64,
    seq: u64,
}

fn state_path() -> PathBuf {
    let base = env::var_os("XDG_STATE_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| {
            let mut p = env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/tmp"));
            p.push(".local/state");
            p
        });
    base.join("sigmaos/notifications.json")
}

fn load() -> NotificationDaemon {
    if let Ok(text) = fs::read_to_string(state_path()) {
        if let Ok(s) = serde_json::from_str::<State>(&text) {
            return NotificationDaemon::restore(s.active, s.history, s.next_id, s.seq);
        }
    }
    NotificationDaemon::new()
}

fn save(d: &NotificationDaemon) -> Result<(), String> {
    let path = state_path();
    if let Some(dir) = path.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let (active, history, next_id, seq) = d.snapshot();
    let s = State {
        active,
        history,
        next_id,
        seq,
    };
    let text = serde_json::to_string_pretty(&s).map_err(|e| e.to_string())?;
    fs::write(&path, text).map_err(|e| format!("cannot write {}: {e}", path.display()))
}

fn parse_priority(s: &str) -> Result<Priority, String> {
    match s.to_lowercase().as_str() {
        "low" => Ok(Priority::Low),
        "normal" => Ok(Priority::Normal),
        "high" => Ok(Priority::High),
        "critical" => Ok(Priority::Critical),
        other => Err(format!("invalid priority '{other}'")),
    }
}

fn usage() -> ! {
    eprintln!("usage: sigmaos-notify <command> [args]");
    eprintln!("commands:");
    eprintln!("  notify <app> <summary> [body] [priority]   post a notification");
    eprintln!("  dismiss <id>                              dismiss by id");
    eprintln!("  dismiss-app <app>                         dismiss all from an app");
    eprintln!("  list                                      list active notifications");
    eprintln!("  history                                   show dismissed history");
    eprintln!("  expire <min-seq>                          expire notifications below seq");
    eprintln!("  status                                    counts + state path");
    eprintln!("priorities: low, normal, high, critical");
    exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let mut daemon = load();
    let result: Result<(), String> = (|| {
        match args[0].as_str() {
            "notify" => {
                if args.len() < 3 {
                    return Err(
                        "usage: sigmaos-notify notify <app> <summary> [body] [priority]".into(),
                    );
                }
                let body = if args.len() >= 4 {
                    args[3].clone()
                } else {
                    String::new()
                };
                let priority = if args.len() >= 5 {
                    parse_priority(&args[4])?
                } else {
                    Priority::Normal
                };
                let id = daemon.notify(&args[1], &args[2], body, priority);
                save(&daemon)?;
                println!("posted notification id={id}");
            }
            "dismiss" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-notify dismiss <id>".into());
                }
                let id: u64 = args[1].parse().map_err(|_| "invalid id".to_string())?;
                match daemon.dismiss(id) {
                    Some(_) => {
                        save(&daemon)?;
                        println!("dismissed id={id}");
                    }
                    None => return Err(format!("no active notification id={id}")),
                }
            }
            "dismiss-app" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-notify dismiss-app <app>".into());
                }
                let n = daemon.dismiss_app(&args[1]);
                save(&daemon)?;
                println!("dismissed {n} notification(s) from '{}'", args[1]);
            }
            "list" => {
                for n in daemon.active() {
                    println!(
                        "id={} [{:?}] {}: {} {}",
                        n.id, n.priority, n.app, n.summary, n.body
                    );
                }
                if daemon.active().is_empty() {
                    println!("(no active notifications)");
                }
            }
            "history" => {
                for n in daemon.history() {
                    println!("id={} [{:?}] {}: {}", n.id, n.priority, n.app, n.summary);
                }
            }
            "expire" => {
                if args.len() != 2 {
                    return Err("usage: sigmaos-notify expire <min-seq>".into());
                }
                let min_seq: u64 = args[1].parse().map_err(|_| "invalid seq".to_string())?;
                daemon.expire_older_than(min_seq);
                save(&daemon)?;
                println!("expired notifications below seq={min_seq}");
            }
            "status" => {
                println!("active: {}", daemon.active().len());
                println!("state: {}", state_path().display());
            }
            other => return Err(format!("unknown command: {other}")),
        }
        Ok(())
    })();
    match result {
        Ok(()) => {}
        Err(e) => {
            eprintln!("sigmaos-notify: {e}");
            if e.starts_with("unknown command") {
                usage();
            }
            exit(1);
        }
    }
}
