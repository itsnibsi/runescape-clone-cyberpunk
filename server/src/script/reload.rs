//! Picking up edited scripts, maps and definitions on a dev server.

use super::{ScriptHost, read_sources};
use crate::world::WorldConfig;
use crate::world::scene::Scene;
use shared::collision::CollisionMap;
use shared::content::{Content, LOCK_FILE};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::time::SystemTime;

/// The maps as they are on disk now.
pub struct ReadMaps {
    pub collision: CollisionMap,
    pub scene: Scene,
    pub settings: WorldConfig,
    pub fingerprint: u64,
}

/// All of the content as it is on disk now.
pub struct ReadAll {
    pub maps: ReadMaps,
    pub scripts: ScriptHost,
    pub content: Content,
    /// The script files read.
    pub seen: Vec<(String, String)>,
}

pub struct Reloader {
    content_dir: PathBuf,
    content: Content,
    /// The files as last read, whether or not they loaded.
    seen: Vec<(String, String)>,
    /// The data and map files as last taken up, or tried.
    files: Stamp,
    /// As they were at the last look, if that was not the same: someone may still be writing.
    settling: Option<Stamp>,
}

/// When each file was written, and how long it is.
type Stamp = BTreeMap<PathBuf, (SystemTime, u64)>;

/// The definitions, maps, zones and ids under a content folder.
fn stamp(content_dir: &Path) -> Stamp {
    let mut out = Stamp::new();
    let mut folders = vec![content_dir.join("data"), content_dir.join("maps")];
    let mut note = |path: PathBuf, meta: &std::fs::Metadata| {
        out.insert(
            path,
            (
                meta.modified().unwrap_or(SystemTime::UNIX_EPOCH),
                meta.len(),
            ),
        );
    };
    for name in [LOCK_FILE, "zones.toml"] {
        let path = content_dir.join(name);
        if let Ok(meta) = path.metadata() {
            note(path, &meta);
        }
    }
    while let Some(folder) = folders.pop() {
        for entry in std::fs::read_dir(folder).into_iter().flatten().flatten() {
            let path = entry.path();
            match entry.metadata() {
                Ok(meta) if meta.is_dir() => folders.push(path),
                Ok(meta) if path.extension().is_some_and(|e| e == "toml") => note(path, &meta),
                _ => {}
            }
        }
    }
    out
}

impl Reloader {
    /// Watch the scripts under `content_dir`, taking what is there now as already loaded.
    pub fn new(content_dir: &Path, content: Content) -> Reloader {
        let mut reloader = Reloader {
            content_dir: content_dir.to_path_buf(),
            content,
            seen: Vec::new(),
            files: stamp(content_dir),
            settling: None,
        };
        let _ = reloader.poll(true);
        reloader
    }

    /// Read everything afresh: the definitions, the maps against them, and the scripts with both. Nothing is taken up
    /// until [`take`](Self::take).
    pub fn everything(&self) -> Result<ReadAll, String> {
        let content = Content::load(&self.content_dir).map_err(|errors| {
            for error in &errors {
                tracing::error!("{error}");
            }
            let first = errors.first().map(ToString::to_string);
            first.unwrap_or_else(|| "unknown problem".to_string())
        })?;
        let with = Reloader {
            content_dir: self.content_dir.clone(),
            content,
            seen: Vec::new(),
            files: Stamp::new(),
            settling: None,
        };
        let maps = with.maps()?;
        let sources = read_sources(&self.content_dir).map_err(|e| format!("scripts: {e}"))?;
        let scripts = ScriptHost::load(&sources, &with.content).map_err(|errors| {
            for error in &errors {
                tracing::error!("{error}");
            }
            let more = errors.len().saturating_sub(1);
            let first = errors.first().map_or("", String::as_str);
            if more == 0 {
                format!("scripts/server/{first}")
            } else {
                format!("scripts/server/{first} (and {more} more)")
            }
        })?;
        let seen = sources.into_iter().map(|s| (s.name, s.code)).collect();
        Ok(ReadAll {
            maps,
            scripts,
            content: with.content,
            seen,
        })
    }

    /// From now on, maps and scripts are read against this content.
    pub fn take(&mut self, content: Content, seen: Vec<(String, String)>) {
        self.content = content;
        self.seen = seen;
    }

    /// Whether data or maps changed since they were last taken up or tried, and have been left alone since the last look.
    pub fn files_changed(&mut self) -> bool {
        let now = stamp(&self.content_dir);
        if now == self.files {
            self.settling = None;
            return false;
        }
        let still = self.settling.as_ref() == Some(&now);
        self.settling = Some(now);
        still
    }

    /// The files as they are have been read, for better or worse.
    pub fn note_files(&mut self) {
        self.files = stamp(&self.content_dir);
        self.settling = None;
    }

    /// Read every map and the zones, by the rules the server starts by, or the first thing wrong with them.
    pub fn maps(&self) -> Result<ReadMaps, String> {
        let map =
            shared::map::load_maps(&self.content_dir, &self.content.defs).map_err(|errors| {
                for error in &errors {
                    tracing::error!("{error}");
                }
                let first = errors.first().map(ToString::to_string);
                first.unwrap_or_else(|| "unknown problem".to_string())
            })?;
        let settings = crate::setup::world_config(&self.content_dir, &self.content, &map, true)?;
        Ok(ReadMaps {
            scene: Scene::new(&self.content, &map),
            fingerprint: map.fingerprint,
            collision: map.collision,
            settings,
        })
    }

    /// The scripts loaded afresh, if any file changed since the last call or `forced`.
    pub fn poll(&mut self, forced: bool) -> Option<Result<ScriptHost, Vec<String>>> {
        let sources = match read_sources(&self.content_dir) {
            Ok(sources) => sources,
            // An editor may be mid-save; the next look will do.
            Err(e) => return forced.then(|| Err(vec![format!("cannot read scripts: {e}")])),
        };
        let now: Vec<(String, String)> = sources
            .iter()
            .map(|s| (s.name.clone(), s.code.clone()))
            .collect();
        if !forced && now == self.seen {
            return None;
        }
        self.seen = now;
        Some(ScriptHost::load(&sources, &self.content))
    }
}
