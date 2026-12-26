#![forbid(unsafe_code)]
use server::access::{Access, Limits};
use server::cli::{USAGE, parse_args};
use server::net::{NetConfig, ServerConfig, start_server};
use server::numbers::NUMBERS;
use server::persist::actor::unix_now;
use server::persist::backup::{Backups, DbLock, Every};
use server::script::{Reloader, ScriptHost, read_sources};
use server::world::scene::Scene;
use shared::content::{Content, ContentError, Kind};
use shared::map::load_maps;
use shared::{branding::DISPLAY_NAME, constants::TICK_MS};
use std::path::Path;
use tracing_subscriber::EnvFilter;

/// Log every problem with the content folder and give up.
fn unusable(content: &Path, problems: &[ContentError]) -> ! {
    for problem in problems {
        tracing::error!("{problem}");
    }
    tracing::error!(content = %content.display(), "content is not usable; run content-check");
    std::process::exit(1);
}

/// The server will not start on scripts that do not load, as with broken content.
fn load_scripts(dir: &Path, content: &Content) -> ScriptHost {
    let loaded = read_sources(dir)
        .map_err(|e| vec![format!("cannot read scripts: {e}")])
        .and_then(|sources| ScriptHost::load(&sources, content));
    loaded.unwrap_or_else(|errors| {
        for error in &errors {
            tracing::error!("{error}");
        }
        tracing::error!("scripts are not usable");
        std::process::exit(1);
    })
}

#[tokio::main]
async fn main() {
    let cli = match parse_args(std::env::args().skip(1)) {
        Ok(cli) => cli,
        Err(e) => {
            eprintln!("{e}\n{USAGE}");
            std::process::exit(2);
        }
    };
    // Logs go to stderr: stdout carries only the `LISTENING` line the parent process reads.
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();
    if let Some((name, rank)) = &cli.grant {
        let code = match server::ranks::grant(&cli.db, name, *rank).await {
            Ok(said) => {
                tracing::info!("{said}");
                0
            }
            Err(why) => {
                tracing::error!("{why}");
                1
            }
        };
        std::process::exit(code);
    }
    if let Some(backup) = &cli.restore {
        let code = match server::persist::backup::restore(&cli.db, backup, unix_now()).await {
            Ok(said) => {
                tracing::info!("{said}");
                0
            }
            Err(why) => {
                tracing::error!("{why}");
                1
            }
        };
        std::process::exit(code);
    }
    tracing::info!("{DISPLAY_NAME} server starting (tick = {TICK_MS} ms)");

    let tls = cli.tls.as_ref().map(|(cert, key)| {
        server::tls::load(cert, key).unwrap_or_else(|e| {
            tracing::error!("{e}");
            std::process::exit(1);
        })
    });
    let access = if cli.online {
        let mut limits = Limits::default();
        if let Some(most) = cli.max_players {
            limits.players = most;
            limits.connections = most.saturating_add(most / 2).saturating_add(10);
        }
        Access::accounts(limits)
    } else {
        Access::Local
    };

    // Checked before anything listens.
    let content = Content::load(&cli.content).unwrap_or_else(|e| unusable(&cli.content, &e));
    let map = load_maps(&cli.content, &content.defs).unwrap_or_else(|e| unusable(&cli.content, &e));
    let count = |kind| content.defs.keys(kind).count();
    tracing::info!(
        items = count(Kind::Item),
        npcs = count(Kind::Npc),
        objects = count(Kind::Object),
        vars = count(Kind::Var),
        "content loaded"
    );

    tracing::info!(squares = map.squares, spawn = ?map.spawn, "maps loaded");

    if cli.realm {
        let regions = shared::regions::load(&cli.content).unwrap_or_else(|e| {
            tracing::error!("{e}");
            std::process::exit(1);
        });
        if regions.regions().is_empty() {
            tracing::error!("--realm needs content/regions.toml with at least one region");
            std::process::exit(1);
        }
        let seed = std::env::var("JIG_SEED")
            .ok()
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        let bind: std::net::SocketAddr = std::net::SocketAddr::new(cli.bind, cli.port);
        if let Some(port) = cli.metrics {
            match server::metrics::serve(port).await {
                Ok(addr) => tracing::info!("numbers at http://{addr}/metrics"),
                Err(e) => {
                    tracing::error!(error = %e, port, "cannot serve the numbers");
                    std::process::exit(1);
                }
            }
        }
        let _lock = cli.online.then(|| lock_database(&cli.db));
        let realm = server::realm::runner::start_realm(server::realm::runner::RealmConfig {
            content: cli.content.clone(),
            regions,
            spawn: map.spawn,
            tick: std::time::Duration::from_millis(TICK_MS),
            seed,
            online: cli.online,
            dev: cli.dev,
            db_path: Some(cli.db.clone()),
            bind,
            access: access.clone(),
            tls: tls.clone(),
            // `server --realm` is the gate: each region ticks in its own `region` process
            // (found beside this binary), never in this one.
            separate_processes: true,
            region_exe: None,
        })
        .await
        .unwrap_or_else(|e| {
            tracing::error!(error = %e, "could not start realm");
            std::process::exit(1);
        });
        println!("LISTENING {}", realm.gate_addr);
        let stdin_closed = watch_stdin(cli.exit_on_stdin_close);
        tokio::select! {
            result = tokio::signal::ctrl_c() => {
                if let Err(e) = result {
                    tracing::error!(error = %e, "cannot listen for ctrl-c; running until killed");
                    std::future::pending::<()>().await;
                }
            }
            _ = stdin_closed => tracing::info!("stdin closed (parent gone)"),
            () = told_to_stop() => tracing::info!("told to stop"),
        }
        tracing::info!("shutting down realm");
        realm.stop().await;
        return;
    }

    let mut world = server::setup::world_config(&cli.content, &content, &map, cli.dev)
        .unwrap_or_else(|e| {
            eprintln!("{e}");
            std::process::exit(1);
        });
    if cli.online {
        world = world.online();
    }
    if let Some(n) = cli.autosave_ticks {
        world.autosave_ticks = n;
    }
    if cli.dev {
        // `--seed=` of the screenshot tool: a world that repeats exactly.
        if let Some(seed) = std::env::var("JIG_SEED").ok().and_then(|s| s.parse().ok()) {
            world.seed = seed;
        }
        world.marks_file = Some(cli.db.with_file_name("dev").join("marks.toml"));
    }
    tracing::info!(db = %cli.db.display(), "using database");
    let scene = Scene::new(&content, &map);
    let scripts = load_scripts(&cli.content, &content);
    // Never on an ordinary server: scripts change only when it is restarted.
    let reload = cli
        .dev
        .then(|| Reloader::new(&cli.content, content.clone()));
    let cfg = ServerConfig {
        net: NetConfig {
            // Test runs and screenshots make a new character each time and want it standing at the spawn.
            arrivals: std::env::var_os("SKIP_ARRIVAL").is_none(),
            ..NetConfig::default()
        },
        reload,
        scripts: Some(scripts),
        scene,
        bind: cli.bind,
        port: cli.port,
        access,
        tls,
        db_path: cli.db.clone(),
        world,
        fingerprint: map.fingerprint,
        ..ServerConfig::default()
    };
    // Before the database is opened: a restore must not be under way, nor another online server on the same file.
    let lock = cli.online.then(|| lock_database(&cli.db));
    NUMBERS.started(unix_now());
    if let Some(port) = cli.metrics {
        match server::metrics::serve(port).await {
            Ok(addr) => tracing::info!("numbers at http://{addr}/metrics"),
            Err(e) => {
                tracing::error!(error = %e, port, "cannot serve the numbers");
                std::process::exit(1);
            }
        }
    }
    let server = match start_server(cfg, map.collision).await {
        Ok(s) => s,
        Err(e) => {
            tracing::error!(error = %e, "could not start the server");
            std::process::exit(1);
        }
    };
    println!("LISTENING {}", server.addr);
    let backups = cli
        .online
        .then(|| Backups::start(cli.db.clone(), Every::default()));

    let stdin_closed = watch_stdin(cli.exit_on_stdin_close);
    tokio::select! {
        result = tokio::signal::ctrl_c() => {
            if let Err(e) = result {
                tracing::error!(error = %e, "cannot listen for ctrl-c; running until killed");
                std::future::pending::<()>().await;
            }
        }
        _ = stdin_closed => tracing::info!("stdin closed (parent gone)"),
        () = told_to_stop() => tracing::info!("told to stop"),
    }
    tracing::info!("shutting down");
    server.stop().await;
    // After the final saves are written.
    if let Some(backups) = backups {
        backups.finish().await;
    }
    drop(lock);
}

