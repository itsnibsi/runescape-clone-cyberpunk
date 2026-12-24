//! `studio godot play-bot <name>`: what happens around a playthrough (`client/scripts/play_bot.gd` does the playing). It
//! makes the folder, and turns the frames the game saved into a video and a contact sheet small enough for a phone.

use std::path::{Path, PathBuf};
use std::process::Command;

/// Where a run's files go: `target/bot/<name>/`, emptied of the last run's.
pub struct Run {
    pub steps: PathBuf,
    pub folder: PathBuf,
}

impl Run {
    pub fn prepare(root: &Path, name: &str) -> Result<Run, String> {
        let fits = |c: char| c.is_ascii_alphanumeric() || c == '_';
        let steps = root.join("client/plays").join(format!("{name}.txt"));
        if name.is_empty() || !name.chars().all(fits) || !steps.is_file() {
            return Err(format!(
                "no playthrough called {name}; there are: {}",
                names(root).join(", ")
            ));
        }
        let folder = root.join("target/bot").join(name);
        let made = || -> std::io::Result<()> {
            if folder.exists() {
                std::fs::remove_dir_all(&folder)?;
            }
            std::fs::create_dir_all(folder.join("frames"))?;
            std::fs::create_dir_all(folder.join("stills"))
        };
        made().map_err(|error| format!("cannot make {}: {error}", folder.display()))?;
        Ok(Run { steps, folder })
    }

    /// What `play_bot.gd` is told.
    pub fn args(&self) -> Vec<String> {
        let plain = |path: &Path| path.to_string_lossy().replace('\\', "/");
        vec![
            format!("--play-bot={}", plain(&self.steps)),
            format!("--play-out={}", plain(&self.folder)),
        ]
    }

    /// The video and the sheet, and a line on each. The frames go once the video holds them; without `ffmpeg` they stay.
    pub fn finish(&self) -> Vec<String> {
        let shown = |name: &str| self.folder.join(name).display().to_string();
        let mut lines = vec![format!("      report {}", shown("report.md"))];
        if !self.folder.join("film.txt").is_file() {
            return vec!["      no report: the run ended early".to_string()];
        }
        let film = self.ffmpeg(&[
            "-f",
            "concat",
            "-safe",
            "0",
            "-i",
            "film.txt",
            "-r",
            "15",
            "-c:v",
            "libx264",
            "-preset",
            "veryfast",
            "-crf",
            "30",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
            "video.mp4",
        ]);
        if let Err(why) = film {
            lines.push(format!(
                "      no video ({why}); frames in {}",
                shown("frames")
            ));
            return lines;
        }
        let size = std::fs::metadata(self.folder.join("video.mp4")).map_or(0, |m| m.len());
        lines.push(format!(
            "      video  {} ({} KB)",
            shown("video.mp4"),
            size / 1024
        ));
        let every = format!(
            "thumbnail={},scale=426:-1,tile=3x4",
            (self.frames() / 12).max(1)
        );
        match self.ffmpeg(&[
            "-i",
            "video.mp4",
            "-vf",
            &every,
            "-frames:v",
            "1",
            "sheet.jpg",
        ]) {
            Ok(()) => lines.push(format!("      sheet  {}", shown("sheet.jpg"))),
            Err(why) => lines.push(format!("      no sheet ({why})")),
        }
        if let Err(error) = std::fs::remove_dir_all(self.folder.join("frames")) {
            lines.push(format!("      the frames could not be removed: {error}"));
        }
        lines
    }

    fn frames(&self) -> usize {
        std::fs::read_dir(self.folder.join("frames")).map_or(0, Iterator::count)
    }

    fn ffmpeg(&self, args: &[&str]) -> Result<(), String> {
        let ran = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error"])
            .args(args)
            .current_dir(&self.folder)
            .output()
            .map_err(|error| format!("ffmpeg does not start: {error}"))?;
        if ran.status.success() {
            return Ok(());
        }
        let said = String::from_utf8_lossy(&ran.stderr);
        Err(said.lines().last().unwrap_or("ffmpeg failed").to_string())
    }
}

/// Every playthrough there is.
pub fn names(root: &Path) -> Vec<String> {
    let Ok(folder) = std::fs::read_dir(root.join("client/plays")) else {
        return Vec::new();
    };
    let mut names: Vec<String> = folder
        .flatten()
        .filter_map(|entry| Some(entry.path().file_stem()?.to_string_lossy().into_owned()))
        .collect();
    names.sort();
    names
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_run_wants_a_playthrough_that_exists() {
        let root = std::env::temp_dir().join(format!("studio-bot-{}", std::process::id()));
        std::fs::create_dir_all(root.join("client/plays")).unwrap();
        std::fs::write(root.join("client/plays/walk.txt"), "wait 1\n").unwrap();
        let why = Run::prepare(&root, "run").err().unwrap();
        assert!(why.ends_with("there are: walk"), "{why}");
        assert!(Run::prepare(&root, "../walk").is_err());
        let run = Run::prepare(&root, "walk").unwrap();
        assert!(run.folder.join("frames").is_dir());
        std::fs::write(run.folder.join("old.txt"), "").unwrap();
        let again = Run::prepare(&root, "walk").unwrap();
        assert!(!again.folder.join("old.txt").exists());
        std::fs::remove_dir_all(&root).unwrap();
    }
}
