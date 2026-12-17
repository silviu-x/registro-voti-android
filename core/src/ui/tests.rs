use super::*;
use egui::{Pos2, RawInput};

#[test]
fn grade_badges_have_readable_threshold_colors() {
    let palette = Palette::new(false, "Oceano");
    let colors = |value| kit::grade_colors(palette, value).1;
    let red = colors(4.99);
    let yellow = colors(5.);
    let green = colors(6.);
    assert!(red.r() > red.g() && red.r() > red.b());
    assert!(yellow.r() > yellow.g() && yellow.g() > yellow.b());
    assert!(green.g() > green.r() && green.g() > green.b());
    assert_ne!(colors(5.99), green);
    for pair in [6., 7., 8., 9., 10.].windows(2) {
        assert!(colors(pair[0]).g() > colors(pair[1]).g());
    }
    for light in [true, false] {
        for gradient in GRADIENTS {
            let p = Palette::new(light, gradient);
            for step in 200..=1000 {
                let (fill, ink) = kit::grade_colors(p, f64::from(step) / 100.);
                let luminance = |color| {
                    let c = egui::Rgba::from(color);
                    0.2126 * c.r() + 0.7152 * c.g() + 0.0722 * c.b()
                };
                let (a, b) = (luminance(fill), luminance(ink));
                assert!(
                    (a.max(b) + 0.05) / (a.min(b) + 0.05) >= 4.5,
                    "{step} {gradient} {light}"
                );
            }
        }
    }
}

#[test]
fn text_and_status_colors_contrast_in_all_eight_palettes() {
    fn luminance(c: egui::Color32) -> f32 {
        let channel = |x: u8| {
            let x = f32::from(x) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }

    for light in [true, false] {
        for gradient in GRADIENTS {
            let p = Palette::new(light, gradient);
            let check = |fg, bg| {
                let (a, b) = (luminance(fg), luminance(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(
                    ratio >= 4.5,
                    "{gradient}, light={light}, {fg:?} on {bg:?} = {ratio}"
                );
            };
            for bg in [p.bg, p.glow, p.card] {
                for fg in [p.ink, p.muted, p.danger, p.good, p.accent] {
                    check(fg, bg);
                }
            }
            check(p.on_accent, p.accent);
            check(p.ink, p.soft);
            check(p.accent, p.soft);
            for ink in [p.good, p.danger, p.muted] {
                check(ink, ink.lerp_to_gamma(p.card, 0.86));
            }
        }
    }
}

fn open(app: &mut App, owner: &str) {
    app.event(json!({"event":"session", "owner":owner, "account":"a".repeat(128)}));
    app.event(json!({"event":"book", "owner":owner, "book":Book::empty("2026-10-12").unwrap()}));
}

fn frame(app: &mut App, width: f32, height: f32, scale: f32) -> Vec<Value> {
    let ctx = Context::default();
    let mut nodes = Vec::new();
    let input = RawInput {
        screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(width, height))),
        ..Default::default()
    };
    for _ in 0..2 {
        let _ = ctx.run(input.clone(), |ctx| {
            nodes = app.draw(ctx, scale, true, false, 0.).nodes;
        });
    }
    serde_json::from_value(json!(nodes)).unwrap()
}

#[test]
fn privacy_precedes_login_and_password_is_private() {
    let mut app = App::default();
    app.back();
    assert!(app.commands.is_empty());
    let nodes = frame(&mut app, 390., 1500., 1.);
    assert!(nodes.iter().any(|n| n[2] == "Ho letto"));
    assert!(!nodes.iter().any(|n| n[2] == "Email"));
    app.event(json!({"event":"accepted"}));
    app.password = "never-in-accessibility".into();
    let nodes = frame(&mut app, 390., 1500., 1.);
    assert!(nodes
        .iter()
        .any(|n| n[1] == "password" && n[2] == "Password"));
    assert!(!json!(nodes).to_string().contains(&app.password));
}

#[test]
fn keyboard_corrections_keep_multiline_notes_and_ignore_stale_fields() {
    let mut app = App {
        accepted: true,
        today: "2026-10-12".into(),
        ..App::default()
    };
    open(&mut app, "guest");
    app.edit(None);
    let ctx = Context::default();
    let render = |app: &mut App, events| {
        let mut frame = FrameOutput::default();
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(400., 1600.))),
            events,
            ..Default::default()
        };
        let _ = ctx.run(input, |ctx| frame = app.draw(ctx, 1., false, false, 0.));
        frame
    };
    render(&mut app, vec![]);
    let fields = serde_json::to_value(render(&mut app, vec![]).nodes).unwrap();
    let bounds = &fields
        .as_array()
        .unwrap()
        .iter()
        .find(|f| f[1] == "field" && f[2] == "Nota")
        .unwrap()[0];
    let pos = pos2(
        bounds[0].as_f64().unwrap() as f32 + 22.,
        bounds[1].as_f64().unwrap() as f32 + 20.,
    );
    let tap = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    render(&mut app, vec![egui::Event::PointerMoved(pos), tap(true)]);
    let focus = render(&mut app, vec![tap(false)]).ime;
    assert!(focus.starts_with("note:"));
    let text = "Città 📖\nprova";
    let mut edit = json!({"field":focus, "owner":"guest", "note":[text, 7, 7]});
    app.edit_note(&ctx, &edit);
    assert_eq!(render(&mut app, vec![]).note, Some((text.into(), 7, 7)));
    edit["note"] = json!(["altro", 5, 5]);
    edit["owner"] = json!("user:other");
    app.edit_note(&ctx, &edit);
    edit["owner"] = json!("guest");
    edit["field"] = json!("note:old");
    app.edit_note(&ctx, &edit);
    assert_eq!(app.register.editor.as_ref().unwrap().note, text);
    let after = render(&mut app, vec![egui::Event::Text("!".into())]);
    assert_eq!(after.note, Some(("Città 📖!\nprova".into(), 8, 8)));
}

