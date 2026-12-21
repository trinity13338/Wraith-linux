//! Wraith's palette, as in the Android app: a dark base, translucent "glass" surfaces and one accent
//! colour (presets, the colour of your photo, or the desktop's accent). Fonts come from fontconfig.

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, FontId, Stroke, Visuals};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

static CJK: AtomicBool = AtomicBool::new(false);
pub fn has_cjk() -> bool { CJK.load(Ordering::Relaxed) }

#[derive(Clone, Copy, PartialEq)]
pub struct Palette {
    pub bg: Color32, pub glass: Color32, pub glass_high: Color32, pub stroke: Color32,
    pub text: Color32, pub muted: Color32, pub faint: Color32,
    pub accent: Color32, pub on_accent: Color32, pub accent_soft: Color32,
    pub good: Color32, pub warn: Color32, pub bad: Color32,
    /// Opaque surfaces for menus, text fields and dialogs.
    pub surface: Color32, pub surface_high: Color32, pub surface_highest: Color32, pub outline: Color32,
}

const fn c(hex: u32) -> Color32 { Color32::from_rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8) }
fn argb(hex: u32) -> Color32 { Color32::from_rgba_unmultiplied((hex >> 16) as u8, (hex >> 8) as u8, hex as u8, (hex >> 24) as u8) }

/// Accent presets (key, colour); "photo" and "system" are resolved at runtime.
pub const ACCENTS: &[(&str, Color32)] = &[
    ("sakura", c(0xF2A7D8)), ("lavender", c(0xB8A6FF)), ("mint", c(0x8BE6C6)),
    ("ice", c(0x8FD0FF)), ("amber", c(0xFFC978)), ("coral", c(0xFF9E8A)),
];
pub fn preset(key: &str) -> Option<Color32> { ACCENTS.iter().find(|(k, _)| *k == key).map(|(_, c)| *c) }
pub fn accent_name(key: &str) -> &'static str {
    match key {
        "sakura" => crate::tr!("Сакура", "Sakura"), "lavender" => crate::tr!("Лаванда", "Lavender"), "mint" => crate::tr!("Мята", "Mint"),
        "ice" => crate::tr!("Лёд", "Ice"), "amber" => crate::tr!("Янтарь", "Amber"), "coral" => crate::tr!("Коралл", "Coral"),
        "photo" => crate::tr!("Из фото", "From photo"), _ => crate::tr!("Система", "System"),
    }
}

pub fn luminance(c: Color32) -> f32 {
    let f = |v: u8| { let v = v as f32 / 255.0; if v <= 0.03928 { v / 12.92 } else { ((v + 0.055) / 1.055).powf(2.4) } };
    0.2126 * f(c.r()) + 0.7152 * f(c.g()) + 0.0722 * f(c.b())
}
pub fn lerp(a: Color32, b: Color32, t: f32) -> Color32 {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round().clamp(0.0, 255.0) as u8;
    let (a, b) = (a.to_srgba_unmultiplied(), b.to_srgba_unmultiplied());
    Color32::from_rgba_unmultiplied(f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2]), f(a[3], b[3]))
}
/// The colour with a new opacity (0..1), whatever its alpha was.
pub fn alpha(c: Color32, a: f32) -> Color32 {
    let [r, g, b, _] = c.to_srgba_unmultiplied();
    Color32::from_rgba_unmultiplied(r, g, b, (a.clamp(0.0, 1.0) * 255.0).round() as u8)
}

pub fn palette(accent: Color32, amoled: bool) -> Palette {
    // Keep any accent readable on the dark base: very dark picks are lifted towards white.
    let a = if luminance(accent) < 0.25 { lerp(accent, Color32::WHITE, 0.45) } else { accent };
    let on = if luminance(a) > 0.45 { lerp(a, Color32::BLACK, 0.82) } else { Color32::WHITE };
    Palette {
        bg: if amoled { Color32::BLACK } else { c(0x0B0A10) },
        glass: argb(0xA6141219), glass_high: argb(0xCC1E1B26), stroke: argb(0x1AFFFFFF),
        text: c(0xF5F2FA), muted: c(0xAAA5B8), faint: c(0x6E6A7A),
        accent: a, on_accent: on, accent_soft: alpha(a, 0.18),
        good: c(0x7BE0A6), warn: c(0xFFCF7A), bad: c(0xFF8F8F),
        surface: c(0x16141C), surface_high: c(0x1E1B26), surface_highest: c(0x26222F), outline: c(0x4A4655),
    }
}

