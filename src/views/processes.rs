use eframe::egui::{
    self, Align, Align2, Color32, CornerRadius, CursorIcon, Id, Layout, Margin, Order, Rect, ScrollArea, Sense,
    Stroke, StrokeKind, TextEdit, Ui, UiBuilder, pos2,
    text::{LayoutJob, TextFormat, TextWrapping},
    vec2,
};

use super::{card, title};
use crate::app::{App, SEARCH_ID, frac};
use crate::format;
use crate::procs::SortKey;
use crate::sampler::Proc;
use crate::settings::Owner;
use crate::signal::Sig;
use crate::theme::parts::{self, Btn, Icon};
use crate::theme::{Theme, W, font, motion};

pub const ROW_H: f32 = 30.0;
const HEAD_H: f32 = 38.0;
const GAP: f32 = 18.0;
const PAD: f32 = 16.0;

#[derive(Clone, Copy, PartialEq)]
enum Align3 {
    Left,
    Right,
    Center,
}

struct Col {
    key: SortKey,
    title: &'static str,
    width: f32,
    align: Align3,
}

const COLS: [Col; 8] = [
    Col { key: SortKey::Pid, title: "PID", width: 64.0, align: Align3::Right },
    Col { key: SortKey::User, title: "User", width: 96.0, align: Align3::Left },
    Col { key: SortKey::Cpu, title: "CPU %", width: 84.0, align: Align3::Right },
    Col { key: SortKey::Mem, title: "Memory", width: 88.0, align: Align3::Right },
    Col { key: SortKey::Threads, title: "Threads", width: 58.0, align: Align3::Right },
    Col { key: SortKey::State, title: "State", width: 40.0, align: Align3::Center },
    Col { key: SortKey::Time, title: "CPU time", width: 78.0, align: Align3::Right },
    Col { key: SortKey::Command, title: "Command", width: 0.0, align: Align3::Left },
];

/// Left x of each column, and the command column's width.
fn layout(rect: Rect) -> ([f32; 8], f32) {
    let mut xs = [0.0; 8];
    let mut x = rect.left() + PAD;
    for (i, c) in COLS.iter().enumerate() {
        xs[i] = x;
        x += c.width + GAP;
    }
    (xs, (rect.right() - PAD - xs[7]).max(40.0))
}

enum Act {
    Select(u32),
    Ask(u32, Sig),
    Copy(String),
    Sort(SortKey),
}

pub fn show(ui: &mut Ui, t: &Theme, app: &mut App) {
    topbar(ui, t, app);
    ui.add_space(16.0);
    stat_cards(ui, t, app);
    ui.add_space(8.0);
    toolbar(ui, t, app);
    ui.add_space(6.0);
    table(ui, t, app);
}

fn topbar(ui: &mut Ui, t: &Theme, app: &mut App) {
    let sub = match &app.snap {
        Some(s) => format!("{} · up {}", app.host, format::uptime(s.uptime)),
        None => app.host.clone(),
    };
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 40.0), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 0.0;
        title(ui, t, "Processes", &sub);
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            let ic = if app.paused { Icon::Play } else { Icon::Pause };
            let tip = if app.paused { "Resume (Space)" } else { "Pause (Space)" };
            if parts::icon_button(ui, t, ic, app.paused).on_hover_text(tip).clicked() {
                app.paused = !app.paused;
            }
            live_status(ui, t, app.paused);
        });
    });
}

pub fn live_status(ui: &mut Ui, t: &Theme, paused: bool) {
    let (dot, label) = if paused { (t.gold, "Paused") } else { (t.foam, "Live, every 1.5 s") };
    let p = ui.painter().clone();
    let ts = parts::text_size(&p, label, W::Medium, 12.0);
    let (rect, _) = ui.allocate_exact_size(vec2(ts.x + 16.0, 20.0), Sense::hover());
    let r = parts::text(&p, rect.right_center(), Align2::RIGHT_CENTER, label, W::Medium, 12.0, t.muted);
    p.circle_filled(pos2(r.min.x - 11.5, r.center().y), 3.5, dot);
}