#[test]
fn drafts_follow_only_their_owner_and_back_needs_confirmation() {
    let mut app = App {
        accepted: true,
        today: "2026-10-12".into(),
        ..App::default()
    };
    let previous: Grade = serde_json::from_value(json!({
        "id":"g1", "subject":"Matematica", "value":7, "date":"2026-10-10",
        "note":"precedente","type":"Orale"
    }))
    .unwrap();
    open(&mut app, "user:a");
    app.edit(Some(previous.clone()));
    let edit = app.register.editor.as_mut().unwrap();
    edit.note = "solo di a".into();
    edit.row.raw = "8+".into();
    edit.row.day = "2026-10-11".into();
    edit.row.kind = "Laboratorio".into();
    edit.row.subject = "Italiano".into();
    let expected = edit.row.clone();
    app.back();
    assert_eq!(app.stack.last(), Some(&Panel::Discard));
    app.back();
    assert_eq!(app.stack.last(), Some(&Panel::Edit));
    open(&mut app, "guest");
    assert!(app.register.editor.is_none());
    app.edit(None);
    app.register.editor.as_mut().unwrap().note = "guest draft".into();
    open(&mut app, "user:b");
    app.event(json!({"event":"result","owner":"user:a","kind":"save"}));
    assert!(app.register.editor.is_none() && app.stack.is_empty());
    open(&mut app, "user:a");
    let edit = app.register.editor.as_ref().unwrap();
    assert_eq!(edit.row, expected);
    assert_eq!(edit.old, Some(previous));
    assert_eq!(edit.note, "solo di a");
    open(&mut app, "guest");
    assert_eq!(app.register.editor.as_ref().unwrap().note, "guest draft");
}

#[test]
fn a_retry_uses_the_same_id_and_another_grade_gets_a_new_one() {
    let mut app = App {
        accepted: true,
        today: "2026-10-12".into(),
        ..App::default()
    };
    open(&mut app, "user:a");
    app.edit(None);
    let edit = app.register.editor.as_mut().unwrap();
    edit.row.raw = "8".into();
    edit.note = "prova".into();
    edit.another = true;
    let change = Change::Save {
        old: None,
        draft: edit.row.clone(),
        note: edit.note.clone(),
        id: edit.id.clone(),
        ts: edit.ts,
    };
    app.save(change.clone());
    app.save(change.clone());
    assert_eq!(app.commands.len(), 1);
    let first = app.commands.pop().unwrap();
    assert_eq!(first["owner"], "user:a");
    app.event(json!({"event":"result","owner":"user:b","kind":"save"}));
    assert!(app.busy);
    app.event(json!({"event":"result","owner":"user:a","error":"Offline"}));
    assert_eq!(app.stack.last(), Some(&Panel::Message));
    app.back();
    let restored = app.register.editor.as_ref().unwrap();
    assert_eq!(restored.note, "prova");
    assert_eq!(restored.id, first["change"]["id"]);
    app.save(change);
    assert_eq!(app.commands.pop(), Some(first.clone()));
    app.event(json!({"event":"result","owner":"user:a","kind":"save"}));
    let next = app.register.editor.as_ref().unwrap();
    assert!(!next.dirty() && next.row.raw.is_empty());
    assert_ne!(next.id, first["change"]["id"]);
    app.back();
    assert!(app.register.editor.is_none());
}

