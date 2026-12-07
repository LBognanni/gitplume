//! Image previews drawn with the terminal's graphics protocol, or half blocks.

use std::hash::{DefaultHasher, Hash, Hasher};
use std::io::{Cursor, ErrorKind, Read};
use std::path::Path;
use std::sync::OnceLock;

use image::ImageReader;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::widgets::StatefulWidget;
use ratatui_image::picker::Picker;
use ratatui_image::protocol::StatefulProtocol;
use ratatui_image::{Resize, StatefulImage};

const MAX_IMAGE_BYTES: u64 = 32 * 1024 * 1024;
/// Longest side, in pixels, an image is kept at after decoding.
const MAX_SIDE: u32 = 2048;
const EXTENSIONS: [&str; 5] = ["png", "jpg", "jpeg", "gif", "webp"];

static PICKER: OnceLock<Picker> = OnceLock::new();

/// Ask the terminal for its graphics protocol and font size. Call once, in
/// raw mode, before anything else reads input; half blocks if it never answers.
pub fn detect_protocol() {
    let picker = Picker::from_query_stdio().unwrap_or_else(|_| Picker::halfblocks());
    let _ = PICKER.set(picker);
}

/// Whether `path` names an image format gitplume can show.
pub fn is_image(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| EXTENSIONS.contains(&ext.to_ascii_lowercase().as_str()))
}

/// A decoded image, fitted into its area when drawn.
pub struct Picture {
    /// Hash of the file bytes, so a reload of an unchanged file compares equal.
    hash: u64,
    protocol: StatefulProtocol,
}

impl PartialEq for Picture {
    fn eq(&self, other: &Self) -> bool {
        self.hash == other.hash
    }
}

impl Picture {
    /// Read and decode the image at `path`, or a message saying why not.
    pub fn load(path: &Path) -> Result<Self, &'static str> {
        let read = || -> std::io::Result<Option<Vec<u8>>> {
            if !path.symlink_metadata()?.file_type().is_file() {
                return Ok(None);
            }
            let mut data = Vec::new();
            std::fs::File::open(path)?
                .take(MAX_IMAGE_BYTES + 1)
                .read_to_end(&mut data)?;
            Ok(Some(data))
        };
        let data = match read() {
            Ok(Some(data)) => data,
            Ok(None) => return Err("Only regular files can be previewed."),
            Err(error) if error.kind() == ErrorKind::NotFound => {
                return Err("File is no longer available.");
            }
            Err(_) => return Err("File could not be read."),
        };
        if data.len() as u64 > MAX_IMAGE_BYTES {
            return Err("Image is too large to preview (maximum 32 MiB).");
        }
        let mut hasher = DefaultHasher::new();
        data.hash(&mut hasher);
        // The reader's default limits refuse images that would decode to over 512 MiB.
        let mut image = ImageReader::new(Cursor::new(data))
            .with_guessed_format()
            .ok()
            .and_then(|reader| reader.decode().ok())
            .ok_or("Image could not be decoded.")?;
        // No terminal pane needs more; this bounds memory and the cost of
        // refitting on every pane resize, which runs on the UI thread.
        if image.width().max(image.height()) > MAX_SIDE {
            image = image.thumbnail(MAX_SIDE, MAX_SIDE);
        }
        let picker = PICKER.get_or_init(Picker::halfblocks);
        Ok(Self {
            hash: hasher.finish(),
            protocol: picker.new_resize_protocol(image),
        })
    }

    /// Draw the image scaled down to fit `area`, keeping its aspect ratio.
    pub fn render(&mut self, area: Rect, buf: &mut Buffer) {
        StatefulImage::default()
            .resize(Resize::Fit(None))
            .render(area, buf, &mut self.protocol);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn image_extensions_are_recognized_in_any_case() {
        assert!(is_image(Path::new("logo.png")));
        assert!(is_image(Path::new("docs/Photo.JPEG")));
        assert!(!is_image(Path::new("notes.txt")));
        assert!(!is_image(Path::new("png")));
    }
}