fn stat_cards(ui: &mut Ui, t: &Theme, app: &App) {
    let w = ui.available_width();
    let gap = 12.0;
    let cw = (w - 3.0 * gap) / 4.0;
    let (row, _) = ui.allocate_exact_size(vec2(w, 100.0), Sense::hover());
    let Some(s) = &app.snap else {
        for i in 0..4 {
            let r = Rect::from_min_size(row.min + vec2(i as f32 * (cw + gap), 0.0), vec2(cw, row.height()));
            ui.painter().rect_filled(r, CornerRadius::same(10), t.surface);
        }
        return;
    };
    let h = &app.hist;
    let cores = s.cores.len().max(1);
    let mem = frac(s.mem_used, s.mem_total);
    let swap = frac(s.swap_used, s.swap_total);
    let load_max = h.load.iter().copied().fold(cores as f32 * 0.5, f32::max);
    let cards = [
        card::Stat {
            head: "CPU",
            corner: format!("{cores} cores"),
            value: format!("{:.0}%", s.cpu_total),
            value_color: t.load(s.cpu_total / 100.0),
            sub: format!("{:.2} GHz", s.freq_mhz as f32 / 1000.0),
            series: &h.cpu,
            max: 100.0,
            color: t.iris,
        },
        card::Stat {
            head: "Memory",
            corner: format!("{:.0}%", mem * 100.0),
            value: format::gib(s.mem_used),
            value_color: t.load(mem),
            sub: format!("of {}", format::gib(s.mem_total)),
            series: &h.mem,
            max: 100.0,
            color: t.foam,
        },
        card::Stat {
            head: "Swap",
            corner: if s.swap_total == 0 { "off".into() } else { format!("{:.0}%", swap * 100.0) },
            value: format::gib(s.swap_used),
            value_color: if swap > 0.5 { t.gold } else { t.text },
            sub: format!("of {}", format::gib(s.swap_total)),
            series: &h.swap,
            max: 100.0,
            color: t.gold,
        },
        card::Stat {
            head: "Load",
            corner: format!("{} tasks", s.procs.len()),
            value: format!("{:.2}", s.load[0]),
            value_color: t.load(s.load[0] as f32 / cores as f32),
            sub: format!("5 min {:.2} · 15 min {:.2}", s.load[1], s.load[2]),
            series: &h.load,
            max: load_max,
            color: t.rose,
        },
    ];
    for (i, c) in cards.iter().enumerate() {
        let r = Rect::from_min_size(row.min + vec2(i as f32 * (cw + gap), 0.0), vec2(cw, row.height()));
        card::stat(ui.painter(), t, r, c);
    }
}

fn toolbar(ui: &mut Ui, t: &Theme, app: &mut App) {
    let counts = owner_counts(app);
    let mut search_rect = Rect::NOTHING;
    ui.allocate_ui_with_layout(vec2(ui.available_width(), 48.0), Layout::left_to_right(Align::Center), |ui| {
        ui.spacing_mut().item_spacing.x = 20.0;
        let on = usize::from(app.settings.tree);
        let picked = parts::segmented(ui, t, "view-mode", &["List", "Tree"], on);
        if let Some(i) = picked {
            app.change(|s| s.tree = i == 1);
        }
        let (r, _) = ui.allocate_exact_size(vec2(1.0, 20.0), Sense::hover());
        ui.painter().rect_filled(r, CornerRadius::ZERO, t.hl_med);
        let mut line = None;
        for (owner, name, color, n) in [
            (Owner::All, "All", None, counts[0]),
            (Owner::Mine, "Mine", Some(t.iris), counts[1]),
            (Owner::System, "Others", Some(t.gold), counts[2]),
        ] {
            let active = app.settings.owner == owner;
            let (clicked, rect) = tab(ui, t, name, color, n, active);
            if clicked {
                app.change(|s| s.owner = owner);
            }
            if active {
                line = Some(rect);
            }
        }
        if let Some(r) = line {
            let ctx = ui.ctx().clone();
            let x = motion::value(&ctx, Id::unique("tab-line-x"), r.min.x);
            let w = motion::value(&ctx, Id::unique("tab-line-w"), r.width());
            let l = Rect::from_min_max(pos2(x, r.max.y - 4.0), pos2(x + w, r.max.y - 2.0));
            ui.painter().rect_filled(l, CornerRadius::same(1), t.iris);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            ui.spacing_mut().item_spacing.x = 10.0;
            if cfg!(target_os = "linux") && parts::toggle(ui, t, "Kernel threads", "K", app.settings.kernel) {
                app.change(|s| s.kernel = !s.kernel);
            }
            let (r, _) = ui.allocate_exact_size(vec2(300.0, 32.0), Sense::hover());
            search_rect = r;
        });
    });
    search(ui, t, app, search_rect);
}

