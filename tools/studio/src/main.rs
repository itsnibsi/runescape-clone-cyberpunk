#![forbid(unsafe_code)]
use std::process::ExitCode;
use studio::{bot, check, doctor, find_root, godot, play, route_client};

const USAGE: &str = "usage: studio [--root <project dir>] <command>
  studio check [--ci] [--json]               fmt, clippy, tests, content-check, and the optional tool checks
  studio check --godot [--json]               build, then every headless client check CI runs (needs Godot: GODOT=<exe>)
  studio check --changed [--json]             only the checks the working tree's changes can affect
  studio test                                 cargo test --workspace
  studio test --scenarios [--json] [--verbose] [name...]
                                              run the scenario library (each twice; timelines on failure)
  studio build                                build the server and the client extension
  studio content-index [--json]               every definition, its file and what refers to it, as JSON (for Jig)
  studio quest-graph                          one graph per quest (stages, script sites, edges), as JSON (for Jig)
  studio sim <combat|loot> <npc.key> | progression <skill> [--from N --to N] | verify [--seed N --count N] [--json]
                                              what a fight or a kill comes to on average (docs/tech/commands.md)
  studio bench-route [--json] [--both]       time the server tick along Junction to Acres (release build) against the 50 ms budget
  studio world-doctor [--json]                reachability across levels, broken ladders and stairs, anchors (also part of `studio check`)
  studio replay <bundle.json>                 run a `::trace capture` bundle again and check the world ends the same
  studio new <item|npc|object|resource|recipe|shop|ability|skill|quest> <name> [--at x y]
                                              starter content that passes content-check; --at also stands it on the map
                                              (npc, object, resource, shop). A quest is data + script + scenario
  studio plans [--open]                       every plan in docs/plans with its frontmatter status
  studio doctor [--strict] [--json]           installed tool versions against the pins in .github/workflows/ci.yml
  studio play [--fast] [--godot <exe>] [game args]  build, then start the game as F5 does (--fast: release server, starts in 0.16 s)
  studio edit [--godot <exe>]                 open the Godot editor on the client project
  studio look [name...] [--tour=<file>]       photograph the places of client/tours/world.txt (or those whose names begin so) into
                                              target/look/, with one sheet of them all and what each costs to draw
  studio art neon [kit...]                    build the neon kits from tools/blender/neon and import them (needs Blender: BLENDER=<exe>)
  studio godot <mode> [args] [--timeout=N]    mode: scripts|jig|plugin|ui-live|smoke|ui|login|gallery|workbench|world|editor|drive|play-bot|shot|arena|route (play-bot <name> plays client/plays/<name>.txt with real clicks and leaves a video and a report in target/bot/<name>; drive <steps file> [--keep] does a job in the editor on a copy, pictures in target/drive/shots; shot <abs .png> [game args]; arena is a shot of yourself in the empty arena; gallery --sheet <abs .png> [--only=shop] draws the contact sheet, or one window of it)";

