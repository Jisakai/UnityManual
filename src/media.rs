use crate::library::Library;
use eframe::egui::{ColorImage, Context, TextureHandle, TextureOptions, Vec2, vec2};
use std::{
    collections::{HashMap, HashSet, VecDeque},
    path::Path,
    sync::mpsc::{self, Receiver, Sender},
};

// Only decode pictures intersecting the viewport. The UI never waits for PNG or JPEG compression.
type Decoded = (String, Option<ColorImage>);
type Job = (String, Context);
pub struct Media {
    queue: Sender<Job>,
    ready: Receiver<Decoded>,
    waiting: HashSet<String>,
    sizes: HashMap<String, Option<Vec2>>,
    textures: VecDeque<(String, TextureHandle)>,
    bytes: usize,
}
fn decode(b: &[u8]) -> Option<ColorImage> {
    let mut im = image::load_from_memory(b).ok()?;
    if im.width() > 2048 || im.height() > 2048 {
        im = im.thumbnail(2048, 2048)
    }
    if let Some(rgb) = im.as_rgb8() {
        return Some(ColorImage::from_rgb(
            [rgb.width() as _, rgb.height() as _],
            rgb.as_raw(),
        ));
    }
    let im = im.into_rgba8();
    Some(ColorImage::from_rgba_unmultiplied(
        [im.width() as _, im.height() as _],
        im.as_raw(),
    ))
}
impl Media {
    pub fn new(path: &Path) -> Self {
        let (queue, jobs) = mpsc::channel::<Job>();
        let (out, ready) = mpsc::sync_channel::<Decoded>(1);
        let path = path.to_owned();
        std::thread::spawn(move || {
            let db = Library::open(path).ok();
            while let Ok((key, ctx)) = jobs.recv() {
                let pixels = match key.as_str() {
                    "#cover" => decode(include_bytes!("../assets/folio.jpg")),
                    "#app" => decode(include_bytes!("../assets/icon.png")),
                    _ => db
                        .as_ref()
                        .and_then(|db| db.image(&key).ok())
                        .and_then(|b| decode(&b)),
                };
                if out.send((key, pixels)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self {
            queue,
            ready,
            waiting: HashSet::new(),
            sizes: HashMap::new(),
            textures: VecDeque::new(),
            bytes: 0,
        }
    }
    pub fn size(&mut self, db: &Library, key: &str) -> Option<Vec2> {
        if let Some(size) = self.sizes.get(key) {
            return *size;
        }
        let size = db
            .dimensions(key)
            .ok()
            .map(|(w, h)| vec2(w as f32, h as f32));
        self.sizes.insert(key.to_owned(), size);
        size
    }
    pub fn drain(&mut self, ctx: &Context) {
        while let Ok((key, pixels)) = self.ready.try_recv() {
            self.waiting.remove(&key);
            if let Some(pixels) = pixels {
                let texture = ctx.load_texture(&key, pixels, TextureOptions::LINEAR);
                self.bytes += texture.byte_size();
                self.textures.push_back((key, texture));
                while self.bytes > 20 * 1024 * 1024 && self.textures.len() > 1 {
                    if let Some((_, old)) = self.textures.pop_front() {
                        self.bytes -= old.byte_size();
                    }
                }
            } else {
                self.sizes.insert(key, None);
            }
        }
    }
    pub fn get(&mut self, ctx: &Context, key: &str) -> Option<TextureHandle> {
        if let Some(i) = self.textures.iter().position(|(k, _)| k == key) {
            let item = self.textures.remove(i)?;
            let tex = item.1.clone();
            self.textures.push_back(item);
            return Some(tex);
        }
        if !self.waiting.contains(key)
            && !matches!(self.sizes.get(key), Some(None))
            && self.waiting.len() < 2
        {
            self.waiting.insert(key.to_owned());
            let _ = self.queue.send((key.to_owned(), ctx.clone()));
        }
        None
    }
    // Navigation history stores only paths + offsets. Release large off-page textures.
    pub fn change_page(&mut self) {
        self.textures.retain(|(k, _)| k == "#app");
        self.bytes = self.textures.iter().map(|(_, tex)| tex.byte_size()).sum();
        self.sizes.clear();
    }
    pub fn idle(&self) -> bool {
        self.waiting.is_empty()
    }
}
