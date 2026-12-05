//! Seite: Layout + Rasterisierung. Eine Quelle für Bildschirm und Export,
//! damit das gespeicherte Bild exakt so aussieht wie auf dem Schirm.

use ab_glyph::{point, Font, FontRef, PxScale, ScaleFont};
use std::{fs::File, io::BufWriter, path::Path};

/// A4 bei 300 dpi.
pub const PAGE_W: u32 = 2480;
pub const PAGE_H: u32 = 3508;
pub const DPI: f32 = 300.0;
/// 20 mm Rand.
pub const MARGIN: f32 = 20.0 / 25.4 * DPI;

/// Schrift für Layout und Rasterung.
pub fn font() -> FontRef<'static> {
    crate::schrift::ab_glyph()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Rgb(pub u8, pub u8, pub u8);

#[derive(Clone, Copy)]
pub struct Letter {
    pub ch: char,
    pub color: Rgb,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Align {
    Left,
    Center,
    Right,
}

#[derive(Clone)]
pub struct Doc {
    pub letters: Vec<Letter>,
    pub paper: Rgb,
    pub size_pt: f32,
    /// Ausrichtung je Absatz. Invariante: len == Anzahl '\n' + 1.
    pub aligns: Vec<Align>,
}

impl Doc {
    pub fn new(paper: Rgb, size_pt: f32) -> Self {
        Self { letters: Vec::new(), paper, size_pt, aligns: vec![Align::Left] }
    }

    /// Schriftgröße in Seiten-Pixeln (300 dpi).
    pub fn px(&self) -> f32 {
        self.size_pt / 72.0 * DPI
    }

