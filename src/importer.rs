//! The UI lives in the reader. Only the one-shot indexing job runs out of process.
use super::*;
use fastframe_ui::Button as Btn;
use std::{
    fs,
    process::{Child, Command},
    time::{SystemTime, UNIX_EPOCH},
};

pub fn edition(name: &str) -> Option<Edition> {
    EDITIONS.iter().copied().find(|v| v.name == name)
}

pub fn preferred(folder: &Path, last: Option<&str>) -> Edition {
    let installed = |v: &Edition| folder.join(v.filename()).is_file();
    last.and_then(edition)
        .filter(installed)
        .or_else(|| EDITIONS.iter().copied().find(installed))
        .unwrap_or_else(|| edition("6.5").unwrap())
}

pub fn progress(line: &str) -> (String, Option<f32>) {
    let mut parts = line.split_whitespace();
    if let (Some(stage), Some(done), Some(total)) = (parts.next(), parts.next(), parts.next())
        && let (Ok(n), Ok(t)) = (done.parse::<u64>(), total.parse::<u64>())
        && t > 0
        && n <= t
    {
        let label = match stage {
            "Download" => format!(
                "Downloading from Unity   ·   {} of {} MB",
                n / 1_000_000,
                t.div_ceil(1_000_000)
            ),
            "Pages" => format!("Indexing pages   ·   {n} of {t}"),
            "Images" => format!("Importing images   ·   {n} of {t}"),
            "Optimize" => format!("Optimizing images   ·   {n} of {t}"),
            _ => return ("Preparing library…".into(), None),
        };
        return (label, Some(n as f32 / t as f32));
    }
    let label = match line {
        "Connecting to Unity..."
        | "Verifying the original ZIP..."
        | "Building search index..."
        | "Optimizing images..."
        | "Checking the library..."
        | "Installing library..." => line,
        "Ready." => "Opening library…",
        _ => "Preparing library…",
    };
    (label.to_owned(), None)
}

struct Job {
    child: Child,
    log: PathBuf,
    cancelling: bool,
}
impl Job {
    fn start(folder: &Path, version: Edition, source: Option<&Path>) -> std::io::Result<Self> {
        let id = format!(
            "{}{}",
            std::process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default()
                .as_nanos()
        );
        let log = folder.join(format!(".import-{id}.log"));
        let mut worker = Command::new(folder.join("Import Manual.exe"));
        worker
            .current_dir(folder)
            .args(["--job", &id, "--version", version.name]);
        if let Some(path) = source {
            worker.arg(path);
        } else {
            worker.arg("--download");
        }
        Ok(Self {
            child: worker.spawn()?,
            log,
            cancelling: false,
        })
    }
    fn cancel(&mut self) -> std::io::Result<()> {
        if !self.cancelling {
            fs::File::create_new(self.log.with_extension("cancel"))?;
            self.cancelling = true;
        }
        Ok(())
    }
}

#[cfg(windows)]
fn browse(owner: isize) -> std::io::Result<Option<PathBuf>> {
    use std::{ffi::OsString, os::windows::ffi::OsStringExt};
    use windows_sys::Win32::UI::Controls::Dialogs::*;
    let mut file = vec![0u16; 32768];
    let filter: Vec<u16> = "Unity documentation (*.zip)\0*.zip\0\0"
        .encode_utf16()
        .collect();
    let mut dialog = OPENFILENAMEW {
        lStructSize: std::mem::size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner as _,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_NOCHANGEDIR | OFN_HIDEREADONLY,
        ..Default::default()
    };
    // SAFETY: modal on the window thread; both UTF-16 buffers live through the call.
    if unsafe { GetOpenFileNameW(&mut dialog) } == 0 {
        // SAFETY: the last dialog error is thread-local. Zero indicates Cancel.
        let code = unsafe { CommDlgExtendedError() };
        if code == 0 {
            return Ok(None);
        }
        return Err(std::io::Error::other(format!(
            "File picker error {code}. Drop the ZIP here instead."
        )));
    }
    let end = file.iter().position(|&ch| ch == 0).unwrap_or(file.len());
    Ok(Some(OsString::from_wide(&file[..end]).into()))
}
#[cfg(not(windows))]
fn browse(_: isize) -> std::io::Result<Option<PathBuf>> {
    Err(std::io::Error::other("Drop the ZIP here instead."))
}