/// The lock of an online server on its database, or give up.
fn lock_database(db: &Path) -> DbLock {
    match DbLock::take(db) {
        Ok(Some(lock)) => lock,
        Ok(None) => {
            tracing::error!(db = %db.display(), "another server or a restore is using this database");
            std::process::exit(1);
        }
        Err(e) => {
            tracing::error!(db = %db.display(), error = %e, "cannot lock the database");
            std::process::exit(1);
        }
    }
}

/// Resolves when the system asks the process to end: `systemctl stop`, `docker stop`, a plain `kill`. Without this it
/// would end at once, and with it everything since the last autosave.
#[cfg(unix)]
async fn told_to_stop() {
    use tokio::signal::unix::{SignalKind, signal};
    match signal(SignalKind::terminate()) {
        Ok(mut asked) => {
            asked.recv().await;
        }
        Err(e) => {
            tracing::error!(error = %e, "cannot listen for SIGTERM; ctrl-c still stops cleanly");
            std::future::pending::<()>().await;
        }
    }
}

/// Windows has no such signal.
#[cfg(not(unix))]
async fn told_to_stop() {
    std::future::pending::<()>().await;
}

/// Resolves when stdin hits EOF, if `enabled`; otherwise never resolves.
async fn watch_stdin(enabled: bool) {
    if !enabled {
        return std::future::pending().await;
    }
    let (tx, rx) = tokio::sync::oneshot::channel();
    // A blocking read on its own thread: tokio's stdin would block runtime shutdown.
    std::thread::spawn(move || {
        let mut sink = [0u8; 256];
        let mut stdin = std::io::stdin();
        while matches!(std::io::Read::read(&mut stdin, &mut sink), Ok(n) if n > 0) {}
        let _ = tx.send(());
    });
    let _ = rx.await;
}
