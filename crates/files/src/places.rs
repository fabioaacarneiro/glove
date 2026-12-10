//! Where the user left each item in the icon view, by folder (as in the Finder: drag an
//! icon to an empty spot and it stays there). Kept in cells, not points, so a zoom keeps
//! the arrangement. Items without a place fill the free cells of the grid, in order.
//! Saved in `~/.local/state/glove/icon-places` (one line per item: folder, name, x, y).

use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// A spot in cells of the grid (fractions allowed: the item stays where it was dropped).
pub type Place = (f32, f32);

#[derive(Default)]
pub struct Places {
    by_dir: HashMap<PathBuf, HashMap<String, Place>>,
    loaded: bool,
}

fn file() -> PathBuf {
    let state = std::env::var_os("XDG_STATE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/state"));
    state.join("glove/icon-places")
}

fn parse(text: &str) -> HashMap<PathBuf, HashMap<String, Place>> {
    let mut out: HashMap<PathBuf, HashMap<String, Place>> = HashMap::new();
    for line in text.lines() {
        let mut f = line.split('\t');
        let (Some(dir), Some(name), Some(x), Some(y)) = (f.next(), f.next(), f.next(), f.next()) else { continue };
        let (Ok(x), Ok(y)) = (x.parse::<f32>(), y.parse::<f32>()) else { continue };
        if x.is_finite() && y.is_finite() {
            out.entry(PathBuf::from(dir)).or_default().insert(name.to_string(), (x.max(0.0), y.max(0.0)));
        }
    }
    out
}

fn format(by_dir: &HashMap<PathBuf, HashMap<String, Place>>) -> String {
    let mut lines: Vec<String> = Vec::new();
    for (dir, items) in by_dir {
        for (name, (x, y)) in items {
            // A tab or a line break in a name would break the line: such names are not kept.
            if name.contains(['\t', '\n']) || dir.to_string_lossy().contains(['\t', '\n']) {
                continue;
            }
            lines.push(format!("{}\t{name}\t{x:.3}\t{y:.3}", dir.display()));
        }
    }
    lines.sort();
    lines.join("\n") + "\n"
}

impl Places {
    fn load(&mut self) {
        if !self.loaded {
            self.loaded = true;
            self.by_dir = std::fs::read_to_string(file()).map(|t| parse(&t)).unwrap_or_default();
        }
    }

    fn save(&self) {
        let f = file();
        if let Some(d) = f.parent() {
            let _ = std::fs::create_dir_all(d);
        }
        let _ = std::fs::write(f, format(&self.by_dir));
    }

    /// The places in a folder (by name).
    pub fn of(&mut self, dir: &Path) -> HashMap<String, Place> {
        self.load();
        self.by_dir.get(dir).cloned().unwrap_or_default()
    }

    /// Puts items of `dir` in new places (by name) and saves.
    pub fn set(&mut self, dir: &Path, moved: impl IntoIterator<Item = (String, Place)>) {
        self.load();
        let m = self.by_dir.entry(dir.to_path_buf()).or_default();
        for (name, (x, y)) in moved {
            m.insert(name, (x.max(0.0), y.max(0.0)));
        }
        self.save();
    }

    /// Clean Up: the folder back to the grid.
    pub fn clear(&mut self, dir: &Path) {
        self.load();
        if self.by_dir.remove(dir).is_some() {
            self.save();
        }
    }

    pub fn any(&mut self, dir: &Path) -> bool {
        self.load();
        self.by_dir.get(dir).is_some_and(|m| !m.is_empty())
    }
}

/// The cell (top left, in cells) of every item: the placed ones where they were left, the
/// others in the free cells of a grid `per_row` wide, in order. Items whose place no
/// longer exists (renamed, deleted) are ignored.
pub fn layout(names: &[&str], places: &HashMap<String, Place>, per_row: usize) -> Vec<Place> {
    let per_row = per_row.max(1);
    // Cells covered by a placed item (it covers the cells it overlaps).
    let mut taken = std::collections::HashSet::new();
    for n in names {
        if let Some(&(x, y)) = places.get(*n) {
            for cx in [x.floor() as i64, x.ceil() as i64] {
                for cy in [y.floor() as i64, y.ceil() as i64] {
                    taken.insert((cx, cy));
                }
            }
        }
    }
    let mut next = 0usize;
    names
        .iter()
        .map(|n| {
            if let Some(&p) = places.get(*n) {
                return p;
            }
            loop {
                let cell = ((next % per_row) as i64, (next / per_row) as i64);
                next += 1;
                if !taken.contains(&cell) {
                    return (cell.0 as f32, cell.1 as f32);
                }
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unplaced_items_fill_the_free_cells() {
        let mut p = HashMap::new();
        p.insert("b".to_string(), (0.0, 0.0));
        let got = layout(&["a", "b", "c"], &p, 3);
        assert_eq!(got, vec![(1.0, 0.0), (0.0, 0.0), (2.0, 0.0)]);
    }

    #[test]
    fn a_dropped_item_stays_where_it_fell() {
        let mut p = HashMap::new();
        p.insert("a".to_string(), (2.4, 3.7));
        let got = layout(&["a", "b"], &p, 4);
        assert_eq!(got[0], (2.4, 3.7));
        assert_eq!(got[1], (0.0, 0.0));
    }

    #[test]
    fn saved_lines_read_back() {
        let mut m = HashMap::new();
        m.entry(PathBuf::from("/home/u/Mesa")).or_insert_with(HashMap::new).insert("foto.jpg".to_string(), (1.5, 2.0));
        let back = parse(&format(&m));
        assert_eq!(back.get(Path::new("/home/u/Mesa")).and_then(|d| d.get("foto.jpg")), Some(&(1.5, 2.0)));
        assert!(parse("bad line\n/a\tb\tx\t1\n").is_empty());
    }
}
