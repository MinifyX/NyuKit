// SPDX-License-Identifier: GPL-2.0-or-later
//! Sperr- und Anmeldebild: der Ring aus Milchglas über dem Hintergrund und der Schleier, auf dem die Schrift lesbar bleibt.
use crate::{logo::{angle, around, length, REST_ARC, TURN}, mix, pointer::rainbow, Canvas, Color, Rect, Surface};
use alloc::{vec, vec::Vec};

/// Der Hintergrund stark weichgezeichnet. Ein Punkt steht für vier mal vier, mehr sieht man ihm nicht an.
pub struct Soft {
    width: usize,
    height: usize,
    pixels: Vec<Color>,
}
const PART: usize = 4;
impl Soft {
    /// `None`, wenn der Speicher nicht reicht.
    pub fn new(image: &Surface) -> Option<Self> {
        let whole = image.bounds();
        let (width, height) = ((whole.right as usize).div_ceil(PART), (whole.bottom as usize).div_ceil(PART));
        // So viele Nachbarn auf jeder Seite zählen.
        let reach = ((height + 27) / 54).max(1);
        let mut pixels = Vec::new();
        pixels.try_reserve_exact(width * height).ok()?;
        for y in 0..height {
            let rows = (y * PART..((y + 1) * PART).min(whole.bottom as usize)).map(|y| image.read(y as i32));
            pixels.extend((0..width).map(|x| {
                let (mut sums, mut count) = ([0; 3], 0);
                for &color in rows.clone().flat_map(|row| &row[x * PART..((x + 1) * PART).min(row.len())]) {
                    count += 1;
                    (0..3).for_each(|i| sums[i] += color >> (8 * i) & 255);
                }
                (0..3).map(|i| sums[i] / count << (8 * i)).sum::<Color>()
            }));
        }
        let mut soft = Soft { width, height, pixels };
        // Dreimal der Durchschnitt der Nachbarn kommt einer Glockenkurve sehr nahe.
        let mut line = vec![0; width.max(height)];
        for _ in 0..3 {
            for y in 0..height {
                average(&mut soft.pixels, y * width, 1, &mut line[..width], reach);
            }
            for x in 0..width {
                average(&mut soft.pixels, x, width, &mut line[..height], reach);
            }
        }
        Some(soft)
    }
    /// Farbe an einem Punkt des ganzen Bilds, zwischen den Nachbarn gemischt
    fn at(&self, x: i32, y: i32) -> Color {
        let place = |at: i32, most: usize| {
            let eighths = (2 * at + 1 - PART as i32).max(0) as usize;
            ((eighths / 8).min(most - 1), (eighths / 8 + 1).min(most - 1), (eighths % 8 * 32) as u32)
        };
        let ((left, right, across), (top, bottom, down)) = (place(x, self.width), place(y, self.height));
        let row = |y: usize| {
            let row = &self.pixels[y * self.width..][..self.width];
            blend(row[left], row[right], across)
        };
        blend(row(top), row(bottom), down)
    }
}
/// `part` von 256 der zweiten Farbe, alle drei Teile auf einmal
pub(crate) fn blend(a: Color, b: Color, part: u32) -> Color {
    let both = |mask: u32| ((a & mask) * (256 - part) + (b & mask) * part) >> 8 & mask;
    both(0xff00ff) | (((a >> 8 & 0xff) * (256 - part) + (b >> 8 & 0xff) * part) & 0xff00)
}
/// Jeder Punkt einer Zeile oder Spalte wird der Durchschnitt aus sich und `reach` Nachbarn auf jeder Seite.
pub(crate) fn average(pixels: &mut [Color], first: usize, step: usize, line: &mut [Color], reach: usize) {
    let last = line.len() - 1;
    line.iter_mut().enumerate().for_each(|(i, color)| *color = pixels[first + i * step]);
    // Alle drei Farben in einer Zahl, je 21 Bit
    let parts = |color: Color| u64::from(color & 255) | u64::from(color >> 8 & 255) << 21 | u64::from(color >> 16 & 255) << 42;
    let whole = 2 * reach as u64 + 1;
    // Teilen kostet viel mehr als Malnehmen. Bis 8 Bit je Farbe und 257 Nachbarn kommt genau dasselbe heraus.
    let share = (1 << 32) / whole + 1;
    let mut sums = (0..whole as usize).map(|i| parts(line[i.saturating_sub(reach).min(last)])).sum::<u64>();
    for i in 0..=last {
        let part = |shift: u32| (((sums >> shift & 0x1f_ffff) + whole / 2) * share >> 32) as u32;
        pixels[first + i * step] = part(42) << 16 | part(21) << 8 | part(0);
        sums = sums + parts(line[(i + reach + 1).min(last)]) - parts(line[i.saturating_sub(reach)]);
    }
}

