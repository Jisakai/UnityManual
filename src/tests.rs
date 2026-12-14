use super::*;
#[test]
fn picker_navigation_prevents_simultaneous_import() {
    let ctx = Context::default();
    style::setup(&ctx);
    let active = importer::edition("6.5");
    let mut picker = importer::Manager::new(
        PathBuf::from("Cargo.toml").join("not-a-library"),
        importer::edition("6.3").unwrap(),
    );
    // The folder cannot exist. A launch attempt will always set an error,
    // without ever starting an importer or requesting a real download.
    let pos = pos2(309., 232.);
    let button = |pressed| Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    };
    let frame = |picker: &mut importer::Manager, events: Vec<Event>, close: bool| {
        let mut raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920., 600.))),
            events,
            ..Default::default()
        };
        if close {
            raw.viewports
                .get_mut(&ViewportId::ROOT)
                .unwrap()
                .events
                .push(ViewportEvent::Close);
        }
        let mut open = None;
        let mut out = ctx.run_ui(raw, |ui| open = picker.draw(ui, active));
        out.textures_delta.clear();
        open
    };
    for action in ["escape", "close", "download"] {
        frame(&mut picker, vec![], false);
        frame(&mut picker, vec![Event::PointerMoved(pos)], false);
        frame(
            &mut picker,
            vec![Event::PointerMoved(pos), button(true)],
            false,
        );
        let mut events = vec![Event::PointerMoved(pos), button(false)];
        if action == "escape" {
            events.push(Event::Key {
                key: Key::Escape,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            });
        }
        let open = frame(&mut picker, events, action == "close");
        assert_eq!(open, if action == "escape" { active } else { None });
        assert_eq!(
            !picker.error.is_empty(),
            action == "download",
            "{action}: {}",
            picker.error
        );
    }
}

#[test]
fn picker_clicks_switch_real_libraries_and_return_to_reader() {
    let Some(path) = std::env::var_os("UNITY_TEST_LIBRARY") else {
        return;
    };
    let ctx = Context::default();
    style::setup(&ctx);
    let mut shell = Shell::new(path.into(), None, Backdrop::Solid, None);
    shell.manage(&ctx, importer::edition("6.5").unwrap(), None, String::new());
    let draw = |shell: &mut Shell, events: Vec<Event>| {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(920., 600.))),
            events,
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| shell.draw(ui));
        out.textures_delta.clear();
    };
    let click = |shell: &mut Shell, pos: Pos2| {
        draw(shell, vec![]);
        draw(shell, vec![Event::PointerMoved(pos)]);
        for pressed in [true, false] {
            draw(
                shell,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: PointerButton::Primary,
                        pressed,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        }
        draw(shell, vec![]);
    };
    for name in ["6.7", "6.3", "2022.3", "6.0", "6.6", "6.5"] {
        let row = EDITIONS.iter().position(|v| v.name == name).unwrap();
        let y = 132. + 37. * row as f32;
        click(&mut shell, pos2(105., y));
        assert_eq!(shell.manager.as_ref().unwrap().selected.name, name);
        click(&mut shell, pos2(309., 232.));
        assert!(shell.manager.is_none(), "open {name}");
        assert_eq!(shell.reader.as_ref().unwrap().db.1.name, name);
        click(&mut shell, pos2(36., 31.));
        assert_eq!(shell.manager.as_ref().unwrap().selected.name, name);
    }
}

#[test]
fn unity_67_has_its_own_library_and_preferences() {
    let edition = importer::edition("6.7").expect("Unity 6.7 in the version picker");
    assert_eq!(edition.series, "6000.7");
    assert_eq!(edition.filename(), "Manual-6.7.db");
    assert_eq!(edition.config(), "reader-67.json");
}