    /// Absatznummer an Position `pos` (0..=len).
    pub fn para_of(&self, pos: usize) -> usize {
        self.letters[..pos].iter().filter(|l| l.ch == '\n').count()
    }
}

/// Tabulator-Raster: 12,5 mm.
pub const TAB: f32 = 12.5 / 25.4 * DPI;

pub struct Placed {
    pub ch: char,
    pub color: Rgb,
    pub x: f32,
    pub baseline: f32,
}

/// Cursorposition vor Zeichen i (bzw. am Textende).
#[derive(Clone, Copy, Default)]
pub struct Caret {
    pub x: f32,
    pub baseline: f32,
    pub line: usize,
}

pub struct Layout {
    pub glyphs: Vec<Placed>,
    /// len == letters.len() + 1
    pub carets: Vec<Caret>,
    pub overflow: bool,
}

/// Nur Zeichen zulassen, die die Schrift auch kann.
pub fn supported(font: &FontRef, ch: char) -> bool {
    matches!(ch, ' ' | '\n' | '\t') || (!ch.is_control() && font.glyph_id(ch).0 != 0)
}

/// Absätze → Zeilen (Wortumbruch, zu lange Wörter hart umbrochen) → Ausrichtung.
/// Alle Koordinaten in Seiten-Pixeln (2480 × 3508).
pub fn layout(font: &FontRef, doc: &Doc) -> Layout {
    let sf = font.as_scaled(PxScale::from(doc.px()));
    let ascent = sf.ascent();
    let descent = sf.descent();
    let line_h = ascent - descent + sf.line_gap();
    let left = MARGIN;
    let width = PAGE_W as f32 - 2.0 * MARGIN;
    let bottom = PAGE_H as f32 - MARGIN;
    let adv = |c: char| sf.h_advance(font.glyph_id(c));

    let ls = &doc.letters;
    let n = ls.len();
    let mut carets = vec![Caret::default(); n + 1];
    let mut glyphs = Vec::with_capacity(n);

    let mut base = MARGIN + ascent;
    let mut line_no = 0usize;
    let mut first_line = true;
    let mut start = 0usize;
    let mut para = 0usize;

    loop {
        let end = ls[start..].iter().position(|l| l.ch == '\n').map_or(n, |p| start + p);
        let align = doc.aligns.get(para).copied().unwrap_or(Align::Left);

        // Zeilen: Liste von (Index, x relativ zum Zeilenanfang, Breite)
        let mut lines: Vec<Vec<(usize, f32, f32)>> = vec![Vec::new()];
        let mut x = 0.0f32;
        let mut i = start;
        while i < end {
            match ls[i].ch {
                ' ' => {
                    // Leerzeichen darf am Zeilenende überhängen, erst wenn gar kein Platz mehr ist → Umbruch
                    if x >= width {
                        lines.push(Vec::new());
                        x = 0.0;
                    }
                    let a = adv(' ');
                    lines.last_mut().unwrap().push((i, x, a));
                    x += a;
                    i += 1;
                }
                '\t' => {
                    let mut w = TAB - (x % TAB);
                    if w < 1.0 {
                        w = TAB;
                    }
                    if x + w > width && x > 0.0 {
                        lines.push(Vec::new());
                        x = 0.0;
                        w = TAB;
                    }
                    lines.last_mut().unwrap().push((i, x, w));
                    x += w;
                    i += 1;
                }
                _ => {
                    let ws = i;
                    while i < end && !matches!(ls[i].ch, ' ' | '\t') {
                        i += 1;
                    }
                    let ww: f32 = ls[ws..i].iter().map(|l| adv(l.ch)).sum();
                    if x + ww > width && x > 0.0 {
                        lines.push(Vec::new());
                        x = 0.0;
                    }
                    for (k, l) in ls.iter().enumerate().take(i).skip(ws) {
                        let a = adv(l.ch);
                        if x + a > width && x > 0.0 {
                            lines.push(Vec::new());
                            x = 0.0;
                        }
                        lines.last_mut().unwrap().push((k, x, a));
                        x += a;
                    }
                }
            }
        }

        let last = lines.len() - 1;
        for (li, line) in lines.iter().enumerate() {
            if !first_line {
                base += line_h;
                line_no += 1;
            }
            first_line = false;

            // sichtbare Breite ohne Leerzeichen am Ende
            let vis = line
                .iter()
                .rev()
                .find(|(k, _, _)| ls[*k].ch != ' ')
                .map_or(0.0, |(_, rx, w)| rx + w);
            let off = match align {
                Align::Left => 0.0,
                Align::Center => ((width - vis) / 2.0).max(0.0),
                Align::Right => (width - vis).max(0.0),
            };
            for &(k, rx, _) in line {
                carets[k] = Caret { x: left + off + rx, baseline: base, line: line_no };
                if !matches!(ls[k].ch, ' ' | '\t') {
                    glyphs.push(Placed { ch: ls[k].ch, color: ls[k].color, x: left + off + rx, baseline: base });
                }
            }
            if li == last {
                let ex = line.last().map_or(0.0, |(_, rx, w)| rx + w);
                carets[end] = Caret { x: left + off + ex, baseline: base, line: line_no };
            }
        }

        if end >= n {
            break;
        }
        start = end + 1;
        para += 1;
    }

    Layout { glyphs, carets, overflow: base - descent > bottom }
}

/// Rendert die Seite in Breite `w` (Höhe folgt aus A4). `channels` = 3 (RGB) oder 4 (RGBA).
pub fn render(font: &FontRef, doc: &Doc, lay: &Layout, w: u32, channels: usize) -> (Vec<u8>, u32, u32) {
    let h = ((w as f32) * PAGE_H as f32 / PAGE_W as f32).round() as u32;
    let s = w as f32 / PAGE_W as f32;
    let (wu, hu) = (w as usize, h as usize);

    let mut buf = vec![255u8; wu * hu * channels];
    let p = [doc.paper.0, doc.paper.1, doc.paper.2];
    for px in buf.chunks_exact_mut(channels) {
        px[..3].copy_from_slice(&p);
    }

    let scale = PxScale::from(doc.px() * s);
    for g in &lay.glyphs {
        let glyph = font
            .glyph_id(g.ch)
            .with_scale_and_position(scale, point(g.x * s, g.baseline * s));
        let Some(outline) = font.outline_glyph(glyph) else { continue };
        let b = outline.px_bounds();
        let c = [g.color.0 as f32, g.color.1 as f32, g.color.2 as f32];
        outline.draw(|gx, gy, cov| {
            let x = b.min.x as i32 + gx as i32;
            let y = b.min.y as i32 + gy as i32;
            if x < 0 || y < 0 || x >= w as i32 || y >= h as i32 {
                return;
            }
            let a = cov.clamp(0.0, 1.0);
            let idx = (y as usize * wu + x as usize) * channels;
            for k in 0..3 {
                let old = buf[idx + k] as f32;
                buf[idx + k] = (old + (c[k] - old) * a).round() as u8;
            }
        });
    }
    (buf, w, h)
}

/// Speichert die Seite als PNG, 2480 × 3508 px, pHYs = 300 dpi.
pub fn export_png(font: &FontRef, doc: &Doc, path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let lay = layout(font, doc);
    let (rgb, w, h) = render(font, doc, &lay, PAGE_W, 3);
    let mut enc = png::Encoder::new(BufWriter::new(File::create(path)?), w, h);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    // 300 dpi = 11811 Pixel pro Meter
    enc.set_pixel_dims(Some(png::PixelDimensions {
        xppu: 11811,
        yppu: 11811,
        unit: png::Unit::Meter,
    }));
    let mut writer = enc.write_header()?;
    writer.write_image_data(&rgb)?;
    writer.finish()?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCHWARZ: Rgb = Rgb(0, 0, 0);

    fn doc(text: &str) -> Doc {
        let mut d = Doc::new(Rgb(255, 255, 255), 54.0);
        d.letters = text.chars().map(|ch| Letter { ch, color: SCHWARZ }).collect();
        d.aligns = vec![Align::Left; text.matches('\n').count() + 1];
        d
    }

    #[test]
    fn eine_cursorposition_mehr_als_zeichen() {
        let f = font();
        for t in ["", "A", "Hallo Mama!", "a\nb\n\nc", "\tEinzug\tund Tab", "ÄÖÜ äöü ß 123"] {
            let lay = layout(&f, &doc(t));
            assert_eq!(lay.carets.len(), t.chars().count() + 1, "{t:?}");
        }
    }

    #[test]
    fn leerzeichen_und_tabs_werden_nicht_gezeichnet() {
        let lay = layout(&font(), &doc("a b\tc\nd"));
        let zeichen: String = lay.glyphs.iter().map(|g| g.ch).collect();
        assert_eq!(zeichen, "abcd");
    }

    #[test]
    fn absatz_zaehlt_zeilenumbrueche() {
        let d = doc("ab\ncd\nef");
        assert_eq!(d.para_of(0), 0);
        assert_eq!(d.para_of(2), 0); // vor dem ersten '\n'
        assert_eq!(d.para_of(3), 1);
        assert_eq!(d.para_of(8), 2);
    }

    #[test]
    fn langer_text_wird_umbrochen_ohne_woerter_zu_trennen() {
        let t = "Der Hund heißt Bello und spielt gern im Garten mit dem Ball";
        let lay = layout(&font(), &doc(t));
        let letzte = lay.carets.last().unwrap().line;
        assert!(letzte > 0, "Text sollte mehrere Zeilen brauchen");
        // Innerhalb eines Worts bleibt die Zeile gleich (Umbruch nur an Leerzeichen)
        let cs: Vec<char> = t.chars().collect();
        for i in 1..cs.len() {
            if cs[i - 1] != ' ' && cs[i] != ' ' {
                assert_eq!(lay.carets[i - 1].line, lay.carets[i].line, "Wort bei {i} getrennt");
            }
        }
        // Alles bleibt zwischen den Rändern
        for g in &lay.glyphs {
            assert!(g.x >= MARGIN - 0.5 && g.x <= PAGE_W as f32 - MARGIN, "{} bei x = {}", g.ch, g.x);
        }
    }

    #[test]
    fn ausrichtung_rechts_endet_am_rand() {
        let mut d = doc("Hallo");
        d.aligns = vec![Align::Right];
        let lay = layout(&font(), &d);
        let ende = lay.carets[5].x;
        assert!((ende - (PAGE_W as f32 - MARGIN)).abs() < 1.0, "Ende bei {ende}");

        d.aligns = vec![Align::Center];
        let lay = layout(&font(), &d);
        let mitte = (lay.carets[0].x + lay.carets[5].x) / 2.0;
        assert!((mitte - PAGE_W as f32 / 2.0).abs() < 1.0, "Mitte bei {mitte}");
    }

    #[test]
    fn volle_seite_meldet_ueberlauf() {
        assert!(!layout(&font(), &doc("")).overflow);
        assert!(!layout(&font(), &doc(&"a\n".repeat(10))).overflow);
        assert!(layout(&font(), &doc(&"a\n".repeat(200))).overflow);
    }

    #[test]
    fn export_ist_a4_mit_300_dpi() {
        let pfad = std::env::temp_dir().join(format!("gemeinsam-test-{}.png", std::process::id()));
        export_png(&font(), &doc("Test"), &pfad).unwrap();
        let dec = png::Decoder::new(std::io::BufReader::new(File::open(&pfad).unwrap()));
        let reader = dec.read_info().unwrap();
        let info = reader.info();
        assert_eq!((info.width, info.height), (PAGE_W, PAGE_H));
        let dims = info.pixel_dims.unwrap();
        assert_eq!((dims.xppu, dims.yppu), (11811, 11811));
        let _ = std::fs::remove_file(pfad);
    }
}
