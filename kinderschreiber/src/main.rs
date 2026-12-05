// Windows: kein Konsolenfenster in der Release-Version
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod editor;

use editor::Editor;
use gemeinsam::seite as page;

use eframe::egui::{
    self, Align2, Color32, CornerRadius, FontId, Pos2, Rect, Sense, Stroke, Vec2, pos2, vec2,
};
use page::{Align, Doc, Letter, PAGE_H, PAGE_W, Rgb};
use std::time::Duration;

const PENS: [Rgb; 10] = [
    Rgb(0x22, 0x22, 0x2E), // schwarz
    Rgb(0xE6, 0x39, 0x46), // rot
    Rgb(0xF7, 0x8C, 0x2B), // orange
    Rgb(0xF2, 0xC2, 0x1B), // gelb
    Rgb(0x3B, 0xB2, 0x73), // grün
    Rgb(0x1F, 0xB5, 0xC4), // türkis
    Rgb(0x3A, 0x6E, 0xF0), // blau
    Rgb(0x83, 0x38, 0xEC), // lila
    Rgb(0xFF, 0x4F, 0xA3), // pink
    Rgb(0x8D, 0x55, 0x24), // braun
];

const PAPERS: [Rgb; 6] = [
    Rgb(0xFF, 0xFF, 0xFF), // weiß
    Rgb(0xFF, 0xF4, 0xDB), // creme
    Rgb(0xE3, 0xF0, 0xFD), // hellblau
    Rgb(0xFD, 0xE4, 0xEE), // rosa
    Rgb(0xE2, 0xF6, 0xEA), // mint
    Rgb(0x26, 0x2B, 0x3A), // Tafel
];

/// Schriftgrößen in pt (auf A4).
const SIZES: [f32; 3] = [36.0, 54.0, 80.0];

const BG: Color32 = Color32::from_rgb(0xEC, 0xEE, 0xF2);
const INK: Color32 = Color32::from_rgb(0x2B, 0x2D, 0x42);
const MUTED: Color32 = Color32::from_rgb(0x8A, 0x8F, 0x9C);
const SAVE_GREEN: Color32 = Color32::from_rgb(0x3B, 0xB2, 0x73);
const WARN_RED: Color32 = Color32::from_rgb(0xE6, 0x39, 0x46);

fn c32(c: Rgb) -> Color32 {
    Color32::from_rgb(c.0, c.1, c.2)
}

struct App {
    ed: Editor,
    pen: Rgb,
    tex: Option<(egui::TextureHandle, u64, u32)>,
    shake_start: Option<f64>,
    toast: Option<(String, f64)>,
    confirm_clear_until: f64,
}

impl App {
    fn new(cc: &eframe::CreationContext<'_>) -> Self {
        gemeinsam::schrift::einrichten(&cc.egui_ctx);

        Self {
            ed: Editor::new(PAPERS[0], SIZES[1]),
            pen: PENS[6],
            tex: None,
            shake_start: None,
            toast: None,
            confirm_clear_until: 0.0,
        }
    }

    /// Seite voll: Blatt wackelt, kurzer Hinweis. Sonst nichts.
    fn voll(&mut self, ok: bool, now: f64) {
        if !ok {
            self.shake_start = Some(now);
            self.toast = Some(("Die Seite ist voll".into(), now));
        }
    }

    fn save(&mut self, now: f64) {
        let dir = gemeinsam::pfade::bilder("Kinderschreiber");
        let name = format!("Seite_{}.png", chrono::Local::now().format("%Y-%m-%d_%H-%M-%S"));
        let path = dir.join(&name);
        let res = std::fs::create_dir_all(&dir)
            .map_err(|e| e.into())
            .and_then(|_| page::export_png(&self.ed.font, &self.ed.doc, &path));
        self.toast = Some(match res {
            Ok(()) => (format!("Gespeichert!\n{}", path.display()), now),
            Err(e) => (format!("Speichern ging nicht:\n{e}"), now),
        });
    }

    fn handle_input(&mut self, ctx: &egui::Context, now: f64) {
        let events = ctx.input(|i| i.events.clone());
        for e in events {
            match e {
                egui::Event::Text(t) => {
                    // Tab/Enter kommen über Key-Events
                    for ch in t.chars().filter(|c| !matches!(c, '\t' | '\n' | '\r')) {
                        let ok = self.ed.tippe(ch, self.pen);
                        self.voll(ok, now);
                    }
                }
                egui::Event::Key { key, pressed: true, modifiers, .. } => match key {
                    egui::Key::Backspace => {
                        let ok = self.ed.ruecktaste();
                        self.voll(ok, now);
                    }
                    egui::Key::Delete => {
                        let ok = self.ed.entf();
                        self.voll(ok, now);
                    }
                    egui::Key::Enter => {
                        let ok = self.ed.tippe('\n', self.pen);
                        self.voll(ok, now);
                    }
                    egui::Key::Tab => {
                        let ok = self.ed.tippe('\t', self.pen);
                        self.voll(ok, now);
                    }
                    egui::Key::ArrowLeft => self.ed.links(),
                    egui::Key::ArrowRight => self.ed.rechts(),
                    egui::Key::ArrowUp => self.ed.hoch(),
                    egui::Key::ArrowDown => self.ed.runter(),
                    egui::Key::Home => self.ed.zeilenrand(false),
                    egui::Key::End => self.ed.zeilenrand(true),
                    egui::Key::S if modifiers.command => self.save(now),
                    _ => {}
                },
                _ => {}
            }
        }
    }

