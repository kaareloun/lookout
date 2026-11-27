use std::collections::VecDeque;

use eframe::egui::{Align2, Color32, CornerRadius, Painter, Rect, Stroke, pos2, vec2};

use crate::app::HISTORY;
use crate::theme::parts;
use crate::theme::{Theme, W};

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

/// Small card: name and a corner note on top, a big value with a note under it, a history line at the right.
pub fn stat(p: &Painter, t: &Theme, r: Rect, s: &Stat) {
    p.rect_filled(r, CornerRadius::same(10), t.surface);
    let top = r.min.y + 22.0;
    parts::text(p, pos2(r.min.x + 16.0, top), Align2::LEFT_CENTER, s.head, W::SemiBold, 13.0, t.text);
    parts::text(p, pos2(r.max.x - 16.0, top), Align2::RIGHT_CENTER, &s.corner, W::MonoMedium, 11.0, t.muted);
    let v = parts::text(p, pos2(r.min.x + 16.0, r.min.y + 54.0), Align2::LEFT_CENTER, &s.value, W::MonoMedium, 22.0, s.value_color);
    parts::text(p, pos2(r.min.x + 16.0, v.max.y + 10.0), Align2::LEFT_CENTER, &s.sub, W::Medium, 11.0, t.muted);
    let left = (v.max.x + 16.0).max(r.center().x - 10.0);
    let chart = Rect::from_min_max(pos2(left, r.min.y + 40.0), pos2(r.max.x - 16.0, r.max.y - 16.0));
    if chart.width() > 30.0 {
        parts::sparkline(p, chart, s.series.iter().copied(), s.max, HISTORY / 2, s.color);
    }
}

/// Large chart card with a grid. `fmt` labels the grid lines.
#[allow(clippy::too_many_arguments)]
pub fn chart(
    p: &Painter,
    t: &Theme,
    r: Rect,
    head: &str,
    value: &str,
    value_color: Color32,
    sub: &str,
    series: &VecDeque<f32>,
    max: f32,
    color: Color32,
    fmt: impl Fn(f32) -> String,
) {
    p.rect_filled(r, CornerRadius::same(10), t.surface);
    let top = r.min.y + 24.0;
    let h = parts::text(p, pos2(r.min.x + 18.0, top), Align2::LEFT_CENTER, head, W::SemiBold, 14.0, t.text);
    parts::text(p, pos2(h.max.x + 10.0, top + 1.0), Align2::LEFT_CENTER, sub, W::Medium, 12.0, t.muted);
    parts::text(p, pos2(r.max.x - 18.0, top), Align2::RIGHT_CENTER, value, W::MonoMedium, 20.0, value_color);

    let area = Rect::from_min_max(pos2(r.min.x + 54.0, r.min.y + 52.0), pos2(r.max.x - 18.0, r.max.y - 30.0));
    let grid = Stroke::new(1.0, t.hl_low.lerp_to_gamma(t.hl_med, 0.45));
    for k in 0..=4 {
        let y = area.bottom() - area.height() * k as f32 / 4.0;
        p.hline(area.x_range(), y, grid);
        let label = fmt(max * k as f32 / 4.0);
        parts::text(p, pos2(area.min.x - 10.0, y), Align2::RIGHT_CENTER, &label, W::Mono, 10.0, t.muted);
    }
    parts::sparkline(p, area, series.iter().copied(), max, HISTORY, color);
    let y = area.bottom() + 14.0;
    parts::text(p, pos2(area.min.x, y), Align2::LEFT_CENTER, "3 min ago", W::Mono, 10.0, t.muted);
    parts::text(p, pos2(area.max.x, y), Align2::RIGHT_CENTER, "now", W::Mono, 10.0, t.muted);
}

/// Core tile: name, usage and a short history line.
pub fn core(p: &Painter, t: &Theme, r: Rect, n: usize, usage: f32, series: &VecDeque<f32>) {
    p.rect_filled(r, CornerRadius::same(10), t.surface);
    let top = r.min.y + 18.0;
    parts::text(p, pos2(r.min.x + 14.0, top), Align2::LEFT_CENTER, &format!("CPU {n}"), W::MonoMedium, 11.0, t.subtle);
    let c = t.load(usage / 100.0);
    parts::text(p, pos2(r.max.x - 14.0, top), Align2::RIGHT_CENTER, &format!("{usage:.0}%"), W::MonoMedium, 13.0, c);
    let chart = Rect::from_min_max(pos2(r.min.x + 14.0, r.min.y + 32.0), pos2(r.max.x - 14.0, r.max.y - 18.0));
    parts::sparkline(p, chart, series.iter().copied(), 100.0, HISTORY, c);
    let bar = Rect::from_min_size(pos2(r.min.x + 14.0, r.max.y - 11.0), vec2(r.width() - 28.0, 4.0));
    parts::meter(p, t, bar, usage / 100.0, c);
}