/// Wo der Ring liegt, in echten Punkten
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct GlassRing {
    pub center: (i32, i32),
    pub radius: i32,
    /// So weit ist er im Uhrzeigersinn gedreht, ein voller Kreis ist `TURN`.
    pub turn: i64,
}
impl GlassRing {
    fn half(&self) -> i32 {
        self.radius * 146 / 1000
    }
    pub fn area(&self) -> Rect {
        let reach = self.radius + self.half() + 2;
        Rect::new(self.center.0 - reach, self.center.1 - reach, self.center.0 + reach, self.center.1 + reach)
    }
    /// `light`: auf einem hellen Bild ist das Glas heller. `amount` von 255 blendet alles ein.
    pub fn draw(&self, canvas: &mut Canvas, soft: &Soft, light: bool, amount: u32) {
        let (radius, half) = (i64::from(self.radius) * 256, i64::from(self.half()) * 256);
        let (glass, edge) = if light { (107, 230) } else { (43, 128) };
        let line = (i64::from(self.radius) * 256 / 200).max(256);
        // Der helle Teil reicht rundherum, bis auf 98 Grad um den bunten.
        let dark = (self.turn + TURN * 94 / 360, TURN * 262 / 360);
        let bright = (self.turn + REST_ARC.0, REST_ARC.1);
        // `around` ist auf zwei Tausendstel genau. Bei einem so großen Ring gäbe das einen Knick an den runden Enden.
        let tips = |(from, whole): (i64, i64)| [from, from + whole].map(|at| {
            let (x, y) = around(at, radius);
            let far = length(x, y).max(1);
            (x * radius / far, y * radius / far)
        });
        let (dark_tips, bright_tips) = (tips(dark), tips(bright));
        let (inside, outside) = ((radius - half - 512).max(0).pow(2), (radius + half + 512).pow(2));
        // Dazwischen gibt es weder Kante noch hellen Rand.
        let (solid_from, solid_to) = ((radius - half + line + 256).pow(2), (radius + half - line - 256).max(0).pow(2));
        let [start, end] = dark_tips;
        let turned = |a: (i64, i64), b: (i64, i64)| a.0 * b.1 - a.1 * b.0;
        let cover = |distance: i64| (128 + distance).clamp(0, 255) as u32;
        canvas.real().rows(&self.area(), |row_y, first, row| {
            let y = i64::from(row_y - self.center.1) * 256 + 128;
            for (column, pixel) in (first..).zip(row) {
                let x = i64::from(column - self.center.0) * 256 + 128;
                let square = x * x + y * y;
                if square < inside || square > outside {
                    continue;
                }
                // Nur in der Lücke liegen Enden und Buntes, dort muss es genau sein. Sonst reicht der Abstand zur Mitte.
                if turned(end, (x, y)) <= 0 || turned((x, y), start) <= 0 {
                    let clear = mix(soft.at(column, row_y), 0xffffff, glass);
                    let (over, color) = if square > solid_from && square < solid_to { (255, clear) } else {
                        let near = (length(x, y) - radius).abs();
                        let over = cover(half - near);
                        (over, mix(clear, 0xffffff, (over - cover(half - line - near).min(over)) * edge / 255))
                    };
                    *pixel = mix(*pixel, color, over * amount / 255);
                    continue;
                }
                let (at, middle) = (angle(x, y), (length(x, y) - radius).abs());
                let distance = |arc: (i64, i64), tips: [(i64, i64); 2]| {
                    let along = (at - arc.0).rem_euclid(TURN);
                    if along <= arc.1 {
                        return (middle, along);
                    }
                    let [start, end] = tips.map(|tip| length(x - tip.0, y - tip.1));
                    if start < end { (start, 0) } else { (end, arc.1) }
                };
                let (near, _) = distance(dark, dark_tips);
                let over = cover(half - near);
                if over > 0 {
                    let rim = over - cover(half - line - near).min(over);
                    let color = mix(mix(soft.at(column, row_y), 0xffffff, glass), 0xffffff, rim * edge / 255);
                    *pixel = mix(*pixel, color, over * amount / 255);
                }
                let (near, along) = distance(bright, bright_tips);
                let over = cover(half - near);
                if over > 0 {
                    let color = mix(soft.at(column, row_y), rainbow(along * 5 * 256 / bright.1), 200);
                    *pixel = mix(*pixel, color, over * amount / 255);
                }
            }
        });
    }
}