    fn toolbar(&mut self, ui: &mut egui::Ui, now: f64) {
        ui.horizontal_centered(|ui| {
            ui.spacing_mut().item_spacing = vec2(6.0, 4.0);

            group(ui, "Stift", |ui| {
                for c in PENS {
                    if pen_swatch(ui, c32(c), self.pen == c).clicked() {
                        self.pen = c;
                    }
                }
            });
            ui.add_space(26.0);

            group(ui, "Blatt", |ui| {
                for c in PAPERS {
                    if paper_swatch(ui, c32(c), self.ed.doc.paper == c).clicked() {
                        let ok = self.ed.setze_papier(c);
                        self.voll(ok, now);
                    }
                }
            });
            ui.add_space(26.0);

            group(ui, "Größe", |ui| {
                for (i, s) in SIZES.iter().enumerate() {
                    if size_button(ui, i, self.ed.doc.size_pt == *s).clicked() {
                        let ok = self.ed.setze_groesse(*s);
                        self.voll(ok, now);
                    }
                }
            });
            ui.add_space(26.0);

            group(ui, "Ausrichtung", |ui| {
                let cur = self.ed.ausrichtung();
                for a in [Align::Left, Align::Center, Align::Right] {
                    if align_button(ui, a, cur == a).clicked() {
                        let ok = self.ed.setze_ausrichtung(a);
                        self.voll(ok, now);
                    }
                }
            });

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.add_space(8.0);
                if pill_button(ui, "Speichern", SAVE_GREEN, Color32::WHITE).clicked() {
                    self.save(now);
                }
                ui.add_space(6.0);
                let confirming = now < self.confirm_clear_until;
                let (label, fill, fg) = if confirming {
                    ("Wirklich?", WARN_RED, Color32::WHITE)
                } else {
                    ("Neu", Color32::from_rgb(0xE4, 0xE7, 0xEC), INK)
                };
                if pill_button(ui, label, fill, fg).clicked() {
                    if confirming {
                        self.ed.neu();
                        self.confirm_clear_until = 0.0;
                    } else {
                        self.confirm_clear_until = now + 3.0;
                    }
                }
            });
        });
    }

    fn page_view(&mut self, ui: &mut egui::Ui, now: f64) {
        let avail = ui.available_rect_before_wrap().shrink(28.0);
        let ratio = PAGE_W as f32 / PAGE_H as f32;
        let mut size = vec2(avail.height() * ratio, avail.height());
        if size.x > avail.width() {
            size = vec2(avail.width(), avail.width() / ratio);
        }
        let mut rect = Rect::from_center_size(avail.center(), size);

        // Wackeln, wenn die Seite voll ist
        if let Some(t0) = self.shake_start {
            let t = (now - t0) as f32;
            if t < 0.4 {
                rect = rect.translate(vec2((t * 45.0).sin() * 10.0 * (1.0 - t / 0.4), 0.0));
                ui.ctx().request_repaint();
            } else {
                self.shake_start = None;
            }
        }

        // Textur nur neu rendern, wenn sich etwas geändert hat
        let ppp = ui.ctx().pixels_per_point();
        let w_px = (rect.width() * ppp).round().max(1.0) as u32;
        let stale = match &self.tex {
            Some((_, g, w)) => *g != self.ed.generation || *w != w_px,
            None => true,
        };
        if stale {
            let (rgba, w, h) = page::render(&self.ed.font, &self.ed.doc, &self.ed.lay, w_px, 4);
            let img = egui::ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &rgba);
            match &mut self.tex {
                Some((tex, g, w)) => {
                    tex.set(img, egui::TextureOptions::LINEAR);
                    *g = self.ed.generation;
                    *w = w_px;
                }
                None => {
                    let tex = ui.ctx().load_texture("page", img, egui::TextureOptions::LINEAR);
                    self.tex = Some((tex, self.ed.generation, w_px));
                }
            }
        }

        let painter = ui.painter();
        let shadow = egui::epaint::Shadow {
            offset: [0, 8],
            blur: 28,
            spread: 0,
            color: Color32::from_black_alpha(38),
        };
        painter.add(shadow.as_shape(rect, CornerRadius::same(6)));
        if let Some((tex, _, _)) = &self.tex {
            painter.image(
                tex.id(),
                rect,
                Rect::from_min_max(Pos2::ZERO, pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }

        let s = rect.width() / PAGE_W as f32;

        if self.ed.doc.letters.is_empty() {
            let dark = luminance(self.ed.doc.paper) < 0.5;
            let hint = if dark { Color32::from_white_alpha(70) } else { Color32::from_black_alpha(45) };
            painter.text(
                rect.center(),
                Align2::CENTER_CENTER,
                "Tipp los!",
                FontId::proportional(rect.height() * 0.05),
                hint,
            );
        }

        // Block-Cursor wie im Terminal, ohne Blinken, in Stiftfarbe
        {
            let px = self.ed.doc.px();
            let caret = self.ed.caret();
            let top = caret.baseline - px * 0.72;
            let bottom = caret.baseline + px * 0.16;
            let x = rect.min.x + caret.x * s;
            let y = rect.min.y + top * s;
            // Steht ein Buchstabe unter dem Block, halbtransparent, damit er lesbar bleibt
            let over_letter = self
                .ed
                .doc
                .letters
                .get(self.ed.cursor)
                .is_some_and(|l| !matches!(l.ch, ' ' | '\t' | '\n'));
            let col = if over_letter { c32(self.pen).gamma_multiply(0.5) } else { c32(self.pen) };
            painter.rect_filled(
                Rect::from_min_size(pos2(x, y), vec2(px * 0.25 * s, (bottom - top) * s)),
                CornerRadius::ZERO,
                col,
            );
        }
    }

    fn toast_view(&mut self, ctx: &egui::Context, now: f64) {
        let Some((msg, t0)) = &self.toast else { return };
        let age = now - t0;
        if age > 3.5 {
            self.toast = None;
            return;
        }
        let alpha = if age > 3.0 { (1.0 - (age - 3.0) / 0.5) as f32 } else { 1.0 };
        let mut lines = msg.lines();
        let head = lines.next().unwrap_or_default().to_owned();
        let sub: Vec<_> = lines.collect();
        egui::Area::new(egui::Id::unique("toast"))
            .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -36.0))
            .interactable(false)
            .show(ctx, |ui| {
                ui.multiply_opacity(alpha);
                egui::Frame::new()
                    .fill(INK)
                    .corner_radius(CornerRadius::same(22))
                    .inner_margin(egui::Margin::symmetric(26, 14))
                    .show(ui, |ui| {
                        ui.vertical_centered(|ui| {
                            ui.label(egui::RichText::new(head).size(26.0).color(Color32::WHITE));
                            for l in sub {
                                ui.label(egui::RichText::new(l).size(13.0).color(Color32::from_gray(190)));
                            }
                        });
                    });
            });
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let ctx = &ctx;
        let now = ctx.input(|i| i.time);

        // Kleine Bildschirme: alles etwas verkleinern, damit die Leiste passt
        let w1 = ctx.content_rect().width() * ctx.zoom_factor();
        let want = (w1 / 1460.0).clamp(0.6, 1.0);
        if (want - ctx.zoom_factor()).abs() > 0.01 {
            ctx.set_zoom_factor(want);
        }

        self.handle_input(ctx, now);

        egui::Panel::top("bar")
            .exact_size(96.0)
            .frame(
                egui::Frame::new()
                    .fill(Color32::WHITE)
                    .inner_margin(egui::Margin::symmetric(22, 0))
                    .stroke(Stroke::new(1.0, Color32::from_rgb(0xDF, 0xE2, 0xE8))),
            )
            .show(ui, |ui| self.toolbar(ui, now));

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG))
            .show(ui, |ui| self.page_view(ui, now));

        self.toast_view(ctx, now);
        ctx.request_repaint_after(Duration::from_millis(120));
    }
}