/// The desktop's accent colour: KDE (kdeglobals AccentColor) or GNOME 47+ (accent-color).
pub fn system_accent() -> Option<Color32> {
    use std::sync::OnceLock;
    static ACCENT: OnceLock<Option<Color32>> = OnceLock::new();
    *ACCENT.get_or_init(|| {
        if let Ok(text) = std::fs::read_to_string(crate::util::config_home().join("kdeglobals")) {
            let mut general = false;
            for line in text.lines() {
                let l = line.trim();
                if l.starts_with('[') { general = l == "[General]"; continue; }
                if !general { continue; }
                if let Some(rgb) = l.strip_prefix("AccentColor=") {
                    let v: Vec<u8> = rgb.split(',').filter_map(|x| x.trim().parse().ok()).collect();
                    if v.len() >= 3 { return Some(Color32::from_rgb(v[0], v[1], v[2])); }
                }
            }
        }
        let name = crate::util::output("gsettings", &["get", "org.gnome.desktop.interface", "accent-color"])?;
        Some(match name.trim_matches(['\'', ' ', '\n']) {
            "blue" => c(0x3584E4), "teal" => c(0x2190A4), "green" => c(0x3A944A), "yellow" => c(0xC88800),
            "orange" => c(0xED5B00), "red" => c(0xE62D42), "pink" => c(0xD56199), "purple" => c(0x9141AC), "slate" => c(0x6F8396),
            _ => return None,
        })
    })
}

pub fn apply(ctx: &egui::Context, p: &Palette) {
    let mut v = Visuals::dark();
    v.panel_fill = p.bg; v.window_fill = p.surface; v.extreme_bg_color = p.surface_highest; v.faint_bg_color = p.surface;
    v.code_bg_color = p.surface; v.override_text_color = Some(p.text);
    v.window_corner_radius = CornerRadius::same(28); v.menu_corner_radius = CornerRadius::same(16);
    v.window_stroke = Stroke::new(1.0_f32, p.stroke);
    v.window_shadow = egui::epaint::Shadow { offset: [0, 10], blur: 36, spread: 0, color: Color32::from_black_alpha(170) };
    v.popup_shadow = egui::epaint::Shadow { offset: [0, 6], blur: 20, spread: 0, color: Color32::from_black_alpha(150) };
    v.selection.bg_fill = alpha(p.accent, 0.35); v.selection.stroke = Stroke::new(1.0_f32, p.accent);
    v.hyperlink_color = p.accent; v.error_fg_color = p.bad; v.warn_fg_color = p.warn;
    let r = CornerRadius::same(14);
    for (w, fill) in [(&mut v.widgets.noninteractive, p.surface), (&mut v.widgets.inactive, p.surface_high), (&mut v.widgets.hovered, p.surface_highest), (&mut v.widgets.active, p.surface_highest), (&mut v.widgets.open, p.surface_highest)] {
        w.corner_radius = r; w.bg_fill = fill; w.weak_bg_fill = fill; w.bg_stroke = Stroke::NONE; w.fg_stroke = Stroke::new(1.0_f32, p.text); w.expansion = 0.0;
    }
    v.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, p.stroke);
    v.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, c(0x3A3644));
    v.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, p.outline);
    v.widgets.active.bg_stroke = Stroke::new(1.5_f32, p.accent);
    v.text_cursor.stroke = Stroke::new(2.0_f32, p.accent);
    v.text_edit_bg_color = Some(p.surface_high);
    ctx.options_mut(|o| o.theme_preference = egui::ThemePreference::Dark);
    ctx.set_visuals_of(egui::Theme::Dark, v.clone());
    ctx.set_visuals_of(egui::Theme::Light, v);
    ctx.all_styles_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0); s.spacing.button_padding = egui::vec2(16.0, 9.0); s.spacing.interact_size.y = 36.0;
        s.spacing.scroll = egui::style::ScrollStyle::floating(); s.spacing.menu_margin = egui::Margin::same(8);
        s.text_styles.insert(egui::TextStyle::Body, FontId::new(14.5, FontFamily::Proportional));
        s.text_styles.insert(egui::TextStyle::Button, FontId::new(14.5, FontFamily::Proportional));
        s.text_styles.insert(egui::TextStyle::Small, FontId::new(12.0, FontFamily::Proportional));
        s.text_styles.insert(egui::TextStyle::Heading, FontId::new(30.0, FontFamily::Proportional));
        s.text_styles.insert(egui::TextStyle::Monospace, FontId::new(12.5, FontFamily::Monospace));
        s.interaction.selectable_labels = false;
    });
}

