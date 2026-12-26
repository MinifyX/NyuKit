# Zeichnen und Bilder

Die Kiste `grafik` malt in ein Bild im Speicher. Sie ruft Windows nicht auf und rechnet nur mit ganzen Zahlen. Darum sieht das Ergebnis überall gleich aus, und du kannst dein Zeichnen auch unter Linux testen. Wie das fertige Bild ins Fenster kommt, steht unter [Einbinden](Einbinden.md).

## Die wichtigsten Begriffe

| Begriff | Bedeutung |
|---|---|
| `Color` | Eine Farbe als Zahl, `0xRRGGBB`. `0xff0000` ist Rot. |
| `Rect` | Ein Rechteck. `Rect::sized(x, y, breite, höhe)` legt eins an. Der rechte und der untere Rand gehören nicht mehr dazu. |
| `Surface` | Das Bild selbst. `Surface::new` gibt `None`, wenn der Speicher nicht reicht. |
| `Canvas` | Der Pinsel. Er malt in ein `Surface` und lässt weg, was darüber hinausragt. |
| `TextCache` | Merkt sich fertige Buchstaben. Behalte einen für die ganze Laufzeit, dann geht Text schneller. |

## Ein Beispiel

Diese Funktion liest ein PNG und malt daraus eine Karte mit Titel:

```rust
use grafik::{png, cover, Canvas, Color, Rect, Surface, TextCache, NORMAL};

/// Eine Karte mit Bild und Titel. `None`, wenn das Bild unlesbar ist oder der Speicher fehlt.
fn card(file: &[u8]) -> Option<Surface> {
    let picture = png::read_up_to(file, 4096)?;
    let photo: Vec<Color> = cover(&picture, 200, 120);
    let mut surface = Surface::new(232, 184, 0xf4f4f6)?;
    let mut canvas = Canvas::new(&mut surface);
    canvas.rounded(&Rect::sized(8, 8, 216, 168), 12, 0xffffff);
    // `rows` zählt in echten Punkten, so passt es bei 100 Prozent.
    canvas.rows(&Rect::sized(16, 16, 200, 120), |y, x, row| {
        let start = ((y - 16) * 200 + x - 16) as usize;
        row.copy_from_slice(&photo[start..start + row.len()]);
    });
    canvas.text_within(&mut TextCache::new(), &NORMAL, 16, 16, 146, 200, "Ein ziemlich langer Titel, der nicht passt", 0x202020);
    Some(surface)
}
```

## Formen

| Aufruf | Was er malt |
|---|---|
| `fill(&area, color)` | Rechteck |
| `blend(…)` | Rechteck, das durchscheint |
| `rounded(&area, radius, color)` | Rechteck mit runden Ecken |
| `field(&area, radius, border, color)` | Dasselbe mit dünnem Rand, etwa für Eingabefelder |
| `pill(…)` | Form mit ganz runden Enden |
| `dot(…)` | Runder Punkt mit weichem Rand. Mitte und Radius in 1/256 Punkt. |
| `rows(&area, …)` | Gibt dir jede Zeile zum Selberfüllen, in echten Punkten |

Für alles andere gibt es `Path`. Du fängst mit `Path::default()` an, beschreibst einen Umriss mit `go`, `line`, `curve` und `close`, und `canvas.path(umriss, farbe)` malt ihn aus. Vorsicht bei den Maßen: `Path` rechnet in 1/256 Punkt, damit Kanten weich werden.

Mit `canvas.part` und `canvas.clipped` malst du nur in einem Teil des Bildes, ohne die Lage selbst umzurechnen.

## Schrift

Drei Schriften sind eingebaut: `NORMAL` und `BOLD` für Oberflächen, `CONSOLE` mit gleich breiten Zeichen.

- `canvas.text(…)` malt eine Zeile. `y` ist der obere Rand. Zurück kommt die Stelle hinter dem letzten Zeichen.
- `canvas.text_within(…)` kürzt mit „…“, wenn der Platz nicht reicht.
- `canvas.steady_text(…)` nimmt gleich breite Ziffern, damit zum Beispiel eine Uhr nicht wackelt.
- `NORMAL.width(text, größe)` sagt dir vorher, wie breit ein Text wird.

## Bilder lesen