pub struct Manager {
    folder: PathBuf,
    pub selected: Edition,
    pub installed: HashSet<u32>,
    pub zip: Option<PathBuf>,
    pub error: String,
    pub owner: isize,
    job: Option<Job>,
    phase: (String, Option<f32>),
    close_after: bool,
    logo: Option<TextureHandle>,
}
impl Manager {
    pub fn new(folder: PathBuf, selected: Edition) -> Self {
        let local = folder.join("UnityDocumentation.zip");
        let mut this = Self {
            folder,
            selected,
            installed: HashSet::new(),
            zip: local.is_file().then_some(local),
            error: String::new(),
            owner: 0,
            job: None,
            phase: Default::default(),
            close_after: false,
            logo: None,
        };
        this.refresh();
        this
    }
    pub fn refresh(&mut self) {
        self.installed = EDITIONS
            .iter()
            .filter(|v| self.folder.join(v.filename()).is_file())
            .map(|v| v.id)
            .collect();
    }
    fn start(&mut self, local: bool) {
        if self.job.is_some() {
            return;
        }
        self.error.clear();
        let src = if local {
            let Some(path) = self.zip.as_deref() else {
                return;
            };
            Some(path)
        } else {
            None
        };
        match Job::start(&self.folder, self.selected, src) {
            Ok(job) => {
                self.phase = ("Starting importer…".into(), None);
                self.job = Some(job);
            }
            Err(e) => {
                self.error = format!(
                    "Could not start Import Manual.exe. Extract both apps into a writable folder. {e}"
                )
            }
        }
    }
    fn poll(&mut self, ctx: &Context) -> bool {
        let Some(job) = &mut self.job else {
            return false;
        };
        ctx.request_repaint_after(Duration::from_millis(180));
        if ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(ViewportCommand::CancelClose);
            self.close_after = true;
            if let Err(e) = job.cancel() {
                self.error = e.to_string();
            }
        }
        let state = job.child.try_wait();
        let latest = fs::read_to_string(&job.log).unwrap_or_default();
        let line = latest.lines().last().unwrap_or("");
        let result = match state {
            Ok(Some(status)) => status,
            Ok(None) => {
                if !line.is_empty() {
                    self.phase = progress(line);
                }
                return false;
            }
            Err(e) => {
                self.error = format!("Could not check import: {e}");
                return false;
            }
        };
        let _ = fs::remove_file(&job.log);
        if job.cancelling {
            let _ = fs::remove_file(job.log.with_extension("cancel"));
        }
        self.job = None;
        self.refresh();
        if self.close_after {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return false;
        }
        if result.success() && self.installed.contains(&self.selected.id) {
            return true;
        }
        self.error = line
            .strip_prefix("Error: ")
            .unwrap_or("Import failed. Check that the folder is writable and has 2 GB free.")
            .to_owned();
        false
    }
    fn status(&mut self, ui: &mut Ui) {
        let Some(job) = &mut self.job else { return };
        let (label, value) = &self.phase;
        ui.horizontal(|ui| {
            if value.is_none() || job.cancelling {
                ui.add(Spinner::new().size(17.).color(ACCENT));
            }
            ui.label(txt(
                if job.cancelling {
                    "Cancelling… Waiting for cleanup."
                } else {
                    label
                },
                15.,
                WHITE,
            ));
        });
        if let Some(frac) = value {
            ui.add_space(7.);
            ui.add(
                ProgressBar::new(*frac)
                    .desired_width(ui.available_width())
                    .desired_height(7.)
                    .fill(ACCENT),
            );
        }
        ui.add_space(14.);
        if !job.cancelling
            && ui.add(Btn::ghost("Cancel import")).clicked()
            && let Err(e) = job.cancel()
        {
            self.error = e.to_string();
        }
    }
    fn sources(&mut self, ui: &mut Ui) {
        let v = self.selected;
        ui.label(txt(
            &format!("Download from Unity   ·   about {} MB", v.mb),
            15.,
            WHITE,
        ));
        ui.add_space(6.);
        if ui
            .add(Btn::primary(format!("Download Unity {} docs", v.name)))
            .clicked()
        {
            self.start(false);
            return;
        }
        ui.add_space(16.);
        rule(ui);
        ui.add_space(14.);
        ui.label(txt("Already have the English ZIP?", 15., WHITE));
        ui.label(txt(
            "Choose or drop the original UnityDocumentation.zip to import offline.",
            14.,
            MUTED,
        ));
        ui.add_space(6.);
        if let Some(zip) = self.zip.as_ref() {
            ui.add(
                Label::new(txt(
                    &zip.file_name().unwrap_or_default().to_string_lossy(),
                    14.,
                    ACCENT,
                ))
                .truncate(),
            )
            .on_hover_text(zip.display().to_string());
        }
        ui.horizontal_wrapped(|ui| {
            if self.zip.is_some() && ui.add(Btn::primary("Import ZIP")).clicked() {
                self.start(true);
            }
            if ui.add(Btn::ghost("Choose ZIP…")).clicked() {
                match browse(self.owner) {
                    Ok(Some(path)) => {
                        self.zip = Some(path);
                        self.error.clear();
                    }
                    Err(e) => self.error = e.to_string(),
                    _ => (),
                }
            }
        });
        ui.add_space(12.);
        ui.label(txt(
            "Allow 2 GB for setup. Each version stays in its own file beside the app.",
            13.,
            MUTED,
        ));
    }
    pub fn draw(&mut self, ui: &mut Ui, active: Option<Edition>) -> Option<Edition> {
        let ctx = ui.ctx().clone();
        if self.poll(&ctx) {
            return Some(self.selected);
        }
        let idle = self.job.is_none();
        let mut open = None;
        if idle {
            if self.close_after || ctx.input(|i| i.viewport().close_requested()) {
                return None;
            }
            if ctx.input(|i| i.key_pressed(Key::Escape)) {
                return active;
            }
            if let Some(path) =
                ctx.input(|i| i.raw.dropped_files.first().map(|d| d.path().to_owned()))
            {
                self.zip = Some(path);
                self.error.clear();
            }
        }
        Panel::top("library-toolbar")
            .exact_size(62.)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(TOOLBAR)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                ui.horizontal_centered(|ui| {
                    let logo = self.logo.get_or_insert_with(|| {
                        let img = image::load_from_memory(include_bytes!("../assets/icon.png"))
                            .unwrap()
                            .to_rgba8();
                        ctx.load_texture(
                            "library-logo",
                            ColorImage::from_rgba_unmultiplied(
                                [img.width() as _, img.height() as _],
                                &img,
                            ),
                            TextureOptions::LINEAR,
                        )
                    });
                    let (r, _) = ui.allocate_exact_size(vec2(33., 33.), Sense::hover());
                    cover(ui, logo, r, 7);
                    ui.label(RichText::new("Unity Manual").font(bold(18.)).color(WHITE));
                    ui.label(txt(" /  Offline library", 15., MUTED));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if let Some(v) = active
                            && idle
                            && ui
                                .add(Btn::ghost(format!("Back to Unity {}", v.name)))
                                .clicked()
                        {
                            open = active;
                        }
                    });
                });
            });
        if open.is_some() {
            return open;
        }
        Panel::left("editions")
            .exact_size(222.)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(11, 19)),
            )
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.add_space(9.);
                    cap(ui, "UNITY VERSION");
                });
                ui.add_space(10.);
                ui.add_enabled_ui(idle, |ui| {
                    for &v in EDITIONS {
                        let selected = v == self.selected;
                        let label = format!("Unity {}", v.name);
                        let (pressed, _, res) = chrome::row(ui, &label, "book", selected, 0., None);
                        if self.installed.contains(&v.id) {
                            ui.painter().text(
                                res.rect.right_center() - vec2(10., 0.),
                                Align2::RIGHT_CENTER,
                                "Local",
                                med(12.),
                                MINT,
                            );
                        }
                        if pressed && !selected {
                            self.selected = v;
                            self.error.clear();
                        }
                    }
                });
                ui.add_space(12.);
                rule(ui);
                ui.add_space(10.);
                ui.horizontal(|ui| {
                    ui.add_space(9.);
                    ui.label(txt(
                        &format!("{} installed", self.installed.len()),
                        13.,
                        MUTED,
                    ));
                });
            });
        CentralPanel::default()
            .frame(
                Frame::NONE
                    .fill(EDITOR)
                    .inner_margin(Margin::symmetric(30, 23)),
            )
            .show(ui, |ui| {
                ScrollArea::vertical()
                    .id_salt(("import", self.selected.id))
                    .show(ui, |ui| {
                        ui.set_max_width(ui.available_width().min(630.));
                        let v = self.selected;
                        let installed = self.installed.contains(&v.id);
                        ui.label(
                            RichText::new(format!("Unity {}", v.name))
                                .font(bold(30.))
                                .color(WHITE),
                        );
                        ui.label(txt(
                            "User Manual and Scripting API   ·   English",
                            15.,
                            BODY,
                        ));
                        ui.add_space(14.);
                        rule(ui);
                        ui.add_space(13.);
                        if !self.error.is_empty() {
                            ui.label(txt(&self.error, 14., Color32::from_rgb(255, 167, 160)));
                            ui.add_space(8.);
                        }
                        if !idle {
                            self.status(ui)
                        } else if installed {
                            ui.label(txt(&format!("Installed   ·   {}", v.filename()), 15., MINT));
                            ui.add_space(10.);
                            if ui
                                .add(Btn::primary(format!("Open Unity {}", v.name)))
                                .clicked()
                            {
                                open = Some(v);
                            }
                        } else {
                            self.sources(ui);
                        }
                    });
            });
        if !idle || self.job.is_some() {
            ctx.request_repaint_after(Duration::from_millis(180));
        }
        open
    }
}
