# NyuKit

NyuKit ist der gemeinsame Unterbau der Apps von [NyuOS](https://nyuos.de/). NyuOS ist ein eigenes Betriebssystem in Rust, das unveränderte Windows-Programme ausführt. Mit NyuKit baust du Programme, die auf beiden laufen: unter Windows und unter NyuOS.

Darin steckt, was fast jede App braucht: Fenster, Zeichnen, Schrift, Bilder, Pfade, ZIP und die Aufrufe von Windows. Alles ist in Rust geschrieben und kommt ohne Laufzeitbibliothek aus. Eine Laufzeitbibliothek ist der Teil, den ein Compiler sonst ungefragt mit ins Programm packt, bei Rust die `std`.

## Für wen

- Du willst eine App in Rust schreiben, die klein ist und unter Windows wie unter NyuOS läuft. Dann fang mit [Einbinden](Einbinden.md) an.
- Du willst wissen, wie der Unterbau entsteht oder etwas daran verbessern. Dann lies [Entwickeln](Entwickeln.md).

Bist du nur Nutzer einer App, brauchst du NyuKit nicht. Es ist kein Programm und es gibt nichts zu installieren.

Eine App, die NyuKit benutzt, ist [NyuPhotos](https://github.com/MinifyX/NyuPhotos), eine Foto-App für Windows. Ein fertiges Setup hat sie noch nicht, du musst sie selbst bauen. Ihr Quelltext ist zugleich das beste Beispiel.

## Kisten im Überblick

Eine Kiste (in Rust „crate“) ist ein Baustein, den du einzeln einbinden kannst.

| Kiste | Wofür | Mehr dazu |
|---|---|---|
| [`grafik`](https://github.com/MinifyX/NyuKit/tree/main/grafik) | Flächen, Formen, Schrift, Symbole, PNG und JPEG lesen | [Zeichnen und Bilder](Zeichnen-und-Bilder.md) |
| [`bilder`](https://github.com/MinifyX/NyuKit/tree/main/bilder) | WebP und TIFF lesen, noch nicht in `v1` | [Zeichnen und Bilder](Zeichnen-und-Bilder.md#webp-und-tiff) |
| [`ordner`](https://github.com/MinifyX/NyuKit/tree/main/ordner) | Namen und Pfade, ZIP, Aufnahmedatum, Kopieren und Verschieben | [Pfade und Archive](Pfade-und-Archive.md) |
| [`windows/gui`](https://github.com/MinifyX/NyuKit/tree/main/windows/gui) | Fenster und Dialoge | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |
| [`windows/client`](https://github.com/MinifyX/NyuKit/tree/main/windows/client) | Dateien, Prozesse, Speicher | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |
| [`windows/bridge`](https://github.com/MinifyX/NyuKit/tree/main/windows/bridge) | Derselbe Code für 64 und 32 Bit | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |
| [`windows/papierkorb`](https://github.com/MinifyX/NyuKit/tree/main/windows/papierkorb) | In den Papierkorb werfen und zurückholen | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |
| [`windows/base`](https://github.com/MinifyX/NyuKit/tree/main/windows/base) | Speicher kopieren, Zeichensätze umwandeln | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |
| [`nt`](https://github.com/MinifyX/NyuKit/tree/main/nt) | Konstanten und Aufbau der Windows-Daten | [Fenster und Windows-Aufrufe](Fenster-und-Windows-Aufrufe.md) |

`grafik`, `bilder` und `ordner` rufen Windows nicht auf. Du kannst sie also auch auf anderen Systemen benutzen und testen.

## Stand

- Die Fassungen heißen `v1`, `v2` und so weiter. Eine App nennt eine feste Marke und bekommt nur dann etwas Neues, wenn sie die Marke ändert. Welche es gibt, zeigt die [Liste der Marken](https://github.com/MinifyX/NyuKit/tags). Was neuer ist als die letzte Marke, bekommst du über einen [festen Commit](Einbinden.md#auf-einen-neuen-stand-wechseln).
- Fertige Pakete auf crates.io gibt es nicht, Cargo holt den Quelltext direkt von GitHub.
- NyuOS selbst läuft bisher in einer virtuellen Maschine und ist auf echten PCs kaum getestet.
- NyuKit ist noch jung und auf das zugeschnitten, was NyuOS und seine Apps brauchen. Es ist kein vollständiger Ersatz für das Windows-SDK. Fehlt dir ein Aufruf, holst du ihn dir selbst dazu, [so geht das](Fenster-und-Windows-Aufrufe.md#eigene-aufrufe-dazuholen).

## Lizenz

NyuKit steht unter `GPL-2.0-or-later`. Du darfst es benutzen, ändern und weitergeben. Gibst du ein Programm weiter, das NyuKit enthält, muss auch dessen Quelltext unter einer passenden Lizenz offen sein. Die eingebauten Schriften stehen unter der SIL Open Font License.

Fragen und Ideen gern an [ideas@nyuos.de](mailto:ideas@nyuos.de).
