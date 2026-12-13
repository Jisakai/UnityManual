#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod article;
mod chrome;
mod importer;
mod library;
mod media;
#[cfg(feature = "record-demo")]
#[path = "../tools/record_demo.rs"]
mod record_demo;
mod style;
#[cfg(test)]
mod tests;
use eframe::egui::{self, *};
use library::{EDITIONS, Edition, Entry, HOME, Library, Page};
use media::Media;
use serde::{Deserialize, Serialize};
use std::{
    collections::HashSet,
    path::{Path, PathBuf},
    sync::mpsc,
    time::{Duration, Instant},
};
use style::*;

#[derive(Serialize, Deserialize)]
#[serde(default)]
struct Preferences {
    saved: Vec<Entry>,
    recent: Vec<Entry>,
    size: f32,
    wide: bool,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            saved: vec![],
            recent: vec![],
            size: 17.,
            wide: false,
        }
    }
}
#[derive(Default, Clone, Copy, PartialEq)]
enum Mode {
    #[default]
    Read,
    Saved,
    History,
    Api,
}
type Request = (u64, String, u8, Context);
type Results = (u64, Result<Vec<Entry>, String>);
struct Search {
    input: String,
    filter: u8,
    pending: bool,
    seq: u64,
    scheduled: Option<Instant>,
    hits: Vec<Entry>,
    tx: mpsc::Sender<Request>,
    rx: mpsc::Receiver<Results>,
    error: String,
}
impl Search {
    fn new(path: &Path) -> Self {
        let path = path.to_owned();
        let (tx, jobs) = mpsc::channel::<Request>();
        let (results, rx) = mpsc::channel();
        std::thread::spawn(move || {
            let db = Library::open(path).map_err(|e| e.to_string());
            while let Ok(mut current) = jobs.recv() {
                for newer in jobs.try_iter() {
                    current = newer
                }
                let (seq, q, filter, ctx) = current;
                let rows = match &db {
                    Ok(db) => db.search(&q, filter).map_err(|e| e.to_string()),
                    Err(e) => Err(e.clone()),
                };
                if results.send((seq, rows)).is_err() {
                    break;
                }
                ctx.request_repaint();
            }
        });
        Self {
            input: String::new(),
            filter: 0,
            pending: false,
            seq: 0,
            scheduled: None,
            hits: vec![],
            error: String::new(),
            tx,
            rx,
        }
    }
    fn clear(&mut self) {
        self.input.clear();
        self.seq += 1;
        self.pending = false;
        self.scheduled = None;
        self.hits.clear();
        self.error.clear()
    }
    fn active(&self) -> bool {
        !self.input.trim().is_empty()
    }
    fn changed(&mut self) {
        self.seq += 1;
        self.hits.clear();
        self.error.clear();
        self.pending = self.active();
        self.scheduled = self
            .pending
            .then(|| Instant::now() + Duration::from_millis(105))
    }
    fn update(&mut self, ctx: &Context) {
        if let Some(t) = self.scheduled {
            if t <= Instant::now() {
                self.scheduled = None;
                let _ = self
                    .tx
                    .send((self.seq, self.input.clone(), self.filter, ctx.clone()));
            } else {
                ctx.request_repaint_after(t.saturating_duration_since(Instant::now()));
            }
        }
        for (seq, result) in self.rx.try_iter() {
            if seq == self.seq {
                self.pending = false;
                match result {
                    Ok(hits) => self.hits = hits,
                    Err(e) => self.error = e,
                }
            }
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Backdrop {
    Solid,
    Acrylic,
    Mica,
}

#[cfg(windows)]
fn window_backdrop(cc: &eframe::CreationContext<'_>) -> Backdrop {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    use windows_sys::Win32::{Graphics::Dwm::DwmExtendFrameIntoClientArea, UI::Controls::MARGINS};

    let Ok(handle) = cc.window_handle() else {
        return Backdrop::Solid;
    };
    let RawWindowHandle::Win32(win) = handle.as_raw() else {
        return Backdrop::Solid;
    };
    // Request the material behind the whole client area, not just the native title bar.
    let margins = MARGINS {
        cxLeftWidth: -1,
        cxRightWidth: -1,
        cyTopHeight: -1,
        cyBottomHeight: -1,
    };
    // SAFETY: the borrowed HWND is live on the window thread for this synchronous call.
    if unsafe { DwmExtendFrameIntoClientArea(win.hwnd.get() as _, &margins) } < 0 {
        return Backdrop::Solid;
    }
    if window_vibrancy::apply_acrylic(cc, Some((28, 32, 38, 22))).is_ok() {
        Backdrop::Acrylic
    } else if window_vibrancy::apply_mica(cc, Some(true)).is_ok() {
        Backdrop::Mica
    } else {
        Backdrop::Solid
    }
}

struct Reader {
    db: Library,
    media: Media,
    toc: Vec<Entry>,
    expanded: HashSet<usize>,
    current: Option<usize>,
    ancestors: Vec<usize>,
    follow: bool,
    page: Page,
    offset: f32,
    restore: Option<f32>,
    jump: Option<usize>,
    back: Vec<(String, f32)>,
    forward: Vec<(String, f32)>,
    prefs: Preferences,
    file: Option<PathBuf>,
    search: Search,
    mode: Mode,
    sidebar: bool,
    settings: bool,
    manage: bool,
    backdrop: Backdrop,
    zoom: Option<String>,
    notice: Option<(String, Instant)>,
    go: Option<String>,
}
impl Reader {
    fn new(path: &Path, file: Option<PathBuf>) -> library::Result<Self> {
        let db = Library::open(path)?;
        let page = db.page(HOME)?;
        let toc = db.contents()?;
        let mut prefs: Preferences = file
            .as_ref()
            .and_then(|p| std::fs::read(p).ok())
            .and_then(|b| serde_json::from_slice(&b).ok())
            .unwrap_or_default();
        prefs.size = prefs.size.clamp(14., 23.);
        Ok(Self {
            db,
            media: Media::new(path),
            toc,
            expanded: HashSet::new(),
            current: Some(0),
            ancestors: vec![],
            follow: false,
            page,
            offset: 0.,
            restore: None,
            jump: None,
            back: vec![],
            forward: vec![],
            prefs,
            file,
            search: Search::new(path),
            mode: Mode::Read,
            sidebar: true,
            settings: false,
            manage: false,
            backdrop: Backdrop::Solid,
            zoom: None,
            notice: None,
            go: None,
        })
    }
    fn persist(&self) {
        if let Some(p) = &self.file
            && let Some(dir) = p.parent()
            && std::fs::create_dir_all(dir).is_ok()
            && let Ok(json) = serde_json::to_vec(&self.prefs)
        {
            let tmp = p.with_extension("part");
            if std::fs::write(&tmp, json).is_ok() {
                let _ = std::fs::rename(tmp, p);
            }
        }
    }
    fn notify(&mut self, s: impl Into<String>) {
        self.notice = Some((s.into(), Instant::now() + Duration::from_secs(3)))
    }
    fn saved(&self) -> bool {
        self.prefs.saved.iter().any(|e| e.path == self.page.path)
    }
    fn entry(&self) -> Entry {
        Entry {
            path: self.page.path.clone(),
            title: self.page.title.clone(),
            depth: 0,
        }
    }
    fn toggle_saved(&mut self) {
        if self.saved() {
            self.prefs.saved.retain(|e| e.path != self.page.path);
            self.notify("Bookmark removed")
        } else {
            self.prefs.saved.insert(0, self.entry());
            self.notify("Page bookmarked")
        }
        self.persist()
    }
    fn open(&mut self, target: &str, record: bool) -> library::Result<()> {
        let (path, anchor) = target.split_once('#').unwrap_or((target, ""));
        let path = match path {
            "Manual/ScriptingSection" if self.db.1.id != 20223 => "Manual/scripting",
            "Manual/IL2CPP" if self.db.1.id != 20223 => "Manual/scripting-backends-il2cpp",
            "Manual/urp/universal-render-pipeline" => "Manual/universal-render-pipeline",
            "Manual/index" => HOME,
            _ => path,
        };
        if !path.starts_with("Manual/") && !path.starts_with("ScriptReference/") {
            return Err("Not in this offline edition".into());
        }
        let page = self.db.page(path)?;
        let canonical = page.path.clone();
        let path = canonical.as_str();
        if record && (path != self.page.path || !anchor.is_empty()) {
            self.back.push((self.page.path.clone(), self.offset));
            if self.back.len() > 150 {
                self.back.remove(0);
            }
            self.forward.clear();
        }
        if path != self.page.path {
            self.media.change_page();
        }
        self.page = page;
        self.mode = Mode::Read;
        self.search.clear();
        self.restore = Some(0.);
        self.offset = 0.;
        self.zoom = None;
        self.jump = if anchor.is_empty() {
            None
        } else {
            self.page.blocks.iter().position(|b| {
                b.anchors.iter().any(|a| a.eq_ignore_ascii_case(anchor))
                    || b.kind == "heading" && b.text.eq_ignore_ascii_case(anchor)
            })
        };
        self.current = self.toc.iter().position(|e| e.path == path);
        self.ancestors.clear();
        if let Some(i) = self.current {
            let mut d = self.toc[i].depth;
            for j in (0..i).rev() {
                if d == 0 {
                    break;
                }
                if self.toc[j].depth < d {
                    self.ancestors.push(j);
                    self.expanded.insert(j);
                    d = self.toc[j].depth;
                }
            }
            self.ancestors.reverse();
            self.follow = true;
        }
        if path != HOME {
            self.prefs.recent.retain(|v| v.path != path);
            self.prefs.recent.insert(0, self.entry());
            self.prefs.recent.truncate(50);
        }
        Ok(())
    }
    fn travel(&mut self, next: bool) {
        if self.search.active() || self.mode != Mode::Read {
            self.mode = Mode::Read;
            self.search.clear();
            return;
        }
        let step = if next {
            self.forward.pop()
        } else {
            self.back.pop()
        };
        if let Some((path, y)) = step {
            let prior = (self.page.path.clone(), self.offset);
            if self.open(&path, false).is_ok() {
                self.restore = Some(y);
                if next {
                    self.back.push(prior)
                } else {
                    self.forward.push(prior)
                }
            }
        }
    }
    fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        self.media.drain(&ctx);
        self.shortcuts(&ctx);
        // Each pane tints the backdrop once. A full-window fill underneath would
        // raise the reading pane's opacity from 72% to 88% before Windows blur.
        self.top(ui);
        self.search.update(&ctx);
        if self.sidebar {
            self.navigation(ui);
        }
        if self.mode == Mode::Read
            && !self.search.active()
            && ui.available_width() > 1010.
            && self.page.path != HOME
            && !self.prefs.wide
        {
            self.outline(ui);
        }
        CentralPanel::default()
            .frame(Frame::NONE.fill(EDITOR))
            .show(ui, |ui| {
                if self.search.active() || self.mode != Mode::Read {
                    self.list(ui)
                } else {
                    self.read(ui)
                }
            });
        self.dialogs(&ctx);
        if let Some(t) = self.go.take() {
            if t.starts_with("https://") || t.starts_with("http://") {
                ctx.copy_text(t);
                self.notify("External link copied. This reader stays offline.")
            } else if self.open(&t, true).is_err() {
                self.notify("This link isn't in Unity's offline edition.")
            }
            ctx.request_repaint();
        }
        if let Some((message, until)) = &self.notice {
            if *until > Instant::now() {
                Area::new(Id::unique("notice"))
                    .order(Order::Foreground)
                    .anchor(Align2::CENTER_BOTTOM, vec2(0., -26.))
                    .show(&ctx, |ui| {
                        card()
                            .inner_margin(Margin::symmetric(18, 10))
                            .show(ui, |ui| {
                                ui.label(txt(message, 14., WHITE));
                            });
                    });
                ctx.request_repaint_after(until.saturating_duration_since(Instant::now()));
            } else {
                self.notice = None
            }
        }
    }
}
struct Shell {
    folder: PathBuf,
    config: Option<PathBuf>,
    backdrop: Backdrop,
    reader: Option<Reader>,
    manager: Option<importer::Manager>,
    owner: isize,
    capture: Option<PathBuf>,
    frames: u32,
}
impl Shell {
    fn new(
        folder: PathBuf,
        config: Option<PathBuf>,
        backdrop: Backdrop,
        capture: Option<PathBuf>,
    ) -> Self {
        Self {
            folder,
            config,
            backdrop,
            reader: None,
            manager: None,
            owner: 0,
            capture,
            frames: 0,
        }
    }
    fn manage(&mut self, ctx: &Context, version: Edition, zip: Option<PathBuf>, error: String) {
        let mut manager = importer::Manager::new(self.folder.clone(), version);
        manager.owner = self.owner;
        if zip.is_some() {
            manager.zip = zip;
        }
        manager.error = error;
        self.manager = Some(manager);
        ctx.send_viewport_cmd(ViewportCommand::Title(
            "Unity Manual  |  Offline library".into(),
        ));
        ctx.request_repaint();
    }
    fn switch(&mut self, ctx: &Context, v: Edition) -> library::Result<()> {
        if self.reader.as_ref().map(|r| r.db.1) != Some(v) {
            let path = self.folder.join(v.filename());
            let mut new = Reader::new(&path, self.config.as_ref().map(|d| d.join(v.config())))?;
            new.backdrop = self.backdrop;
            if let Some(old) = &self.reader {
                old.persist();
            }
            self.reader = Some(new);
            if let Some(d) = &self.config
                && std::fs::create_dir_all(d).is_ok()
            {
                let _ = std::fs::write(d.join("edition.txt"), v.name);
            }
        }
        self.manager = None;
        ctx.send_viewport_cmd(ViewportCommand::Title(v.title()));
        ctx.request_repaint();
        Ok(())
    }
    fn draw(&mut self, ui: &mut Ui) {
        let ctx = ui.ctx().clone();
        if let Some(manager) = &mut self.manager {
            let active = self.reader.as_ref().map(|r| r.db.1);
            if let Some(v) = manager.draw(ui, active)
                && let Err(e) = self.switch(&ctx, v)
            {
                let file = v.filename();
                self.manage(
                    &ctx,
                    v,
                    None,
                    format!("Could not open {file}: {e} Move the file aside to import again."),
                );
            }
        } else if let Some(r) = &mut self.reader {
            r.draw(ui);
            if std::mem::take(&mut r.manage) {
                let v = r.db.1;
                self.manage(&ctx, v, None, String::new());
            }
        }
    }
}
impl eframe::App for Shell {
    fn logic(&mut self, ctx: &Context, _: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().minimized == Some(true))
            && let Some(r) = &mut self.reader
        {
            r.media.change_page();
        }
    }
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        if self.backdrop == Backdrop::Solid {
            Rgba::from(Color32::from_rgb(0x1c, 0x20, 0x26)).to_array()
        } else {
            [0.; 4]
        }
    }
    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        self.draw(ui);
        if self.capture.is_some() {
            self.frames += 1;
            let ctx = ui.ctx().clone();
            if self.frames > 6
                && (self.manager.is_some()
                    || self
                        .reader
                        .as_ref()
                        .is_some_and(|r| r.media.idle() && !r.search.pending))
            {
                let path = self.capture.take().unwrap();
                let end = ctx.clone();
                ctx.request_screenshot(move |im| {
                    let pixels = im
                        .pixels()
                        .iter()
                        .flat_map(|p| p.to_array())
                        .collect::<Vec<_>>();
                    let _ = image::save_buffer(
                        &path,
                        &pixels,
                        im.resolution()[0] as u32,
                        im.resolution()[1] as u32,
                        image::ColorType::Rgba8,
                    );
                    end.send_viewport_cmd(ViewportCommand::Close);
                });
            }
            ctx.request_repaint_after(Duration::from_millis(50));
        }
    }
    fn on_exit(&mut self, _: Option<&eframe::glow::Context>) {
        if let Some(r) = &self.reader {
            r.persist();
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "record-demo")]
    if let Some(out) = std::env::var_os("UNITY_READER_DEMO") {
        return record_demo::run(out.into());
    }
    let folder = std::env::current_exe()?.parent().unwrap().to_path_buf();
    let capture = std::env::var_os("UNITY_READER_PREVIEW").map(PathBuf::from);
    let config = std::env::var_os("LOCALAPPDATA")
        .map(|p| PathBuf::from(p).join("UnityManual"))
        .filter(|_| capture.is_none());
    let last = config
        .as_ref()
        .and_then(|p| std::fs::read_to_string(p.join("edition.txt")).ok());
    let mut version = importer::preferred(&folder, last.as_deref());
    let mut manage = false;
    let mut zip = None;
    let mut target = None;
    let mut args = std::env::args_os().skip(1);
    while let Some(arg) = args.next() {
        let s = arg.to_string_lossy();
        if s == "--import" {
            manage = true;
        } else if s == "--version" || s.starts_with("--version=") {
            let v = s
                .strip_prefix("--version=")
                .map(String::from)
                .or_else(|| args.next()?.into_string().ok());
            if let Some(choice) = v.as_deref().and_then(importer::edition) {
                version = choice;
            } else {
                manage = true;
            }
        } else if s.to_ascii_lowercase().ends_with(".zip") {
            zip = Some(PathBuf::from(arg));
            manage = true;
        } else {
            target = Some(s.into_owned());
        }
    }
    manage |= !folder.join(version.filename()).is_file();
    let icon = image::load_from_memory(include_bytes!("../assets/icon.png"))
        .unwrap()
        .to_rgba8();
    let viewport = ViewportBuilder::default()
        .with_inner_size(if manage { [920., 600.] } else { [1300., 840.] })
        .with_min_inner_size([720., 500.])
        .with_active(capture.is_none())
        .with_drag_and_drop(true)
        .with_transparent(true)
        .with_icon(IconData {
            width: icon.width(),
            height: icon.height(),
            rgba: icon.into_raw(),
        });
    let options = eframe::NativeOptions {
        viewport,
        centered: true,
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    let title = if manage {
        "Unity Manual  |  Offline library".to_owned()
    } else {
        version.title()
    };
    eframe::run_native(
        &title,
        options,
        Box::new(move |cc| {
            let ctx = &cc.egui_ctx;
            style::setup(ctx);
            ctx.send_viewport_cmd(ViewportCommand::SetTheme(egui::SystemTheme::Dark));
            #[cfg(windows)]
            let backdrop = window_backdrop(cc);
            #[cfg(not(windows))]
            let backdrop = Backdrop::Solid;
            let mut app = Shell::new(folder, config, backdrop, capture);
            #[cfg(windows)]
            {
                use raw_window_handle::{HasWindowHandle, RawWindowHandle};
                if let Ok(handle) = cc.window_handle()
                    && let RawWindowHandle::Win32(win) = handle.as_raw()
                {
                    app.owner = win.hwnd.get();
                }
            }
            if manage {
                app.manage(ctx, version, zip, String::new());
            } else if let Err(e) = app.switch(ctx, version) {
                app.manage(
                    ctx,
                    version,
                    None,
                    format!(
                        "Unable to open {}: {e} Move the file aside to import again.",
                        version.filename()
                    ),
                );
            } else if let (Some(arg), Some(reader)) = (target, app.reader.as_mut()) {
                if let Some(q) = arg.strip_prefix("--search=") {
                    reader.search.input = q.into();
                    reader.search.changed()
                } else if arg == "--settings" {
                    reader.settings = true;
                } else if reader.open(&arg, false).is_err() {
                    reader.notify("Page not available offline")
                }
            }
            Ok(Box::new(app))
        }),
    )?;
    Ok(())
}
