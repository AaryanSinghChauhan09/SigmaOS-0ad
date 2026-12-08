#![forbid(unsafe_code)]
//! SigmaOS-0ad — RTS game-state CLI.
//!
//! Commands:
//!   unit add <id> <name> <type> <hp> <atk>
//!   unit list | info <id> | remove <id>
//!   res add <name> <amount> | res get <name> | res list
//!   attack <attacker> <defender>
//!   dead | stats
//!
//! State persists to --store <path>, $SIGMAOS_0AD_STORE, or
//! $XDG_STATE_HOME/sigmaos/0ad/game.json (fallback ~/.local/state/...).

use std::path::PathBuf;
use std::process::ExitCode;

use sigmaos_0ad::{GameEngine, Unit};

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("0ad: {msg}");
    ExitCode::FAILURE
}

fn usage() -> ! {
    eprintln!(
        "usage: sigmaos-0ad [--store <path>] <command> [args]\n\
         commands:\n\
         \x20 unit add <id> <name> <type> <hp> <atk>\n\
         \x20 unit list | unit info <id> | unit remove <id>\n\
         \x20 res add <name> <amount> | res get <name> | res list\n\
         \x20 attack <attacker> <defender>\n\
         \x20 dead | stats"
    );
    std::process::exit(2);
}

fn store_path(args: &[String]) -> Result<(PathBuf, usize), ExitCode> {
    if args.first().map(String::as_str) == Some("--store") {
        if let Some(p) = args.get(1) {
            return Ok((PathBuf::from(p), 2));
        }
        return Err(fail("--store requires a path"));
    }
    if let Ok(p) = std::env::var("SIGMAOS_0AD_STORE") {
        return Ok((PathBuf::from(p), 0));
    }
    let base = std::env::var("XDG_STATE_HOME")
        .map(PathBuf::from)
        .or_else(|_| std::env::var("HOME").map(|h| PathBuf::from(h).join(".local/state")))
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    Ok((base.join("sigmaos/0ad/game.json"), 0))
}

fn load(path: &std::path::Path) -> Result<GameEngine, ExitCode> {
    if path.exists() {
        GameEngine::load_from(path).map_err(|e| fail(format!("load: {e}")))
    } else {
        Ok(GameEngine::new("game"))
    }
}

fn save(g: &GameEngine, path: &std::path::Path) -> Result<(), ExitCode> {
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    g.save_to(path).map_err(|e| fail(format!("save: {e}")))
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }
    let (store, off) = match store_path(&args) {
        Ok(v) => v,
        Err(c) => return c,
    };
    let rest = &args[off..];
    if rest.is_empty() {
        usage();
    }
    let mut g = match load(&store) {
        Ok(g) => g,
        Err(c) => return c,
    };

    let mut dirty = false;
    let code = match rest[0].as_str() {
        "unit" => {
            let sub = rest.get(1).map(String::as_str).unwrap_or("");
            let a = &rest[2..];
            match sub {
                "add" => {
                    let (Some(id), Some(name), Some(ty), Some(hp), Some(atk)) =
                        (a.first(), a.get(1), a.get(2), a.get(3), a.get(4))
                    else {
                        usage()
                    };
                    let (Ok(hp), Ok(atk)) = (hp.parse::<u32>(), atk.parse::<u32>()) else {
                        return fail("hp/atk must be integers");
                    };
                    match g.add_unit(Unit {
                        id: id.clone(),
                        name: name.clone(),
                        unit_type: ty.clone(),
                        health: hp,
                        attack: atk,
                    }) {
                        Ok(()) => {
                            dirty = true;
                            println!("added unit {id}");
                            ExitCode::SUCCESS
                        }
                        Err(e) => fail(e),
                    }
                }
                "list" => {
                    for u in g.units() {
                        println!(
                            "{:<12} {:<16} {:<12} hp={:<4} atk={}",
                            u.id, u.name, u.unit_type, u.health, u.attack
                        );
                    }
                    ExitCode::SUCCESS
                }
                "info" => {
                    let Some(id) = a.first() else { usage() };
                    match g.get_unit(id) {
                        Some(u) => {
                            println!("id:    {}", u.id);
                            println!("name:  {}", u.name);
                            println!("type:  {}", u.unit_type);
                            println!("hp:    {}", u.health);
                            println!("atk:   {}", u.attack);
                            ExitCode::SUCCESS
                        }
                        None => fail(format!("unknown unit {id}")),
                    }
                }
                "remove" => {
                    let Some(id) = a.first() else { usage() };
                    if g.remove_unit(id).is_some() {
                        dirty = true;
                        println!("removed {id}");
                        ExitCode::SUCCESS
                    } else {
                        fail(format!("unknown unit {id}"))
                    }
                }
                _ => usage(),
            }
        }
        "res" => {
            let sub = rest.get(1).map(String::as_str).unwrap_or("");
            let a = &rest[2..];
            match sub {
                "add" => {
                    let (Some(name), Some(amt)) = (a.first(), a.get(1)) else {
                        usage()
                    };
                    let Ok(amt) = amt.parse::<u32>() else {
                        return fail("amount must be an integer");
                    };
                    g.add_resource(name.clone(), amt);
                    dirty = true;
                    println!("{name}: {}", g.get_resource(name).unwrap());
                    ExitCode::SUCCESS
                }
                "get" => {
                    let Some(name) = a.first() else { usage() };
                    match g.get_resource(name) {
                        Some(v) => {
                            println!("{name}: {v}");
                            ExitCode::SUCCESS
                        }
                        None => fail(format!("unknown resource {name}")),
                    }
                }
                "list" => {
                    for (name, amt) in g.resources() {
                        println!("{name}: {amt}");
                    }
                    ExitCode::SUCCESS
                }
                _ => usage(),
            }
        }
        "attack" => {
            let (Some(att), Some(def)) = (rest.get(1), rest.get(2)) else {
                usage()
            };
            match g.attack(att, def) {
                Ok(hp) => {
                    dirty = true;
                    println!("{def} health: {hp}");
                    ExitCode::SUCCESS
                }
                Err(e) => fail(e),
            }
        }
        "dead" => {
            for u in g.dead_units() {
                println!("{} ({})", u.id, u.name);
            }
            ExitCode::SUCCESS
        }
        "stats" => {
            println!("game:    {}", g.name);
            println!("units:   {}", g.unit_count());
            println!("dead:    {}", g.dead_units().len());
            println!("res:     {}", g.resources().count());
            ExitCode::SUCCESS
        }
        _ => usage(),
    };

    if dirty {
        if let Err(c) = save(&g, &store) {
            return c;
        }
    }
    code
}