pub fn medium() -> FontFamily { FontFamily::Name("semibold".into()) }
pub fn icons() -> FontFamily { FontFamily::Name("icons".into()) }

/// The desktop's UI font (+ its medium/semibold) and monospace font, found through fontconfig.
/// Shared with the Liquid Glass live backdrop, whose off-screen copy must lay text out identically.
pub fn fonts() -> FontDefinitions {
    let mut fonts = FontDefinitions::default();
    let find = |pattern: &str| -> Option<(Vec<u8>, u32)> {
        let spec = crate::util::output("fc-match", &["-f", "%{file}\n%{index}", pattern])?;
        let mut lines = spec.lines();
        let path = lines.next()?.trim().to_string();
        let index: u32 = lines.next().and_then(|s| s.trim().parse().ok()).unwrap_or(0);
        let lower = path.to_lowercase();
        if !(lower.ends_with(".ttf") || lower.ends_with(".otf") || lower.ends_with(".ttc")) { return None; }
        Some((std::fs::read(path).ok()?, index))
    };
    let mut load = |name: &str, patterns: &[&str]| -> bool {
        for p in patterns {
            if let Some((bytes, index)) = find(p) {
                let mut data = FontData::from_owned(bytes);
                data.index = index;
                fonts.font_data.insert(name.into(), Arc::new(data));
                return true;
            }
        }
        false
    };
    let ui = load("ui", &["sans-serif:style=Regular", "sans-serif"]);
    let sb = load("ui-semibold", &["sans-serif:style=Medium", "sans-serif:style=SemiBold", "sans-serif:weight=100", "sans-serif:style=Bold"]);
    let mono = load("mono", &["monospace:style=Regular", "monospace"]);
    let sym = load("symbols", &["Noto Sans Symbols 2", "Noto Sans Symbols"]);
    // Matrix rain uses katakana when a Japanese-capable font is present.
    let cjk = load("cjk", &["sans-serif:charset=30a2", "Noto Sans CJK JP"]);
    // Arrows, ∞, ★ and ✓ are missing from some UI fonts (Noto Sans): a font that has them follows.
    let extra = load("fallback", &["sans-serif:charset=2190 2191 2192 2193 221e 2605 2713"]);
    let prop = fonts.families.entry(FontFamily::Proportional).or_default();
    if ui { prop.insert(0, "ui".into()); }
    if extra { prop.insert(if ui { 1 } else { 0 }, "fallback".into()); }
    if sym { prop.push("symbols".into()); }
    if cjk { prop.push("cjk".into()); }
    let mut semibold = vec![]; if sb { semibold.push("ui-semibold".to_string()); } if ui { semibold.push("ui".into()); }
    semibold.extend(fonts.families[&FontFamily::Proportional].iter().cloned());
    fonts.families.insert(medium(), semibold);
    let mut icon: Vec<String> = ["emoji-icon-font", "NotoEmoji-Regular"].iter().map(|s| s.to_string()).filter(|n| fonts.font_data.contains_key(n)).collect();
    icon.extend(fonts.families[&FontFamily::Proportional].iter().filter(|n| !icon.contains(n)).cloned().collect::<Vec<_>>());
    fonts.families.insert(icons(), icon);
    if mono { fonts.families.entry(FontFamily::Monospace).or_default().insert(0, "mono".into()); }
    if cjk { fonts.families.entry(FontFamily::Monospace).or_default().push("cjk".into()); }
    CJK.store(cjk, Ordering::Relaxed);
    fonts
}

pub fn install_fonts(ctx: &egui::Context) { ctx.set_fonts(fonts()); }

/// The accent the settings ask for: a preset, the system's (the default) or the photo's (resolved by the
/// window; here the system's stands in). The first preset when the system has none.
pub fn accent_color() -> Color32 {
    let key = crate::store::try_setting("accent");
    match key.as_str() { "" | "system" | "photo" => system_accent(), k => preset(k) }.unwrap_or(ACCENTS[0].1)
}

/// The palette before the store is loaded (installer, message boxes) or without a window.
pub fn default_palette() -> Palette { palette(accent_color(), false) }