#[test]
fn progress_follows_the_worker_without_early_success() {
    for (line, percent) in [
        ("Download 50000000 100000000", 0.5),
        ("Pages 25 100", 0.25),
        ("Images 80 100", 0.8),
        ("Optimize 3 4", 0.75),
    ] {
        assert_eq!(importer::progress(line).1, Some(percent));
    }
    for line in ["Images 15 0", "Pages 5", "Ready.", "Index built: 123 bytes"] {
        assert_eq!(importer::progress(line).1, None);
    }
}
#[test]
fn switch_between_installed_editions_in_one_window() {
    let Some(path) = std::env::var_os("UNITY_TEST_LIBRARY") else {
        return;
    };
    let folder = PathBuf::from(path);
    let mut app = Shell::new(folder.clone(), None, Backdrop::Solid, None);
    let ctx = Context::default();
    style::setup(&ctx);
    for &v in EDITIONS {
        app.switch(&ctx, v).unwrap();
        assert_eq!(importer::preferred(&folder, Some(v.name)), v);
        let r = app.reader.as_mut().unwrap();
        assert_eq!(r.db.1, v);
        assert_eq!(r.page.path, HOME);
        assert!(r.prefs.recent.is_empty());
        assert!(!r.db.search("Rigidbody", 0).unwrap().is_empty());
        for entry in &r.toc {
            assert!(r.db.page(&entry.path).is_ok(), "{} {}", v.name, entry.path);
        }
        r.open("Manual/class-Rigidbody", true).unwrap();
        r.open("ScriptReference/MonoBehaviour.Update", true)
            .unwrap();
        if v.id == 20223 {
            r.open("Manual/AudioReference", true).unwrap();
            assert_eq!(r.page.blocks.len(), 9);
            r.open("Manual/ScriptingSection", true).unwrap();
            r.open("Manual/IL2CPP", true).unwrap();
        }
    }
}
#[test]
fn version_label_does_not_depend_on_unbundled_arrow_glyphs() {
    let ctx = Context::default();
    style::setup(&ctx);
    let mut reader = Reader::new(Path::new("dist/Manual-6.5.db"), None).unwrap();
    let mut out = ctx.run_ui(RawInput::default(), |ui| reader.draw(ui));
    out.textures_delta.clear();
    assert!(
        out.shapes
            .iter()
            .any(|s| matches!(&s.shape,Shape::Text(t) if t.pos.y<62. && t.galley.text() == "6.5"))
    );
}
#[test]
fn version_control_remains_visible_after_a_compact_import() {
    let ctx = Context::default();
    style::setup(&ctx);
    let mut reader = Reader::new(Path::new("dist/Manual-6.5.db"), None).unwrap();
    for width in [720., 920., 1300.] {
        let raw = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, 600.))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| reader.draw(ui));
        out.textures_delta.clear();
        assert!(out.shapes.iter().any(|s|matches!(&s.shape,Shape::Text(t) if t.pos.y<62. && t.galley.text().starts_with("6.5"))), "version badge at {width}");
    }
}
#[test]
fn importer_matches_reader_and_switches_offline() {
    let ctx = Context::default();
    style::setup(&ctx);
    let mut manager = importer::Manager::new(PathBuf::from("dist"), EDITIONS[0]);
    assert!(manager.installed.contains(&65));
    let raw = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(890., 570.))),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| {
        manager.draw(ui, None);
    });
    out.textures_delta.clear();
    for (p, c) in [
        (pos2(5., 5.), TOOLBAR),
        (pos2(5., 100.), PANEL),
        (pos2(280., 75.), EDITOR),
    ] {
        let fills: Vec<_> = out
            .shapes
            .iter()
            .filter_map(|s| match &s.shape {
                Shape::Rect(r)
                    if s.clip_rect.contains(p) && r.rect.contains(p) && r.fill.a() != 0 =>
                {
                    Some(r.fill)
                }
                _ => None,
            })
            .collect();
        assert_eq!(fills, [c]);
    }
    let v = EDITIONS.iter().find(|v| v.name == "6.3").unwrap();
    assert_ne!(
        v.config(),
        EDITIONS.iter().find(|v| v.name == "6.5").unwrap().config()
    );
}

