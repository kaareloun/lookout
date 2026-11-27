use std::collections::VecDeque;

use eframe::egui::{Align2, Color32, CornerRadius, Id, Painter, Rect, Sense, Ui, pos2, vec2};

use crate::app::HISTORY;
use crate::sampler::Snapshot;
use crate::theme::parts;
use crate::theme::{Theme, W};

pub const HEIGHT: f32 = 124.0;
const PAD: f32 = 16.0;

pub struct Stat<'a> {
    pub head: &'a str,
    pub corner: String,
    pub value: String,
    pub value_color: Color32,
    pub sub: String,
    pub series: &'a VecDeque<f32>,
    pub max: f32,
    pub color: Color32,
}

/// Name and a corner note on top, a big value with a note under it, and the history line along the bottom.
pub fn stat(p: &Painter, t: &Theme, r: Rect, s: &Stat) {
    p.rect_filled(r, CornerRadius::same(10), t.surface);
    head(p, t, r, s.head, &s.corner);
    let v = parts::text(p, pos2(r.min.x + PAD, r.min.y + 52.0), Align2::LEFT_CENTER, &s.value, W::MonoMedium, 22.0, s.value_color);
    parts::text(p, pos2(r.min.x + PAD, v.max.y + 9.0), Align2::LEFT_CENTER, &s.sub, W::Medium, 11.0, t.muted);
    parts::sparkline(p, history_rect(r), s.series.iter().copied(), s.max, HISTORY, s.color);
}

/// CPU card: total usage on the left, one bar per core on the right, history along the bottom.
/// Hovering a core bar shows its number and usage.
pub fn cpu(ui: &Ui, t: &Theme, r: Rect, s: &Snapshot, history: &VecDeque<f32>) {
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(10), t.surface);
    let cores = s.cores.len();
    head(p, t, r, "CPU", &format!("{cores} cores · {:.2} GHz", s.freq_mhz as f32 / 1000.0));
    let value_c = t.load(s.cpu_total / 100.0);
    let v = parts::text(p, pos2(r.min.x + PAD, r.min.y + 52.0), Align2::LEFT_CENTER, &format!("{:.0}%", s.cpu_total), W::MonoMedium, 22.0, value_c);
    parts::text(p, pos2(r.min.x + PAD, v.max.y + 9.0), Align2::LEFT_CENTER, "all cores", W::Medium, 11.0, t.muted);

    let area = Rect::from_min_max(pos2(r.min.x + PAD + 110.0, r.min.y + 38.0), pos2(r.max.x - PAD, r.min.y + 82.0));
    if cores > 0 && area.width() > 40.0 {
        let gap = if cores > 32 { 2.0 } else { 4.0 };
        let bar_w = ((area.width() - gap * (cores - 1) as f32) / cores as f32).clamp(2.0, 18.0);
        let total = bar_w * cores as f32 + gap * (cores - 1) as f32;
        let mut x = area.max.x - total;
        let radius = CornerRadius::same((bar_w / 2.0).min(3.0) as u8);
        for (i, usage) in s.cores.iter().enumerate() {
            let bar = Rect::from_min_size(pos2(x, area.min.y), vec2(bar_w, area.height()));
            p.rect_filled(bar, radius, t.hl_low.lerp_to_gamma(t.overlay, 0.6));
            let f = (usage / 100.0).clamp(0.0, 1.0);
            if f > 0.01 {
                let h = (bar.height() * f).max(bar_w.min(4.0));
                let fill = Rect::from_min_max(pos2(bar.min.x, bar.max.y - h), bar.max);
                p.rect_filled(fill, radius, t.load(f));
            }
            let hit = ui.interact(bar.expand2(vec2(gap / 2.0, 4.0)), Id::unique(("core", i)), Sense::hover());
            hit.on_hover_text(format!("CPU {i}: {usage:.0}%"));
            x += bar_w + gap;
        }
    }
    parts::sparkline(p, history_rect(r), history.iter().copied(), 100.0, HISTORY, t.iris);
}

fn head(p: &Painter, t: &Theme, r: Rect, name: &str, corner: &str) {
    let top = r.min.y + 20.0;
    parts::text(p, pos2(r.min.x + PAD, top), Align2::LEFT_CENTER, name, W::SemiBold, 13.0, t.text);
    parts::text(p, pos2(r.max.x - PAD, top), Align2::RIGHT_CENTER, corner, W::MonoMedium, 11.0, t.muted);
}

fn history_rect(r: Rect) -> Rect {
    Rect::from_min_max(pos2(r.min.x + PAD, r.max.y - 30.0), pos2(r.max.x - PAD, r.max.y - 10.0))
}
