//! Von Hand gezeichnete Bausteine der Oberfläche: Pillen-Knopf, Stern, Schatten, Toast.
//! Maße bestimmt jedes Programm selbst; Gestaltung (weich, groß, freundlich) ist hier gemeinsam.

use eframe::egui::{self, Align2, Color32, CornerRadius, FontId, Painter, Pos2, Rect, Sense, Shape, Stroke, vec2};

/// Weiches Hover-Einblenden (0..1), für Knöpfe und Farbfelder.
pub fn hover(ui: &egui::Ui, resp: &egui::Response) -> f32 {
    ui.ctx().animate_bool_with_time(resp.id, resp.hovered(), 0.12)
}

/// Runder Knopf mit Text. `hoehe` ab 44 – große Klickfläche für Kinder.
pub fn pille(ui: &mut egui::Ui, text: &str, fill: Color32, fg: Color32, schrift: f32, hoehe: f32) -> egui::Response {
    let galley = ui.painter().layout_no_wrap(text.to_owned(), FontId::proportional(schrift), fg);
    let (rect, resp) = ui.allocate_exact_size(vec2(galley.size().x + hoehe - 8.0, hoehe), Sense::CLICK);
    let h = hover(ui, &resp);
    let p = ui.painter();
    p.rect_filled(rect, CornerRadius::same((hoehe / 2.0) as u8), fill.lerp_to_gamma(Color32::BLACK, 0.07 * h));
    p.galley(rect.center() - galley.size() / 2.0, galley, fg);
    resp.on_hover_cursor(egui::CursorIcon::PointingHand)
}

/// Weicher Schatten unter Blatt oder Karte.
pub fn schatten(p: &Painter, rect: Rect, radius: u8, alpha: u8) {
    let s = egui::epaint::Shadow { offset: [0, 8], blur: 28, spread: 0, color: Color32::from_black_alpha(alpha) };
    p.add(s.as_shape(rect, CornerRadius::same(radius)));
}

/// Fünfzackiger Stern aus konvexen Teilen (Mitte + 5 Zacken) – `convex_polygon` kann nur konvex.
pub fn stern(p: &Painter, c: Pos2, r: f32, col: Color32) {
    let ri = r * 0.45;
    let pt = |k: usize, rad: f32| {
        let a = -std::f32::consts::FRAC_PI_2 + k as f32 * std::f32::consts::PI / 5.0;
        c + vec2(a.cos(), a.sin()) * rad
    };
    let inner: Vec<Pos2> = (0..5).map(|k| pt(2 * k + 1, ri)).collect();
    p.add(Shape::convex_polygon(inner.clone(), col, Stroke::NONE));
    for k in 0..5 {
        p.add(Shape::convex_polygon(vec![inner[(k + 4) % 5], pt(2 * k, r), inner[k]], col, Stroke::NONE));
    }
}

/// Kurze Meldung unten in der Mitte: erste Zeile groß, weitere klein (z. B. Dateipfad).
/// Steht 3 s, blendet dann aus und wird gelöscht.
pub fn toast(ctx: &egui::Context, eintrag: &mut Option<(String, f64)>, now: f64, unten: f32, kopf: f32, farbe: Color32) {
    let Some((msg, t0)) = eintrag else { return };
    let age = now - *t0;
    if age > 3.5 {
        *eintrag = None;
        return;
    }
    let alpha = if age > 3.0 { (1.0 - (age - 3.0) / 0.5) as f32 } else { 1.0 };
    let mut lines = msg.lines();
    let head = lines.next().unwrap_or_default().to_owned();
    let sub: Vec<String> = lines.map(str::to_owned).collect();
    egui::Area::new(egui::Id::unique("toast"))
        .anchor(Align2::CENTER_BOTTOM, vec2(0.0, -unten))
        .interactable(false)
        .show(ctx, |ui| {
            ui.multiply_opacity(alpha);
            egui::Frame::new()
                .fill(farbe)
                .corner_radius(CornerRadius::same(22))
                .inner_margin(egui::Margin::symmetric(26, 14))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        ui.label(egui::RichText::new(head).size(kopf).color(Color32::WHITE));
                        for l in sub {
                            ui.label(egui::RichText::new(l).size(13.0).color(Color32::from_gray(190)));
                        }
                    });
                });
        });
}
