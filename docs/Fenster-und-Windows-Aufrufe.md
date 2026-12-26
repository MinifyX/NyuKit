# Fenster und Windows-Aufrufe

Diese Seite ist für dich, wenn du eine App mit NyuKit baust und wissen willst, welche Kiste welche Aufrufe mitbringt. Die Aufrufe von Windows heißen hier so wie bei Microsoft, ihre Beschreibung steht also in deren Doku. Ein ganzes Programm findest du unter [Einbinden](Einbinden.md).

Fast alle Aufrufe sind `unsafe`. Rust kann nicht prüfen, ob eine Adresse stimmt, das ist deine Aufgabe. Texte erwartet Windows als UTF-16 mit einer 0 am Ende.

## windows/client: Dateien, Prozesse, Speicher

`client` ist die Grundlage. Wer es einbindet, bekommt automatisch zwei Dinge dazu:

- Einen Speicherverwalter. Damit gehen `Vec`, `String` und `Box` aus `alloc`, ohne `std`.
- Einen Umgang mit Abstürzen. Bei einem `panic` schreibt das Programm die Stelle auf die Fehlerausgabe und beendet sich. Die Meldung beginnt immer mit „Fehler in einer Systembibliothek“, auch wenn der Fehler in deiner App steckt.

Beides darf es im Programm nur einmal geben. Definiere also keinen eigenen `#[global_allocator]` oder `#[panic_handler]`.

| Teil | Inhalt |
|---|---|
| `client::kernel32` | Dateien und Ordner (`CreateFileW`, `ReadFile`, `FindFirstFileW`, `MoveFileExW`), Prozesse (`CreateProcessW`), Bibliotheken (`LoadLibraryW`), Speicher (`VirtualAlloc`) und mehr |
| `client::ntdll` | Die Ebene darunter: `Nt…`, `Rtl…` und `Ldr…` |
| `client::Mutex` | Ein Schloss für Daten, die mehrere Threads benutzen: `Mutex::new`, `lock` |
| `client::resource` | Liest eingebaute Daten aus Programmen, etwa Symbole und Texte |
| `client::letters` | Texte in beiden Schreibweisen von Windows, `A` und `W` |
| `last_error()` | Die Fehlernummer des letzten Aufrufs |

Für Suchergebnisse gibt es `Found` mit den Helfern `name()`, `written()` und `is_folder()`.

## windows/gui: Fenster und Dialoge

`gui` holt Aufrufe aus `user32` und `gdi32`: Fenster anlegen, Nachrichten schicken, Zeitgeber, Zwischenablage, Meldungen, Dialoge, einfaches Zeichnen. Dazu kommen die passenden Strukturen `Class`, `Paint`, `Scroll` und `Track`. Speicherverwalter und Umgang mit Abstürzen bringt `gui` nicht mit, dafür brauchst du zusätzlich `client`.

Diese Helfer sparen dir Tipparbeit:

| Helfer | Was er tut |
|---|---|
| `wide(text)` | Macht aus Text UTF-16 mit einer 0 am Ende |
| `low(wert)`, `high(wert)` | Teilen den letzten Wert einer Nachricht in seine zwei Hälften, etwa in x und y der Maus |
| `size(window)` | Innenfläche des Fensters |
| `window_text(window)` | Text eines Fensters oder Feldes |
| `color(rgb)` | Dreht eine Farbe so, wie Windows sie will |
| `template::Template` | Baut einen Dialog im Programm, ohne Ressourcendatei |

Die Nachrichtenschleife (`GetMessageW`, `DispatchMessageW`) ist nicht dabei. Die holst du dir selbst, siehe unten.

## Nur unter NyuOS

Aufrufe, die mit `Nyu` anfangen, gibt es bei Windows nicht. Benutzt dein Programm einen davon, startet es unter Windows nicht. Das betrifft auch Helfer, die so etwas innen verwenden:

- in `gui`: `pill`, `toggle` und `bar`, dazu `NyuDrawPixels` und `NyuCopyBitmap`
- in `client`: `place()` sowie alles mit `Nyu` im Namen

Was du nicht benutzt, landet auch nicht im Programm. Es stört also nicht, dass diese Teile da sind. Runde Ecken gehen überall mit `gui::round`, weich gezeichnet mit [`grafik`](Zeichnen-und-Bilder.md).

## Eigene Aufrufe dazuholen

