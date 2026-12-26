//! Off-thread thumbnail generation into machine-local cache so live outputs never stall.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Sender};
use std::sync::{Arc, RwLock};
use std::thread::{self, JoinHandle};

use image::imageops::FilterType;
use image::{ImageBuffer, Rgba};
use souffleur_core::invariant;

use crate::library::{classify_extension, MediaKind};

/// Target dimensions for generated thumbnails.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct ThumbnailSpec {
    pub width: u32,
    pub height: u32,
}

impl Default for ThumbnailSpec {
    fn default() -> Self {
        Self {
            width: 160,
            height: 90,
        }
    }
}

/// Cached thumbnail status for a media file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ThumbnailRecord {
    pub source_path: PathBuf,
    pub cache_path: PathBuf,
    pub width: u32,
    pub height: u32,
    pub ready: bool,
    pub used_fallback: bool,
}

struct ThumbnailJob {
    source_path: PathBuf,
    spec: ThumbnailSpec,
}

/// Asynchronous off-thread thumbnail generator writing PNG thumbnails into `cache_dir`.
pub struct ThumbnailService {
    cache_dir: PathBuf,
    records: Arc<RwLock<BTreeMap<PathBuf, ThumbnailRecord>>>,
    tx: Option<Sender<ThumbnailJob>>,
    worker: Option<JoinHandle<()>>,
}

impl ThumbnailService {
    /// Spawns a dedicated background worker thread writing thumbnails into `cache_dir`.
    pub fn new(cache_dir: impl Into<PathBuf>) -> Self {
        let cache_dir = cache_dir.into();
        let _ = fs::create_dir_all(&cache_dir);
        let records = Arc::new(RwLock::new(BTreeMap::new()));
        let (tx, rx) = mpsc::channel::<ThumbnailJob>();

        let worker_cache = cache_dir.clone();
        let worker_records = Arc::clone(&records);
        let worker = thread::spawn(move || {
            while let Ok(job) = rx.recv() {
                let record = process_thumbnail_job(&worker_cache, &job.source_path, job.spec);
                match worker_records.write() {
                    Ok(mut map) => {
                        map.insert(job.source_path, record);
                    }
                    Err(poisoned) => {
                        invariant!(false, "ThumbnailService lock poisoned");
                        poisoned.into_inner().insert(job.source_path, record);
                    }
                }
            }
        });

        Self {
            cache_dir,
            records,
            tx: Some(tx),
            worker: Some(worker),
        }
    }

    /// Enqueues a non-blocking thumbnail generation request for `source_path`.
    pub fn request(&self, source_path: impl Into<PathBuf>, spec: ThumbnailSpec) {
        let path = source_path.into();
        if let Some(tx) = &self.tx {
            let _ = tx.send(ThumbnailJob {
                source_path: path,
                spec,
            });
        }
    }

    /// Returns the thumbnail record for `source_path` if ready.
    pub fn get(&self, source_path: &Path) -> Option<ThumbnailRecord> {
        match self.records.read() {
            Ok(map) => map.get(source_path).cloned(),
            Err(poisoned) => {
                invariant!(false, "ThumbnailService lock poisoned");
                poisoned.into_inner().get(source_path).cloned()
            }
        }
    }

    /// Returns the machine-local cache directory path.
    pub fn cache_dir(&self) -> &Path {
        &self.cache_dir
    }
}

impl Drop for ThumbnailService {
    fn drop(&mut self) {
        self.tx.take();
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

fn process_thumbnail_job(
    cache_dir: &Path,
    source_path: &Path,
    spec: ThumbnailSpec,
) -> ThumbnailRecord {
    let w = spec.width.clamp(16, 1024);
    let h = spec.height.clamp(16, 1024);
    let hash = stable_path_hash(source_path);
    let cache_path = cache_dir.join(format!("thumb_{hash:016x}_{w}x{h}.png"));

    let ext = source_path
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("");
    let is_image = matches!(classify_extension(ext), Some(MediaKind::Image));

    let mut used_fallback = false;
    let img_result = if is_image {
        image::open(source_path).map(|img| img.resize_exact(w, h, FilterType::Triangle).to_rgba8())
    } else {
        Err(image::ImageError::Unsupported(
            image::error::UnsupportedError::from_format_and_kind(
                image::error::ImageFormatHint::Unknown,
                image::error::UnsupportedErrorKind::GenericFeature(
                    "video/placeholder thumbnail".to_string(),
                ),
            ),
        ))
    };

    let rgba = match img_result {
        Ok(buf) => buf,
        Err(_) => {
            used_fallback = true;
            build_fallback_thumbnail(w, h, is_image)
        }
    };

    let ready = fs::create_dir_all(cache_dir).is_ok() && rgba.save(&cache_path).is_ok();

    ThumbnailRecord {
        source_path: source_path.to_path_buf(),
        cache_path,
        width: w,
        height: h,
        ready,
        used_fallback,
    }
}

fn build_fallback_thumbnail(w: u32, h: u32, is_image: bool) -> ImageBuffer<Rgba<u8>, Vec<u8>> {
    let (r, g, b) = if is_image {
        (51, 65, 85)
    } else {
        (30, 58, 138)
    };
    ImageBuffer::from_pixel(w, h, Rgba([r, g, b, 255]))
}

fn stable_path_hash(path: &Path) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in path.to_string_lossy().as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0100_0000_01b3);
    }
    hash
}
