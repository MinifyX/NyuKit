# Einbinden

Hier baust du ein kleines Fensterprogramm mit NyuKit. Du brauchst Rust und etwas Erfahrung damit. Ein Windows-SDK oder Visual Studio brauchst du nicht, und bauen kannst du auch unter Linux.

## 1. Ziel installieren

```sh
rustup target add x86_64-pc-windows-msvc
```

Das ist das Ziel für 64-Bit-Windows. Das Beispiel auf dieser Seite ist nur dafür gedacht. Was für 32 Bit anders ist, steht unter [64 und 32 Bit](Fenster-und-Windows-Aufrufe.md#windowsbridge-64-und-32-bit).

## 2. Linker einstellen

Der Linker setzt aus den übersetzten Teilen die `.exe` zusammen. Rust bringt mit `rust-lld` einen eigenen mit. Lege im Hauptordner deines Projekts `.cargo/config.toml` an:

```toml
[target.x86_64-pc-windows-msvc]
linker = "rust-lld"
rustflags = ["-C", "link-arg=/NODEFAULTLIB"]
```

`/NODEFAULTLIB` heißt: keine Laufzeitbibliothek dazunehmen. NyuKit hat dieselbe Datei, sie gilt aber nur für NyuKit selbst. Jedes Projekt braucht seine eigene.

## 3. Kisten eintragen

So sieht die `Cargo.toml` aus:

```toml
[package]
name = "hallo"
version = "0.1.0"
edition = "2021"

[[bin]]
name = "hallo"
test = false

[dependencies]
bridge = { git = "https://github.com/MinifyX/NyuKit", tag = "v1" }
client = { git = "https://github.com/MinifyX/NyuKit", tag = "v1" }
grafik = { git = "https://github.com/MinifyX/NyuKit", tag = "v1" }
gui = { git = "https://github.com/MinifyX/NyuKit", tag = "v1" }

[profile.dev]
panic = "abort"
opt-level = 1

[profile.release]
panic = "abort"
```

- Nenne immer eine Marke (`tag`) oder einen Commit (`rev`), und bei allen Kisten denselben Stand. Sonst landet NyuKit womöglich zweimal in deinem Programm.
- `panic = "abort"` muss sein, weil ohne Laufzeitbibliothek nichts da ist, das nach einem Fehler aufräumt.
- Trage nur ein, was du benutzt. Die Kisten heißen `nt`, `grafik`, `bilder`, `ordner`, `base`, `bridge`, `client`, `gui` und `papierkorb`. `bilder` ist in `v1` noch nicht dabei.

Dazu kommt eine `build.rs`. Sie sagt dem Linker, wo das Programm anfängt und dass es ein Fensterprogramm ist:

```rust
fn main() {
    println!("cargo:rustc-link-arg=/ENTRY:start");
    println!("cargo:rustc-link-arg=/SUBSYSTEM:WINDOWS");
}
```

## 4. Das Programm

`src/main.rs` öffnet ein Fenster und schreibt einen Satz hinein:

```rust
#![no_std]
#![no_main]

extern crate alloc;

use alloc::vec::Vec;
use client::kernel32::GetModuleHandleW;
use core::ptr::null;
use grafik::{Canvas, Surface, TextCache, NORMAL};
use gui::{
    size, wide, BeginPaint, Class, CreateWindowExW, DefWindowProcW, EndPaint, LoadCursorW, Paint,
    RegisterClassExW, ShowWindow,
};

#[bridge::import]
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetMessageW(message: *mut [u64; 6], window: u64, from: u32, to: u32) -> i32;
    fn DispatchMessageW(message: *const [u64; 6]) -> i64;
    fn PostQuitMessage(code: i32);
}

#[bridge::import]
#[link(name = "gdi32", kind = "raw-dylib")]
extern "system" {
    fn SetDIBitsToDevice(
        dc: u64, x: i32, y: i32, width: u32, height: u32, from_x: i32, from_y: i32,
        start: u32, lines: u32, bits: *const u32, info: *const [u32; 10], usage: u32,
    ) -> i32;
}

#[bridge::import]
#[link(name = "kernel32", kind = "raw-dylib")]
extern "system" {
    fn ExitProcess(code: u32) -> !;
}

/// Zeichnet das ganze Fenster in ein Bild im Speicher und gibt es an Windows weiter.
unsafe fn draw(window: u64) {
    let mut paint = Paint::default();
    let dc = BeginPaint(window, &mut paint);
    let area = size(window);
    let (width, height) = (area.width(), area.height());
    if let Some(mut image) = Surface::new(width, height, 0xffffff) {
        let mut canvas = Canvas::new(&mut image);
        canvas.text(&mut TextCache::new(), &NORMAL, 24, 24, 24, "Hallo aus NyuKit", 0x202020);
        let mut pixels = Vec::new();
        for y in 0..height {
            pixels.extend_from_slice(image.read(y));
        }
        // Kopf eines Bildes mit 32 Bit je Punkt. Negative Höhe heißt: oberste Zeile zuerst.
        let info = [40, width as u32, -height as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0];
        let (w, h) = (width as u32, height as u32);
        SetDIBitsToDevice(dc, 0, 0, w, h, 0, 0, 0, h, pixels.as_ptr(), &info, 0);
    }
    EndPaint(window, &paint);
}

#[bridge::callback]
unsafe extern "system" fn proc(window: u64, message: u32, first: u64, second: i64) -> i64 {
    match message {
        0x02 => PostQuitMessage(0),             // WM_DESTROY
        0x0f => draw(window),                   // WM_PAINT
        _ => return DefWindowProcW(window, message, first, second),
    }
    0
}

#[bridge::export]
unsafe extern "system" fn start(_peb: u64) -> u32 {
    let module = GetModuleHandleW(null());
    let (class, title) = (wide("Hallo"), wide("Hallo"));
    RegisterClassExW(&Class {
        size: size_of::<Class>() as u32,
        style: 3, // bei neuer Größe alles neu zeichnen
        proc,
        class_extra: 0,
        window_extra: 0,
        instance: module,
        icon: 0,
        cursor: LoadCursorW(0, 32512 as *const u16),
        background: 0,
        menu: null(),
        name: class.as_ptr(),
        small_icon: 0,
    });
    let window = CreateWindowExW(
        0, class.as_ptr(), title.as_ptr(), 0xcf_0000, 100, 100, 480, 320, 0, 0, module, 0,
    );
    ShowWindow(window, 5);
    let mut message = [0; 6];
    while GetMessageW(&mut message, 0, 0, 0) > 0 {
        DispatchMessageW(&message);
    }
    ExitProcess(0)
}
```

So hängt das zusammen:

- `client` bringt den Speicher mit (`Vec`, `String` und so weiter gehen dadurch auch ohne `std`). Bei einem `panic` beendet es das Programm.
- `bridge` passt Aufrufe beim Bauen an 64 oder 32 Bit an. Darum stehen Adressen und Handles hier immer als `u64`. Ein Handle ist die Nummer, unter der Windows zum Beispiel ein Fenster führt.
- `grafik` malt in ein Bild im Speicher. Erst `SetDIBitsToDevice` bringt es auf den Bildschirm.
- `GetMessageW` und ein paar andere Aufrufe holt sich das Programm selbst dazu, weil sie nicht in NyuKit stehen. Mehr dazu unter [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md#eigene-aufrufe-dazuholen).

## 5. Bauen

```sh
cargo build --release --target x86_64-pc-windows-msvc
```

Die fertige Datei ist `target/x86_64-pc-windows-msvc/release/hallo.exe`. Sie läuft für sich, ohne weitere Dateien daneben.

## Wie es weitergeht

Was dem Beispiel zu einer richtigen App fehlt, zeigt [NyuPhotos](https://github.com/MinifyX/NyuPhotos):

| Thema | Wo du es findest |
|---|---|
| Ein Stand für alle Kisten an einer Stelle | [`Cargo.toml`](https://github.com/MinifyX/NyuPhotos/blob/main/Cargo.toml) |
| Symbol, Version und scharfe Darstellung auf feinen Bildschirmen | [`fotos/build.rs`](https://github.com/MinifyX/NyuPhotos/blob/main/fotos/build.rs) |
| Maus, Tastatur, Bildlauf, Vergrößerung | [`fotos/src/main.rs`](https://github.com/MinifyX/NyuPhotos/blob/main/fotos/src/main.rs) |
| Arbeit im Hintergrund | [`fotos/src/work.rs`](https://github.com/MinifyX/NyuPhotos/blob/main/fotos/src/work.rs) |
| Fremde Bilder in einem eigenen, abgeschotteten Prozess entpacken | [`fotos/src/cell.rs`](https://github.com/MinifyX/NyuPhotos/blob/main/fotos/src/cell.rs) |

Hat dein Programm kein Manifest mit `PerMonitorV2`, vergrößert Windows auf feinen Bildschirmen das fertige Bild, und alles wirkt unscharf. Ein Manifest ist ein kleiner Text in der `.exe`, der Windows sagt, was das Programm kann. Die `build.rs` von NyuPhotos erzeugt es mit.

## Auf einen neuen Stand wechseln

Ändere `v1` bei allen Kisten auf die neue Marke und baue neu. Solange du nichts änderst, bleibt dein Programm beim alten Stand.

Brauchst du etwas, das neuer ist als die letzte Marke, nenn statt der Marke einen festen Commit. Das macht NyuPhotos auch so:

```toml
bilder = { git = "https://github.com/MinifyX/NyuKit", rev = "f970a1d89e10fd06550991ea77d8e0d95cc6b84b" }
```