/// Visible process counts for All, Mine and Others, with the kernel filter applied.
fn owner_counts(app: &App) -> [usize; 3] {
    let Some(s) = &app.snap else { return [0; 3] };
    let mut c = [0; 3];
    for p in s.procs.iter().filter(|p| app.settings.kernel || !p.kernel) {
        c[0] += 1;
        c[if p.uid == app.me { 1 } else { 2 }] += 1;
    }
    c
}

fn tab(ui: &mut Ui, t: &Theme, name: &str, color: Option<Color32>, count: usize, on: bool) -> (bool, Rect) {
    let p = ui.painter().clone();
    let count = count.to_string();
    let ns = parts::text_size(&p, name, W::SemiBold, 13.0);
    let cs = parts::text_size(&p, &count, W::MonoMedium, 11.0);
    let sq = if color.is_some() { 18.0 } else { 0.0 };
    let (rect, resp) = ui.allocate_exact_size(vec2(4.0 + sq + ns.x + 8.0 + cs.x + 4.0, 48.0), Sense::click());
    let resp = resp.on_hover_cursor(CursorIcon::PointingHand);
    let mid = rect.center().y;
    let mut x = rect.min.x + 4.0;
    if let Some(c) = color {
        p.rect_filled(Rect::from_center_size(pos2(x + 5.0, mid), vec2(10.0, 10.0)), CornerRadius::same(3), c);
        x += sq;
    }
    let lit = motion::toggle(ui.ctx(), resp.id.with("lit"), on || resp.hovered());
    let active = motion::toggle(ui.ctx(), resp.id.with("on"), on);
    let r = parts::text(&p, pos2(x, mid), Align2::LEFT_CENTER, name, W::SemiBold, 13.0, t.subtle.lerp_to_gamma(t.text, lit));
    let cc = t.muted.lerp_to_gamma(t.iris, active);
    parts::text(&p, pos2(r.max.x + 8.0, mid + 0.5), Align2::LEFT_CENTER, &count, W::MonoMedium, 11.0, cc);
    (resp.clicked() && !on, rect)
}

