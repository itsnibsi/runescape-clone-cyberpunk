//! Picking up edited scripts on a dev server. Content is not reread: a new key needs a restart.

use super::{ScriptHost, read_sources};
use shared::content::Content;
use std::path::{Path, PathBuf};

pub struct Reloader {
    content_dir: PathBuf,
    content: Content,
    /// The files as last read, whether or not they loaded.
    seen: Vec<(String, String)>,
}

impl Reloader {
    /// Watch the scripts under `content_dir`, taking what is there now as already loaded.
    pub fn new(content_dir: &Path, content: Content) -> Reloader {
        let mut reloader = Reloader {
            content_dir: content_dir.to_path_buf(),
            content,
            seen: Vec::new(),
        };
        let _ = reloader.poll(true);
        reloader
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
