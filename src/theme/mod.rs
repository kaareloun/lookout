mod fonts;
pub mod motion;
pub mod parts;

use std::process::Command;

use eframe::egui::{self, Color32, CornerRadius, Shadow, Stroke, Visuals};

pub use fonts::{W, font};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Theme {
    pub dark: bool,
    pub base: Color32,
    pub surface: Color32,
    pub overlay: Color32,
    pub muted: Color32,
    pub subtle: Color32,
    pub text: Color32,
    pub love: Color32,
    pub gold: Color32,
    pub rose: Color32,
    pub pine: Color32,
    pub foam: Color32,
    pub iris: Color32,
    pub hl_low: Color32,
    pub hl_med: Color32,
    pub hl_high: Color32,
}

const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Variant {
    Main,
    Moon,
    Dawn,
}

impl Variant {
    pub fn label(self) -> &'static str {
        match self {
            Variant::Main => "Rosé Pine",
            Variant::Moon => "Rosé Pine Moon",
            Variant::Dawn => "Rosé Pine Dawn",
        }
    }

    pub fn theme(self) -> Theme {
        match self {
            Variant::Main => Theme::MAIN,
            Variant::Moon => Theme::MOON,
            Variant::Dawn => Theme::DAWN,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    System,
    Fixed(Variant),
}

impl Choice {
    pub fn key(self) -> &'static str {
        match self {
            Choice::System => "system",
            Choice::Fixed(Variant::Main) => "main",
            Choice::Fixed(Variant::Moon) => "moon",
            Choice::Fixed(Variant::Dawn) => "dawn",
        }
    }

    pub fn from_key(s: &str) -> Option<Choice> {
        match s.trim() {
            "system" => Some(Choice::System),
            "main" => Some(Choice::Fixed(Variant::Main)),
            "moon" => Some(Choice::Fixed(Variant::Moon)),
            "dawn" => Some(Choice::Fixed(Variant::Dawn)),
            _ => None,
        }
    }
}

impl Theme {
    pub const MAIN: Theme = Theme {
        dark: true,
        base: hex(0x191724),
        surface: hex(0x1f1d2e),
        overlay: hex(0x26233a),
        muted: hex(0x6e6a86),
        subtle: hex(0x908caa),
        text: hex(0xe0def4),
        love: hex(0xeb6f92),
        gold: hex(0xf6c177),
        rose: hex(0xebbcba),
        pine: hex(0x31748f),
        foam: hex(0x9ccfd8),
        iris: hex(0xc4a7e7),
        hl_low: hex(0x21202e),
        hl_med: hex(0x403d52),
        hl_high: hex(0x524f67),
    };

    pub const MOON: Theme = Theme {
        dark: true,
        base: hex(0x232136),
        surface: hex(0x2a273f),
        overlay: hex(0x393552),
        muted: hex(0x6e6a86),
        subtle: hex(0x908caa),
        text: hex(0xe0def4),
        love: hex(0xeb6f92),
        gold: hex(0xf6c177),
        rose: hex(0xea9a97),
        pine: hex(0x3e8fb0),
        foam: hex(0x9ccfd8),
        iris: hex(0xc4a7e7),
        hl_low: hex(0x2a283e),
        hl_med: hex(0x44415a),
        hl_high: hex(0x56526e),
    };

    pub const DAWN: Theme = Theme {
        dark: false,
        base: hex(0xfaf4ed),
        surface: hex(0xfffaf3),
        overlay: hex(0xf2e9e1),
        muted: hex(0x9893a5),
        subtle: hex(0x797593),
        text: hex(0x575279),
        love: hex(0xb4637a),
        gold: hex(0xea9d34),
        rose: hex(0xd7827e),
        pine: hex(0x286983),
        foam: hex(0x56949f),
        iris: hex(0x907aa9),
        hl_low: hex(0xf4ede8),
        hl_med: hex(0xdfdad9),
        hl_high: hex(0xcecacd),
    };

