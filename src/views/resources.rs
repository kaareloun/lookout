use eframe::egui::{Align, Align2, Layout, Rect, ScrollArea, Sense, Ui, pos2, vec2};

use super::processes::live_status;
use super::{card, title};
use crate::app::{App, frac};
use crate::format;
use crate::theme::parts::{self, Icon};
use crate::theme::{Theme, W};

const GAP: f32 = 12.0;

pub fn show(ui: &mut Ui, t: &Theme, app: &mut App) {
    let cores = app.snap.as_ref().map_or(0, |s| s.cores.len());
    let sub = if app.cpu_brand.is_empty() { format!("{cores} cores") } else { format!("{} · {cores} cores", app.cpu_brand) };
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 40.0), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        title(ui, t, "Resources", &sub);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let ic = if app.paused { Icon::Play } else { Icon::Pause };
            if parts::icon_button(ui, t, ic, app.paused).on_hover_text("Pause (Space)").clicked() {
                app.paused = !app.paused;
            }
            live_status(ui, t, app.paused);
        });
    });
    ui.add_space(16.0);
    let Some(s) = &app.snap else {
        let r = ui.available_rect_before_wrap();
        parts::text(ui.painter(), r.center(), Align2::CENTER_CENTER, "Reading system", W::Medium, 13.0, t.muted);
        return;
    };
    let h = &app.hist;
    ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
        let w = ui.available_width();
        let (r, _) = ui.allocate_exact_size(vec2(w, 220.0), Sense::hover());
        let pct = |v: f32| format!("{v:.0}%");
        card::chart(
            ui.painter(),
            t,
            r,
            "CPU",
            &format!("{:.0}%", s.cpu_total),
            t.load(s.cpu_total / 100.0),
            &format!("{:.2} GHz average", s.freq_mhz as f32 / 1000.0),
            &h.cpu,
            100.0,
            t.iris,
            pct,
        );
        ui.add_space(GAP);

        let cw = (w - 2.0 * GAP) / 3.0;
        let (row, _) = ui.allocate_exact_size(vec2(w, 190.0), Sense::hover());
        let at = |i: usize| Rect::from_min_size(row.min + vec2(i as f32 * (cw + GAP), 0.0), vec2(cw, row.height()));
        let mem = frac(s.mem_used, s.mem_total);
        card::chart(
            ui.painter(),
            t,
            at(0),
            "Memory",
            &format::gib(s.mem_used),
            t.load(mem),
            &format!("of {}", format::gib(s.mem_total)),
            &h.mem,
            100.0,
            t.foam,
            pct,
        );
        let swap = frac(s.swap_used, s.swap_total);
        card::chart(
            ui.painter(),
            t,
            at(1),
            "Swap",
            &format::gib(s.swap_used),
            if swap > 0.5 { t.gold } else { t.text },
            &format!("of {}", format::gib(s.swap_total)),
            &h.swap,
            100.0,
            t.gold,
            pct,
        );
        let n = s.cores.len().max(1) as f32;
        let load_max = h.load.iter().copied().fold(n * 0.5, f32::max).ceil();
        card::chart(
            ui.painter(),
            t,
            at(2),
            "Load",
            &format!("{:.2}", s.load[0]),
            t.load(s.load[0] as f32 / n),
            &format!("{:.2} · {:.2}", s.load[1], s.load[2]),
            &h.load,
            load_max,
            t.rose,
            |v| format!("{v:.1}"),
        );
        ui.add_space(22.0);

        let (head, _) = ui.allocate_exact_size(vec2(w, 22.0), Sense::hover());
        let p = ui.painter();
        let r = parts::text(p, head.left_center(), Align2::LEFT_CENTER, "Cores", W::SemiBold, 14.0, t.text);
        parts::text(p, pos2(r.max.x + 8.0, head.center().y + 0.5), Align2::LEFT_CENTER, &s.cores.len().to_string(), W::MonoMedium, 11.0, t.muted);
        ui.add_space(10.0);

        let min_w = 150.0;
        let cols = (((w + GAP) / (min_w + GAP)).floor() as usize).max(1);
        let tw = (w - GAP * (cols - 1) as f32) / cols as f32;
        let th = 86.0;
        let rows = s.cores.len().div_ceil(cols);
        let (grid, _) = ui.allocate_exact_size(vec2(w, rows as f32 * (th + GAP)), Sense::hover());
        for (i, usage) in s.cores.iter().enumerate() {
            let (cx, cy) = (i % cols, i / cols);
            let r = Rect::from_min_size(grid.min + vec2(cx as f32 * (tw + GAP), cy as f32 * (th + GAP)), vec2(tw, th));
            if let Some(series) = h.cores.get(i) {
                card::core(ui.painter(), t, r, i, *usage, series);
            }
        }
    });
}
