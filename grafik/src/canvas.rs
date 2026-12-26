// SPDX-License-Identifier: GPL-2.0-or-later
use crate::{mix, Color, Font, Mask, Path, Rect, Scale, TextCache};
use alloc::vec::Vec;

/// Etwas, in das man zeilenweise zeichnen kann.
pub trait Pixels {
    fn size(&self) -> (i32, i32);
    /// `y` liegt immer im Bild.
    fn row(&mut self, y: i32) -> &mut [Color];
    /// So viel feiner ist es als das, was hineingezeichnet wird.
    fn scale(&self) -> Scale {
        Scale::ONE
    }
    /// Stelle des ersten Punkts, siehe `Surface::set_corner`
    fn corner(&self) -> (i32, i32) {
        (0, 0)
    }
}

/// Bild im Speicher. In Streifen, damit es keinen großen Speicher am Stück braucht.
#[derive(Default)]
pub struct Surface {
    width: i32,
    height: i32,
    rows: i32,
    bands: Vec<Vec<Color>>,
    scale: Scale,
    corner: (i32, i32),
}
impl Surface {
    const BAND: i32 = 64 * 1024;

    /// `None`, wenn der Speicher nicht reicht.
    pub fn new(width: i32, height: i32, color: Color) -> Option<Self> {
        let (width, height) = (width.max(0), height.max(0));
        let rows = (Self::BAND / width.max(1)).max(1);
        let mut bands = Vec::new();
        bands.try_reserve_exact((height / rows + 1) as usize).ok()?;
        let mut left = height;
        while left > 0 && width > 0 {
            let length = rows.min(left) as usize * width as usize;
            let mut band = Vec::new();
            band.try_reserve_exact(length).ok()?;
            band.resize(length, color);
            bands.push(band);
            left -= rows;
        }
        Some(Surface { width, height, rows, bands, scale: Scale::ONE, corner: (0, 0) })
    }
    /// Zeichnen kann man in `width` mal `height` Punkten, echte hat es entsprechend mehr.
    pub fn scaled(width: i32, height: i32, scale: Scale, color: Color) -> Option<Self> {
        let mut surface = Self::new(scale.to(width), scale.to(height), color)?;
        surface.scale = scale;
        Some(surface)
    }
    pub fn set_scale(&mut self, scale: Scale) {
        self.scale = scale;
    }
    /// So heißt der erste echte Punkt oben links, sonst ist es der Nullpunkt. Beim Bild über mehrere Bildschirme liegen manche davor.
    pub fn set_corner(&mut self, corner: (i32, i32)) {
        self.corner = corner;
    }
    /// Zeile aus echten Punkten, sie beginnt am linken Rand.
    pub fn read(&self, y: i32) -> &[Color] {
        if self.width == 0 {
            return &[];
        }
        let y = y - self.corner.1;
        let start = (y % self.rows) as usize * self.width as usize;
        &self.bands[(y / self.rows) as usize][start..start + self.width as usize]
    }
    /// Ein Stück daraus, von `left` bis vor `right`
    pub fn span(&self, y: i32, left: i32, right: i32) -> &[Color] {
        &self.read(y)[(left - self.corner.0) as usize..(right - self.corner.0) as usize]
    }
    /// In echten Punkten
    pub fn bounds(&self) -> Rect {
        Rect::sized(self.corner.0, self.corner.1, self.width, self.height)
    }
}
impl Pixels for Surface {
    fn size(&self) -> (i32, i32) {
        (self.width, self.height)
    }
    fn scale(&self) -> Scale {
        self.scale
    }
    fn corner(&self) -> (i32, i32) {
        self.corner
    }
    fn row(&mut self, y: i32) -> &mut [Color] {
        if self.width == 0 {
            return &mut [];
        }
        let y = y - self.corner.1;
        let start = (y % self.rows) as usize * self.width as usize;
        &mut self.bands[(y / self.rows) as usize][start..start + self.width as usize]
    }
}

/// Zeichenfläche: ein Bild mit Ursprung und einem Bereich, außerhalb dessen nichts
/// verändert wird. Alle Koordinaten gelten ab dem Ursprung. Auf feinen Bildschirmen sind es nicht die echten Punkte,
/// siehe `Scale`.
pub struct Canvas<'a> {
    pixels: &'a mut dyn Pixels,
    origin: (i32, i32),
    /// In echten Punkten des Bilds, liegt immer ganz darin
    clip: Rect,
    scale: Scale,
}