fn main() -> ExitCode {
    let all: Vec<String> = std::env::args().skip(1).collect();
    let (given, args) = match studio::split_root(&all) {
        Ok(parts) => parts,
        Err(why) => {
            eprintln!("studio: {why}");
            return ExitCode::from(2);
        }
    };
    let args = args.to_vec();
    let found = match given {
        // Only that folder: climbing from it to another project would write in the wrong one.
        Some(dir) if studio::is_root(&dir) => Some(dir),
        Some(dir) => {
            eprintln!(
                "studio: {} is not a project folder (it needs Cargo.toml and tools/studio)",
                dir.display()
            );
            return ExitCode::from(2);
        }
        None => find_root(),
    };
    let Some(root) = found else {
        eprintln!("studio: run it from inside the project folder");
        return ExitCode::from(2);
    };
    let flag = |name: &str| args[1..].iter().any(|a| a == name);
    let failed = match args.first().map(String::as_str) {
        Some("check") if flag("--changed") => match studio::changed::changed_paths(&root) {
            Err(why) => {
                eprintln!("studio: {why}");
                true
            }
            Ok(paths) => {
                let scope = studio::changed::scope(&paths);
                if scope.is_empty() && !flag("--json") {
                    println!(
                        "ok    nothing to check ({} changed files, none checkable)",
                        paths.len()
                    );
                }
                let steps = studio::changed::steps(&root, &scope);
                if flag("--json") {
                    check::run_all_json(&root, &steps, flag("--ci"))
                } else {
                    check::run_all(&root, &steps, flag("--ci"))
                }
            }
        },
        Some("plans") => match studio::plans::list(&root) {
            Err(why) => {
                eprintln!("studio: {why}");
                true
            }
            Ok(plans) => {
                for line in studio::plans::render(&plans, flag("--open")) {
                    println!("{line}");
                }
                false
            }
        },
        Some("check") if flag("--godot") => {
            if flag("--json") {
                check::run_all_json(&root, &check::godot_steps(), flag("--ci"))
            } else {
                check::run_all(&root, &check::godot_steps(), flag("--ci"))
            }
        }
        Some("check") if flag("--json") => {
            check::run_all_json(&root, &check::check_steps(&root), flag("--ci"))
        }
        Some("check") => check::run_all(&root, &check::check_steps(&root), flag("--ci")),
        Some("test") if flag("--scenarios") => {
            let mut cmd = std::process::Command::new("cargo");
            cmd.args(["run", "-q", "-p", "server", "--bin", "scenarios", "--"])
                .arg("--content")
                .arg(root.join("content"))
                .arg("--dir")
                .arg(root.join("server/tests/scenarios"))
                .args(args[1..].iter().filter(|a| *a != "--scenarios"))
                .current_dir(&root);
            !cmd.status().is_ok_and(|s| s.success())
        }
        Some("test") => {
            let status = std::process::Command::new("cargo")
                .args(["test", "--workspace"])
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("build") => check::run_all(&root, &check::build_steps(), false),
        Some("content-index") => {
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "content-check", "--", "--index"])
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("sim") => {
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "sim", "--"])
                .args(&args[1..])
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("bench-route") => {
            // `--both` also judges the last `studio godot route` run, after the server's numbers.
            let both = flag("--both");
            let status = std::process::Command::new("cargo")
                .args([
                    "run",
                    "-q",
                    "--release",
                    "-p",
                    "server",
                    "--bin",
                    "bench_route",
                    "--",
                ])
                .args(args[1..].iter().filter(|a| *a != "--both"))
                .current_dir(&root)
                .status();
            let server_over = !status.is_ok_and(|s| s.success());
            let client_over = both && client_report(&root.join("target").join("route_client.json"));
            server_over || client_over
        }
        Some("world-doctor") => {
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "content-check", "--", "--world"])
                .args(&args[1..])
                .arg("--content")
                .arg(root.join("content"))
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("replay") => {
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "server", "--bin", "replay", "--"])
                .args(&args[1..])
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("quest-graph") => {
            let status = std::process::Command::new("cargo")
                .args(["run", "-q", "-p", "content-check", "--", "--quests"])
                .current_dir(&root)
                .status();
            !status.is_ok_and(|s| s.success())
        }
        Some("new") => {
            let (Some(kind), Some(name)) = (args.get(1), args.get(2)) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let at = match &args[3..] {
                [] => None,
                [flag, x, y] if flag == "--at" => match (x.parse(), y.parse()) {
                    (Ok(x), Ok(y)) => Some((x, y)),
                    _ => {
                        eprintln!("studio: --at takes two whole numbers");
                        return ExitCode::from(2);
                    }
                },
                _ => {
                    eprintln!("{USAGE}");
                    return ExitCode::from(2);
                }
            };
            match studio::new::create(&root, kind, name, at) {
                Err(why) => {
                    eprintln!("studio: {why}");
                    true
                }
                Ok(files) => {
                    for file in &files {
                        println!("created {file}");
                    }
                    // Ids and the script typings follow the new keys.
                    let status = std::process::Command::new("cargo")
                        .args(["run", "-q", "-p", "content-check", "--", "--write"])
                        .current_dir(&root)
                        .status();
                    let written = status.is_ok_and(|s| s.success());
                    if written {
                        for line in studio::new::next_steps(kind, name, at.is_some()) {
                            println!("{line}");
                        }
                    }
                    !written
                }
            }
        }
        Some("look") => !studio::art::look(&root, &args[1..]),
        Some("art") if args.get(1).map(String::as_str) == Some("neon") => {
            !studio::art::neon(&root, &args[2..])
        }
        Some("doctor") => doctor::run(&root, flag("--strict"), flag("--json")),
        Some("edit") => play::edit(&root, &args[1..]),
        Some("play") => play::run(&root, &args[1..]),
        Some("godot") => {
            let Some(mode) = args.get(1).and_then(|m| godot::Mode::parse(m)) else {
                eprintln!("{USAGE}");
                return ExitCode::from(2);
            };
            let mut timeout = None;
            let mut rest = Vec::new();
            for arg in &args[2..] {
                match arg.strip_prefix("--timeout=").map(str::parse::<u64>) {
                    Some(Ok(secs)) => timeout = Some(secs),
                    _ => rest.push(arg.clone()),
                }
            }
            let trace = root.join("target").join("route_client.json");
            if mode == godot::Mode::Route && rest.is_empty() {
                rest.push(trace.to_string_lossy().into_owned());
            }
            if mode == godot::Mode::Editor {
                match godot::editor_folder(&root) {
                    Ok(folder) => rest.insert(0, folder),
                    Err(error) => {
                        eprintln!("cannot copy the content for the editor smoke: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            if mode == godot::Mode::Drive {
                let keep = rest.iter().any(|a| a == "--keep");
                rest.retain(|a| a != "--keep");
                if let Some(steps) = rest.first_mut()
                    && let Ok(whole) = std::path::absolute(&*steps)
                {
                    *steps = whole.to_string_lossy().replace('\\', "/");
                }
                match godot::drive_folder(&root, keep) {
                    Ok(folder) => rest.insert(0, folder),
                    Err(error) => {
                        eprintln!("cannot copy the content to work on: {error}");
                        return ExitCode::from(1);
                    }
                }
            }
            let mut played = None;
            if mode == godot::Mode::PlayBot {
                let run = match bot::Run::prepare(&root, rest.first().map_or("", String::as_str)) {
                    Ok(run) => run,
                    Err(why) => {
                        eprintln!("studio: {why}");
                        return ExitCode::from(2);
                    }
                };
                rest = run.args();
                played = Some(run);
            }
            let outcome = if mode == godot::Mode::World && rest.is_empty() {
                godot::run_world(&godot::godot_binary(), &root, timeout)
            } else {
                godot::run(&godot::godot_binary(), &root, mode, &rest, timeout)
            };
            for line in &outcome.output {
                println!("{line}");
            }
            for line in played.iter().flat_map(bot::Run::finish) {
                println!("{line}");
            }
            let over = mode == godot::Mode::Route && outcome.ok && client_report(&trace);
            !outcome.ok || over
        }
        _ => {
            eprintln!("{USAGE}");
            return ExitCode::from(2);
        }
    };
    ExitCode::from(u8::from(failed))
}

/// Prints the client frame report of a route trace; true if it is over budget or cannot be read.
fn client_report(path: &std::path::Path) -> bool {
    let read = std::fs::read_to_string(path)
        .map_err(|e| {
            format!(
                "cannot read {}: {e} (run `studio godot route` first)",
                path.display()
            )
        })
        .and_then(|text| serde_json::from_str(&text).map_err(|e| e.to_string()))
        .and_then(|trace| route_client::judge(&trace));
    match read {
        Ok(stops) => {
            for line in route_client::lines(&stops) {
                println!("{line}");
            }
            stops.iter().any(|s| !s.within_budget())
        }
        Err(why) => {
            eprintln!("studio: {why}");
            true
        }
    }
}
