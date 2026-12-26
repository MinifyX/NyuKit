# Entwickeln

Diese Seite ist für dich, wenn du wissen willst, wie NyuKit entsteht, oder etwas daran verbessern möchtest. Willst du nur eine App bauen, reicht [Einbinden](Einbinden.md).

## Woher die Dateien kommen

Der Code von NyuKit wird nicht hier geschrieben, sondern in NyuOS. Dort benutzen ihn auch der Kernel und die mitgelieferten Programme. Ein Skript in NyuOS (`os/auszug/auszug.py`) kopiert die gemeinsamen Kisten hierher. Der Verlauf von NyuOS geht dabei nicht mit.

Ändere den Code also nicht in diesem Repo. Beim nächsten Auszug ersetzt das Skript jede Kiste ganz, und deine Änderung ist weg.

| Was | Wo es gepflegt wird |
|---|---|
| Alle Kisten: `nt`, `grafik`, `bilder`, `ordner`, `windows/…` | NyuOS |
| `README.md`, `LICENSE`, `Cargo.toml`, `.cargo/`, die Schutz-Prüfung und die Einstellungen für Git | NyuOS, das Skript schreibt sie jedes Mal neu |
| `docs/` | Hier. Das Skript fasst den Ordner nicht an. |

Die Seiten dieses Wikis sind die Dateien aus `docs/`. Was jemand direkt im Wiki ändert, geht beim nächsten Abgleich verloren.

## Aufbau

Die Kisten bauen so aufeinander auf:

| Kiste | Benutzt |
|---|---|
| `nt`, `ordner`, `windows/bridge` | keine andere Kiste |
| `grafik`, `windows/base` | `nt` |
| `bilder` | `grafik`, `ordner` |
| `windows/client` | `nt`, `base`, `bridge` |
| `windows/gui` | `nt`, `bridge`, `grafik` |
| `windows/papierkorb` | `nt`, `base`, `bridge`, `client` |

Fremde Pakete gibt es keine. Der gesamte Code ist hier im Repo.

Jede Kiste außer `bridge` ist `no_std`. `bridge` läuft nur beim Bauen und kommt nicht ins fertige Programm.

## Bauen

```sh
git clone https://github.com/MinifyX/NyuKit
cd NyuKit
rustup target add x86_64-pc-windows-msvc
cargo build --target x86_64-pc-windows-msvc
```

Heraus kommen nur Bibliotheken, kein Programm. Für 32 Bit nimmst du das Ziel `i686-pc-windows-msvc`. Die Einstellungen für den Linker liegen in [`.cargo/config.toml`](https://github.com/MinifyX/NyuKit/blob/main/.cargo/config.toml). Ein Windows-SDK ist nicht nötig, und es geht auch unter Linux.

## Testen

```sh
cargo test -p grafik -p bilder -p ordner
```

Diese drei laufen auf jedem System, weil sie Windows nicht aufrufen. Die Kisten unter `windows/` haben hier keine eigenen Tests, sie prüfst du mit einem echten Programm.

Einen automatischen Bau oder Testlauf auf GitHub gibt es in diesem Repo nicht.

Willst du eine Änderung mit deiner App ausprobieren, lass Cargo auf deinen Klon zeigen. Das kommt in die `Cargo.toml` der App. Trag dort alle Kisten ein, auch `nt` und `base`, sonst mischt Cargo zwei Stände:

```toml
[patch."https://github.com/MinifyX/NyuKit"]
nt = { path = "../NyuKit/nt" }
grafik = { path = "../NyuKit/grafik" }
bilder = { path = "../NyuKit/bilder" }
ordner = { path = "../NyuKit/ordner" }
base = { path = "../NyuKit/windows/base" }
bridge = { path = "../NyuKit/windows/bridge" }
client = { path = "../NyuKit/windows/client" }
gui = { path = "../NyuKit/windows/gui" }
papierkorb = { path = "../NyuKit/windows/papierkorb" }
```

## Marken

Eine Marke (in Git „tag“) hält einen Stand fest: `v1`, `v2` und so weiter. Apps nennen immer eine feste Marke oder einen festen Commit. Darum darf eine neue Marke auch etwas ändern, das nicht mehr zum alten Stand passt. Keine App bricht dadurch, sie wechselt erst, wenn jemand den Stand in ihrer `Cargo.toml` hochsetzt.

## Schutz-Prüfung

Bei jedem Push auf `main` und bei jedem Pull Request läuft [`schutz.yml`](https://github.com/MinifyX/NyuKit/blob/main/.github/workflows/schutz.yml). Sie sucht mit dem Werkzeug gitleaks in neuen Commits nach Schlüsseln, Kennwörtern und privaten Mailadressen. Geprüft wird der Inhalt, dazu Autor und Text der Commits.

Schlägt sie an, nennt sie nur Ort und Art des Fundes, nie den Wert. Ein echter Schlüssel, der einmal öffentlich war, gilt als verbrannt: zuerst zurückziehen und neu erzeugen, dann aufräumen.

Damit sie bei dir nicht anschlägt:

- Nimm für Commits die Adresse, die GitHub dir dafür gibt. Sie endet auf `noreply.github.com`.
- Nimm in Beispielen nur Adressen wie `name@example.com`.

## Mitmachen

NyuOS nimmt noch keine fremden Pull Requests an. Weil der Code von dort kommt, gilt das auch hier. Ideen und Fehler helfen trotzdem, am besten mit einer kurzen Beschreibung und der Marke, die du benutzt: [ideas@nyuos.de](mailto:ideas@nyuos.de).

Hast du eine Sicherheitslücke gefunden, melde sie bitte nicht öffentlich, sondern an [security@nyuos.de](mailto:security@nyuos.de).

## Lizenz

Alles hier steht unter `GPL-2.0-or-later`, der ganze Text liegt in [`LICENSE`](https://github.com/MinifyX/NyuKit/blob/main/LICENSE). So passt es zum Kernel von NyuOS, der dieselben Teile benutzt. Durch das „or later“ darfst du es auch unter der GPLv3 nehmen, so machen es die Apps.

Die Schriften in [`grafik/schrift`](https://github.com/MinifyX/NyuKit/tree/main/grafik/schrift) stehen unter der SIL Open Font License. Ihr Text liegt daneben.