/// Nimmt dem Bild hinter der Schrift die Unruhe. Alles in echten Punkten, Stärken von 255
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Veil {
    /// Bis `inner` voll, bei `outer` vorbei
    Around { center: (i32, i32), inner: i32, outer: i32, strength: u32 },
    /// Von links bis `inner` voll, bei `outer` vorbei
    Left { inner: i32, outer: i32, strength: u32 },
    All { strength: u32 },
}
/// Volle Stärke in 256steln
const FULL: u32 = 255 * 256;
impl Veil {
    /// Bis `FULL`
    fn at(&self, x: i32, y: i32) -> u32 {
        let (distance, inner, outer, strength) = match *self {
            Veil::Around { center, inner, outer, strength } => {
                let (x, y) = (i64::from(x - center.0), i64::from(y - center.1));
                (((x * x + y * y) as u64).isqrt() as i32, inner, outer, strength)
            }
            Veil::Left { inner, outer, strength } => (x, inner, outer, strength),
            Veil::All { strength } => return strength * 256,
        };
        let part = (i64::from(distance - inner) * 1024 / i64::from((outer - inner).max(1))).clamp(0, 1024);
        let rest = 1024 - part * part * (3 * 1024 - 2 * part) / (1024 * 1024);
        strength * rest as u32 / 4
    }
    /// Mehrere übereinander in einem Durchgang, denn jeder geht über das ganze Bild.
    pub fn draw(veils: &[Veil], canvas: &mut Canvas, color: Color) {
        /// Dazwischen ist der Verlauf so gut wie gerade.
        const STEP: i32 = 8;
        let area = canvas.real().visible();
        canvas.real().rows(&area, |y, first, row| {
            let at = |x: i32| FULL - veils.iter().fold(FULL, |clear, veil| clear * (FULL - veil.at(x, y)) / FULL);
            let mut left = at(first);
            for (piece, x) in row.chunks_mut(STEP as usize).zip((first..).step_by(STEP as usize)) {
                let right = at(x + STEP);
                if left != 0 || right != 0 {
                    for (i, pixel) in piece.iter_mut().enumerate() {
                        let strength = (left * (STEP as u32 - i as u32) + right * i as u32) / STEP as u32;
                        // Ein festes Muster verteilt, was beim Runden übrig bleibt. Sonst sähe man Stufen.
                        let noise = ((x + i as i32) as u32 * 97 ^ y as u32 * 57).wrapping_mul(0x9e37_79b1) >> 24;
                        *pixel = mix(*pixel, color, (strength + noise) >> 8);
                    }
                }
                left = right;
            }
        });
    }
}

