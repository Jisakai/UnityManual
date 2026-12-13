use super::*;
use egui::text::LayoutJob;
use fastframe_ui::Button as Btn;
use library::{Block, Span};

fn paragraph(ui: &mut Ui, runs: &[Span], size: f32, heading: bool, go: &mut Option<String>) {
    let mut text = LayoutJob::default();
    let mut links = vec![];
    let mut count = 0;
    for (s, flags, target) in runs {
        let emphasis = heading || flags & 1 != 0;
        let code = flags & 4 != 0;
        let link = !target.is_empty();
        let n = s.chars().count();
        if link {
            links.push((count..count + n, target));
        }
        count += n;
        let font_id = if code {
            FontId::monospace(size * 0.91)
        } else if emphasis {
            bold(size)
        } else if link {
            med(size)
        } else {
            reg(size)
        };
        let color = if link {
            ACCENT
        } else if code {
            MINT
        } else if emphasis {
            WHITE
        } else {
            BODY
        };
        text.append(
            s,
            0.,
            TextFormat {
                font_id,
                color,
                italics: flags & 2 != 0,
                line_height: Some(size * 1.48),
                background: if code { INK } else { Color32::TRANSPARENT },
                background_corner_radius: 3.into(),
                ..Default::default()
            },
        );
    }
    if text.is_empty() {
        return;
    }
    text.wrap.max_width = ui.available_width().max(30.);
    let galley = ui.fonts_mut(|f| f.layout_job(text));
    let mut label = Label::new(galley.clone()).selectable(true);
    if !links.is_empty() {
        label = label.sense(Sense::click_and_drag())
    }
    let res = ui.add(label);
    if let Some(p) = res.hover_pos() {
        let point = p - res.rect.min;
        let cursor = galley.cursor_from_pos(point);
        let mut idx = cursor.index.0;
        if galley.pos_from_cursor(cursor).left() > point.x {
            idx = idx.saturating_sub(1)
        }
        if let Some((_, link)) = links.iter().find(|(r, _)| r.contains(&idx)) {
            let hint = if link.starts_with("http") {
                format!("Copy external URL: {link}")
            } else {
                link.to_string()
            };
            if res
                .on_hover_cursor(CursorIcon::PointingHand)
                .on_hover_text(hint)
                .clicked()
            {
                *go = Some((*link).clone())
            }
        }
    }
}
fn syntax(text: &str, size: f32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut rest = text;
    while !rest.is_empty() {
        let first = rest.chars().next().unwrap();
        let end;
        let color = if rest.starts_with("//") {
            end = rest.find('\n').unwrap_or(rest.len());
            MUTED
        } else if first == '"' {
            end = rest[1..].find(['"', '\n']).map_or(rest.len(), |i| i + 2);
            Color32::from_rgb(244, 199, 150)
        } else if first.is_alphanumeric() || first == '_' {
            end = rest
                .find(|c: char| !c.is_alphanumeric() && c != '_')
                .unwrap_or(rest.len());
            match &rest[..end] {
                "using" | "void" | "float" | "new" | "class" | "bool" | "int" | "var"
                | "string" | "public" | "private" | "static" | "return" | "ref" | "out"
                | "protected" | "override" | "if" | "else" | "while" | "for" | "foreach" | "in"
                | "true" | "false" | "null" => Color32::from_rgb(200, 169, 255),
                _ if first.is_uppercase() => MINT,
                _ if first.is_numeric() => Color32::from_rgb(244, 199, 150),
                _ => BODY,
            }
        } else {
            end = first.len_utf8();
            BODY
        };
        job.append(
            &rest[..end],
            0.,
            TextFormat {
                font_id: FontId::monospace(size),
                color,
                line_height: Some(size * 1.54),
                ..Default::default()
            },
        );
        rest = &rest[end..];
    }
    job
}
fn code(ui: &mut Ui, b: &Block, size: f32, i: usize) -> bool {
    let mut copied = false;
    card()
        .fill(INK)
        .inner_margin(Margin::symmetric(16, 12))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                cap(ui, if b.lang.is_empty() { "CODE" } else { &b.lang });
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.add(Btn::new("Copy").small()).clicked() {
                        ui.ctx().copy_text(b.text.clone());
                        copied = true
                    }
                });
            });
            rule(ui);
            ui.add_space(4.);
            ScrollArea::horizontal()
                .id_salt(("code", i))
                .auto_shrink([false, true])
                .show(ui, |ui| {
                    ui.add(
                        Label::new(syntax(&b.text, size * 0.86))
                            .selectable(true)
                            .extend(),
                    );
                });
        });
    copied
}
fn table(ui: &mut Ui, b: &Block, size: f32, index: usize, go: &mut Option<String>) {
    let n = b.rows.iter().map(Vec::len).max().unwrap_or(0);
    if n == 0 {
        return;
    }
    let width = ui.available_width();
    let full = width.max(n as f32 * 152.);
    ScrollArea::horizontal()
        .id_salt(("table", index))
        .auto_shrink([false, true])
        .show(ui, |ui| {
            ui.set_width(full);
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for (i, row) in b.rows.iter().enumerate() {
                let header = i == 0 && b.header;
                let bg = if header {
                    ACTIVE
                } else if i % 2 == 0 {
                    ACTIVE_LINE
                } else {
                    INK
                };
                let frame = Frame::NONE
                    .fill(bg)
                    .inner_margin(Margin::symmetric(0, 11))
                    .corner_radius(CornerRadius {
                        nw: if i == 0 { 10 } else { 0 },
                        ne: if i == 0 { 10 } else { 0 },
                        sw: if i + 1 == b.rows.len() { 10 } else { 0 },
                        se: if i + 1 == b.rows.len() { 10 } else { 0 },
                    });
                let response = frame
                    .show(ui, |ui| {
                        ui.set_width(full);
                        ui.horizontal_top(|ui| {
                            for (j, runs) in row.iter().enumerate() {
                                let w = if row.len() == 1 {
                                    full
                                } else if n == 2 {
                                    if j == 0 { full * 0.325 } else { full * 0.675 }
                                } else {
                                    full / n as f32
                                };
                                ui.add_space(13.);
                                ui.allocate_ui_with_layout(
                                    vec2(w - 26., 0.),
                                    Layout::top_down(Align::Min),
                                    |ui| {
                                        ui.set_width(w - 26.);
                                        paragraph(ui, runs, size * 0.91, header, go);
                                    },
                                );
                                ui.add_space(13.);
                            }
                        });
                    })
                    .response;
                if i > 0 {
                    ui.painter().hline(
                        response.rect.x_range(),
                        response.rect.top(),
                        Stroke::new(1., LINE),
                    );
                }
            }
        });
}
fn tile(ui: &mut Ui, b: &Block, media: &mut Media) -> bool {
    let w = ui.available_width();
    let h = (w * 0.47).clamp(79., 145.);
    let (r, res) = ui.allocate_exact_size(vec2(w, h + 52.), Sense::click());
    if ui.is_rect_visible(r) {
        let hot = res.hovered() || res.has_focus();
        ui.painter()
            .rect_filled(r, 12, if hot { ACTIVE } else { TILE });
        let image = Rect::from_min_size(r.min, vec2(w, h));
        if let Some(tex) = media.get(ui.ctx(), &b.src) {
            cover(ui, &tex, image, 12)
        }
        ui.painter().rect_stroke(
            r,
            12,
            Stroke::new(1., if hot { ACCENT } else { LINE }),
            StrokeKind::Inside,
        );
        let label = Rect::from_min_max(r.min + vec2(15., h), r.max - vec2(35., 0.));
        elide(ui, label, &b.text, bold(16.), WHITE);
        icon(
            ui.painter(),
            pos2(r.right() - 21., label.center().y),
            "arrow",
            if hot { WHITE } else { MUTED },
        );
    }
    res.on_hover_cursor(CursorIcon::PointingHand)
        .on_hover_text(b.runs.iter().map(|s| s.0.as_str()).collect::<String>())
        .clicked()
}
impl Reader {
    fn home(&mut self, ui: &mut Ui) {
        let w = ui.available_width();
        let compact = w < 640.;
        let h = (w * 0.23).clamp(168., 233.);
        let gap = if compact { 20. } else { 32. };
        let (r, _) = ui.allocate_exact_size(vec2(w, h), Sense::hover());
        ui.painter().rect_filled(r, 18, TILE);
        if let Some(tex) = self.media.get(ui.ctx(), "#cover") {
            cover(ui, &tex, r, 18);
        }
        ui.painter()
            .rect_stroke(r, 18, Stroke::new(1., LINE), StrokeKind::Inside);
        let origin = r.left_center() + vec2(gap, 0.);
        ui.painter().text(
            origin - vec2(0., 52.),
            Align2::LEFT_CENTER,
            format!("UNITY   /   {}", self.db.1.name),
            bold(12.5),
            ACCENT,
        );
        ui.painter().text(
            origin - vec2(0., 10.),
            Align2::LEFT_CENTER,
            "User Manual",
            bold(if compact { 33. } else { 46. }),
            WHITE,
        );
        let mut bar = ui.new_child(
            UiBuilder::new()
                .max_rect(Rect::from_min_size(
                    origin + vec2(0., 30.),
                    vec2(w - gap * 2., 34.),
                ))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let edition = self.db.1;
        let start = if edition.id == 20223 {
            "Manual/UnityOverview"
        } else {
            "Manual/get-started"
        };
        if bar.add(Btn::primary("Get started")).clicked() {
            self.go = Some(start.into());
        }
        let news = match edition.id {
            60 => "Manual/WhatsNewUnity6".to_owned(),
            20223 => "Manual/WhatsNew2022LTS".to_owned(),
            n => format!("Manual/WhatsNewUnity{n}"),
        };
        if self.toc.iter().any(|e| e.path == news)
            && bar
                .add(Btn::ghost(format!("What's new in {}", edition.name)))
                .clicked()
        {
            self.go = Some(news);
        }
        ui.add_space(19.);
        ui.horizontal(|ui| {
            ui.label(RichText::new("Explore topics").font(bold(24.)).color(WHITE));
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.add(Btn::ghost("Scripting API").small()).clicked() {
                    self.mode = Mode::Api;
                    self.search.filter = 2;
                }
            });
        });
        ui.add_space(8.);
        let order = [
            "Physics",
            "Scripting",
            "2D game development",
            "Animation",
            "Rendering",
            "Multiplayer",
            "Lighting",
            "UI",
            "Visual effects",
            "Audio",
            "Platform development",
            "XR",
            "Unity Building Blocks",
            "Package management",
            "Unity AI",
            "Unity services",
        ];
        let columns = if compact {
            2
        } else if w > 1040. {
            4
        } else {
            3
        };
        ui.scope(|ui| {
            ui.spacing_mut().item_spacing = vec2(15., 15.);
            let topics: Vec<_> = order
                .iter()
                .filter_map(|name| {
                    self.page
                        .blocks
                        .iter()
                        .find(|b| b.kind == "feature" && b.text == *name)
                })
                .collect();
            if topics.is_empty() {
                for e in self.toc.iter().filter(|e| e.depth == 0 && e.path != HOME) {
                    if ui
                        .add(Label::new(txt(&e.title, 16., ACCENT)).sense(Sense::click()))
                        .clicked()
                    {
                        self.go = Some(e.path.clone());
                    }
                }
            }
            for group in topics.chunks(columns) {
                ui.columns(columns, |cols| {
                    for (col, b) in cols.iter_mut().zip(group) {
                        if tile(col, b, &mut self.media) {
                            self.go = Some(b.target.clone());
                        }
                    }
                });
            }
        });
        ui.add_space(24.);
        rule(ui);
        ui.add_space(16.);
        ui.label(
            RichText::new("About this edition")
                .font(bold(23.))
                .color(WHITE),
        );
        ui.add_space(8.);
        for b in &self.page.blocks {
            if b.kind == "feature" {
                if !order.contains(&b.text.as_str()) {
                    if ui
                        .add(Label::new(txt(&b.text, 17., ACCENT)).sense(Sense::click()))
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.go = Some(b.target.clone())
                    }
                    paragraph(ui, &b.runs, self.prefs.size, false, &mut self.go);
                }
            } else {
                if b.kind == "heading" {
                    ui.add_space(12.)
                }
                paragraph(
                    ui,
                    &b.runs,
                    if b.kind == "heading" {
                        21.
                    } else {
                        self.prefs.size
                    },
                    b.kind == "heading",
                    &mut self.go,
                )
            }
        }
    }
    fn body(&mut self, ui: &mut Ui) {
        let size = self.prefs.size;
        let w = ui.available_width();
        ui.horizontal_wrapped(|ui| {
            if ui
                .add(Label::new(txt("Manual", 13., ACCENT)).sense(Sense::click()))
                .on_hover_cursor(CursorIcon::PointingHand)
                .clicked()
            {
                self.go = Some(HOME.into())
            }
            if self.page.path.starts_with("ScriptReference/") {
                ui.label(txt("/   Scripting API", 13., MUTED));
            }
            for i in self.ancestors.iter().rev().take(2).rev() {
                let e = &self.toc[*i];
                ui.label(txt("/", 13., MUTED));
                if ui
                    .add(Label::new(txt(&e.title, 13., ACCENT)).sense(Sense::click()))
                    .on_hover_cursor(CursorIcon::PointingHand)
                    .clicked()
                {
                    self.go = Some(e.path.clone())
                }
            }
        });
        ui.add_space(12.);
        ui.add(
            Label::new(
                RichText::new(&self.page.title)
                    .font(bold(if w < 540. { 29. } else { 36. }))
                    .color(WHITE),
            )
            .selectable(true)
            .wrap(),
        );
        ui.add_space(12.);
        rule(ui);
        ui.add_space(14.);
        let mut copied = false;
        for (i, b) in self.page.blocks.iter().enumerate() {
            if self.jump == Some(i) {
                ui.scroll_to_cursor(Some(Align::Min));
                self.jump = None;
            }
            match b.kind.as_str() {
                "heading" => {
                    ui.add_space(15.);
                    paragraph(
                        ui,
                        &b.runs,
                        if b.level <= 2 {
                            size * 1.47
                        } else {
                            size * 1.19
                        },
                        true,
                        &mut self.go,
                    );
                    ui.add_space(3.);
                }
                "table" => table(ui, b, size, i, &mut self.go),
                "item" => {
                    ui.horizontal_top(|ui| {
                        ui.add_space(5. + b.level.min(6) as f32 * 14.);
                        ui.label(txt(&b.text, size, ACCENT));
                        ui.vertical(|ui| {
                            paragraph(ui, &b.runs, size, false, &mut self.go);
                        });
                    });
                }
                "note" => {
                    let r = card()
                        .fill(TAB_ACTIVE)
                        .show(ui, |ui| {
                            ui.set_width(ui.available_width());
                            paragraph(ui, &b.runs, size, false, &mut self.go);
                        })
                        .response
                        .rect;
                    ui.painter().rect_filled(
                        Rect::from_min_size(r.min + vec2(1., 8.), vec2(3., r.height() - 16.)),
                        3,
                        ACCENT,
                    );
                }
                "code" => copied |= code(ui, b, size, i),
                "image" => {
                    if let Some(d) = self.media.size(&self.db, &b.src) {
                        let dims = d * (w / d.x).min(1.);
                        let (frame, _) = ui.allocate_exact_size(vec2(w, dims.y), Sense::hover());
                        if ui.is_rect_visible(frame) {
                            let r = Rect::from_center_size(frame.center(), dims);
                            if let Some(tex) = self.media.get(ui.ctx(), &b.src) {
                                egui::Image::from_texture(&tex)
                                    .corner_radius(6)
                                    .paint_at(ui, r);
                                if ui
                                    .interact(r, ui.scope_id().with(("figure", i)), Sense::click())
                                    .on_hover_cursor(CursorIcon::ZoomIn)
                                    .clicked()
                                {
                                    self.zoom = Some(b.src.clone())
                                }
                            } else {
                                ui.painter().rect_filled(r, 8, TILE);
                            }
                        }
                    } else if !b.text.is_empty() {
                        ui.label(txt("Image not included in the offline source", 13., MUTED));
                    }
                    if !b.text.is_empty() {
                        ui.add(Label::new(txt(&b.text, 14., MUTED)).wrap());
                    }
                }
                "feature" => {
                    if tile(ui, b, &mut self.media) {
                        self.go = Some(b.target.clone())
                    }
                    paragraph(ui, &b.runs, size, false, &mut self.go);
                }
                _ => paragraph(ui, &b.runs, size, false, &mut self.go),
            }
            ui.add_space(if b.kind == "item" { 0. } else { 6. });
        }
        if copied {
            self.notify("Code copied")
        }
        if let Some(idx) = self.current {
            ui.add_space(18.);
            rule(ui);
            ui.add_space(13.);
            ui.columns(2, |cols| {
                if let Some(e) = idx.checked_sub(1).and_then(|j| self.toc.get(j)) {
                    cap(&mut cols[0], "PREVIOUS");
                    if cols[0]
                        .add(
                            Label::new(txt(&e.title, 16., ACCENT))
                                .wrap()
                                .sense(Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.go = Some(e.path.clone())
                    }
                }
                if let Some(e) = self.toc.get(idx + 1) {
                    cap(&mut cols[1], "NEXT");
                    if cols[1]
                        .add(
                            Label::new(txt(&e.title, 16., ACCENT))
                                .wrap()
                                .sense(Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.go = Some(e.path.clone())
                    }
                }
            });
        }
    }
    pub(super) fn read(&mut self, ui: &mut Ui) {
        let home = self.page.path == HOME;
        let mut scroll = ScrollArea::vertical()
            .id_salt("reader")
            .auto_shrink([false, false]);
        if let Some(y) = self.restore.take() {
            scroll = scroll.vertical_scroll_offset(y)
        }
        let output = scroll.show(ui, |ui| {
            let limit = if home {
                1180.
            } else if self.prefs.wide {
                1310.
            } else {
                838.
            };
            let w = ui.available_width();
            let pad = if w > 710. { 34. } else { 21. };
            let margin = ((w - limit) * 0.5).max(pad).round().min(125.) as i8;
            Frame::NONE
                .inner_margin(Margin::symmetric(margin, 26))
                .show(ui, |ui| {
                    ui.set_width(ui.available_width());
                    ui.spacing_mut().item_spacing.y = 5.;
                    if home {
                        self.home(ui)
                    } else {
                        self.body(ui)
                    }
                    ui.add_space(27.);
                    rule(ui);
                    ui.add_space(9.);
                    if ui
                        .add(
                            Label::new(txt(
                                "© Unity Technologies   /   Trademarks and terms of use",
                                12.5,
                                MUTED,
                            ))
                            .sense(Sense::click()),
                        )
                        .on_hover_cursor(CursorIcon::PointingHand)
                        .clicked()
                    {
                        self.go = Some("Manual/TermsOfUse".into())
                    }
                    ui.add_space(18.);
                });
        });
        self.offset = output.state.clamped_offset().y;
        let max = output.content_size.y - output.inner_rect.height();
        if max > 1. && !home {
            let r = output.inner_rect;
            ui.painter().rect_filled(
                Rect::from_min_size(
                    r.min,
                    vec2(r.width() * (self.offset / max).clamp(0., 1.), 2.),
                ),
                1,
                ACCENT,
            );
        }
    }
}
