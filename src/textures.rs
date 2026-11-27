use eframe::egui::{self, Color32, ColorImage, CornerRadius, Sense, TextureHandle, TextureOptions, Ui, Vec2};
use std::collections::{HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread;

#[derive(Clone)]
pub struct CachedTexture {
    pub handle: TextureHandle,
    pub size: Vec2,
}

enum DecodeResult {
    Loaded { rel_path: String, image: ColorImage },
    Missing { rel_path: String },
}

pub struct TextureCache {
    assets_root: PathBuf,
    cache: HashMap<String, Option<CachedTexture>>,
    pending: HashSet<String>,
    req_tx: Sender<(String, PathBuf, egui::Context)>,
    res_rx: Receiver<DecodeResult>,
    preloaded_core: bool,
}

impl TextureCache {
    pub fn new(app_root: &Path) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<(String, PathBuf, egui::Context)>();
        let (res_tx, res_rx) = mpsc::channel::<DecodeResult>();

        thread::Builder::new()
            .name("ftl-texture-loader".to_string())
            .spawn(move || {
                while let Ok((rel_path, full_path, ctx)) = req_rx.recv() {
                    let outcome = if full_path.exists() {
                        match image::open(&full_path) {
                            Ok(dyn_img) => {
                                let rgba = dyn_img.to_rgba8();
                                let (w, h) = rgba.dimensions();
                                let color_img = ColorImage::from_rgba_unmultiplied(
                                    [w as usize, h as usize],
                                    rgba.as_raw(),
                                );
                                DecodeResult::Loaded {
                                    rel_path,
                                    image: color_img,
                                }
                            }
                            Err(_) => DecodeResult::Missing { rel_path },
                        }
                    } else {
                        DecodeResult::Missing { rel_path }
                    };
                    let _ = res_tx.send(outcome);
                    ctx.request_repaint();
                }
            })
            .expect("spawn texture loader thread");

        Self {
            assets_root: app_root.join("assets"),
            cache: HashMap::new(),
            pending: HashSet::new(),
            req_tx,
            res_rx,
            preloaded_core: false,
        }
    }

    pub fn clear(&mut self) {
        self.cache.clear();
        self.pending.clear();
        self.preloaded_core = false;
    }

    /// Upload decoded textures from the background worker thread without blocking UI frames.
    pub fn poll_uploads(&mut self, ctx: &egui::Context) {
        if !self.preloaded_core {
            self.preloaded_core = true;
            for core in [
                "ui/custom_background_people.png",
                "ui/button_ship_arrow_on.png",
                "badges/S_Q_on.png",
                "badges/S_Q_off.png",
                "badges/S_F_on.png",
                "badges/S_F_off.png",
                "badges/S_T_on.png",
                "badges/S_T_off.png",
                "badges/S_N_on.png",
                "badges/S_N_off.png",
                "badges/S_C_on.png",
                "badges/S_C_off.png",
                "badges/S_P_on.png",
                "badges/S_P_off.png",
                "badges/S_S_on.png",
                "badges/S_S_off.png",
                "badges/ach_locked.png",
            ] {
                self.enqueue(ctx, core);
            }
        }

        // Upload up to 24 decoded textures per frame so GPU upload never hitches
        let mut uploaded = 0usize;
        while uploaded < 24 {
            match self.res_rx.try_recv() {
                Ok(DecodeResult::Loaded { rel_path, image }) => {
                    let sz = Vec2::new(image.size[0] as f32, image.size[1] as f32);
                    let handle = ctx.load_texture(rel_path.clone(), image, TextureOptions::NEAREST);
                    self.pending.remove(&rel_path);
                    self.cache
                        .insert(rel_path, Some(CachedTexture { handle, size: sz }));
                    uploaded += 1;
                }
                Ok(DecodeResult::Missing { rel_path }) => {
                    self.pending.remove(&rel_path);
                    self.cache.insert(rel_path, None);
                }
                Err(_) => break,
            }
        }
        if !self.pending.is_empty() && uploaded == 24 {
            ctx.request_repaint();
        }
    }

    fn enqueue(&mut self, ctx: &egui::Context, rel_path: &str) {
        if rel_path.is_empty()
            || self.cache.contains_key(rel_path)
            || self.pending.contains(rel_path)
        {
            return;
        }
        let full_path = self.assets_root.join(rel_path.replace('/', "\\"));
        self.pending.insert(rel_path.to_string());
        let _ = self
            .req_tx
            .send((rel_path.to_string(), full_path, ctx.clone()));
    }

    pub fn get(&mut self, ctx: &egui::Context, rel_path: &str) -> Option<CachedTexture> {
        if rel_path.is_empty() {
            return None;
        }
        if let Some(existing) = self.cache.get(rel_path) {
            return existing.clone();
        }
        self.enqueue(ctx, rel_path);
        None
    }

    /// Non-blocking sprite renderer. Only queues a background PNG decode when the
    /// allocated rect is actually inside the visible viewport, keeping huge lists instant.
    pub fn draw_fitted(
        &mut self,
        ui: &mut Ui,
        rel_path: &str,
        max_size: Vec2,
        tint: Color32,
    ) -> Option<egui::Response> {
        if rel_path.is_empty() {
            return None;
        }
        if let Some(cached_opt) = self.cache.get(rel_path) {
            let tex = cached_opt.as_ref()?;
            let fitted = fit_size(tex.size, max_size);
            let img = egui::Image::from_texture((tex.handle.id(), fitted)).tint(tint);
            return Some(ui.add(img));
        }

        // Reserve space immediately so layout stays rock-steady while decoding off-thread
        let (rect, resp) = ui.allocate_exact_size(max_size, Sense::hover());
        if ui.is_rect_visible(rect) {
            self.enqueue(ui.ctx(), rel_path);
            ui.painter().rect_filled(
                rect,
                CornerRadius::same(2),
                Color32::from_rgba_unmultiplied(18, 30, 42, 90),
            );
        }
        Some(resp)
    }
}

pub fn fit_size(orig: Vec2, max: Vec2) -> Vec2 {
    if orig.x <= 0.0 || orig.y <= 0.0 {
        return max;
    }
    let scale = (max.x / orig.x).min(max.y / orig.y);
    Vec2::new((orig.x * scale).max(1.0), (orig.y * scale).max(1.0))
}

pub fn load_window_icon(app_root: &Path) -> Option<egui::IconData> {
    let candidates = [
        app_root.join("assets").join("badges").join("S_T_on.png"),
        app_root.join("assets").join("badges").join("S_F_on.png"),
    ];
    for p in candidates {
        if let Ok(img) = image::open(&p) {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            return Some(egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            });
        }
    }
    None
}
