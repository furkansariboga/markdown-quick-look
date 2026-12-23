//! Finds the encoding of a text file.

use encoding_rs::{Encoding, UTF_16BE, UTF_16LE, UTF_8};

/// Decodes a whole file, or its start if `cut` is set.
pub fn decode(bytes: &[u8], cut: bool) -> String {
    let encoding = Encoding::for_bom(bytes).map(|(found, _)| found).unwrap_or_else(|| guess(bytes, cut));
    let text = encoding.decode(bytes).0;
    // A NUL ends strings in C, and Markdown replaces it anyway.
    if text.contains('\0') { text.replace('\0', "\u{fffd}") } else { text.into_owned() }
}

fn guess(bytes: &[u8], cut: bool) -> &'static Encoding {
    match std::str::from_utf8(bytes) {
        Ok(text) if !text.contains('\0') => return UTF_8,
        // The end of the piece may be in the middle of a character.
        Err(e) if cut && e.error_len().is_none() => return UTF_8,
        _ => {}
    }
    // UTF-16 without a mark: every second byte of Western text is zero.
    let sample = &bytes[..bytes.len().min(4096) & !1];
    let zeros = |odd: usize| sample.iter().skip(odd).step_by(2).filter(|b| **b == 0).count() * 2;
    if sample.len() >= 4 {
        if zeros(1) * 10 > sample.len() * 4 && zeros(0) * 10 < sample.len() {
            return UTF_16LE;
        }
        if zeros(0) * 10 > sample.len() * 4 && zeros(1) * 10 < sample.len() {
            return UTF_16BE;
        }
    }
    // Mostly UTF-8 with a few damaged places is still UTF-8.
    let (mut good, mut bad) = (0, 0);
    for chunk in bytes.utf8_chunks() {
        good += chunk.valid().chars().filter(|c| !c.is_ascii()).count();
        bad += usize::from(!chunk.invalid().is_empty());
    }
    if good > bad {
        return UTF_8;
    }
    let mut detector = chardetng::EncodingDetector::new(chardetng::Iso2022JpDetection::Deny);
    detector.feed(&bytes[..bytes.len().min(1 << 20)], true);
    detector.guess(None, chardetng::Utf8Detection::Deny)
}