    /// Color for a usage level from 0 to 1. It turns gold, then love, as the load rises.
    pub fn load(&self, frac: f32) -> Color32 {
        if frac >= 0.85 {
            self.love
        } else if frac >= 0.6 {
            self.gold
        } else {
            self.foam
        }
    }

    pub fn tint(c: Color32, alpha: f32) -> Color32 {
        c.gamma_multiply(alpha)
    }

    /// Text color on a filled accent: base or text, whichever has more contrast.
    pub fn on_accent(&self, fill: Color32) -> Color32 {
        if contrast(self.base, fill) >= contrast(self.text, fill) { self.base } else { self.text }
    }

    /// `c`, mixed toward the text color until it reads on `bg`. Pine on a dark card is too dark otherwise.
    pub fn readable(&self, c: Color32, bg: Color32) -> Color32 {
        let mut out = c;
        let mut k = 0.0;
        while contrast(out, bg) < 3.5 && k < 1.0 {
            k += 0.1;
            out = c.lerp_to_gamma(self.text, k);
        }
        out
    }

    pub fn shadow(&self) -> Shadow {
        Shadow { offset: [0, 12], blur: 32, spread: 0, color: self.shade(128) }
    }

    pub fn shadow_sm(&self) -> Shadow {
        Shadow { offset: [0, 6], blur: 16, spread: 0, color: self.shade(89) }
    }

    /// Black at `alpha`. Light themes get 40 percent, because a full black shadow on a light page looks dirty.
    pub fn shade(&self, alpha: u8) -> Color32 {
        let a = if self.dark { alpha } else { (alpha as f32 * 0.4) as u8 };
        Color32::from_black_alpha(a)
    }

    pub fn visuals(&self) -> Visuals {
        let mut v = if self.dark { Visuals::dark() } else { Visuals::light() };
        v.dark_mode = self.dark;
        v.override_text_color = Some(self.text);
        v.panel_fill = self.base;
        v.window_fill = self.surface;
        v.window_stroke = Stroke::new(1.0, self.hl_med);
        v.window_corner_radius = CornerRadius::same(12);
        v.menu_corner_radius = CornerRadius::same(8);
        v.extreme_bg_color = self.base;
        v.faint_bg_color = self.hl_low;
        v.code_bg_color = self.overlay;
        v.hyperlink_color = self.iris;
        v.warn_fg_color = self.gold;
        v.error_fg_color = self.love;
        v.selection.bg_fill = self.iris.gamma_multiply(0.35);
        v.selection.stroke = Stroke::new(1.0, self.iris);
        v.text_cursor.stroke = Stroke::new(2.0, self.iris);
        v.window_shadow = self.shadow();
        v.popup_shadow = self.shadow_sm();

        let w = &mut v.widgets;
        let radius = CornerRadius::same(6);
        for s in [&mut w.noninteractive, &mut w.inactive, &mut w.hovered, &mut w.active, &mut w.open] {
            s.corner_radius = radius;
        }
        w.noninteractive.bg_fill = self.base;
        w.noninteractive.weak_bg_fill = self.base;
        w.noninteractive.bg_stroke = Stroke::new(1.0, self.hl_med);
        w.noninteractive.fg_stroke = Stroke::new(1.0, self.text);
        w.inactive.bg_fill = self.overlay;
        w.inactive.weak_bg_fill = self.overlay;
        w.inactive.bg_stroke = Stroke::new(1.0, self.hl_med);
        w.inactive.fg_stroke = Stroke::new(1.0, self.subtle);
        w.hovered.bg_fill = self.hl_med;
        w.hovered.weak_bg_fill = self.hl_med;
        w.hovered.bg_stroke = Stroke::new(1.0, self.hl_high);
        w.hovered.fg_stroke = Stroke::new(1.0, self.text);
        w.active.bg_fill = self.hl_high;
        w.active.weak_bg_fill = self.hl_high;
        w.active.bg_stroke = Stroke::new(1.0, self.iris);
        w.active.fg_stroke = Stroke::new(1.0, self.text);
        w.open = w.active;
        v
    }
}

