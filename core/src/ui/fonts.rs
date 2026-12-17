//! Typefaces of the graphics. Each graphic has a body face and a display face for titles.
use egui::{FontData, FontDefinitions, FontFamily};
use std::sync::{Arc, OnceLock};

static SYSTEM: OnceLock<Vec<u8>> = OnceLock::new();

/// Registers the system face (Roboto on Android). It stays the fallback for glyphs a design font lacks.
pub fn set_system_font(bytes: Vec<u8>) {
    let _ = SYSTEM.set(bytes);
}

pub fn display() -> FontFamily {
    FontFamily::Name("display".into())
}

/// (body, display) font names of each graphic, in the order of `DESIGN_IDS`. None keeps the system face.
const FACES: [(Option<&str>, Option<&str>); 12] = [
    (None, None),
    (Some("caveat"), Some("caveat")),
    (Some("patrick-hand"), Some("patrick-hand")),
    (Some("caslon"), Some("caslon")),
    (Some("archivo"), Some("archivo")),
    (Some("bricolage"), Some("bricolage")),
    (Some("plex-mono"), Some("vt323")),
    (Some("fredoka"), Some("fredoka")),
    (Some("outfit"), Some("outfit")),
    (Some("courier-prime"), Some("syne")),
    (Some("plex-mono"), Some("architects")),
    (None, None),
];

fn bytes(name: &str) -> &'static [u8] {
    match name {
        "caveat" => include_bytes!("../../assets/fonts/caveat.ttf"),
        "patrick-hand" => include_bytes!("../../assets/fonts/patrick-hand.ttf"),
        "caslon" => include_bytes!("../../assets/fonts/caslon.ttf"),
        "courier-prime" => include_bytes!("../../assets/fonts/courier-prime.ttf"),
        "archivo" => include_bytes!("../../assets/fonts/archivo.ttf"),
        "bricolage" => include_bytes!("../../assets/fonts/bricolage.ttf"),
        "vt323" => include_bytes!("../../assets/fonts/vt323.ttf"),
        "fredoka" => include_bytes!("../../assets/fonts/fredoka.ttf"),
        "outfit" => include_bytes!("../../assets/fonts/outfit.ttf"),
        "syne" => include_bytes!("../../assets/fonts/syne.ttf"),
        "architects" => include_bytes!("../../assets/fonts/architects.ttf"),
        _ => include_bytes!("../../assets/fonts/plex-mono.ttf"),
    }
}

/// Font set for graphic number `n` (0 is Classica). Always defines the "display" family.
pub fn definitions(n: usize) -> FontDefinitions {
    let mut defs = FontDefinitions::default();
    if let Some(system) = SYSTEM.get() {
        defs.font_data.insert(
            "system".into(),
            Arc::new(FontData::from_owned(system.clone())),
        );
        defs.families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, "system".into());
    }
    let (body, title) = FACES[n];
    for name in [body, title].into_iter().flatten() {
        defs.font_data
            .entry(name.into())
            .or_insert_with(|| Arc::new(FontData::from_static(bytes(name))));
    }
    if let Some(name) = body {
        defs.families
            .get_mut(&FontFamily::Proportional)
            .unwrap()
            .insert(0, name.into());
    }
    let mut display = defs.families[&FontFamily::Proportional].clone();
    if let Some(name) = title {
        display.insert(0, name.into());
    }
    defs.families.insert(display_family(), display);
    defs
}

fn display_family() -> FontFamily {
    display()
}