#[test]
fn every_tab_renders_with_large_text_and_long_records() {
    let mut app = App {
        accepted: true,
        size: "Molto grande".into(),
        ..App::default()
    };
    open(&mut app, "guest");
    let name = "Materia".repeat(20);
    app.event(json!({"event":"book","owner":"guest","book":{
        "v":1, "demo":false, "subjects":[name],
        "grades":[{"id":"g1","subject":name,"value":7.5,"date":"2026-01-31","note":"città e scienza ".repeat(120)}],
        "settings":{"cutoff":"2026-01-31","mode":"subjects"}
    }}));
    for (width, height) in [(306., 610.), (740., 292.)] {
        for (tab, label) in TABS.iter().enumerate() {
            app.register.tab = tab;
            let nodes = frame(&mut app, width, height, 2.0);
            assert!(nodes.iter().any(|n| n[1] == "selected" && n[2] == *label));
            assert!(nodes.iter().all(|n| {
                let b = &n[0];
                b[0].as_f64().unwrap() >= 0.
                    && b[1].as_f64().unwrap() >= 0.
                    && b[2].as_f64().unwrap() <= f64::from(width)
                    && b[3].as_f64().unwrap() <= f64::from(height)
            }));
        }
    }
}

#[test]
fn empty_ocr_explains_the_result_and_keeps_import_in_the_back_stack() {
    let mut app = App {
        accepted: true,
        today: "2026-10-12".into(),
        ..App::default()
    };
    open(&mut app, "guest");
    app.push(Panel::Screenshot);
    app.event(json!({"event":"scan","owner":"guest","rows":[]}));
    assert_eq!(app.stack.last(), Some(&Panel::ScanEmpty(false)));
    let nodes = frame(&mut app, 310., 1050., 2.);
    assert!(nodes.iter().any(|n| n[2] == "Nessun nuovo voto"));
    assert!(nodes.iter().any(|n| n[2] == "Scegli un altro screenshot"));
    app.back();
    assert_eq!(app.stack.last(), Some(&Panel::Screenshot));

    app.push(Panel::ScanEmpty(true));
    let nodes = frame(&mut app, 310., 1050., 2.);
    assert!(nodes
        .iter()
        .any(|n| n[2] == "I voti riconosciuti sono già nel registro."));
}

#[test]
fn update_card_keeps_the_release_link_and_can_be_dismissed() {
    for action in ["Scarica su GitHub", "Più tardi"] {
        let mut app = App {
            accepted: true,
            ..App::default()
        };
        open(&mut app, "guest");
        app.event(json!({"event":"update","version":"4.9.9"}));
        let ctx = Context::default();
        let render = |app: &mut App, events| {
            let mut out = FrameOutput::default();
            let input = RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(310., 1050.))),
                events,
                ..Default::default()
            };
            let _ = ctx.run(input, |ctx| out = app.draw(ctx, 2., false, false, 0.));
            serde_json::to_value(out.nodes).unwrap()
        };
        render(&mut app, vec![]);
        let nodes = render(&mut app, vec![]);
        assert!(nodes
            .as_array()
            .unwrap()
            .iter()
            .any(|n| n[2] == "È disponibile Registro Voti 4.9.9."));
        let bounds = &nodes
            .as_array()
            .unwrap()
            .iter()
            .find(|n| n[2] == action)
            .unwrap()[0];
        let middle = |first: usize, second: usize| {
            (bounds[first].as_f64().unwrap() + bounds[second].as_f64().unwrap()) as f32 * 0.5
        };
        let pos = pos2(middle(0, 2), middle(1, 3));
        let tap = |pressed| egui::Event::PointerButton {
            pos,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::NONE,
        };
        render(&mut app, vec![egui::Event::PointerMoved(pos), tap(true)]);
        render(&mut app, vec![tap(false)]);
        assert!(app.stack.is_empty() && app.update.is_empty());
        if action == "Scarica su GitHub" {
            assert_eq!(
                app.commands,
                [json!({"op":"link","link":"update","version":"4.9.9","owner":"guest"})]
            );
        } else {
            assert!(app.commands.is_empty());
        }
    }
}