/// Reads the desktop theme. A Rosé Pine GTK theme gives its own variant.
/// Any other theme only tells dark from light. `None` means the desktop does not say.
pub fn detect_system() -> Option<Variant> {
    // GTK settings exist only on Linux desktops. Elsewhere egui asks the OS for dark or light.
    if !cfg!(target_os = "linux") {
        return None;
    }
    let gtk = gsettings("gtk-theme").or_else(gtk_settings_ini);
    if let Some(v) = gtk.as_deref().and_then(rose_pine_variant) {
        return Some(v);
    }
    match gsettings("color-scheme").as_deref() {
        Some("prefer-dark") => return Some(Variant::Main),
        Some("prefer-light") => return Some(Variant::Dawn),
        _ => {}
    }
    let name = gtk?.to_lowercase();
    if name.ends_with("-dark") || name.contains("dark") {
        Some(Variant::Main)
    } else {
        None
    }
}

fn rose_pine_variant(gtk_theme: &str) -> Option<Variant> {
    let n = gtk_theme.to_lowercase().replace(['_', ' ', 'é'], "-").replace("rosepine", "rose-pine");
    if !n.contains("rose-pine") {
        return None;
    }
    Some(if n.contains("moon") {
        Variant::Moon
    } else if n.contains("dawn") {
        Variant::Dawn
    } else {
        Variant::Main
    })
}

fn gsettings(key: &str) -> Option<String> {
    let out = Command::new("gsettings").args(["get", "org.gnome.desktop.interface", key]).output().ok()?;
    if !out.status.success() {
        return None;
    }
    let v = String::from_utf8_lossy(&out.stdout).trim().trim_matches('\'').to_string();
    (!v.is_empty()).then_some(v)
}

/// Fallback for desktops without gsettings. Tools like nwg-look write these files.
fn gtk_settings_ini() -> Option<String> {
    let config = dirs::config_dir()?;
    ["gtk-4.0/settings.ini", "gtk-3.0/settings.ini"].iter().find_map(|f| {
        let text = std::fs::read_to_string(config.join(f)).ok()?;
        text.lines().find_map(|l| {
            let (k, v) = l.split_once('=')?;
            (k.trim() == "gtk-theme-name").then(|| v.trim().to_string())
        })
    })
}

fn luminance(c: Color32) -> f32 {
    let ch = |v: u8| {
        let s = v as f32 / 255.0;
        if s <= 0.04045 { s / 12.92 } else { ((s + 0.055) / 1.055).powf(2.4) }
    };
    0.2126 * ch(c.r()) + 0.7152 * ch(c.g()) + 0.0722 * ch(c.b())
}

/// WCAG contrast ratio of two opaque colors, from 1 to 21.
pub fn contrast(a: Color32, b: Color32) -> f32 {
    let (x, y) = (luminance(a), luminance(b));
    (x.max(y) + 0.05) / (x.min(y) + 0.05)
}

pub fn install(ctx: &egui::Context) {
    fonts::install(ctx);
    ctx.global_style_mut(|s| {
        s.spacing.item_spacing = egui::vec2(8.0, 8.0);
        s.interaction.tooltip_delay = 0.2;
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rose_pine_gtk_names_map_to_variants() {
        assert_eq!(rose_pine_variant("rose-pine-gtk"), Some(Variant::Main));
        assert_eq!(rose_pine_variant("rose-pine-moon-gtk"), Some(Variant::Moon));
        assert_eq!(rose_pine_variant("RosePine-Dawn"), Some(Variant::Dawn));
        assert_eq!(rose_pine_variant("Adwaita-dark"), None);
    }

    #[test]
    fn choice_keys_round_trip() {
        for c in [Choice::System, Choice::Fixed(Variant::Main), Choice::Fixed(Variant::Moon), Choice::Fixed(Variant::Dawn)] {
            assert_eq!(Choice::from_key(c.key()), Some(c));
        }
    }
}