| Aufruf | Was er kann |
|---|---|
| `png::is_png`, `jpeg::is_jpeg` | Erkennen das Format am Inhalt, nicht am Namen |
| `png::read_up_to(daten, seite)` | PNG, höchstens so groß je Seite |
| `jpeg::read_up_to(daten, seite)` | JPEG, gewöhnlich und progressiv, farbig und grau |
| `jpeg::read_at_least(daten, seite, mindestens)` | Dasselbe für Vorschaubilder, aber viel schneller: entpackt gleich auf die Hälfte, ein Viertel oder ein Achtel, solange die längere Seite `mindestens` Punkte behält. Dazu kommt die wahre Größe. |
| `cover(&bild, breite, höhe)` | Füllt eine Fläche mit dem Bild und schneidet ab, was übersteht. Durchsichtiges wird weiß. |
| `icon::read`, `icon::scaled` | Symbole lesen, deren Daten du schon aus einem Programm geholt hast, und auf eine Größe bringen |

Ein gelesenes Bild ist ein `Picture` mit `width`, `height` und `pixels`. Jeder Punkt ist `0xAARRGGBB`, vorn steht also die Deckkraft.

Gut zu wissen:

- Die Grenze je Seite ist wichtig. Ein winziges Bild kann riesige Maße angeben. Ist es größer als erlaubt, kommt `None`, bevor viel Speicher weg ist.
- Kaputte Dateien liefern ebenfalls `None`.
- Bei JPEG gehen CMYK, 12 Bit und arithmetische Kodierung nicht.
- Die Prüfsummen in PNG-Dateien werden nicht geprüft.
- Bilder schreiben kann `grafik` nicht.

### WebP und TIFF

Dafür gibt es die Kiste `bilder`. Sie ist neuer als `v1`, du brauchst also einen [festen Commit](Einbinden.md#auf-einen-neuen-stand-wechseln).

| Aufruf | Was er kann |
|---|---|
| `webp::is_webp`, `tiff::is_tiff` | Erkennen das Format am Inhalt |
| `webp::size`, `tiff::size` | Nur die Maße, ohne das Bild zu entpacken |
| `webp::read_up_to`, `tiff::read_up_to` | Das Bild als `Picture`, höchstens so groß je Seite |
| `webp::profile`, `tiff::profile` | Das Farbprofil, falls eins drinsteckt |
| `webp::exif`, `tiff::orientation` | Die Aufnahmedaten und wie herum das Bild gehört |

- Von einem bewegten WebP kommt das erste Bild, von einem TIFF die erste Seite.
- TIFF geht mit 8 und 16 Bit in Grau, Farbe und mit Farbtabelle, ungepackt oder mit PackBits, LZW oder Deflate.
- Bei TIFF gehen weniger als 8 Bit, Fax, JPEG im TIFF, CMYK, Kommazahlen, getrennte Farbebenen und BigTIFF nicht.

Liest deine App Bilder aus fremden Quellen, schau dir an, wie [NyuPhotos](https://github.com/MinifyX/NyuPhotos/blob/main/fotos/src/cell.rs) sie in einem eigenen Prozess mit wenig Rechten entpackt.

## Feine Bildschirme

`Scale::new(150)` steht für 150 Prozent. `Surface::scaled(breite, höhe, scale, farbe)` legt ein passend größeres Bild an. Du malst danach mit denselben Maßen wie immer, das Umrechnen übernimmt `Canvas`. Ausnahmen sind `rows` und `mask` (malt eine fertige Maske), die rechnen in echten Punkten. Erlaubt sind 100 bis 300 Prozent, alles andere wird auf den nächsten erlaubten Wert gesetzt.

## Aussehen von NyuOS

Soll deine App zu NyuOS passen, findest du hier die Bausteine:

| Modul | Inhalt |
|---|---|
| `theme` | Farben und Maße, etwa `CANVAS`, `SURFACE`, `INK`, `ACCENT`, `TEXT_SIZE` |
| `sign` | Einfache Strichzeichen wie `CHECK`, `BIN`, `PLUS`, `PEN`, gemalt mit `sign::sign` |
| `tabs` | Tabs in der Titelleiste |
| `motion` | Weiche Verläufe für Bewegungen |

Dazu kommen drei Funktionen für Farben:

- `accent` gibt die Farbe für die wichtigste Schaltfläche.
- `readable` dunkelt eine Farbe ab, bis weiße Schrift darauf lesbar ist.
- `tinted` färbt die Punkte eines Symbols um.