#[test]
fn page_entrance_fades_without_moving_controls() {
    let mut app = App {
        accepted: true,
        ..App::default()
    };
    open(&mut app, "guest");
    let context = Context::default();
    let render = |app: &mut App, time, animate, events| {
        let input = RawInput {
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut nodes = Vec::new();
        let out = context.run(input, |ctx| {
            nodes = app.draw(ctx, 1., false, animate, 0.).nodes
        });
        let card_alpha = out.shapes.iter().find_map(|s| match &s.shape {
            egui::Shape::Rect(rect) if rect.corner_radius == egui::CornerRadius::same(20) => {
                Some(rect.fill.a())
            }
            _ => None,
        });
        (serde_json::to_value(nodes).unwrap(), card_alpha)
    };
    let home = render(&mut app, 0., true, vec![]);
    let settings = home
        .0
        .as_array()
        .unwrap()
        .iter()
        .find(|n| n[2] == "Impostazioni")
        .unwrap();
    let middle = |first: usize, last: usize| {
        ((settings[0][first].as_f64().unwrap() + settings[0][last].as_f64().unwrap()) * 0.5) as f32
    };
    let pos = pos2(middle(0, 2), middle(1, 3));
    let tap = |pressed| egui::Event::PointerButton {
        pos,
        button: egui::PointerButton::Primary,
        pressed,
        modifiers: egui::Modifiers::NONE,
    };
    render(
        &mut app,
        0.97,
        true,
        vec![egui::Event::PointerMoved(pos), tap(true)],
    );
    render(&mut app, 1., true, vec![tap(false)]);
    let outgoing = render(&mut app, 1.08, true, vec![]);
    assert_eq!(outgoing.0, home.0);
    assert!(outgoing.1 < home.1);
    let entering = render(&mut app, 1.11, true, vec![]);
    let mid = render(&mut app, 1.29, true, vec![]);
    let settled = render(&mut app, 1.38, true, vec![]);
    assert_eq!(entering.0, settled.0);
    assert_eq!(mid.0, settled.0);
    assert!(entering.1.unwrap() < 80 && entering.1 < mid.1);
    assert!(mid.1 < settled.1 && settled.1 == Some(255));
    app.register.tab = 0;
    render(&mut app, 2., false, vec![]);
    app.register.tab = 5;
    assert_eq!(render(&mut app, 3., false, vec![]), settled);
}

#[test]
fn new_grade_popup_preserves_the_page_and_confirms_before_discarding() {
    let mut app = App {
        accepted: true,
        ..App::default()
    };
    open(&mut app, "guest");
    app.register.tab = 2;
    app.edit(None);
    let nodes = frame(&mut app, 380., 900., 1.);
    assert!(nodes.iter().any(|n| n[2] == "Nuovo voto"));
    assert!(nodes.iter().any(|n| n[2] == "Importa da screenshot"));
    assert!(nodes.iter().any(|n| n[2] == "Salva voto"));
    assert!(!nodes.iter().any(|n| n[2] == "+ Nuovo voto"));
    app.register.editor.as_mut().unwrap().row.raw = "7+".into();
    app.back();
    assert_eq!(app.stack.last(), Some(&Panel::Discard));
    app.back();
    assert_eq!(app.register.editor.as_ref().unwrap().row.raw, "7+");
    assert_eq!(app.register.tab, 2);
}

#[test]
fn screenshot_submenu_keeps_the_manual_draft_and_reviews_rows_in_a_popup() {
    let mut app = App {
        accepted: true,
        ..App::default()
    };
    open(&mut app, "guest");
    app.register.tab = 2;
    app.edit(None);
    app.register.editor.as_mut().unwrap().row.raw = "7+".into();
    app.push(Panel::Screenshot);

    let chooser = frame(&mut app, 390., 900., 1.);
    assert!(chooser.iter().any(|n| n[2] == "Scegli uno screenshot"));
    assert!(chooser.iter().any(|n| n[2] == "Torna a Nuovo voto"));
    assert!(!chooser
        .iter()
        .any(|n| n[2] == "‹  Indietro" || n[2] == "Salva voto"));

    let ctx = Context::default();
    let mut paint = || {
        let input = RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(390., 900.))),
            ..Default::default()
        };
        ctx.run(input, |ctx| {
            app.draw(ctx, 1., false, false, 0.);
        })
    };
    paint();
    let shapes = paint().shapes;
    let position = |label| {
        shapes.iter().position(|clipped| {
            matches!(&clipped.shape, egui::Shape::Text(text) if text.galley.text() == label)
        }).unwrap()
    };
    assert!(position("Nuovo voto") < position("Scegli uno screenshot"));

    app.event(json!({"event":"scan","owner":"guest","rows":[
        {"subject":"Matematica","raw":"8","day":"2026-10-12","type":"Scritto"}
    ]}));
    let review = frame(&mut app, 390., 900., 1.);
    assert!(review.iter().any(|n| n[2] == "Rivedi i voti"));
    assert!(review.iter().any(|n| n[2] == "Importa (1)"));
    assert!(!review
        .iter()
        .any(|n| n[2] == "‹  Indietro" || n[2] == "Salva voto"));

    app.push(Panel::Pick(Pick::Ocr(0)));
    app.back();
    assert_eq!(app.register.rows[0].day, "2026-10-12");
    app.back();
    assert_eq!(app.stack.last(), Some(&Panel::Edit));
    assert_eq!(app.register.editor.as_ref().unwrap().row.raw, "7+");
    assert!(app.register.rows.is_empty());
    assert_eq!(app.register.tab, 2);
}

