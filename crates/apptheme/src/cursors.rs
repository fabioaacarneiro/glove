//! The "Glove" cursor theme for the apps from outside Glove (GTK, Qt, X11, Firefox): the
//! same drawings the compositor shows (`glove_paint::cursors`), written as Xcursor files in
//! `~/.local/share/icons/Glove`, at the usual sizes. The old names apps ask for are links to
//! the file of their drawing.

use std::path::{Path, PathBuf};

use glove_paint::cursors::{draw, Shape};

/// The name of the theme (the folder and what the settings point to).
pub const THEME: &str = "Glove";

/// The nominal sizes written (24 is the usual one; the others for bigger screens and the
/// bigger cursor of Universal Access). A nominal size `n` is drawn at `n / 24`.
const SIZES: [u32; 7] = [24, 32, 36, 48, 64, 72, 96];

pub fn theme_dir(home: &Path) -> PathBuf {
    home.join(".local/share/icons").join(THEME)
}

/// One Xcursor file with the drawing of `shape` at every size.
pub fn xcursor(shape: Shape) -> Vec<u8> {
    let images: Vec<(u32, u32, u32, u32, u32, Vec<u8>)> = SIZES
        .iter()
        .filter_map(|&n| {
            let k = n as f32 / 24.0;
            let c = draw(shape, k)?;
            // Recorded for a GPU (when this runs in the compositor): played on the CPU here.
            let c = if c.gpu_on() { c.flattened()? } else { c };
            let (w, h) = (c.pm.width(), c.pm.height());
            let (hx, hy) = shape.hotspot();
            let hot = |v: f32, max: u32| ((v * k).round() as u32).min(max.saturating_sub(1));
            // Xcursor pixels: ARGB premultiplied, little endian (B, G, R, A in memory); the
            // picture is RGBA premultiplied.
            let px: Vec<u8> = c.pm.data().chunks_exact(4).flat_map(|p| [p[2], p[1], p[0], p[3]]).collect();
            Some((n, w, h, hot(hx, w), hot(hy, h), px))
        })
        .collect();
    let ntoc = images.len() as u32;
    let mut out = Vec::new();
    let u32le = |out: &mut Vec<u8>, v: u32| out.extend_from_slice(&v.to_le_bytes());
    out.extend_from_slice(b"Xcur");
    u32le(&mut out, 16);
    u32le(&mut out, 0x0001_0000);
    u32le(&mut out, ntoc);
    const IMAGE: u32 = 0xfffd_0002;
    let mut pos = 16 + ntoc * 12;
    for (n, w, h, ..) in &images {
        u32le(&mut out, IMAGE);
        u32le(&mut out, *n);
        u32le(&mut out, pos);
        pos += 36 + w * h * 4;
    }
    for (n, w, h, hx, hy, px) in &images {
        for v in [36, IMAGE, *n, 1, *w, *h, *hx, *hy, 0] {
            u32le(&mut out, v);
        }
        out.extend_from_slice(px);
    }
    out
}

fn mark_path(home: &Path) -> PathBuf {
    theme_dir(home).join("cursors/.glove-mark")
}

/// Writes the theme (only when it is missing or made by another version of Glove).
pub fn write_theme(home: &Path) -> std::io::Result<bool> {
    let mark = format!("{}\n", crate::MARK);
    if std::fs::read_to_string(mark_path(home)).is_ok_and(|m| m == mark) {
        return Ok(false);
    }
    let dir = theme_dir(home);
    let cur = dir.join("cursors");
    let _ = std::fs::remove_dir_all(&cur);
    std::fs::create_dir_all(&cur)?;
    std::fs::write(dir.join("index.theme"), format!("[Icon Theme]\nName={THEME}\nComment=The cursors of Glove OS ({})\n", crate::MARK))?;
    for s in Shape::ALL {
        let names = s.theme_names();
        std::fs::write(cur.join(names[0]), xcursor(s))?;
        for alias in &names[1..] {
            std::os::unix::fs::symlink(names[0], cur.join(alias))?;
        }
    }
    std::fs::write(mark_path(home), mark)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn xcursor_has_every_size_with_the_hotspot_inside() {
        let f = xcursor(Shape::Arrow);
        assert_eq!(&f[0..4], b"Xcur");
        let ntoc = u32::from_le_bytes(f[12..16].try_into().unwrap()) as usize;
        assert_eq!(ntoc, SIZES.len());
        for i in 0..ntoc {
            let at = |o: usize| u32::from_le_bytes(f[o..o + 4].try_into().unwrap());
            let pos = at(16 + i * 12 + 8) as usize;
            let (w, h, hx, hy) = (at(pos + 16), at(pos + 20), at(pos + 24), at(pos + 28));
            assert_eq!(at(pos + 8), SIZES[i]);
            assert!(hx < w && hy < h);
            assert!(pos + 36 + (w * h * 4) as usize <= f.len());
        }
    }

    #[test]
    fn theme_written_once_with_the_links() {
        let home = crate::backup::tests::temp_home("cursors");
        assert!(write_theme(&home).unwrap());
        let cur = theme_dir(&home).join("cursors");
        assert!(cur.join("default").is_file());
        assert!(cur.join("left_ptr").is_file());
        assert!(cur.join("col-resize").is_file());
        assert_eq!(std::fs::read_link(cur.join("hand2")).unwrap(), PathBuf::from("pointer"));
        assert!(!write_theme(&home).unwrap());
        let _ = std::fs::remove_dir_all(&home);
    }
}