fn search(ui: &mut Ui, t: &Theme, app: &mut App, rect: Rect) {
    if rect == Rect::NOTHING {
        return;
    }
    let id = Id::unique(SEARCH_ID);
    let focused = ui.ctx().memory(|m| m.has_focus(id));
    let p = ui.painter().clone();
    let stroke = if focused { Stroke::new(1.5, t.iris) } else { Stroke::new(1.0, t.hl_med) };
    p.rect(rect, CornerRadius::same(8), t.surface, stroke, StrokeKind::Inside);
    parts::icon(&p, pos2(rect.min.x + 18.0, rect.center().y), Icon::Search, 14.0, if focused { t.iris } else { t.muted });
    let right_slot = 34.0;
    let inner = Rect::from_min_max(pos2(rect.min.x + 34.0, rect.min.y + 1.0), pos2(rect.max.x - right_slot, rect.max.y - 1.0));
    let hint = egui::RichText::new("Filter name, command, user, PID").font(font(W::Medium, 13.0)).color(t.muted);
    let edit = TextEdit::singleline(&mut app.filter)
        .id(id)
        .frame(egui::Frame::NONE)
        .hint_text(hint)
        .font(font(W::Medium, 13.0))
        .text_color(t.text)
        .align(Align2::LEFT_CENTER)
        .desired_width(inner.width());
    let resp = ui.put(inner, edit);
    if resp.changed() {
        app.table.dirty = true;
    }
    if app.table.focus_search {
        resp.request_focus();
        app.table.focus_search = false;
    }
    let slot = Rect::from_center_size(pos2(rect.max.x - right_slot / 2.0 - 2.0, rect.center().y), vec2(22.0, 22.0));
    if !app.filter.is_empty() {
        let clear = ui.interact(slot, id.with("clear"), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        if clear.hovered() {
            p.rect_filled(slot, CornerRadius::same(5), t.overlay);
        }
        parts::icon(&p, slot.center(), Icon::X, 11.0, if clear.hovered() { t.text } else { t.subtle });
        if clear.clicked() {
            app.filter.clear();
            app.table.dirty = true;
        }
    } else if !focused {
        let ks = parts::kbd_size(&p, "/");
        parts::kbd(&p, t, pos2(slot.center().x - ks.x / 2.0, slot.center().y), "/");
    }
}

fn table(ui: &mut Ui, t: &Theme, app: &mut App) {
    let rect = ui.available_rect_before_wrap();
    ui.allocate_rect(rect, Sense::hover());
    let p = ui.painter().clone();
    p.rect_filled(rect, CornerRadius::same(10), t.surface);
    let head = Rect::from_min_size(rect.min, vec2(rect.width(), HEAD_H));
    let (xs, cmd_w) = layout(rect);
    let mut acts = Vec::new();

    for (i, c) in COLS.iter().enumerate() {
        let w = if i == 7 { cmd_w } else { c.width };
        let cell = Rect::from_min_size(pos2(xs[i], head.min.y), vec2(w, HEAD_H));
        let resp = ui.interact(cell, Id::unique(("head", i)), Sense::click()).on_hover_cursor(CursorIcon::PointingHand);
        let on = app.settings.sort == c.key;
        let color = if on { t.iris } else if resp.hovered() { t.text } else { t.subtle };
        let wt = if on { W::SemiBold } else { W::Medium };
        let ts = parts::text_size(&p, c.title, wt, 12.0);
        let arrow = if on { 12.0 } else { 0.0 };
        let left = match c.align {
            Align3::Left => cell.min.x,
            Align3::Right => cell.max.x - ts.x - arrow,
            Align3::Center => cell.center().x - (ts.x + arrow) / 2.0,
        };
        let r = parts::text(&p, pos2(left, cell.center().y), Align2::LEFT_CENTER, c.title, wt, 12.0, color);
        if on {
            sort_arrow(&p, pos2(r.max.x + 7.0, cell.center().y), app.settings.desc, t.iris);
        }
        if resp.clicked() {
            acts.push(Act::Sort(c.key));
        }
    }
    p.hline(rect.x_range().shrink(8.0), head.max.y, Stroke::new(1.0, t.hl_low.lerp_to_gamma(t.hl_med, 0.5)));

    let body = Rect::from_min_max(pos2(rect.min.x, head.max.y + 4.0), pos2(rect.max.x, rect.max.y - 6.0));
    app.table.view_h = body.height();
    let Some(snap) = &app.snap else {
        parts::text(&p, body.center(), Align2::CENTER_CENTER, "Reading processes", W::Medium, 13.0, t.muted);
        return;
    };
    if app.table.rows.is_empty() {
        let msg = if app.filter.trim().is_empty() {
            "No processes".to_string()
        } else {
            format!("No processes match \u{201c}{}\u{201d}", app.filter.trim())
        };
        parts::text(&p, body.center(), Align2::CENTER_CENTER, &msg, W::Medium, 13.0, t.muted);
        return;
    }

    let selected = app.table.selected;
    let mut scroll = ScrollArea::vertical().id_salt("procs").auto_shrink([false, false]);
    if app.table.scroll_to_selected {
        app.table.scroll_to_selected = false;
        if let Some(i) = selected.and_then(|pid| app.table.rows.iter().position(|r| snap.procs[r.idx].pid == pid)) {
            let top = i as f32 * ROW_H;
            let off = app.table.offset;
            if top < off {
                scroll = scroll.vertical_scroll_offset(top);
            } else if top + ROW_H > off + body.height() {
                scroll = scroll.vertical_scroll_offset(top + ROW_H - body.height());
            }
        }
    }
    let rows = &app.table.rows;
    // The memory meter compares with the largest process. Against total RAM most rows would read 0.
    let mem_max = snap.procs.iter().map(|p| p.mem).max().unwrap_or(0);
    let me = app.me;
    let out = ui
        .scope_builder(UiBuilder::new().max_rect(body), |ui| {
            ui.spacing_mut().item_spacing.y = 0.0;
            scroll.show_rows(ui, ROW_H, rows.len(), |ui, range| {
                for row in &rows[range] {
                    let proc = &snap.procs[row.idx];
                    let (r, resp) = ui.allocate_exact_size(vec2(ui.available_width(), ROW_H), Sense::click());
                    let on = selected == Some(proc.pid);
                    paint_row(ui, t, r, proc, &row.prefix, on, resp.hovered(), mem_max, me, cmd_w);
                    if resp.clicked() || resp.secondary_clicked() {
                        acts.push(Act::Select(proc.pid));
                    }
                    resp.context_menu(|ui| row_menu(ui, t, proc, &mut acts));
                }
            })
        })
        .inner;
    app.table.offset = out.state.clamped_offset().y;

    for a in acts {
        match a {
            Act::Select(pid) => app.table.selected = Some(pid),
            Act::Ask(pid, sig) => {
                app.table.selected = Some(pid);
                app.ask(sig);
            }
            Act::Copy(s) => app.copied(ui.ctx(), &s),
            Act::Sort(k) => app.sort_by(k),
        }
    }
}

fn sort_arrow(p: &egui::Painter, c: egui::Pos2, desc: bool, color: Color32) {
    let (a, b) = if desc { (-2.0, 2.5) } else { (2.0, -2.5) };
    let pts = vec![pos2(c.x - 4.0, c.y + a), pos2(c.x + 4.0, c.y + a), pos2(c.x, c.y + b)];
    p.add(egui::Shape::convex_polygon(pts, color, Stroke::NONE));
}

#[allow(clippy::too_many_arguments)]
fn paint_row(ui: &Ui, t: &Theme, r: Rect, proc: &Proc, prefix: &str, on: bool, hover: bool, mem_max: u64, me: u32, cmd_w: f32) {
    let p = ui.painter();
    let fill_rect = r.shrink2(vec2(6.0, 1.0));
    if on {
        p.rect_filled(fill_rect, CornerRadius::same(6), Theme::tint(t.iris, 0.16));
        p.rect_filled(Rect::from_min_size(pos2(fill_rect.min.x, r.center().y - 8.0), vec2(3.0, 16.0)), CornerRadius::same(2), t.iris);
    } else if hover {
        p.rect_filled(fill_rect, CornerRadius::same(6), t.overlay);
    }
    let (xs, _) = layout(r);
    let mid = r.center().y;
    let cell = |i: usize| Rect::from_min_size(pos2(xs[i], r.min.y), vec2(COLS[i].width, r.height()));
    let right = |i: usize, s: &str, w: W, c: Color32| {
        parts::text(p, pos2(xs[i] + COLS[i].width, mid), Align2::RIGHT_CENTER, s, w, 12.0, c);
    };

    right(0, &proc.pid.to_string(), W::Mono, t.subtle);
    let uc = if proc.uid == me { t.text } else if proc.uid == 0 { t.gold } else { t.subtle };
    let user = clip(&proc.user, 11);
    parts::text(p, pos2(xs[1], mid), Align2::LEFT_CENTER, &user, W::Medium, 12.0, uc);

    // A short meter left of the number. Idle rows get none, so busy rows stand out.
    let bar = |i: usize, f: f32, c: Color32| {
        if f < 0.01 {
            return;
        }
        let cr = cell(i);
        let m = Rect::from_min_size(pos2(cr.min.x, mid - 2.0), vec2(28.0, 4.0));
        parts::meter(p, t, m, f, c);
    };
    let cpu_f = proc.cpu / 100.0;
    bar(2, cpu_f, t.load(cpu_f));
    right(2, &format!("{:.1}", proc.cpu), W::Mono, if proc.cpu < 0.05 { t.muted } else { t.text });
    bar(3, frac(proc.mem, mem_max), t.foam);
    right(3, &format::bytes_short(proc.mem), W::Mono, if proc.mem == 0 { t.muted } else { t.text });
    right(4, &proc.threads.to_string(), W::Mono, t.subtle);
    let sc = match proc.state {
        'R' => t.foam,
        'D' => t.gold,
        'Z' | 'X' => t.love,
        'T' | 't' => t.iris,
        _ => t.muted,
    };
    parts::text(p, pos2(cell(5).center().x, mid), Align2::CENTER_CENTER, &proc.state.to_string(), W::MonoMedium, 12.0, sc);
    right(6, &format::cpu_time(proc.cpu_time_ms), W::Mono, t.subtle);

    let mut job = LayoutJob::default();
    let fmt = |w: W, size: f32, c: Color32| TextFormat { font_id: font(w, size), color: c, valign: Align::Center, ..Default::default() };
    if !prefix.is_empty() {
        job.append(prefix, 0.0, fmt(W::Mono, 12.0, t.hl_high));
    }
    let name_c = if on { t.iris } else if proc.kernel { t.subtle } else { t.text };
    job.append(&proc.name, 0.0, fmt(W::Medium, 13.0, name_c));
    let args = command_tail(proc);
    if !args.is_empty() {
        job.append(args, 10.0, fmt(W::Mono, 11.0, t.muted));
    }
    job.wrap = TextWrapping::truncate_at_width(cmd_w);
    let g = p.layout_job(job);
    p.galley(pos2(xs[7], mid - g.size().y / 2.0), g, t.text);
}

/// The command line without a first word that only repeats the process name.
fn command_tail(proc: &Proc) -> &str {
    match proc.cmd.split_once(' ') {
        Some((first, rest)) if first == proc.name => rest.trim_start(),
        None if proc.cmd == proc.name => "",
        _ => &proc.cmd,
    }
}

fn clip(s: &str, n: usize) -> String {
    if s.chars().count() <= n { s.to_string() } else { format!("{}…", s.chars().take(n - 1).collect::<String>()) }
}

fn row_menu(ui: &mut Ui, t: &Theme, proc: &Proc, acts: &mut Vec<Act>) {
    ui.spacing_mut().item_spacing.y = 2.0;
    let w = 230.0;
    if parts::menu_item(ui, t, Icon::Stop, "Terminate", Some(&parts::key_hint("Del")), false, w).clicked() {
        acts.push(Act::Ask(proc.pid, Sig::Term));
        ui.close();
    }
    if parts::menu_item(ui, t, Icon::Skull, "Kill", Some(&parts::key_hint("Shift Del")), true, w).clicked() {
        acts.push(Act::Ask(proc.pid, Sig::Kill));
        ui.close();
    }
    ui.separator();
    if parts::menu_item(ui, t, Icon::Copy, "Copy PID", None, false, w).clicked() {
        acts.push(Act::Copy(proc.pid.to_string()));
        ui.close();
    }
    if parts::menu_item(ui, t, Icon::Copy, "Copy command", None, false, w).clicked() {
        acts.push(Act::Copy(if proc.cmd.is_empty() { proc.name.clone() } else { proc.cmd.clone() }));
        ui.close();
    }
}

/// Floating bar for the selected process, at the bottom of the window.
pub fn action_bar(ctx: &egui::Context, t: &Theme, app: &mut App) {
    if app.confirm.is_some() {
        return;
    }
    let Some(proc) = app.table.selected.and_then(|pid| app.proc(pid)).cloned() else { return };
    let mut act = None;
    egui::Area::new(Id::unique("action-bar"))
        .order(Order::Foreground)
        .anchor(Align2::CENTER_BOTTOM, vec2(36.0, -24.0))
        .show(ctx, |ui| {
            parts::float_frame(t).inner_margin(Margin { left: 16, right: 8, top: 8, bottom: 8 }).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing.x = 8.0;
                    let p = ui.painter().clone();
                    let name_w = parts::text_size(&p, &proc.name, W::SemiBold, 13.0).x.min(220.0);
                    let (r, _) = ui.allocate_exact_size(vec2(name_w, 28.0), Sense::hover());
                    let mut job = LayoutJob::single_section(
                        proc.name.clone(),
                        TextFormat { font_id: font(W::SemiBold, 13.0), color: t.text, ..Default::default() },
                    );
                    job.wrap = TextWrapping::truncate_at_width(220.0);
                    let g = p.layout_job(job);
                    p.galley(pos2(r.min.x, r.center().y - g.size().y / 2.0), g, t.text);
                    let label = format!("PID {}", proc.pid);
                    let tw = parts::text_size(&p, &label, W::MonoMedium, 11.0).x + 16.0;
                    let (r, _) = ui.allocate_exact_size(vec2(tw, 28.0), Sense::hover());
                    parts::tag(&p, t, r.left_center(), &label, t.iris, true);
                    let meta = format!("{} · {:.1}% CPU · {}", proc.user, proc.cpu, format::bytes_short(proc.mem));
                    ui.label(egui::RichText::new(meta).font(font(W::Medium, 12.0)).color(t.muted));
                    ui.add_space(8.0);
                    if parts::button(ui, t, "Copy PID", Btn::Ghost, Some(Icon::Copy), None).clicked() {
                        act = Some(Act::Copy(proc.pid.to_string()));
                    }
                    if parts::button(ui, t, "Terminate", Btn::Secondary, Some(Icon::Stop), Some(&parts::key_hint("Del"))).clicked() {
                        act = Some(Act::Ask(proc.pid, Sig::Term));
                    }
                    if parts::button(ui, t, "Kill", Btn::Danger, Some(Icon::Skull), Some(&parts::key_hint("Shift Del"))).clicked() {
                        act = Some(Act::Ask(proc.pid, Sig::Kill));
                    }
                    if parts::icon_button(ui, t, Icon::X, false).on_hover_text("Deselect (Esc)").clicked() {
                        act = Some(Act::Select(u32::MAX));
                    }
                });
            });
        });
    match act {
        Some(Act::Copy(s)) => app.copied(ctx, &s),
        Some(Act::Ask(_, sig)) => app.ask(sig),
        Some(Act::Select(_)) => app.table.selected = None,
        _ => {}
    }
}
