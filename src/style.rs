use eframe::egui::{self, *};
use fastframe_fonts::{FontSetup, Primary, Weight};
// Zed One Dark overrides are straight sRGB RRGGBBAA; egui stores premultiplied color.
const fn rgba(value: u32) -> Color32 {
    let [r, g, b, a] = value.to_be_bytes();
    Color32::from_rgba_unmultiplied_const(r, g, b, a)
}

pub const WHITE: Color32 = rgba(0xf2f4f8ff);
pub const BODY: Color32 = rgba(0xd5dae3ff);
pub const MUTED: Color32 = rgba(0xabb2bfff);
pub const ACCENT: Color32 = rgba(0x61afefff);
pub const MINT: Color32 = rgba(0x98c379ff);
pub const BASE: Color32 = rgba(0x1c202694);
pub const PANEL: Color32 = rgba(0x1c20268a);
pub const PANEL_FOCUS: Color32 = rgba(0x61afef88);
pub const TAB_BAR: Color32 = rgba(0x1c202680);
pub const TAB_ACTIVE: Color32 = rgba(0x282c34c4);
pub const TOOLBAR: Color32 = rgba(0x282c34b4);
pub const EDITOR: Color32 = rgba(0x282c34b8);
pub const ACTIVE_LINE: Color32 = rgba(0x2c313c78);
pub const GUIDE: Color32 = rgba(0xabb2bf1c);
pub const GUIDE_ACTIVE: Color32 = rgba(0xabb2bf48);
pub const LINE: Color32 = rgba(0xffffff18);
pub const HAIRLINE: Color32 = rgba(0xffffff10);
pub const FOCUS: Color32 = rgba(0x61afef99);
pub const RAISED: Color32 = rgba(0x282c34e6);
pub const INK: Color32 = rgba(0x1c202698);
pub const TILE: Color32 = rgba(0x2c313c80);
pub const HOVER: Color32 = rgba(0x353b48a0);
pub const ACTIVE: Color32 = rgba(0x3e4451b8);
pub fn setup(ctx: &Context) {
    ctx.set_theme(egui::Theme::Dark);
    ctx.set_fonts(
        FontSetup::default()
            .primary(Primary::Inter)
            .system_fallbacks(false)
            .weights(&[Weight::Regular, Weight::Medium, Weight::SemiBold])
            .definitions(),
    );
    // Give Fastframe's own controls the same palette as the reader's painted panels.
    let mut c = fastframe_ui::Theme::fastframe().dark;
    c.name = "One Dark".into();
    c.background = BASE;
    c.foreground = BODY;
    c.border = LINE;
    c.input = LINE;
    c.ring = FOCUS;
    c.caret = ACCENT;
    c.selection = ACTIVE;
    c.muted = TILE;
    c.muted_foreground = MUTED;
    c.accent = HOVER;
    c.accent_foreground = WHITE;
    c.popover = RAISED;
    c.popover_foreground = WHITE;
    c.overlay = rgba(0x10131882);
    c.primary = fastframe_ui::Fill {
        background: ACCENT,
        hover: rgba(0x83c5f8ff),
        active: rgba(0x559ad4ff),
        foreground: rgba(0x161b22ff),
    };
    c.button.primary = c.primary;
    c.button.default = fastframe_ui::Fill {
        background: TILE,
        hover: HOVER,
        active: ACTIVE,
        foreground: BODY,
    };
    c.secondary = c.button.default;
    c.button.secondary = c.secondary;
    c.controls.slider_bar = ACCENT;
    c.controls.slider_thumb = WHITE;
    c.tab.background = Color32::TRANSPARENT;
    c.tab.active = TAB_ACTIVE;
    c.tab.bar = TAB_BAR;
    c.tab.foreground = MUTED;
    c.tab.active_foreground = WHITE;
    c.bars.title = BASE;
    c.bars.title_border = LINE;
    c.bars.status = BASE;
    c.bars.status_border = HAIRLINE;
    c.bars.toolbar = TOOLBAR;
    c.sidebar.background = PANEL;
    c.sidebar.foreground = BODY;
    c.sidebar.accent = ACTIVE;
    c.sidebar.border = HAIRLINE;
    c.window_border = LINE;
    let theme = fastframe_ui::Theme::uniform("One Dark", c);
    fastframe_ui::set_look(ctx, fastframe_ui::Look::fastframe().with_theme(theme));
    ctx.global_style_mut(|s| {
        s.visuals.override_text_color = Some(BODY);
        s.visuals.hyperlink_color = ACCENT;
        s.visuals.window_fill = RAISED;
        s.visuals.window_stroke = Stroke::new(1., LINE);
        s.visuals.panel_fill = PANEL;
        s.visuals.extreme_bg_color = INK;
        s.visuals.faint_bg_color = ACTIVE_LINE;
        s.visuals.selection.bg_fill = ACTIVE;
        s.visuals.selection.stroke = Stroke::new(1., WHITE);
        s.visuals.widgets.noninteractive.bg_stroke = Stroke::new(1., LINE);
        for (state, fill, border) in [
            (&mut s.visuals.widgets.inactive, TILE, LINE),
            (&mut s.visuals.widgets.hovered, HOVER, PANEL_FOCUS),
            (&mut s.visuals.widgets.active, ACTIVE, FOCUS),
            (&mut s.visuals.widgets.open, TAB_ACTIVE, FOCUS),
        ] {
            state.bg_fill = fill;
            state.weak_bg_fill = fill;
            state.bg_stroke = Stroke::new(1., border);
            state.fg_stroke.color = WHITE;
        }
        s.spacing.item_spacing = vec2(8., 5.);
        s.spacing.button_padding = vec2(9., 6.);
        s.text_styles.insert(TextStyle::Body, reg(15.));
        s.text_styles.insert(TextStyle::Button, med(14.));
        s.text_styles.insert(TextStyle::Heading, bold(24.));
        s.text_styles.insert(TextStyle::Small, reg(12.));
    });
}
pub fn reg(sz: f32) -> FontId {
    Weight::Regular.font_id(sz)
}
pub fn med(sz: f32) -> FontId {
    Weight::Medium.font_id(sz)
}
pub fn bold(sz: f32) -> FontId {
    Weight::SemiBold.font_id(sz)
}
pub fn txt(t: &str, size: f32, color: Color32) -> RichText {
    RichText::new(t).font(med(size)).color(color)
}
pub fn cap(ui: &mut Ui, t: &str) {
    ui.label(
        RichText::new(t)
            .font(bold(11.))
            .color(MUTED)
            .extra_letter_spacing(1.4),
    );
}
pub fn card() -> Frame {
    Frame::NONE
        .fill(TILE)
        .corner_radius(12)
        .stroke(Stroke::new(1., LINE))
        .inner_margin(16)
}
pub fn rule(ui: &mut Ui) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.), Sense::hover());
    ui.painter()
        .hline(r.x_range(), r.center().y, Stroke::new(1., HAIRLINE));
}
pub fn icon(p: &Painter, center: Pos2, name: &str, c: Color32) {
    let o = center - vec2(10., 10.);
    let s = Stroke::new(1.6, c);
    let line = |v: &[(f32, f32)]| {
        p.add(Shape::line(
            v.iter().map(|&(x, y)| o + vec2(x, y)).collect(),
            s,
        ));
    };
    match name {
        "left" => line(&[(12., 4.), (6., 10.), (12., 16.)]),
        "right" => line(&[(7., 4.), (13., 10.), (7., 16.)]),
        "down" => line(&[(5., 8.), (10., 13.), (15., 8.)]),
        "arrow" => {
            line(&[(4., 10.), (16., 10.)]);
            line(&[(11., 5.), (16., 10.), (11., 15.)])
        }
        "panel" => {
            p.rect_stroke(
                Rect::from_center_size(center, vec2(17., 15.)),
                3,
                s,
                StrokeKind::Inside,
            );
            line(&[(7., 3.), (7., 17.)])
        }
        "settings" => {
            for (x, y) in [(7., 6.), (13., 14.)] {
                line(&[(2., y), (x - 2., y)]);
                line(&[(x + 2., y), (18., y)]);
                p.circle_stroke(o + vec2(x, y), 2.2, s);
            }
        }
        "home" => line(&[
            (2.5, 9.),
            (10., 2.5),
            (17.5, 9.),
            (17.5, 17.5),
            (12., 17.5),
            (12., 12.),
            (8., 12.),
            (8., 17.5),
            (2.5, 17.5),
            (2.5, 9.),
        ]),
        "save" | "saved" => {
            let pts = vec![
                (4., 3.),
                (16., 3.),
                (16., 18.),
                (10., 14.),
                (4., 18.),
                (4., 3.),
            ];
            line(&pts);
            if name == "saved" {
                p.rect_filled(
                    Rect::from_min_max(o + vec2(4., 3.), o + vec2(16., 14.)),
                    1,
                    c,
                );
            }
        }
        "api" => {
            line(&[(6., 5.), (1., 10.), (6., 15.)]);
            line(&[(14., 5.), (19., 10.), (14., 15.)]);
            line(&[(12., 3.), (8., 17.)])
        }
        "history" => {
            p.circle_stroke(center, 7.4, s);
            line(&[(10., 5.), (10., 10.), (14., 12.)])
        }
        "close" => {
            line(&[(5., 5.), (15., 15.)]);
            line(&[(15., 5.), (5., 15.)])
        }
        "book" => {
            line(&[
                (2., 3.5),
                (6., 3.5),
                (10., 5.),
                (14., 3.5),
                (18., 3.5),
                (18., 16.),
                (14., 16.),
                (10., 17.5),
                (6., 16.),
                (2., 16.),
                (2., 3.5),
            ]);
            line(&[(10., 5.), (10., 17.)])
        }
        _ => {
            p.circle_filled(center, 1.6, c);
        }
    }
}
pub fn tool(ui: &mut Ui, name: &str, tip: &str, on: bool) -> bool {
    let (r, res) = ui.allocate_exact_size(vec2(32., 32.), Sense::click());
    if on && (res.hovered() || res.has_focus()) {
        ui.painter().rect_filled(r, 8, HOVER);
        if res.has_focus() {
            ui.painter()
                .rect_stroke(r, 8, Stroke::new(1., FOCUS), StrokeKind::Inside);
        }
    }
    icon(
        ui.painter(),
        r.center(),
        name,
        if !on {
            Color32::from_gray(77)
        } else if name == "saved" {
            ACCENT
        } else {
            BODY
        },
    );
    on && res
        .on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(tip)
        .clicked()
}
pub fn elide(ui: &Ui, r: Rect, t: &str, font: FontId, color: Color32) {
    let mut job = egui::text::LayoutJob::simple(t.into(), font, color, r.width().max(8.));
    job.wrap.max_rows = 1;
    job.wrap.break_anywhere = true;
    let g = ui.fonts_mut(|f| f.layout_job(job));
    ui.painter()
        .galley(pos2(r.left(), r.center().y - g.size().y * 0.5), g, color);
}
pub fn cover(ui: &Ui, tex: &TextureHandle, r: Rect, corner: u8) {
    let ratio = (r.width() / r.height()) / tex.aspect_ratio();
    let v = vec2(ratio.min(1.), (1. / ratio).min(1.));
    let uv = Rect::from_center_size(pos2(0.5, 0.5), v);
    egui::Image::from_texture(tex)
        .uv(uv)
        .corner_radius(corner)
        .paint_at(ui, r);
}