// ---------- Widgets ----------

fn group(ui: &mut egui::Ui, title: &str, add: impl FnOnce(&mut egui::Ui)) {
    ui.vertical(|ui| {
        ui.add_space(10.0);
        ui.label(egui::RichText::new(title).size(14.0).color(MUTED));
        ui.horizontal(add);
    });
}

fn hover_anim(ui: &egui::Ui, resp: &egui::Response) -> f32 {
    ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12)
}

fn pen_swatch(ui: &mut egui::Ui, color: Color32, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(44.0), Sense::CLICK);
    let h = hover_anim(ui, &resp);
    let p = ui.painter();
    let c = rect.center();
    if selected {
        p.circle_stroke(c, 19.5, Stroke::new(3.0, color));
        p.circle_filled(c, 14.0, color);
    } else {
        p.circle_filled(c, 15.0 + 3.0 * h, color);
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn paper_swatch(ui: &mut egui::Ui, color: Color32, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(vec2(38.0, 46.0), Sense::CLICK);
    let h = hover_anim(ui, &resp);
    let r = Rect::from_center_size(rect.center(), vec2(28.0, 38.0) + Vec2::splat(4.0 * h));
    let p = ui.painter();
    p.rect_filled(r, CornerRadius::same(5), color);
    let stroke = if selected {
        Stroke::new(3.0, INK)
    } else {
        Stroke::new(1.0, Color32::from_rgb(0xC9, 0xCD, 0xD6))
    };
    p.rect_stroke(r, CornerRadius::same(5), stroke, egui::StrokeKind::Outside);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn size_button(ui: &mut egui::Ui, idx: usize, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::CLICK);
    let h = hover_anim(ui, &resp);
    let p = ui.painter();
    let (fill, fg) = if selected {
        (INK, Color32::WHITE)
    } else {
        (Color32::from_rgb(0xF1, 0xF3, 0xF5).lerp_to_gamma(Color32::from_rgb(0xE2, 0xE6, 0xEB), h), INK)
    };
    p.rect_filled(rect, CornerRadius::same(12), fill);
    p.text(
        rect.center() + vec2(0.0, -2.0),
        Align2::CENTER_CENTER,
        "a",
        FontId::proportional([15.0, 23.0, 33.0][idx]),
        fg,
    );
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn align_button(ui: &mut egui::Ui, align: Align, selected: bool) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(46.0), Sense::CLICK);
    let h = hover_anim(ui, &resp);
    let p = ui.painter();
    let (fill, fg) = if selected {
        (INK, Color32::WHITE)
    } else {
        (Color32::from_rgb(0xF1, 0xF3, 0xF5).lerp_to_gamma(Color32::from_rgb(0xE2, 0xE6, 0xEB), h), INK)
    };
    p.rect_filled(rect, CornerRadius::same(12), fill);
    let full = 22.0;
    let x0 = rect.center().x - full / 2.0;
    for (i, frac) in [1.0f32, 0.6, 0.85, 0.5].iter().enumerate() {
        let w = full * frac;
        let x = match align {
            Align::Left => x0,
            Align::Center => rect.center().x - w / 2.0,
            Align::Right => x0 + full - w,
        };
        let y = rect.min.y + 14.0 + i as f32 * 6.0;
        p.line_segment([pos2(x, y), pos2(x + w, y)], Stroke::new(2.5, fg));
    }
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn pill_button(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32) -> egui::Response {
    let font = FontId::proportional(21.0);
    let galley = ui.painter().layout_no_wrap(text.to_owned(), font, fg);
    let size = vec2(galley.size().x + 44.0, 52.0);
    let (rect, resp) = ui.allocate_exact_size(size, Sense::CLICK);
    let h = hover_anim(ui, &resp);
    let fill = fill.lerp_to_gamma(Color32::BLACK, 0.08 * h);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same(26), fill);
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

fn luminance(c: Rgb) -> f32 {
    (0.299 * c.0 as f32 + 0.587 * c.1 as f32 + 0.114 * c.2 as f32) / 255.0
}

// ---------- main ----------

/// Fenster-/Dock-Icon.
fn icon() -> egui::IconData {
    gemeinsam::schrift::fenster_icon(include_bytes!("../packaging/kinderschreiber.png"))
}

fn main() -> eframe::Result {
    // Entwickler-Helfer: `kinderschreiber --demo out.png` exportiert eine Beispielseite ohne GUI.
    let args: Vec<String> = std::env::args().collect();
    if args.len() == 3 && args[1] == "--demo" {
        let font = page::font();
        let text = "Hallo Mama!\nIch kann schon schreiben.\tÄÖÜ äöü ß 123\nDer Hund heißt Bello.";
        let letters = text
            .chars()
            .enumerate()
            .map(|(i, ch)| Letter { ch, color: PENS[1 + (i / 4) % 9] })
            .collect();
        let mut doc = Doc::new(PAPERS[1], SIZES[1]);
        doc.letters = letters;
        doc.aligns = vec![Align::Center, Align::Left, Align::Right];
        page::export_png(&font, &doc, std::path::Path::new(&args[2])).expect("Export fehlgeschlagen");
        println!("ok");
        return Ok(());
    }

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("Kinderschreiber")
            .with_app_id("kinderschreiber")
            .with_icon(icon())
            .with_inner_size([1280.0, 900.0])
            .with_min_inner_size([960.0, 640.0])
            .with_maximized(true),
        ..Default::default()
    };
    eframe::run_native("Kinderschreiber", options, Box::new(|cc| Ok(Box::new(App::new(cc)))))
}
