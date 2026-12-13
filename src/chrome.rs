use super::*;
use fastframe_ui::{Button as Btn, Dialog, Input, Slider};
pub(super) fn row(
    ui: &mut Ui,
    label: &str,
    mark: &str,
    selected: bool,
    indent: f32,
    branch: Option<bool>,
) -> (bool, bool, Response) {
    let (r, res) = ui.allocate_exact_size(vec2(ui.available_width(), 32.), Sense::click());
    let mut toggle = false;
    if ui.is_rect_visible(r) {
        let p = ui.painter();
        let text = if selected { WHITE } else { BODY };
        if selected || res.hovered() || res.has_focus() {
            p.rect_filled(r, 7, if selected { ACTIVE } else { HOVER });
        }
        if selected {
            p.rect_filled(
                Rect::from_center_size(pos2(r.left() + 2., r.center().y), vec2(3., 15.)),
                2,
                ACCENT,
            );
        }
        if indent > 0. {
            p.vline(
                r.left() + 9. + indent,
                r.y_range().expand(1.),
                Stroke::new(1., if selected { GUIDE_ACTIVE } else { GUIDE }),
            );
        }
        if res.has_focus() {
            p.rect_stroke(r, 7, Stroke::new(1., PANEL_FOCUS), StrokeKind::Inside);
        }
        let pos = pos2(r.left() + 18. + indent, r.center().y);
        if let Some(open) = branch {
            icon(p, pos, if open { "down" } else { "right" }, MUTED);
            toggle = res
                .interact_pointer_pos()
                .is_some_and(|at| at.x < pos.x + 12.)
                && res.clicked();
        } else {
            icon(p, pos, mark, if selected { ACCENT } else { MUTED });
        }
        elide(
            ui,
            Rect::from_min_max(pos2(pos.x + 17., r.top()), r.right_bottom() - vec2(5., 0.)),
            label,
            if selected { bold(14.) } else { med(14.) },
            text,
        );
    }
    let pressed = res.clicked() && !toggle;
    (
        pressed,
        toggle,
        res.on_hover_cursor(CursorIcon::PointingHand)
            .on_hover_text(label),
    )
}
fn small_title(ui: &mut Ui, label: &str) {
    ui.horizontal(|ui| {
        ui.add_space(9.);
        cap(ui, label);
    });
}
impl Reader {
    pub(super) fn shortcuts(&mut self, ctx: &Context) {
        if self.settings || self.zoom.is_some() {
            return;
        }
        let key = |m, k| ctx.input_mut(|i| i.consume_key(m, k));
        if key(Modifiers::COMMAND, Key::K) || key(Modifiers::COMMAND, Key::F) {
            Input::focus(ctx, Id::unique("lookup"))
        }
        if key(Modifiers::COMMAND, Key::D) {
            self.toggle_saved()
        }
        if key(Modifiers::COMMAND, Key::B) {
            self.sidebar = !self.sidebar;
        }
        if key(Modifiers::COMMAND, Key::Comma) {
            self.settings = true
        }
        if key(Modifiers::ALT, Key::ArrowLeft)
            || ctx.input(|i| i.pointer.button_clicked(PointerButton::Extra1))
        {
            self.travel(false)
        }
        if key(Modifiers::ALT, Key::ArrowRight)
            || ctx.input(|i| i.pointer.button_clicked(PointerButton::Extra2))
        {
            self.travel(true)
        }
        if key(Modifiers::NONE, Key::Escape) {
            self.search.clear();
            self.mode = Mode::Read;
            ctx.memory_mut(|m| m.stop_text_input());
        }
        if self.search.active()
            && key(Modifiers::NONE, Key::Enter)
            && let Some(e) = self.search.hits.first()
        {
            self.go = Some(e.path.clone())
        }
    }
    pub(super) fn top(&mut self, ui: &mut Ui) {
        let tint = TOOLBAR;
        Panel::top("tools")
            .exact_size(62.)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(tint)
                    .inner_margin(Margin::symmetric(16, 10)),
            )
            .show(ui, |ui| {
                let wide = ui.available_width() > 905.;
                ui.horizontal_centered(|ui| {
                    ui.spacing_mut().item_spacing.x = 5.;
                    if wide {
                        let (logo, _) = ui.allocate_exact_size(vec2(33., 33.), Sense::hover());
                        if let Some(tex) = self.media.get(ui.ctx(), "#app") {
                            cover(ui, &tex, logo, 7);
                        }
                        ui.add_space(4.);
                        if ui
                            .add(
                                Label::new(
                                    RichText::new("Unity Manual").font(bold(18.)).color(WHITE),
                                )
                                .sense(Sense::click()),
                            )
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.go = Some(HOME.into())
                        }
                        ui.add_space(3.);
                    }
                    let version = self.db.1.name;
                    let width = ui
                        .painter()
                        .layout_no_wrap(version.into(), med(13.), ACCENT)
                        .size()
                        .x;
                    let (rect, badge) =
                        ui.allocate_exact_size(vec2(width + 36., 28.), Sense::click());
                    let highlight = badge.hovered() || badge.has_focus();
                    ui.painter()
                        .rect_filled(rect, 5, if highlight { HOVER } else { TAB_ACTIVE });
                    ui.painter().text(
                        rect.left_center() + vec2(8., 0.),
                        Align2::LEFT_CENTER,
                        version,
                        med(13.),
                        ACCENT,
                    );
                    icon(
                        ui.painter(),
                        rect.right_center() - vec2(13., 0.),
                        "down",
                        ACCENT,
                    );
                    if badge
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .on_hover_text("Manage Unity versions")
                        .clicked()
                    {
                        self.manage = true;
                    }
                    ui.add_space(if wide { 16. } else { 4. });
                    if tool(ui, "panel", "Toggle sidebar  ·  Ctrl+B", true) {
                        self.sidebar = !self.sidebar
                    }
                    if tool(
                        ui,
                        "left",
                        "Back  ·  Alt+Left",
                        !self.back.is_empty() || self.search.active() || self.mode != Mode::Read,
                    ) {
                        self.travel(false)
                    }
                    if tool(
                        ui,
                        "right",
                        "Forward  ·  Alt+Right",
                        !self.forward.is_empty(),
                    ) {
                        self.travel(true)
                    }
                    let w = (ui.available_width() - 100.).clamp(190., 540.);
                    let gap = ((ui.available_width() - w - 90.) * 0.5).max(0.);
                    ui.add_space(gap);
                    let before = self.search.input.clone();
                    Input::search(&mut self.search.input)
                        .id(Id::unique("lookup"))
                        .placeholder("Search the manual and scripting API")
                        .end_text("Ctrl K")
                        .width(w)
                        .show(ui);
                    if self.search.input != before {
                        self.search.changed();
                    }
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if tool(ui, "settings", "Reading settings  ·  Ctrl+,", true) {
                            self.settings = true
                        }
                        let saved = self.saved();
                        if tool(
                            ui,
                            if saved { "saved" } else { "save" },
                            if saved {
                                "Remove bookmark  ·  Ctrl+D"
                            } else {
                                "Bookmark this page  ·  Ctrl+D"
                            },
                            true,
                        ) {
                            self.toggle_saved()
                        }
                    });
                });
            });
    }
    pub(super) fn navigation(&mut self, ui: &mut Ui) {
        let narrow = ui.available_width() < 900.;
        let tint = PANEL;
        Panel::left("navigation")
            .default_size(260.)
            .size_range(if narrow { 192.0..=221.0 } else { 215.0..=360.0 })
            .resizable(true)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(tint)
                    .inner_margin(Margin::symmetric(11, 13)),
            )
            .show(ui, |ui| {
                ui.spacing_mut().item_spacing.y = 2.;
                for (mode, title, mark) in [
                    (Mode::Read, "Home", "home"),
                    (Mode::Api, "Scripting API", "api"),
                    (Mode::Saved, "Bookmarks", "save"),
                    (Mode::History, "Recent pages", "history"),
                ] {
                    let active = self.mode == mode
                        && !self.search.active()
                        && (mode != Mode::Read || self.page.path == HOME);
                    if row(ui, title, mark, active, 0., None).0 {
                        self.mode = mode;
                        self.search.clear();
                        self.search.filter = if mode == Mode::Api { 2 } else { 0 };
                        if mode == Mode::Read {
                            self.go = Some(HOME.into())
                        }
                    }
                }
                ui.add_space(12.);
                rule(ui);
                ui.add_space(14.);
                small_title(ui, "CONTENTS");
                ui.add_space(7.);
                let h = (ui.available_height() - 41.).max(80.);
                ScrollArea::vertical()
                    .id_salt("contents")
                    .max_height(h)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        let mut depth = 0;
                        for (i, e) in self.toc.iter().enumerate() {
                            if e.depth > depth {
                                continue;
                            }
                            let branch = self
                                .toc
                                .get(i + 1)
                                .is_some_and(|child| child.depth > e.depth);
                            let mut open = self.expanded.contains(&i);
                            let active = self.mode == Mode::Read
                                && self.current == Some(i)
                                && self.page.path != HOME
                                && !self.search.active();
                            let title = if i == 0 { "About the manual" } else { &e.title };
                            let (visit, toggle, response) = row(
                                ui,
                                title,
                                "leaf",
                                active,
                                (e.depth.min(5) * 9) as f32,
                                branch.then_some(open),
                            );
                            if self.follow && self.current == Some(i) {
                                if i == 0 {
                                    response.scroll_to_me(Some(Align::Min));
                                } else {
                                    response.scroll_to_me(Some(Align::Center));
                                }
                                self.follow = false;
                            }
                            if toggle || visit && branch && !open {
                                open = !open;
                                if open {
                                    self.expanded.insert(i);
                                } else {
                                    self.expanded.remove(&i);
                                }
                            }
                            depth = e.depth + usize::from(open);
                            if visit {
                                self.go = Some(e.path.clone())
                            }
                        }
                    });
                ui.add_space(9.);
                rule(ui);
                ui.add_space(6.);
                let status = ui.available_rect_before_wrap();
                ui.painter()
                    .rect_filled(status.expand2(vec2(11., 6.)), 0, BASE);
                ui.horizontal(|ui| {
                    ui.add_space(10.);
                    let (r, _) = ui.allocate_exact_size(vec2(12., 14.), Sense::hover());
                    ui.painter().circle_filled(r.center(), 3.5, MINT);
                    ui.label(txt("Offline", 13., BODY));
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        ui.add_space(8.);
                        ui.label(txt(self.db.1.series, 12., MUTED));
                    });
                });
            });
    }
    pub(super) fn outline(&mut self, ui: &mut Ui) {
        let n = self
            .page
            .blocks
            .iter()
            .filter(|b| b.kind == "heading")
            .count();
        if n < 2 {
            return;
        }
        Panel::right("outline")
            .exact_size(201.)
            .resizable(false)
            .show_separator_line(false)
            .frame(
                Frame::NONE
                    .fill(PANEL)
                    .inner_margin(Margin::symmetric(13, 28)),
            )
            .show(ui, |ui| {
                cap(ui, "ON THIS PAGE");
                ui.add_space(11.);
                ScrollArea::vertical()
                    .id_salt("outline-list")
                    .show(ui, |ui| {
                        for (i, b) in self
                            .page
                            .blocks
                            .iter()
                            .enumerate()
                            .filter(|(_, b)| b.kind == "heading")
                        {
                            let res = ui
                                .add(
                                    Label::new(txt(&b.text, 13.5, BODY))
                                        .sense(Sense::click())
                                        .wrap(),
                                )
                                .on_hover_cursor(CursorIcon::PointingHand);
                            if res.clicked() {
                                self.jump = Some(i)
                            }
                            ui.add_space(5.);
                        }
                    });
            });
    }
    pub(super) fn list(&mut self, ui: &mut Ui) {
        Frame::NONE.inner_margin(30).show(ui, |ui| {
            let searching = self.search.active();
            let title = if searching {
                "Search results"
            } else {
                match self.mode {
                    Mode::History => "Recent pages",
                    Mode::Saved => "Bookmarks",
                    _ => "Scripting API",
                }
            };
            ui.horizontal(|ui| {
                ui.label(RichText::new(title).font(bold(30.)).color(WHITE));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if tool(ui, "close", "Return to article  ·  Esc", true) {
                        self.search.clear();
                        self.mode = Mode::Read;
                    }
                });
            });
            ui.add_space(10.);
            if searching {
                ui.horizontal(|ui| {
                    for (scope, title) in [(0, "All"), (1, "Manual"), (2, "Scripting API")] {
                        let b = if scope == self.search.filter {
                            Btn::primary(title)
                        } else {
                            Btn::new(title)
                        };
                        if ui.add(b.small()).clicked() {
                            self.search.filter = scope;
                            self.search.changed();
                            ui.ctx().request_repaint();
                        }
                    }
                });
            } else if self.mode == Mode::Api {
                ui.label(txt(
                    "Search classes, methods and properties above, or start with a common type.",
                    16.,
                    MUTED,
                ));
            }
            ui.add_space(14.);
            rule(ui);
            ui.add_space(6.);
            if self.search.pending {
                ui.spinner();
                return;
            }
            if !self.search.error.is_empty() {
                ui.label(&self.search.error);
                return;
            }
            let api = [
                ("Welcome to the Scripting API", "index"),
                ("MonoBehaviour", "MonoBehaviour"),
                ("GameObject", "GameObject"),
                ("Transform", "Transform"),
                ("Rigidbody", "Rigidbody"),
                ("Vector3", "Vector3"),
                ("Time", "Time"),
                ("Physics", "Physics"),
                ("Input", "Input"),
                ("Camera", "Camera"),
                ("Mathf", "Mathf"),
                ("Debug", "Debug"),
            ];
            let popular;
            let entries = if searching {
                &self.search.hits
            } else {
                match self.mode {
                    Mode::Saved => &self.prefs.saved,
                    Mode::History => &self.prefs.recent,
                    _ => {
                        popular = api
                            .iter()
                            .map(|(title, p)| Entry {
                                path: format!("ScriptReference/{p}"),
                                title: title.to_string(),
                                depth: 0,
                            })
                            .collect::<Vec<_>>();
                        &popular
                    }
                }
            };
            if entries.is_empty() {
                ui.label(txt(
                    if searching {
                        "No results. Try a shorter name or a different filter."
                    } else if self.mode == Mode::Saved {
                        "Press Ctrl+D on any page to bookmark it."
                    } else {
                        "Pages you read will appear here."
                    },
                    16.,
                    MUTED,
                ));
                return;
            }
            ScrollArea::vertical()
                .id_salt(("results", self.search.seq))
                .auto_shrink([false, false])
                .show_rows(ui, 55., entries.len(), |ui, range| {
                    for i in range {
                        let e = &entries[i];
                        let (r, res) =
                            ui.allocate_exact_size(vec2(ui.available_width(), 55.), Sense::click());
                        if res.hovered() || res.has_focus() {
                            ui.painter().rect_filled(r, 9, HOVER);
                        }
                        icon(
                            ui.painter(),
                            r.left_center() + vec2(20., 0.),
                            if e.is_api() { "api" } else { "book" },
                            ACCENT,
                        );
                        elide(
                            ui,
                            Rect::from_min_max(r.min + vec2(45., 0.), r.max - vec2(110., 0.)),
                            &e.title,
                            med(16.),
                            WHITE,
                        );
                        ui.painter().text(
                            r.right_center() - vec2(30., 0.),
                            Align2::RIGHT_CENTER,
                            if e.is_api() { "API" } else { "Manual" },
                            reg(13.),
                            MUTED,
                        );
                        icon(
                            ui.painter(),
                            r.right_center() - vec2(13., 0.),
                            "right",
                            MUTED,
                        );
                        if res
                            .on_hover_text(&e.title)
                            .on_hover_cursor(CursorIcon::PointingHand)
                            .clicked()
                        {
                            self.go = Some(e.path.clone());
                        }
                    }
                });
        });
    }
    pub(super) fn dialogs(&mut self, ctx: &Context) {
        if self.settings {
            let mut done = false;
            Dialog::new("preferences")
                .title("Reading settings")
                .width(380.)
                .show(ctx, &mut self.settings, |ui| {
                    ui.add_space(5.);
                    ui.horizontal(|ui| {
                        ui.label("Article text");
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            ui.label(txt(&format!("{:.0} px", self.prefs.size), 14., ACCENT));
                        });
                    });
                    ui.add(
                        Slider::new(&mut self.prefs.size, 14.0..=23.0)
                            .step(1.)
                            .length(ui.available_width()),
                    );
                    ui.add_space(12.);
                    ui.checkbox(&mut self.prefs.wide, "Use the full reading width");
                    ui.add_space(13.);
                    rule(ui);
                    ui.add_space(8.);
                    ui.horizontal(|ui| {
                        ui.label(txt(
                            &format!("Unity {}  /  English  /  Offline", self.db.1.name),
                            14.,
                            BODY,
                        ));
                        if ui.add(Btn::ghost("Versions").small()).clicked() {
                            self.manage = true;
                            done = true;
                        }
                    });
                    ui.label(txt(
                        match self.backdrop {
                            Backdrop::Acrylic => "One Dark  ·  Windows Acrylic  ·  Inter Display",
                            Backdrop::Mica => "One Dark  ·  Windows Mica  ·  Inter Display",
                            Backdrop::Solid => "One Dark  ·  Solid  ·  Inter Display",
                        },
                        13.,
                        MUTED,
                    ));
                    ui.add_space(12.);
                    ui.horizontal(|ui| {
                        if ui.add(Btn::ghost("Reset")).clicked() {
                            self.prefs.size = 17.;
                            self.prefs.wide = false;
                        }
                        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                            if ui.add(Btn::primary("Done")).clicked() {
                                done = true
                            }
                        });
                    });
                });
            if done {
                self.settings = false
            }
            if !self.settings {
                self.persist()
            }
        }
        if let Some(key) = &self.zoom {
            let mut visible = true;
            let bounds = ctx.content_rect().size() - vec2(90., 145.);
            Dialog::new("image")
                .title("Figure")
                .width(bounds.x.min(1540.))
                .show(ctx, &mut visible, |ui| {
                    if let Some(tex) = self.media.get(ctx, key) {
                        let dims = tex.resolution_vec2();
                        let scaled = dims * (ui.available_width() / dims.x).min(1.75);
                        ScrollArea::both().max_height(bounds.y).show(ui, |ui| {
                            ui.add(
                                egui::Image::from_texture(&tex)
                                    .fit_to_exact_size(scaled)
                                    .corner_radius(6),
                            );
                        });
                    }
                });
            if !visible {
                self.zoom = None
            }
        }
    }
}
