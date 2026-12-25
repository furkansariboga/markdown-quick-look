//! Finds the files behind image links. Only picture files that belong to the
//! document's surroundings are ever read.

use std::fs::{File, OpenOptions};
use std::io::Read;
use std::os::unix::fs::{MetadataExt, OpenOptionsExt};
use std::path::{Component, Path, PathBuf};

const MAX_BYTES: u64 = 40_000_000;
/// Enough to see the type, also of an SVG that starts with a long comment.
const START: usize = 65_536;
const O_NONBLOCK: i32 = 4;
/// The file is only a stub; reading it makes macOS download the content.
const SF_DATALESS: u32 = 0x4000_0000;

/// Where the document is, to find the files next to it.
#[derive(Clone, Default)]
pub struct Place {
    pub folder: PathBuf,
    pub home: PathBuf,
}

impl Place {
    /// The folder that pictures may not lie outside of: the repository of the
    /// document, or else the home folder or the volume that it is on.
    fn limit(&self) -> PathBuf {
        if let Some(repository) = self.repository() {
            return repository;
        }
        if !self.home.as_os_str().is_empty() && self.folder.starts_with(&self.home) {
            return self.home.clone();
        }
        let mut parts = self.folder.components();
        if self.folder.starts_with("/Volumes") && parts.clone().count() >= 3 {
            return parts.by_ref().take(3).collect();
        }
        self.folder.clone()
    }

    fn repository(&self) -> Option<PathBuf> {
        let found = self.folder.ancestors().take(40).find(|f| f.join(".git").exists())?;
        (found != self.home && found.components().count() > 2).then(|| found.to_path_buf())
    }

    fn resolve(&self, link: &str) -> Option<PathBuf> {
        let link = link.split(['?', '#']).next()?;
        let decoded = percent_decode(link);
        if decoded.is_empty() || decoded.contains('\0') {
            return None;
        }
        let limit = self.limit();
        // As on GitHub, a leading slash means the top of the repository.
        let mut path = if decoded.starts_with('/') { self.repository()? } else { self.folder.clone() };
        for part in Path::new(&decoded).components() {
            match part {
                Component::Normal(name) => path.push(name),
                Component::ParentDir => {
                    path.pop();
                }
                _ => {}
            }
        }
        if !path.starts_with(&limit) {
            return None;
        }
        // Links in the file system must not lead outside either.
        let real = path.canonicalize().ok()?;
        real.starts_with(limit.canonicalize().ok()?).then_some(real)
    }

    /// The content and type of a picture, or None if there is nothing to show.
    pub fn load(&self, link: &str) -> Option<(Vec<u8>, &'static str)> {
        let path = self.resolve(link)?;
        let known = std::fs::metadata(&path).ok()?;
        if !known.is_file() || known.len() > MAX_BYTES || flags(&known) & SF_DATALESS != 0 {
            return None;
        }
        let mut file: File = OpenOptions::new().read(true).custom_flags(O_NONBLOCK).open(&path).ok()?;
        let opened = file.metadata().ok()?;
        if !opened.is_file() || opened.ino() != known.ino() {
            return None;
        }
        let mut start = vec![0; START];
        let mut filled = 0;
        while filled < start.len() {
            match file.read(&mut start[filled..]).ok()? {
                0 => break,
                n => filled += n,
            }
        }
        let kind = picture_type(&start[..filled])?;
        let mut content = start[..filled].to_vec();
        file.take(MAX_BYTES).read_to_end(&mut content).ok()?;
        Some((content, kind))
    }
}

fn flags(data: &std::fs::Metadata) -> u32 {
    std::os::macos::fs::MetadataExt::st_flags(data)
}

/// The type of a picture from its content; the name does not count.
pub fn picture_type(start: &[u8]) -> Option<&'static str> {
    let brand = start.get(4..12).unwrap_or_default();
    Some(match start {
        [0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a, ..] => "image/png",
        [0xff, 0xd8, 0xff, ..] => "image/jpeg",
        [b'G', b'I', b'F', b'8', ..] => "image/gif",
        [b'R', b'I', b'F', b'F', _, _, _, _, b'W', b'E', b'B', b'P', ..] => "image/webp",
        [b'B', b'M', ..] if start.len() > 26 && start[6..10] == [0; 4] => "image/bmp",
        [0, 0, 1, 0, n, 0, ..] if *n > 0 => "image/x-icon",
        [b'I', b'I', 42, 0, ..] | [b'M', b'M', 0, 42, ..] => "image/tiff",
        _ if matches!(brand, b"ftypavif" | b"ftypavis") => "image/avif",
        _ if matches!(brand, b"ftypheic" | b"ftypheix" | b"ftypmif1") => "image/heic",
        _ if is_svg(start) => "image/svg+xml",
        _ => return None,
    })
}

fn is_svg(start: &[u8]) -> bool {
    let text = String::from_utf8_lossy(start);
    let cut = start.len() >= START;
    let mut rest = text.trim_start_matches('\u{feff}').trim_start();
    // What may stand before the root element.
    let mut declared = false;
    loop {
        let end = if rest.starts_with("<?") {
            rest.find("?>").map(|at| at + 2)
        } else if rest.starts_with("<!--") {
            rest.find("-->").map(|at| at + 3)
        } else if rest.get(..13).is_some_and(|d| d.eq_ignore_ascii_case("<!doctype svg")) {
            declared = true;
            // Drawing programs put entities into brackets here.
            let close = rest.find('>').unwrap_or(rest.len());
            match rest.find('[').filter(|at| *at < close) {
                Some(open) => rest[open..].find(']').and_then(|at| rest[open + at..].find('>').map(|e| open + at + e + 1)),
                None => rest.find('>').map(|at| at + 1),
            }
        } else {
            break;
        };
        // A declaration may be longer than the part that was read.
        let Some(end) = end else { return cut && declared };
        rest = rest[end..].trim_start();
    }
    rest.strip_prefix("<svg").is_some_and(|r| r.starts_with([' ', '\t', '\r', '\n', '>']))
}

fn percent_decode(text: &str) -> String {
    let bytes = text.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        let hex = |at: usize| bytes.get(at).and_then(|b| (*b as char).to_digit(16));
        if let (b'%', Some(high), Some(low)) = (bytes[i], hex(i + 1), hex(i + 2)) {
            out.push((high * 16 + low) as u8);
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// A picture that says what is missing.
pub fn placeholder(alt: &str) -> Vec<u8> {
    let label: String = if alt.trim().is_empty() { "Image not found".into() } else { format!("Image not found: {}", alt.trim()) };
    let label: String = if label.chars().count() > 70 { label.chars().take(69).chain(['…']).collect() } else { label };
    let width = 44 + label.chars().count() * 8;
    format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"36\"><style>rect{{fill:#8881;stroke:#8886}}text{{font:13px -apple-system,sans-serif;fill:#777}}@media(prefers-color-scheme:dark){{text{{fill:#aaa}}}}</style><rect x=\".5\" y=\".5\" width=\"{}\" height=\"35\" rx=\"7\" stroke-dasharray=\"4 3\"/><text x=\"50%\" y=\"23\" text-anchor=\"middle\">{}</text></svg>",
        width - 1,
        crate::escape(&label)
    )
    .into_bytes()
}
