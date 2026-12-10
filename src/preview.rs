use egui::{ColorImage, Context, TextureHandle, TextureOptions};
use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};

use crate::fs_engine::FileKind;

pub enum PreviewContent {
    Loading,
    Image {
        texture: TextureHandle,
        orig_w: u32,
        orig_h: u32,
    },
    Text {
        content: String,
        truncated: bool,
    },
    MetadataOnly,
    Error(String),
}

struct ThumbResult {
    path: PathBuf,
    image: Option<ColorImage>,
}

struct QuickLookResult {
    path: PathBuf,
    image: Option<(ColorImage, u32, u32)>,
    text: Option<(String, bool)>,
    error: Option<String>,
}

/// Async cache for grid thumbnails and Quick Look full previews.
pub struct PreviewManager {
    thumbs: HashMap<PathBuf, Option<TextureHandle>>,
    thumbs_in_flight: HashSet<PathBuf>,
    thumb_tx: Sender<ThumbResult>,
    thumb_rx: Receiver<ThumbResult>,

    ql_path: Option<PathBuf>,
    ql_content: PreviewContent,
    ql_tx: Sender<QuickLookResult>,
    ql_rx: Receiver<QuickLookResult>,
}

impl PreviewManager {
    pub fn new() -> Self {
        let (thumb_tx, thumb_rx) = mpsc::channel();
        let (ql_tx, ql_rx) = mpsc::channel();
        Self {
            thumbs: HashMap::new(),
            thumbs_in_flight: HashSet::new(),
            thumb_tx,
            thumb_rx,
            ql_path: None,
            ql_content: PreviewContent::MetadataOnly,
            ql_tx,
            ql_rx,
        }
    }

    pub fn poll(&mut self, ctx: &Context) {
        while let Ok(res) = self.thumb_rx.try_recv() {
            self.thumbs_in_flight.remove(&res.path);
            let tex = res.image.map(|img| {
                ctx.load_texture(
                    format!("thumb:{}", res.path.display()),
                    img,
                    TextureOptions::LINEAR,
                )
            });
            // Cap thumbnail cache to keep RAM ultra low
            if self.thumbs.len() > 220 {
                self.thumbs.clear();
            }
            self.thumbs.insert(res.path, tex);
        }

        while let Ok(res) = self.ql_rx.try_recv() {
            if self.ql_path.as_ref() != Some(&res.path) {
                continue;
            }
            if let Some(err) = res.error {
                self.ql_content = PreviewContent::Error(err);
            } else if let Some((img, orig_w, orig_h)) = res.image {
                let texture = ctx.load_texture(
                    format!("ql:{}", res.path.display()),
                    img,
                    TextureOptions::LINEAR,
                );
                self.ql_content = PreviewContent::Image {
                    texture,
                    orig_w,
                    orig_h,
                };
            } else if let Some((content, truncated)) = res.text {
                self.ql_content = PreviewContent::Text { content, truncated };
            } else {
                self.ql_content = PreviewContent::MetadataOnly;
            }
        }
    }

    pub fn get_or_request_thumbnail(&mut self, path: &Path, ctx: &Context) -> Option<&TextureHandle> {
        if let Some(entry) = self.thumbs.get(path) {
            return entry.as_ref();
        }
        if !self.thumbs_in_flight.contains(path) && self.thumbs_in_flight.len() < 12 {
            let p = path.to_path_buf();
            self.thumbs_in_flight.insert(p.clone());
            let tx = self.thumb_tx.clone();
            let ctx = ctx.clone();

            std::thread::spawn(move || {
                let image = load_resized_color_image(&p, 128, 128).map(|(c, _, _)| c);
                let _ = tx.send(ThumbResult { path: p, image });
                ctx.request_repaint();
            });
        }
        None
    }

    pub fn request_quicklook(&mut self, path: &Path, kind: FileKind, ctx: &Context) {
        if self.ql_path.as_deref() == Some(path) {
            return;
        }
        self.ql_path = Some(path.to_path_buf());

        if kind == FileKind::Image {
            self.ql_content = PreviewContent::Loading;
            let p = path.to_path_buf();
            let tx = self.ql_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let res = match load_resized_color_image(&p, 1024, 768) {
                    Some((img, w, h)) => QuickLookResult {
                        path: p,
                        image: Some((img, w, h)),
                        text: None,
                        error: None,
                    },
                    None => QuickLookResult {
                        path: p,
                        image: None,
                        text: None,
                        error: Some("Não foi possível decodificar a imagem.".into()),
                    },
                };
                let _ = tx.send(res);
                ctx.request_repaint();
            });
        } else if kind.is_text_previewable(path) {
            self.ql_content = PreviewContent::Loading;
            let p = path.to_path_buf();
            let tx = self.ql_tx.clone();
            let ctx = ctx.clone();
            std::thread::spawn(move || {
                let res = match read_text_preview(&p, 64 * 1024) {
                    Ok((content, truncated)) => QuickLookResult {
                        path: p,
                        image: None,
                        text: Some((content, truncated)),
                        error: None,
                    },
                    Err(e) => QuickLookResult {
                        path: p,
                        image: None,
                        text: None,
                        error: Some(e),
                    },
                };
                let _ = tx.send(res);
                ctx.request_repaint();
            });
        } else {
            self.ql_content = PreviewContent::MetadataOnly;
        }
    }

    pub fn clear_quicklook(&mut self) {
        self.ql_path = None;
        self.ql_content = PreviewContent::MetadataOnly;
    }

    pub fn quicklook_content(&self) -> &PreviewContent {
        &self.ql_content
    }
}

fn load_resized_color_image(path: &Path, max_w: u32, max_h: u32) -> Option<(ColorImage, u32, u32)> {
    // Skip very large images (> 25 MB) for safety
    if let Ok(meta) = fs::metadata(path) {
        if meta.len() > 25 * 1024 * 1024 {
            return None;
        }
    }
    let img = image::open(path).ok()?;
    let orig_w = img.width();
    let orig_h = img.height();
    let resized = if orig_w > max_w || orig_h > max_h {
        img.thumbnail(max_w, max_h)
    } else {
        img
    };
    let rgba = resized.to_rgba8();
    let size = [rgba.width() as usize, rgba.height() as usize];
    Some((ColorImage::from_rgba_unmultiplied(size, rgba.as_raw()), orig_w, orig_h))
}

fn read_text_preview(path: &Path, max_bytes: usize) -> Result<(String, bool), String> {
    use std::io::Read;
    let mut file = fs::File::open(path).map_err(|e| format!("Erro ao ler arquivo: {}", e))?;
    let mut buf = vec![0u8; max_bytes + 1];
    let n = file
        .read(&mut buf)
        .map_err(|e| format!("Erro ao ler arquivo: {}", e))?;
    let truncated = n > max_bytes;
    let slice = &buf[..n.min(max_bytes)];
    let text = String::from_utf8_lossy(slice).to_string();
    Ok((text, truncated))
}