#[test]
fn calendar_popup_keeps_the_settings_page_and_hides_its_controls_from_accessibility() {
    let mut app = App {
        accepted: true,
        ..App::default()
    };
    open(&mut app, "guest");
    app.register.tab = 5;
    app.open_cutoff_calendar("2027-01-31");
    let popup = frame(&mut app, 350., 650., 1.);
    assert!(popup.iter().any(|n| n[2] == "Gennaio 2027"));
    assert!(!popup
        .iter()
        .any(|n| n[2] == "Registro scolastico" || n[2] == "Impostazioni"));
    assert!(popup.iter().any(|n| n[2] == "Salva data"));
    app.back();
    assert_eq!(app.register.tab, 5);
    assert!(frame(&mut app, 350., 650., 1.)
        .iter()
        .any(|n| n[2] == "Registro scolastico"));
}

#[test]
fn every_graphic_keeps_text_readable_in_both_themes() {
    fn luminance(c: egui::Color32) -> f32 {
        let channel = |x: u8| {
            let x = f32::from(x) / 255.;
            if x <= 0.04045 {
                x / 12.92
            } else {
                ((x + 0.055) / 1.055).powf(2.4)
            }
        };
        0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
    }
    assert_eq!(DESIGN_IDS.len(), DESIGN_INFO.len());
    for id in DESIGN_IDS {
        for light in [true, false] {
            let p = Palette::design(id, light, "Oceano");
            let check = |what: &str, fg, bg| {
                let (a, b) = (luminance(fg), luminance(bg));
                let ratio = (a.max(b) + 0.05) / (a.min(b) + 0.05);
                assert!(ratio >= 4.5, "design {id:?} light={light} {what} = {ratio}");
            };
            check("ink on card", p.ink, p.card);
            check("ink on bg", p.ink, p.bg);
            check("ink on soft", p.ink, p.soft);
            check("muted on card", p.muted, p.card);
            check("accent on card", p.accent, p.card);
            check("on_accent on accent", p.on_accent, p.accent);
            check("danger on card", p.danger, p.card);
            check("good on card", p.good, p.card);
        }
    }
}

#[test]
fn the_chosen_graphic_is_marked_and_saved() {
    let mut app = App::default();
    app.event(json!({"event":"boot","accepted":true,"design":"06","theme":"Scuro","gradient":"Oceano","size":"Standard","sound":"on","volume":"Medio"}));
    open(&mut app, "guest");
    app.push(Panel::Pick(Pick::Design));
    let nodes = frame(&mut app, 390., 900., 1.);
    let selected: Vec<_> = nodes.iter().filter(|n| n[1] == "selected").collect();
    assert_eq!(selected.len(), 1);
    assert!(selected[0][2].as_str().unwrap().starts_with("Terminale"));
}
