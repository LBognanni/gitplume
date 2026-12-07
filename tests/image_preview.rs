mod common;

use std::io::Cursor;
use std::path::Path;

use common::{Harness, TempDir};
use crossterm::event::KeyCode;
use gitplume::app::Event;
use gitplume::model::{Commit, CommitFile, FileEntry, RepoState, Side};
use gitplume::watcher::{Invalidation, Watch};
use image::{ImageFormat, Rgb, RgbImage};
use ratatui::buffer::Cell;

/// Tests run without a graphics protocol, so images draw as half blocks.
const HALF_BLOCK: &str = "▀";
/// First column of the diff pane (sidebar plus splitter).
const PANE_X: u16 = 31;

const RED: Rgb<u8> = Rgb([255, 0, 0]);
const BLUE: Rgb<u8> = Rgb([0, 0, 255]);
const GREEN: Rgb<u8> = Rgb([0, 255, 0]);
const YELLOW: Rgb<u8> = Rgb([255, 255, 0]);

const BINARY_PATCH: &str =
    "diff --git a/logo.png b/logo.png\nBinary files a/logo.png and b/logo.png differ\n";

/// Write a PNG of alternating `even` and `odd` rows, so every half block has two colors.
fn write_png(path: &Path, even: Rgb<u8>, odd: Rgb<u8>) {
    let image = RgbImage::from_fn(16, 16, |_, y| if y % 2 == 0 { even } else { odd });
    let mut bytes = Cursor::new(Vec::new());
    image.write_to(&mut bytes, ImageFormat::Png).unwrap();
    std::fs::write(path, bytes.into_inner()).unwrap();
}

/// A harness in `dir` whose Unstaged list holds `logo.png` with `status`, opened.
fn open_changed_logo(dir: &Path, status: char) -> Harness {
    let mut harness = Harness::launched(dir, dir, &[]);
    *harness.git.status.lock().unwrap() = Ok(RepoState {
        root: dir.to_path_buf(),
        staged: Vec::new(),
        unstaged: vec![FileEntry::new("logo.png", Side::Unstaged, status)],
        branch: "main".to_string(),
    });
    harness
        .git
        .set_diff("logo.png", Ok(BINARY_PATCH.to_string()));
    harness.press(KeyCode::Char('r'));
    harness.press(KeyCode::Enter);
    harness
}

/// The diff pane's top-left cell, where an image starts.
fn first_image_cell(harness: &Harness) -> Cell {
    harness.buffer()[(PANE_X, 3)].clone()
}

#[test]
fn files_tab_previews_an_image() {
    let dir = TempDir::new("image-files");
    write_png(&dir.0.join("logo.png"), RED, BLUE);
    let mut harness = Harness::launched(&dir.0, &dir.0, &["logo.png"]);
    harness.press(KeyCode::Char('2'));

    harness.press(KeyCode::Char('j'));
    harness.press(KeyCode::Enter);

    let screen = harness.screen();
    assert!(screen.contains(HALF_BLOCK), "{screen}");
    assert!(!screen.contains("Binary"), "{screen}");
}

#[test]
fn changes_tab_shows_the_current_image_of_a_changed_file_without_a_gutter() {
    let dir = TempDir::new("image-changes");
    write_png(&dir.0.join("logo.png"), RED, BLUE);

    let harness = open_changed_logo(&dir.0, 'M');

    let screen = harness.screen();
    assert!(screen.contains(HALF_BLOCK), "{screen}");
    // Below the image, the pane's first column looks like the rest of the row.
    let buffer = harness.buffer();
    let y = buffer.area.height - 3;
    assert_eq!(buffer[(PANE_X, y)].bg, buffer[(PANE_X + 40, y)].bg);
}

#[test]
fn changes_tab_redraws_an_image_changed_on_disk() {
    let dir = TempDir::new("image-refresh");
    let path = dir.0.join("logo.png");
    write_png(&path, RED, BLUE);
    let mut harness = open_changed_logo(&dir.0, 'M');
    let before = first_image_cell(&harness);
    assert_eq!(before.symbol(), HALF_BLOCK);

    write_png(&path, GREEN, YELLOW);
    harness.send(Event::Watch(Watch::Changed(Invalidation {
        status: true,
        changed_paths: ["logo.png".to_string()].into_iter().collect(),
        ..Invalidation::default()
    })));

    let after = first_image_cell(&harness);
    assert_ne!((before.fg, before.bg), (after.fg, after.bg));
}

#[test]
fn changes_tab_falls_back_to_the_diff_when_the_image_is_gone() {
    let dir = TempDir::new("image-deleted");

    let harness = open_changed_logo(&dir.0, 'D');

    let screen = harness.screen();
    assert!(!screen.contains(HALF_BLOCK), "{screen}");
}

#[test]
fn history_diff_of_an_image_does_not_show_the_file_on_disk() {
    let dir = TempDir::new("image-history");
    write_png(&dir.0.join("logo.png"), RED, BLUE);
    let mut harness = Harness::launched(&dir.0, &dir.0, &[]);
    let commit = Commit {
        hash: "a".repeat(40),
        short_hash: "aaaaaaa".to_string(),
        parent: None,
        subject: "Add logo".to_string(),
    };
    harness.git.commit_files.lock().unwrap().insert(
        commit.hash.clone(),
        vec![CommitFile {
            path: "logo.png".to_string(),
            status: 'A',
            commit_hash: commit.hash.clone(),
            parent: None,
        }],
    );
    harness
        .git
        .set_diff("logo.png", Ok(BINARY_PATCH.to_string()));
    *harness.git.commits.lock().unwrap() = Ok(vec![commit]);
    harness.press(KeyCode::Char('r'));

    harness.click(harness.at("A logo.png"));

    let screen = harness.screen();
    assert!(screen.contains("logo.png"), "{screen}");
    assert!(!screen.contains(HALF_BLOCK), "{screen}");
}