#[test]
fn prefers_the_last_installed_edition_then_the_newest_available() {
    // Discovery checks filenames. Keep the fixture independent of the user's library.
    let folder = std::env::temp_dir().join(format!("manual-picker-{}", std::process::id()));
    std::fs::create_dir(&folder).unwrap();
    let older = folder.join("Manual-6.5.db");
    let newer = folder.join("Manual-6.7.db");
    std::fs::File::create_new(&older).unwrap();
    assert_eq!(importer::preferred(&folder, Some("6.3")).name, "6.5");
    assert_eq!(importer::preferred(&folder, Some("../../6.3")).name, "6.5");
    std::fs::File::create_new(&newer).unwrap();
    assert_eq!(importer::preferred(&folder, None).name, "6.7");
    assert_eq!(importer::preferred(&folder, Some("6.3")).name, "6.7");
    assert_eq!(importer::preferred(&folder, Some("6.5")).name, "6.5");
    std::fs::remove_file(newer).unwrap();
    std::fs::remove_file(older).unwrap();
    std::fs::remove_dir(folder).unwrap();
}
#[test]
fn a_second_edition_uses_a_separate_pack() {
    let root = std::env::temp_dir().join(format!("edition-check-{}", std::process::id()));
    std::fs::create_dir_all(&root).unwrap();
    let file = root.join("Manual-6.3.db");
    let db = rusqlite::Connection::open(&file).unwrap();
    db.pragma_update(None, "user_version", 63).unwrap();
    drop(db);
    let opened = Library::open(&file);
    let valid = opened.is_ok();
    drop(opened);
    let wrong = root.join("Manual-6.5.db");
    std::fs::rename(&file, &wrong).unwrap();
    let mismatched = Library::open(&wrong).is_ok();
    std::fs::remove_file(wrong).unwrap();
    std::fs::remove_dir(root).unwrap();
    assert!(valid, "6.3 must be readable");
    assert!(
        !mismatched,
        "never open a different edition under the 6.5 label"
    );
}
#[test]
fn one_dark_controls_use_the_supplied_srgb_and_alpha() {
    let rgba = Color32::from_rgba_unmultiplied;
    assert_eq!(ACCENT, rgba(0x61, 0xaf, 0xef, 255));
    assert_eq!(LINE, rgba(255, 255, 255, 0x18));
    assert_eq!(ACTIVE, rgba(0x3e, 0x44, 0x51, 0xb8));
    assert_eq!(HOVER, rgba(0x35, 0x3b, 0x48, 0xa0));
    let ctx = egui::Context::default();
    style::setup(&ctx);
    let look = ctx.global_style();
    assert_eq!(look.visuals.window_fill, rgba(0x28, 0x2c, 0x34, 0xe6));
    assert_eq!(look.visuals.panel_fill, rgba(0x1c, 0x20, 0x26, 0x8a));
}
#[test]
fn one_dark_translucent_surfaces_are_painted_by_the_reader() {
    let mut reader = Reader::new(Path::new("dist/Manual-6.5.db"), None).unwrap();
    let ctx = egui::Context::default();
    style::setup(&ctx);
    let raw = egui::RawInput {
        screen_rect: Some(egui::Rect::from_min_size(
            egui::Pos2::ZERO,
            egui::vec2(1300., 840.),
        )),
        ..Default::default()
    };
    let mut out = ctx.run_ui(raw, |ui| reader.draw(ui));
    out.textures_delta.clear();
    for (color, w, h) in [
        (TOOLBAR, 1150., 40.),
        (PANEL, 180., 500.),
        (EDITOR, 700., 500.),
    ] {
        assert!(out.shapes.iter().any(|s|matches!(&s.shape, egui::Shape::Rect(r) if r.fill == color && r.rect.width()>w && r.rect.height()>h)), "missing One Dark surface: {color:?}");
    }
}
#[test]
fn one_dark_panes_do_not_stack_tints_over_the_backdrop() {
    let mut reader = Reader::new(Path::new("dist/Manual-6.5.db"), None).unwrap();
    reader.backdrop = Backdrop::Acrylic;
    let ctx = egui::Context::default();
    style::setup(&ctx);
    for page in [HOME, "Manual/class-Rigidbody"] {
        reader.open(page, false).unwrap();
        let raw = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(1300., 840.))),
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw, |ui| reader.draw(ui));
        out.textures_delta.clear();
        // Sample empty gutters, not text, images or the active navigation row.
        for (point, expected) in [
            (pos2(275., 75.), EDITOR),
            (pos2(5., 120.), PANEL),
            (pos2(8., 8.), TOOLBAR),
        ] {
            let fills: Vec<_> = out
                .shapes
                .iter()
                .filter_map(|s| match &s.shape {
                    Shape::Rect(r)
                        if s.clip_rect.contains(point)
                            && r.rect.contains(point)
                            && r.fill.a() != 0 =>
                    {
                        Some(r.fill)
                    }
                    _ => None,
                })
                .collect();
            assert_eq!(fills, [expected], "{page} background at {point:?}");
        }
    }
}
#[test]
fn browse_and_find_offline() {
    let db = Library::open("dist/Manual-6.5.db").unwrap();
    let toc = db.contents().unwrap();
    assert!(
        toc.iter()
            .any(|e| e.path == "Manual/class-Rigidbody" && e.depth > 0)
    );
    assert!(
        db.search("rigidbody mass", 1)
            .unwrap()
            .iter()
            .any(|e| e.path == "Manual/class-Rigidbody")
    );
    assert!(
        db.search("MonoBehaviour.Update()", 2)
            .unwrap()
            .iter()
            .any(|e| e.path == "ScriptReference/MonoBehaviour.Update")
    );
    assert!(db.search("++\"", 0).unwrap().is_empty());
    assert!(
        db.image("uploads/Main/physics-multi-scene-pool.png")
            .unwrap()
            .len()
            > 1000
    );
}
#[test]
fn open_offline_home_from_installed_pack() {
    let db = Library::open("dist/Manual-6.5.db").expect("installed offline pack");
    let home = db.page("Manual/UnityManual").unwrap();
    assert_eq!(home.title, "Unity 6.5 User Manual");
    assert!(!home.blocks.is_empty());
}

