//! Opt-in filmstrip for record_demo.py. No desktop input, saved preferences or wall-clock scrolling.
use super::*;
use std::sync::{
    Arc,
    atomic::{AtomicUsize, Ordering},
};

const QUERY: &str = "Rigidbody";
const ARTICLE: &str = "ScriptReference/Rigidbody";
const LAST: usize = 37; // 11 setup shots, then the article and 26 scroll increments.

pub(super) fn run(out: PathBuf) -> Result<(), Box<dyn std::error::Error>> {
    let mut reader =
        Reader::new(Path::new("dist/Manual-6.5.db"), None).map_err(std::io::Error::other)?;
    reader.backdrop = Backdrop::Acrylic;
    std::fs::create_dir(&out)?;
    let options = eframe::NativeOptions {
        viewport: ViewportBuilder::default()
            .with_inner_size([1300., 840.])
            .with_active(false)
            .with_transparent(true),
        renderer: eframe::Renderer::Glow,
        ..Default::default()
    };
    eframe::run_native(
        "Unity Manual | Demo capture",
        options,
        Box::new(move |cc| {
            style::setup(&cc.egui_ctx);
            Ok(Box::new(Capture {
                reader,
                out,
                next: Arc::default(),
                sent: None,
                requested: false,
            }))
        }),
    )?;
    Ok(())
}

struct Capture {
    reader: Reader,
    out: PathBuf,
    next: Arc<AtomicUsize>,
    sent: Option<usize>,
    requested: bool,
}

fn tap(events: &mut Vec<Event>, key: Key, modifiers: Modifiers) {
    events.push(Event::ModifiersChanged(modifiers));
    for pressed in [true, false] {
        events.push(Event::Key {
            key,
            physical_key: None,
            pressed,
            repeat: false,
            modifiers,
        });
    }
    events.push(Event::ModifiersChanged(Modifiers::NONE));
}

impl eframe::App for Capture {
    fn clear_color(&self, _: &Visuals) -> [f32; 4] {
        [0.; 4]
    }

    fn raw_input_hook(&mut self, _: &Context, input: &mut RawInput) {
        input.events.clear();
        input.focused = true;
        let step = self.next.load(Ordering::Acquire);
        if self.sent == Some(step) {
            return;
        }
        self.sent = Some(step);
        self.requested = false;
        match step {
            1 => tap(
                &mut input.events,
                Key::K,
                Modifiers::CTRL | Modifiers::COMMAND,
            ),
            2..=10 => input
                .events
                .push(Event::Text(QUERY[step - 2..step - 1].into())),
            11 => tap(&mut input.events, Key::Enter, Modifiers::NONE),
            12..=LAST => {
                // Drive the reader's own scroll restoration at exact pixel offsets.
                let t = (step - 11) as f32 / (LAST - 11) as f32;
                self.reader.restore =
                    Some((745. * (1. - (t * std::f32::consts::PI).cos()) / 2.).round());
            }
            _ => {}
        }
    }

    fn ui(&mut self, ui: &mut Ui, _: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let step = self.sent.unwrap_or_default();
        if step > LAST {
            ctx.send_viewport_cmd(ViewportCommand::Close);
            return;
        }
        self.reader.draw(ui);
        ctx.request_repaint_after(Duration::from_millis(16));
        // Hold the same pose until Glow has actually read back its framebuffer.
        if self.requested
            || ctx.cumulative_frame_nr() < 7
            || !self.reader.media.idle()
            || self.reader.search.pending
        {
            return;
        }
        let search = &self.reader.search;
        let name = match step {
            0 => "home".into(),
            1 => "focus".into(),
            2..=10 => {
                assert_eq!(search.input, &QUERY[..step - 1]);
                if step == 10 {
                    assert_eq!(search.hits[0].path, ARTICLE);
                }
                format!("type-{}", step - 1)
            }
            _ => {
                assert_eq!(self.reader.page.path, ARTICLE);
                format!("scroll-{}", step - 11)
            }
        };
        let dest = self.out.join(format!("{name}.rgba"));
        let next = self.next.clone();
        self.requested = true;
        ctx.request_screenshot(move |image| {
            assert_eq!(
                image.resolution(),
                [1300, 840],
                "Use 100% display scaling for capture"
            );
            let bytes: Vec<_> = image.pixels().iter().flat_map(|p| p.to_array()).collect();
            std::fs::write(dest, bytes).expect("write demo capture");
            next.store(step + 1, Ordering::Release);
        });
    }
}