impl<'a> Canvas<'a> {
    pub fn new(pixels: &'a mut dyn Pixels) -> Self {
        let ((width, height), (left, top), scale) = (pixels.size(), pixels.corner(), pixels.scale());
        Canvas { pixels, origin: (0, 0), clip: Rect::sized(left, top, width, height), scale }
    }
    pub fn scale(&self) -> Scale {
        self.scale
    }
    /// Dieselbe Fläche, gerechnet wird aber in echten Punkten.
    pub fn real(&mut self) -> Canvas<'_> {
        let origin = self.base();
        Canvas { pixels: self.pixels, origin, clip: self.clip, scale: Scale::ONE }
    }
    /// Ursprung in echten Punkten
    fn base(&self) -> (i32, i32) {
        (self.scale.to(self.origin.0), self.scale.to(self.origin.1))
    }
    /// Verschiebt den Ursprung und schränkt auf `area` ein.
    pub fn part(&mut self, area: &Rect) -> Canvas<'_> {
        let area = area.moved(self.origin.0, self.origin.1);
        let clip = self.scale.rect(&area).meet(&self.clip);
        Canvas { pixels: self.pixels, origin: (area.left, area.top), clip, scale: self.scale }
    }
    /// Verschiebt nur den Ursprung.
    pub fn from(&mut self, x: i32, y: i32) -> Canvas<'_> {
        Canvas { pixels: self.pixels, origin: (self.origin.0 + x, self.origin.1 + y), clip: self.clip, scale: self.scale }
    }
    /// Schränkt ein, ohne den Ursprung zu verschieben.
    pub fn clipped(&mut self, area: &Rect) -> Canvas<'_> {
        let clip = self.scale.rect(&area.moved(self.origin.0, self.origin.1)).meet(&self.clip);
        Canvas { pixels: self.pixels, origin: self.origin, clip, scale: self.scale }
    }
    /// Was noch sichtbar ist, ab dem Ursprung gerechnet
    pub fn visible(&self) -> Rect {
        self.scale.around(&self.clip).moved(-self.origin.0, -self.origin.1)
    }

    /// Ruft `work` für jede Zeile von `area` mit ihrer Nummer und den Punkten auf, dazu die
    /// erste Spalte. Zeilen und Spalten sind echte Punkte.
    pub fn rows(&mut self, area: &Rect, mut work: impl FnMut(i32, i32, &mut [Color])) {
        let area = self.scale.rect(&area.moved(self.origin.0, self.origin.1)).meet(&self.clip);
        if area.is_empty() {
            return;
        }
        let (base, first) = (self.base(), self.pixels.corner().0);
        for y in area.top..area.bottom {
            let row = &mut self.pixels.row(y)[(area.left - first) as usize..(area.right - first) as usize];
            work(y - base.1, area.left - base.0, row);
        }
    }

    pub fn fill(&mut self, area: &Rect, color: Color) {
        self.rows(area, |_, _, row| row.fill(color & 0xff_ffff));
    }
    pub fn blend(&mut self, area: &Rect, color: Color, amount: u32) {
        self.rows(area, |_, _, row| row.iter_mut().for_each(|p| *p = mix(*p, color, amount)));
    }
    /// Maske und Stelle gelten in echten Punkten.
    pub fn mask(&mut self, mask: &Mask, x: i32, y: i32, color: Color) {
        self.real().rows(&mask.bounds.moved(x, y), |row_y, first, row| {
            let cover = &mask.row(row_y - y)[(first - x - mask.bounds.left) as usize..];
            for (pixel, &amount) in row.iter_mut().zip(cover) {
                *pixel = mix(*pixel, color, amount.into());
            }
        });
    }
    pub fn path(&mut self, mut path: Path, color: Color) {
        path.stretch(self.scale);
        let mask = path.fill(&self.real().visible());
        self.mask(&mask, 0, 0, color);
    }
    pub fn rounded(&mut self, area: &Rect, radius: i32, color: Color) {
        // Die Kanten liegen auf ganzen echten Punkten, dadurch bleiben sie scharf.
        let (area, radius) = (self.scale.rect(area), self.scale.size(radius));
        let mut real = self.real();
        let far = radius + 1;
        if area.width() <= 2 * far || area.height() <= 2 * far {
            let mut path = Path::default();
            path.rounded(area, radius, radius);
            return real.path(path, color);
        }
        // Nur an den Ecken braucht es eine Maske, bei einem großen Menü sind das ein paar Punkte von Hunderttausenden.
        let (left, right, top, bottom) = (area.left + far, area.right - far, area.top + far, area.bottom - far);
        for part in [Rect { bottom: top, left, right, ..area }, Rect { top, bottom, ..area }, Rect { top: bottom, left, right, ..area }] {
            real.fill(&part, color);
        }
        for (x, y) in [(area.left, area.top), (right, area.top), (area.left, bottom), (right, bottom)] {
            let corner = Rect::sized(x, y, far, far).meet(&real.visible());
            if !corner.is_empty() {
                let mut path = Path::default();
                path.rounded(area, radius, radius);
                real.mask(&path.fill(&corner), 0, 0, color);
            }
        }
    }
    /// Balken mit zwei runden Enden, siehe `spans`
    pub fn pill(&mut self, area: &Rect, color: Color) {
        let mut path = Path::default();
        path.pill(self.scale.rect(area));
        self.real().path(path, color);
    }
    /// Abgerundetes Feld mit dünnem Rand
    pub fn field(&mut self, area: &Rect, radius: i32, border: Color, color: Color) {
        let (area, radius, line) = (self.scale.rect(area), self.scale.size(radius), self.scale.line(1));
        let mut real = self.real();
        real.rounded(&area, radius, border);
        real.rounded(&area.grown(-line), radius - line, color);
    }

    /// Runder Punkt mit weichem Rand, Mitte und Halbmesser in 1/256 Punkt
    pub fn dot(&mut self, (x, y): (i32, i32), radius: i32, color: Color, amount: u32) {
        let to = |value: i32| (i64::from(value) * i64::from(self.scale.percent()) / 100) as i32;
        let (x, y, radius) = (to(x), to(y), to(radius));
        let area = Rect::new((x - radius).div_euclid(256) - 1, (y - radius).div_euclid(256) - 1,
            (x + radius).div_euclid(256) + 2, (y + radius).div_euclid(256) + 2);
        self.real().rows(&area, |row_y, first, row| {
            for (at, pixel) in (first..).zip(row) {
                let away = |at: i32, middle: i32| i64::from(at * 256 + 128 - middle);
                let distance = crate::logo::length(away(at, x), away(row_y, y)) as i32;
                *pixel = mix(*pixel, color, (128 + radius - distance).clamp(0, 255) as u32 * amount / 255);
            }
        });
    }

    /// Schreibt eine Zeile, `y` ist ihr oberer Rand. Liefert die Stelle dahinter.
    pub fn text(&mut self, cache: &mut TextCache, font: &'static Font, size: i32, x: i32, y: i32, text: &str,
        color: Color) -> i32 {
        let (scale, base) = (self.scale, self.scale.to(y + font.ascent(size)));
        let mut real = self.real();
        let (right, big) = (real.visible().right, scale.size(size));
        let end = font.spread(scale, x, text.chars().map(|c| (c, font.advance(c, size))), |c, x| {
            // Manche Zeichen ragen links über ihre Stelle hinaus, der Rand eines Teilbilds darf das nicht abschneiden.
            if x - 2 * big < right {
                real.mask(&cache.glyph(font, big, false, c).mask, x, base, color);
            }
        });
        end
    }
    /// Wie `text`, aber mit gleich breiten Ziffern, siehe `Font::steady`. Wo ein Zeichen steht, hängt dann nicht davon ab, welche Ziffern
    /// davor stehen.
    #[allow(clippy::too_many_arguments)]
    pub fn steady_text(&mut self, cache: &mut TextCache, font: &'static Font, size: i32, mut x: i32, y: i32, text: &str, color: Color) {
        let (scale, base) = (self.scale, self.scale.to(y + font.ascent(size)));
        let big = scale.size(size);
        let mut real = self.real();
        for c in text.chars() {
            real.mask(&cache.glyph(font, big, false, c).mask, scale.to(x) + font.steady(c, big).0, base, color);
            x += font.steady(c, size).1;
        }
    }
    /// Wie `text`, kürzt aber mit „…“, was nicht in `width` passt.
    #[allow(clippy::too_many_arguments)]
    pub fn text_within(&mut self, cache: &mut TextCache, font: &'static Font, size: i32, x: i32, y: i32,
        width: i32, text: &str, color: Color) {
        if font.width(text, size) <= width {
            self.text(cache, font, size, x, y, text, color);
            return;
        }
        let mut left = width - font.advance('…', size);
        let end = text.char_indices().find(|&(_, c)| {
            left -= font.advance(c, size);
            left < 0
        });
        let x = self.text(cache, font, size, x, y, &text[..end.map_or(text.len(), |(at, _)| at)], color);
        if width >= font.advance('…', size) {
            self.text(cache, font, size, x, y, "…", color);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{BOLD, CONSOLE, NORMAL};

    /// Milchglas verlässt sich darauf: Zwischen den runden Ecken deckt ein Feld ganz, auch bis an den oberen und unteren Rand.
    #[test]
    fn rounded_is_solid_between_corners() {
        for (radius, width, height) in (0..40).flat_map(|radius| [(radius, 120, 100), (radius, 2 * radius + 3, 80), (radius, 200, 2 * radius + 1)]) {
            let area = Rect::sized(7, 5, width, height);
            let mut path = Path::default();
            path.rounded(area, radius, radius);
            let mask = path.fill(&Rect::new(0, 0, 220, 120));
            for (x, y) in (area.top..area.bottom).flat_map(|y| (area.left + radius + 1..area.right - radius - 1).map(move |x| (x, y))) {
                assert!(mask.bounds.contains(x, y) && mask.row(y)[(x - mask.bounds.left) as usize] == 255, "{radius} {width} {height}: {x}, {y}");
            }
            for (x, y) in (area.top + radius + 1..area.bottom - radius - 1).flat_map(|y| (area.left..area.right).map(move |x| (x, y))) {
                assert!(mask.bounds.contains(x, y) && mask.row(y)[(x - mask.bounds.left) as usize] == 255, "{radius} {width} {height}: {x}, {y}");
            }
            // Und genauso sieht es aus wie mit einer Maske für alles.
            let new = || Surface::new(220, 120, 0x203040).unwrap();
            let (mut quick, mut slow) = (new(), new());
            Canvas::new(&mut quick).rounded(&area, radius, 0xc08040);
            Canvas::new(&mut slow).mask(&mask, 0, 0, 0xc08040);
            (0..120).for_each(|y| assert_eq!(quick.read(y), slow.read(y), "{radius} {width} {height}, Zeile {y}"));
        }
    }
    /// Auch wenn der erste Punkt nicht der Nullpunkt ist, kommt dasselbe heraus.
    #[test]
    fn corners_do_not_change_the_picture() {
        for scale in [Scale::ONE, Scale::new(150)] {
            let new = || Surface::scaled(120, 60, scale, 0xffffff).unwrap();
            let (mut plain, mut moved) = (new(), new());
            moved.set_corner((-scale.to(80), -scale.to(20)));
            let draw = |canvas: &mut Canvas| {
                canvas.text(&mut TextCache::new(), &NORMAL, 13, 10, 5, "Rand", 0);
                canvas.rounded(&Rect::new(60, 10, 110, 50), 8, 0x3366aa);
            };
            draw(&mut Canvas::new(&mut plain));
            draw(&mut Canvas::new(&mut moved).from(-80, -20));
            assert_eq!(moved.bounds().left, -scale.to(80));
            (0..scale.to(60)).for_each(|y| assert_eq!(plain.read(y), moved.read(y - scale.to(20)), "Zeile {y}"));
            assert_eq!(moved.span(0, 0, 5), &plain.read(scale.to(20))[scale.to(80) as usize..][..5]);
        }
    }
    #[test]
    fn parts_look_like_the_whole() {
        let mut cache = TextCache::new();
        let mut draw = |canvas: &mut Canvas| {
            for (font, y) in [(&NORMAL, 0), (&BOLD, 20), (&CONSOLE, 40)] {
                canvas.text(&mut cache, font, 13, 3, y, ">_jfW AT/\\_[]", 0);
            }
            canvas.field(&Rect::new(90, 5, 117, 33), 8, 0x112233, 0x445566);
            canvas.dot((100 * 256, 45 * 256), 700, 0xff0000, 200);
            crate::logo(canvas, 71, 31, 28, 0x331144);
            canvas.fill(&Rect::new(7, 55, 113, 56), 0x00ff00);
        };
        for scale in Scale::STEPS.map(Scale::new) {
            let new = || Surface::scaled(120, 60, scale, 0xffffff).unwrap();
            let (mut whole, mut parts) = (new(), new());
            draw(&mut Canvas::new(&mut whole));
            for x in 0..120 {
                draw(&mut Canvas::new(&mut parts).clipped(&Rect::new(x, 0, x + 1, 60)));
            }
            (0..scale.to(60)).for_each(|y| assert_eq!(whole.read(y), parts.read(y), "Zeile {y} bei {scale:?}"));
        }
    }
    /// Ein Wort endet dort, wo das Programm es erwartet, egal wie fein der Bildschirm ist.
    #[test]
    fn words_stay_in_place() {
        let text = "Größe  und illiWW";
        for (font, percent) in [(&NORMAL, 125), (&BOLD, 150), (&CONSOLE, 200), (&NORMAL, 300)] {
            let (scale, mut seen, mut last) = (Scale::new(percent), 0, i32::MIN);
            let end = font.spread(scale, 5, text.chars().map(|c| (c, font.advance(c, 13))), |c, x| {
                let before: i32 = text.chars().take(seen).map(|c| font.advance(c, 13)).sum();
                let (wanted, starts) = (scale.to(5 + before), seen == 0 || text.chars().nth(seen - 1) == Some(' '));
                assert!(text.chars().nth(seen) == Some(c) && x > last, "{c}");
                assert!(if starts || c == ' ' { x == wanted } else { (x - wanted).abs() <= 2 * percent / 50 }, "{c} {x} {wanted}");
                (seen, last) = (seen + 1, x);
            });
            assert_eq!((seen, end), (text.chars().count(), 5 + font.width(text, 13)));
        }
    }

    #[test]
    fn drawing_never_leaves_its_area() {
        let mut surface = Surface::new(300, 200, 7).unwrap();
        let mut cache = TextCache::new();
        let area = Rect::new(40, 30, 120, 90);
        for (x, y) in [(0, 0), (-50, -40), (70, 50), (-1000, 5), (i32::MAX - 5000, 3)] {
            let mut canvas = Canvas::new(&mut surface);
            let mut canvas = canvas.part(&area);
            for (font, size) in [(&NORMAL, 14), (&BOLD, 60), (&CONSOLE, 1), (&NORMAL, 300)] {
                canvas.text(&mut cache, font, size, x, y, "Grüße \u{1f680}\n", 0xff0000);
            }
            canvas.rounded(&Rect::sized(x, y, 500, 500), 30, 0x00ff00);
            canvas.fill(&Rect::new(i32::MIN, i32::MIN, 5, i32::MAX), 1);
        }
        for y in 0..200 {
            for (x, &pixel) in surface.read(y).iter().enumerate() {
                assert!(area.contains(x as i32, y) || pixel == 7, "{x} {y}");
            }
        }
    }

    #[test]
    fn shapes_cover_what_they_should() {
        let area = Rect::new(-5, -5, 105, 105);
        let sum = |mask: &Mask| mask.cover.iter().map(|&c| u64::from(c)).sum::<u64>() as f64 / 255.0;
        let mut square = Path::default();
        square.rounded(Rect::new(10, 20, 40, 60), 0, 0);
        let mask = square.fill(&area);
        assert_eq!(sum(&mask), 1200.0);
        assert!((20..60).all(|y| mask.row(y)[..30] == [255; 30]));
        let mut circle = Path::default();
        circle.rounded(Rect::new(0, 0, 100, 100), 50, 50);
        assert!((sum(&circle.fill(&area)) - 7854.0).abs() < 25.0);
        // Halbe Punkte
        let mut half = Path::default();
        half.polygon([(128, 128), (384, 128), (384, 384), (128, 384)]);
        assert_eq!(half.fill(&area).cover, [63; 4]);
    }

    #[test]
    fn text_is_cut_with_dots() {
        let mut surface = Surface::new(200, 30, 0).unwrap();
        let mut cache = TextCache::new();
        let text = "Ein viel zu langer Titel für dieses Fenster";
        for width in 0..200 {
            let mut surface_canvas = Canvas::new(&mut surface);
            surface_canvas.fill(&Rect::new(0, 0, 200, 30), 0);
            surface_canvas.text_within(&mut cache, &NORMAL, 14, 0, 0, width, text, 0xffffff);
            assert!((0..30).all(|y| surface.read(y)[(width as usize + 1).min(200)..].iter().all(|&p| p == 0)));
        }
    }

    #[test]
    fn steady_digits_stay_in_place() {
        for font in [&NORMAL, &BOLD] {
            for (size, percent) in [(12, 100), (13, 100), (14, 125), (14, 150), (30, 200)] {
                let scale = Scale::new(percent);
                let drawn = |text: &str| {
                    let mut surface = Surface::new(400, 90, 0).unwrap();
                    surface.set_scale(scale);
                    Canvas::new(&mut surface).steady_text(&mut TextCache::new(), font, size, 5, 5, text, 0xffffff);
                    let real = scale.to(5 + font.steady_width(&text[..text.len() - 1], size)) as usize;
                    // Nur das letzte Zeichen, davor kommt der Doppelpunkt.
                    (0..90).flat_map(|y| surface.read(y)[real..].to_vec()).collect::<alloc::vec::Vec<_>>()
                };
                let wanted = drawn("00:7");
                assert!(wanted.iter().any(|&point| point != 0));
                for first in 10..100 {
                    assert_eq!(font.steady_width(&alloc::format!("{first}:7"), size), font.steady_width("00:7", size));
                    assert!(drawn(&alloc::format!("{first}:7")) == wanted, "{first} bei {size} und {percent} %");
                }
            }
        }
    }
    #[test]
    fn mixing_is_exact_at_the_ends() {
        assert_eq!((mix(0x123456, 0xfedcba, 0), mix(0x123456, 0xfedcba, 255)), (0x123456, 0xfedcba));
        assert_eq!(mix(0, 0xffffff, 128), 0x808080);
        // Und dazwischen genau gerundet, jede Farbe für sich
        for (amount, a) in (0..=255).flat_map(|amount| (0..=255).map(move |a| (amount, a))) {
            for b in 0..=255 {
                let one = |a: u32, b: u32| (a * (255 - amount) + b * amount + 127) / 255;
                let (c, d) = (255 - b, a ^ 0x5a);
                assert_eq!(mix(a << 16 | c << 8 | d, b << 16 | a << 8 | c, amount), one(a, b) << 16 | one(c, a) << 8 | one(d, c));
            }
        }
    }

    /// Zeigt alles auf einem Bild: `cargo test -p grafik -- --ignored`, danach `target/schrift.ppm`.
    #[test]
    #[ignore]
    fn sample() {
        let mut surface = Surface::new(900, 420, 0xffffff).unwrap();
        let (mut canvas, mut cache) = (Canvas::new(&mut surface), TextCache::new());
        let mut y = 10;
        for (font, size) in [(&NORMAL, 12), (&NORMAL, 14), (&BOLD, 14), (&CONSOLE, 14), (&NORMAL, 20), (&BOLD, 32)] {
            canvas.text(&mut cache, font, size, 10, y, "Grüße aus NyuOS: ÄÖÜ äöü ß 0123456789 @&%{}[] „Fenster“ → …", 0x1b1a1f);
            y += font.line(size) + 6;
        }
        canvas.field(&Rect::sized(10, y, 200, 34), 8, 0xd9d9df, 0xf5f5f7);
        canvas.rounded(&Rect::sized(230, y, 120, 34), 17, 0x5f5d66);
        canvas.text(&mut cache, &BOLD, 14, 262, y + 7, "Speichern", 0xffffff);
        let mut out = b"P6 900 420 255\n".to_vec();
        for y in 0..420 {
            surface.read(y).iter().for_each(|p| out.extend(&p.to_be_bytes()[1..]));
        }
        std::fs::write("../target/schrift.ppm", out).unwrap();
    }
}