/// Ist das Bild in diesem Bereich eher hell? Danach richtet sich die Farbe der Schrift.
pub fn is_light(image: &Surface, area: &Rect) -> bool {
    is_above(image, area, 140)
}
pub(crate) fn is_above(image: &Surface, area: &Rect, limit: u64) -> bool {
    let area = area.meet(&image.bounds());
    let (mut sum, mut count) = (0u64, 0u64);
    for y in (area.top..area.bottom).step_by(8) {
        for &color in image.span(y, area.left, area.right).iter().step_by(8) {
            sum += u64::from((color >> 16 & 255) * 54 + (color >> 8 & 255) * 183 + (color & 255) * 19);
            count += 1;
        }
    }
    sum > count * 256 * limit
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::Pixels;

    fn picture(width: i32, height: i32, color: impl Fn(i32, i32) -> Color) -> Surface {
        let mut image = Surface::new(width, height, 0).unwrap();
        for y in 0..height {
            image.row(y).iter_mut().zip(0..).for_each(|(pixel, x)| *pixel = color(x, y));
        }
        image
    }
    /// Eine Fläche bleibt genau, wie sie ist, eine Kante wird weich, ungerade Größen gehen auch.
    #[test]
    fn softens() {
        for (width, height) in [(1, 1), (5, 3), (320, 200), (333, 201)] {
            let soft = Soft::new(&picture(width, height, |_, _| 0x8040c0)).unwrap();
            assert!((0..height).all(|y| (0..width).all(|x| soft.at(x, y) == 0x8040c0)), "{width}x{height}");
        }
        let soft = Soft::new(&picture(640, 400, |x, _| if x < 320 { 0 } else { 0xffffff })).unwrap();
        let row: Vec<_> = (0..640).map(|x| soft.at(x, 200) & 255).collect();
        assert!(row[0] == 0 && row[639] == 255 && row.is_sorted() && (100..156).contains(&row[320]));
        assert!(row.windows(2).all(|two| two[1] - two[0] < 24));
    }
    /// Der Ring ist an der richtigen Stelle offen, und gedreht wandert das mit.
    #[test]
    fn ring_opens() {
        let image = picture(400, 400, |_, _| 0x203040);
        let soft = Soft::new(&image).unwrap();
        for turn in [0, TURN / 4, TURN / 2] {
            let mut shown = picture(400, 400, |_, _| 0x203040);
            let ring = GlassRing { center: (200, 200), radius: 150, turn };
            ring.draw(&mut Canvas::new(&mut shown), &soft, false, 255);
            let at = |degrees: i64| {
                let (x, y) = around(turn + degrees * TURN / 360, 150);
                shown.read(200 + y as i32)[(200 + x) as usize]
            };
            let gray = |color: Color| (color >> 16 & 255).abs_diff(color & 255);
            assert!(at(45) != 0x203040 && gray(at(35)) > 60 && gray(at(55)) > 30, "bunt {turn}");
            assert!([95, 180, 270, 350].iter().all(|&degrees| at(degrees) != 0x203040), "Glas {turn}");
            assert!(shown.read(200)[200] == 0x203040 && shown.read(0)[0] == 0x203040);
        }
    }
    #[test]
    fn veils_end() {
        for veil in [Veil::Around { center: (100, 100), inner: 20, outer: 90, strength: 200 }, Veil::Left { inner: 30, outer: 150, strength: 200 }] {
            let mut image = picture(200, 200, |_, _| 0xffffff);
            Veil::draw(&[veil], &mut Canvas::new(&mut image), 0);
            let row: Vec<_> = image.read(100).iter().map(|color| color & 255).collect();
            assert!(row[199] == 255 && row[if matches!(veil, Veil::Left { .. }) { 5 } else { 100 }] < 60, "{row:?}");
        }
        // Zwei auf einmal sind so stark wie nacheinander.
        let mut image = picture(64, 1, |_, _| 0xffffff);
        Veil::draw(&[Veil::All { strength: 128 }, Veil::All { strength: 128 }], &mut Canvas::new(&mut image), 0);
        assert!(image.read(0).iter().all(|color| (60..68).contains(&(color & 255))));
        assert!(is_light(&picture(64, 64, |_, _| 0xf0f0f0), &Rect::new(0, 0, 64, 64)) && !is_light(&picture(64, 64, |_, _| 0x1a2050), &Rect::new(0, 0, 64, 64)));
    }
}