Fehlt ein Aufruf, trägst du ihn selbst ein. So macht es auch NyuPhotos:

```rust
#[bridge::import]
#[link(name = "user32", kind = "raw-dylib")]
extern "system" {
    fn GetMessageW(message: *mut [u64; 6], window: u64, from: u32, to: u32) -> i32;
}
```

`raw-dylib` heißt: Der Name der DLL reicht, eine `.lib` aus dem Windows-SDK ist nicht nötig.

## windows/bridge: 64 und 32 Bit

Unter 64 Bit ist eine Adresse 8 Byte lang, unter 32 Bit nur 4. Mit `bridge` schreibst du den Code einmal und rechnest immer mit 64 Bit. Für 32 Bit entsteht beim Bauen eine schmale Hülle, die umrechnet.

| Schreibweise | Wofür |
|---|---|
| `#[bridge::import]` | Vor einem `extern`-Block mit Aufrufen von Windows |
| `#[bridge::callback]` | Vor Funktionen, die Windows aufruft, etwa die Fensterfunktion |
| `#[bridge::export]` | Vor Funktionen, die nach außen sichtbar sind, etwa `start` |
| `bridge::call!` | Ruft eine Funktion über ihre Adresse auf |

Dabei gelten ein paar Regeln:

- `u64` und `i64` stehen für etwas, das so breit wie eine Adresse ist: Handles, Adressen, Längen.
- Ist ein Wert auch unter 32 Bit wirklich 64 Bit breit, etwa eine Dateigröße, nimm `nt::Full` oder `nt::FullSigned`.
- In eigenen Strukturen nimmst du für Adressen und Handles `nt::Word`. Das hat immer die richtige Breite.

- Eine Adresse auf ein Feld aus `u64`, etwa `*mut [u64; 6]`, geht nur unter 64 Bit. Nimm `*mut [nt::Word; 6]`, wenn dein Programm auch für 32 Bit gebaut werden soll.

Was `bridge` nicht sicher umrechnen kann, lehnt es mit einer Meldung ab. Bei `import`, `callback` und `export` merkst du das erst, wenn du für 32 Bit baust.

## windows/papierkorb: Löschen mit Rückweg

Der Papierkorb liegt genau so auf dem Datenträger wie bei Windows, im selben Ordner und mit denselben Dateien.

```rust
use ordner::names::units;
use papierkorb::throw;

/// Wirft eine Datei weg und holt sie gleich wieder zurück.
unsafe fn there_and_back() -> Result<(), u32> {
    let path = units(r"C:\Bilder\Katze.jpg");
    let item = throw(&path)?;
    item.restore(&item.from)
}
```

| Funktion | Was sie tut |
|---|---|
| `throw(path)` | Wirft etwas in den Papierkorb. Braucht den vollen Pfad. |
| `items()` | Alles, was drinliegt, das Neueste zuerst |
| `find(now)` | Sucht einen Eintrag nach seinem jetzigen Ort |
| `item.restore(target)` | Legt den Eintrag zurück. Überschreibt nie etwas, fehlende Ordner legt es an. |
| `item.destroy()`, `empty()` | Löschen endgültig: einen Eintrag oder alles auf allen Laufwerken |
| `delete(path)` | Löscht sofort und endgültig, ohne Papierkorb. Ordner samt Inhalt, bei Verknüpfungen von Ordnern nur die Verknüpfung selbst. |

Pfade übergibst du hier ohne 0 am Ende.

Fehler kommen als Fehlernummer von Windows zurück. `ALREADY_THERE` heißt: Es liegt schon im Papierkorb oder dieses Laufwerk hat keinen. Lösche dann nicht einfach endgültig, sondern frag vorher nach.

## windows/base und nt: die Grundlagen

`base` enthält, was sonst die Laufzeitbibliothek liefert: Speicher kopieren und vergleichen. Dazu kommt `base::text` mit Umwandlungen zwischen UTF-8, UTF-16 und der alten westeuropäischen Codepage 1252, zum Beispiel `from_ansi` und `utf16`.

`nt` enthält Konstanten und den Aufbau der Daten, die Windows und der Kernel von NyuOS austauschen. Die Werte von Windows stammen aus der öffentlichen Doku von Microsoft. In einer App brauchst du daraus meist nur `nt::Word`, `nt::Full` und `nt::zone` für Zeitzonen. Einige Module, etwa `nt::account` und `nt::option`, gehören zu Aufrufen, die nur NyuOS kennt.
