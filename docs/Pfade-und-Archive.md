# Pfade und Archive

Die Kiste `ordner` ist der Kern des Dateimanagers von NyuOS, ohne Fenster und ohne Windows. Sie öffnet selbst keine Dateien. Du gibst ihr Daten und bekommst Antworten. Darum lässt sie sich überall benutzen und testen.

Ein Pfad ist hier ein `Vec<u16>`, also Text in UTF-16. So speichert ihn auch Windows, und kein Dateiname geht beim Umwandeln kaputt. Anders als bei den [Aufrufen von Windows](Fenster-und-Windows-Aufrufe.md) steht am Ende keine 0. Die hängst du mit `papierkorb::ended` an.

## Namen und Pfade

```rust
use ordner::names::{check, free, inside, join, name, text, units};

let folder = units(r"C:\Bilder");
let full = join(&folder, &units("Katze.jpg"));
assert_eq!(text(&full), r"C:\Bilder\Katze.jpg");
assert_eq!(text(name(&full)), "Katze.jpg");
assert!(inside(&folder, &full));
assert!(check("Katze?.jpg").is_err());

let next = free(&units("Katze.jpg"), false, false, |name| text(name) == "Katze.jpg");
assert_eq!(next.map(|name| text(&name)).as_deref(), Some("Katze (2).jpg"));
```

| Funktion | Was sie tut |
|---|---|
| `units`, `text` | Text in einen Pfad und zurück. `text` ist nur zum Anzeigen da: Ungültige Zeichen ersetzt es. |
| `join`, `name`, `parent` | Zusammensetzen, letzter Teil, Ordner darüber |
| `same`, `inside` | Vergleichen, ohne auf Groß und Klein zu achten |
| `check` | Darf eine Datei so heißen? Wenn nein, kommt der Grund als deutscher Satz. |
| `free` | Sucht einen freien Namen: `Katze (2).jpg` oder `Katze - Kopie.jpg` |
| `order` | Reihenfolge wie im Explorer, `Bild 2` steht vor `Bild 10` |
| `size`, `number` | Schreiben Zahlen für Menschen: `1,20 MB`, `12.345` |
| `relocated` | Wo ein Pfad liegt, nachdem sein Ordner umbenannt oder verschoben wurde |
| `origin` | Schreibt den Ordner für Menschen: `Dokumente › Rechnungen` |

## ZIP lesen und schreiben

`ordner::zip` kennt keine Dateien. Du sagst ihm über zwei kleine Schnittstellen, wie es liest (`Source`) und schreibt (`Target`). Hier liegt das Archiv im Speicher:

```rust
use ordner::zip::{list, unpack, Fault, Source};

struct Memory(Vec<u8>);

impl Source for Memory {
    fn size(&self) -> u64 {
        self.0.len() as u64
    }
    fn read(&mut self, at: u64, target: &mut [u8]) -> Result<(), u32> {
        let part = self.0.get(at as usize..).and_then(|rest| rest.get(..target.len())).ok_or(38u32)?;
        target.copy_from_slice(part);
        Ok(())
    }
}

/// Der Inhalt der ersten Datei im Archiv.
fn first(archive: Vec<u8>) -> Result<Option<Vec<u8>>, Fault> {
    let mut source = Memory(archive);
    let items = list(&mut source)?;
    let Some(item) = items.iter().find(|item| !item.folder && item.fault.is_none()) else {
        return Ok(None);
    };
    let mut content = Vec::new();
    unpack(&mut source, item, &mut |part| {
        content.extend_from_slice(part);
        Ok(())
    })?;
    Ok(Some(content))
}
```

Zum Packen gibt es `Writer` mit `new`, `add` und `finish`.

- Gelesen werden ungepackte Einträge und solche mit Deflate, der üblichen Art zu packen. Große Archive im ZIP64-Format gehen beim Lesen auch.
- Beim Packen müssen das Archiv und jede Datei darin unter 4 GB bleiben, bei weniger als 65.535 Einträgen. Sonst kommt der Fehler `zip::TOO_BIG`.
- Archive mit Kennwort lassen sich nicht entpacken.

Jeder Eintrag aus `list` hat ein Feld `fault`. Steht dort etwas, lässt er sich nicht entpacken. Auch `list` und `unpack` selbst können mit einem Fehler enden. `Bomb` und `Disk` kommen nur auf diesem Weg:

| Fehler | Bedeutung |
|---|---|
| `Broken` | Kein Archiv oder beschädigt |
| `Locked` | Mit Kennwort geschützt |
| `Method` | Unbekannte Art zu packen |
| `Name` | Der Name geht nicht oder führt aus dem Zielordner hinaus |
| `Bomb` | Ein Eintrag ist größer als angegeben, oder mehrere teilen sich dieselben Daten |
| `Disk(nummer)` | Lesen oder Schreiben ging schief |

Zwei Fallen nimmt dir das ab: Ein Archiv kann keine Dateien außerhalb des Zielordners anlegen, solange du `item.name` benutzt und Einträge mit `fault` auslässt. Und `unpack` prüft die Prüfsumme. Weil sie erst am Ende feststeht, solltest du eine Datei erst dann als fertig behandeln, wenn `unpack` ohne Fehler zurück ist.

## Andere Formate

| Modul | Wofür |
|---|---|
| `exif` | `taken` liefert aus einem Foto Jahr bis Sekunde der Aufnahme. Der Anfang der Datei reicht, siehe `exif::MOST`. |
| `link` | Verknüpfungen (`.lnk`) lesen und schreiben |
| `deflate` | Nur das Packen und Entpacken, ohne ZIP drumherum |
| `cabinet`, `lzx` | Entpacken die Blöcke aus Cabinet-Dateien (`.cab`), wie sie Windows-Setups benutzen. Den Aufbau der Datei selbst liest du woanders. |

## Kopieren, Verschieben, Rückgängig

`ordner::work` erledigt ganze Aufträge: `Copy`, `Move`, `Rename`, `Throw`, `Delete`, `Restore`, `Pack`, `Unpack` und `Undo`. Du startest sie mit `work::run`. Den Zugriff auf den Datenträger bringst du über die Schnittstelle `Disk` mit. `Pack` und `Unpack` gehen nur, wenn dein `Disk` auch `pack` und `unpack` umsetzt. Fortschritt und Rückfragen laufen über `Control`.

Dabei soll nichts verloren gehen:

- Eine Kopie bekommt ihren richtigen Namen erst, wenn sie vollständig ist.
- Was sie ersetzt, kommt vorher in den Papierkorb.
- Beim Verschieben auf ein anderes Laufwerk verschwindet das Alte erst, wenn das Neue fertig ist.
- Ein Fehler hält nur die eine Datei auf. Am Ende steht, was nicht ging.

## Für Oberflächen mit vielen Dateien

| Modul | Wofür |
|---|---|
| `tiles` | Rechnet eine Kachelansicht aus |
| `group` | Teilt Dateien nach Alter, Größe oder Buchstabe ein |
| `usage` | Zeigt, was wie viel Platz braucht |
| `spots` | Ordnet Symbole auf dem Schreibtisch |
| `relocate` | Zieht einen Ordner um und vergleicht dabei jedes Byte. Den Vergleich steuerst du über die Schnittstelle `Exact` bei. |
| `clean` | Sucht heraus, was alt genug zum Aufräumen ist: temporäre Dateien, alte Setups, Papierkorb. Den Datenträger bringst du über die Schnittstelle `Disk` mit. |

`relocated`, `origin` und `clean` sind neuer als `v1`.
