//! Every shipped map comes out of the editor's writer exactly as it went in.
#![allow(
    clippy::unwrap_used,
    reason = "test code: a panic is the failure report"
)]

use shared::map::read_squares;
use shared::map_edit::{FileStyle, write_square};
use std::path::Path;

#[test]
fn every_shipped_map_writes_back_byte_for_byte() {
    let content = Path::new(env!("CARGO_MANIFEST_DIR")).join("../content");
    let squares = read_squares(&content).unwrap();
    assert!(squares.len() > 100, "{} squares", squares.len());
    for map in squares {
        let name = shared::map::file_name_of(map.square.0, map.square.1, map.level);
        let text = std::fs::read_to_string(content.join("maps").join(&name)).unwrap();
        for text in [text.clone(), text.replace('\n', "\r\n")] {
            let written = write_square(&map, &FileStyle::of(&text));
            let differs = written
                .lines()
                .zip(text.lines())
                .enumerate()
                .find(|(_, (a, b))| a != b);
            assert!(written == text, "{name} differs: {differs:?}");
        }
    }
}
