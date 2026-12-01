//! Folder scan, raw/JPEG pairing and label persistence.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};

pub const JPEG_EXTS: &[&str] = &["jpg", "jpeg"];
pub const RAW_EXTS: &[&str] = &[
    "raf", "nef", "nrw", "cr2", "cr3", "crw", "arw", "srf", "sr2", "dng", "orf", "rw2", "pef",
    "raw", "rwl", "3fr", "fff", "iiq", "x3f", "mrw", "kdc", "dcr", "srw", "erf", "mef", "mos",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Label {
    #[default]
    Unlabeled,
    Pick,
    Reject,
}

/// One photo: a JPEG, a raw, or a paired raw+JPEG sharing a file stem.
#[derive(Clone, Debug)]
pub struct Photo {
    pub stem: String,
    pub jpeg: Option<PathBuf>,
    pub raw: Option<PathBuf>,
    pub label: Label,
}

impl Photo {
    /// File used for display: JPEG when available, else the raw's embedded preview.
    pub fn display_path(&self) -> &Path {
        self.jpeg
            .as_deref()
            .or(self.raw.as_deref())
            .expect("photo has at least one file")
    }

    pub fn files(&self) -> impl Iterator<Item = &Path> {
        self.jpeg
            .iter()
            .chain(self.raw.iter())
            .map(PathBuf::as_path)
    }
}

const LABELS_FILE: &str = ".flowcull.json";

fn ext_lower(path: &Path) -> Option<String> {
    path.extension()
        .map(|e| e.to_string_lossy().to_ascii_lowercase())
}

fn stem_lower(path: &Path) -> Option<String> {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_ascii_lowercase())
}

/// Scan `dir` (non-recursive), pair files by stem and restore saved labels.
pub fn scan(dir: &Path) -> Result<Vec<Photo>> {
    let mut by_stem: BTreeMap<String, Photo> = BTreeMap::new();
    for entry in fs::read_dir(dir).with_context(|| format!("reading {}", dir.display()))? {
        let path = entry?.path();
        let (Some(ext), Some(stem)) = (ext_lower(&path), stem_lower(&path)) else {
            continue;
        };
        // Dot files: our own label file, and macOS `._X.JPG` resource forks on SD cards.
        if stem.starts_with('.') {
            continue;
        }
        let photo = by_stem.entry(stem.clone()).or_insert_with(|| Photo {
            stem,
            jpeg: None,
            raw: None,
            label: Label::Unlabeled,
        });
        if JPEG_EXTS.contains(&ext.as_str()) {
            photo.jpeg = Some(path);
        } else if RAW_EXTS.contains(&ext.as_str()) {
            photo.raw = Some(path);
        }
    }
    let labels = load_labels(dir);
    let photos = by_stem
        .into_values()
        .filter(|p| p.jpeg.is_some() || p.raw.is_some())
        .map(|mut p| {
            p.label = labels.get(&p.stem).copied().unwrap_or_default();
            p
        })
        .collect();
    Ok(photos)
}

fn load_labels(dir: &Path) -> BTreeMap<String, Label> {
    fs::read(dir.join(LABELS_FILE))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .unwrap_or_default()
}

/// Persist non-default labels next to the photos.
pub fn save_labels(dir: &Path, photos: &[Photo]) -> Result<()> {
    let labels: BTreeMap<&str, Label> = photos
        .iter()
        .filter(|p| p.label != Label::Unlabeled)
        .map(|p| (p.stem.as_str(), p.label))
        .collect();
    let path = dir.join(LABELS_FILE);
    if labels.is_empty() {
        let _ = fs::remove_file(&path);
        return Ok(());
    }
    fs::write(&path, serde_json::to_vec_pretty(&labels)?)
        .with_context(|| format!("writing {}", path.display()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pairs_raw_and_jpeg_by_stem_and_roundtrips_labels() {
        let dir = std::env::temp_dir().join(format!("flowcull-test-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        for name in [
            "DSCF0001.RAF",
            "DSCF0001.JPG",
            "DSCF0002.RAF",
            "img.jpeg",
            "notes.txt",
            "._DSCF0001.JPG",
        ] {
            fs::write(dir.join(name), b"").unwrap();
        }

        let mut photos = scan(&dir).unwrap();
        assert_eq!(photos.len(), 3);
        assert_eq!(photos[0].stem, "dscf0001");
        assert!(photos[0].jpeg.is_some() && photos[0].raw.is_some());
        assert!(photos[1].jpeg.is_none() && photos[1].raw.is_some());
        assert!(photos[2].jpeg.is_some() && photos[2].raw.is_none());

        photos[0].label = Label::Pick;
        photos[1].label = Label::Reject;
        save_labels(&dir, &photos).unwrap();
        let reloaded = scan(&dir).unwrap();
        assert_eq!(reloaded[0].label, Label::Pick);
        assert_eq!(reloaded[1].label, Label::Reject);
        assert_eq!(reloaded[2].label, Label::Unlabeled);

        fs::remove_dir_all(&dir).unwrap();
    }
}