#[test]
fn reader_navigation_and_saved_pages() {
    let mut reader = Reader::new(std::path::Path::new("dist/Manual-6.5.db"), None).unwrap();
    assert_eq!(reader.page.path, library::HOME);
    reader.offset = 260.0;
    reader.open("Manual/class-Rigidbody", true).unwrap();
    reader.toggle_saved();
    assert!(reader.saved());
    reader
        .open("ScriptReference/Rigidbody.AddForce", true)
        .unwrap();
    assert!(!reader.saved());
    reader.travel(false);
    assert!(reader.saved());
    reader.travel(false);
    assert_eq!(reader.restore, Some(260.0));
    reader.travel(true);
    assert_eq!(reader.page.path, "Manual/class-Rigidbody");
    assert!(reader.open("https://example.org", true).is_err());
    assert_eq!(reader.page.path, "Manual/class-Rigidbody");
}
#[test]
fn low_memory_assets_and_legacy_links() {
    let db = Library::open("dist/Manual-6.5.db").unwrap();
    for key in [
        "2dintro.jpg",
        "ui-land.jpg",
        "xr-land.jpg",
        "ex-direct-indirect-noise.jpeg",
        "monobehaviour_flowchart.svg",
    ] {
        let bytes = db.image(&format!("uploads/Main/{key}")).unwrap();
        let img = image::load_from_memory(&bytes).expect(key);
        assert!(img.width().max(img.height()) <= 2048 && img.width() * img.height() <= 2_500_000);
    }
    assert_eq!(
        db.page("Manual/coroutines").unwrap().path,
        "Manual/Coroutines"
    );
    assert!(
        db.0.query_row("PRAGMA cache_size", [], |row| row.get::<_, i32>(0))
            .unwrap()
            .abs()
            <= 1024
    );
}
#[test]
fn render_real_manual_on_wide_and_compact_windows() {
    let mut reader = Reader::new(std::path::Path::new("dist/Manual-6.5.db"), None).unwrap();
    let ctx = egui::Context::default();
    style::setup(&ctx);
    for path in [
        library::HOME,
        "Manual/class-Rigidbody",
        "Manual/class-MonoBehaviour",
        "ScriptReference/MonoBehaviour.Update",
        "Manual/Glossary",
    ] {
        reader.open(path, true).unwrap();
        for width in [1280.0, 780.0] {
            let raw = egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    egui::Pos2::ZERO,
                    egui::vec2(width, 800.),
                )),
                ..Default::default()
            };
            let mut out = ctx.run_ui(raw, |ui| reader.draw(ui));
            // Headless frames have no GPU backend to consume uploads.
            out.textures_delta.clear();
            assert!(out.shapes.len() > 20, "{path}");
        }
    }
}
