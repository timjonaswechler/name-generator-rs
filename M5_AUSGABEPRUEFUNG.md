# M5 — Ausgabeprüfung und Präfixstreuung

**Ergebnis:** Die fortgesetzte Tiefensuche erzeugte starke Präfixblöcke.
Die Wortauswahl beginnt jetzt nach jeder Ausgabe mit neuen lokalen
Zufallsentscheidungen. Bereits erledigte beschriftete Pfade bleiben gesperrt.
Sprachregeln, Längengewichte und Schreibungsidentität wurden dafür nicht geändert.
Das ist eine technische Verbesserung, keine abgeschlossene Lesbarkeitsstudie.

## Reproduzieren und Geltungsbereich

```sh
cargo run --locked --example audition
cargo run --locked --example names
cargo test --locked --test sampling_contracts
```

Das [Audition-Beispiel](examples/audition.rs) gibt JSON mit Kontrollmetriken,
Namensschreibung, phonemischer Darstellung, IPA, Silbenzahl und Prüfstatus aus.
Seine [drei ausdrücklich gestalteten Profile](examples/audition/profiles.rs)
sind Inspektionsbeispiele, keine sprachlichen Defaults oder empirisch
kalibrierten Sprachen. Ein viertes Profil entsteht nur aus menschlicher Anatomie.

Verglichen wurde derselbe M5-Längenprofilstand mit denselben Profilen,
Anfragen und Seeds: vorher der Iterator aus
`e3c4c4e:src/language/system/sampling/walk.rs`, nachher die überarbeitete
[Wortauswahl](src/language/system/sampling/walk.rs). Ein vollständiger Checkout
von `e3c4c4e` allein reproduziert die Untersuchung nicht, weil dort die neueren
Längenprofile noch fehlen. Umgebung: `rustc 1.99.1 (58cf8f9c3 2026-10-13)`,
Cargo-Aufrufe mit `--locked`. Eine versionsübergreifende Seed-Garantie besteht nicht.

Die Vorher-/Nachher-JSON-Ausgaben dieses Laufs liegen lokal unter
`target/audition-before.json` und `target/audition-after.json`. Das sind ignorierte
Prüfartefakte, keine Eingabetabellen für die Generierung. Das Beispiel erzeugt
bei erneutem Aufruf die Ausgabe des jeweils aktuellen Samplers.

## Kontrollversuch: Ursache der Präfixblöcke

Die künstliche Sprache G hat `/p,t/` als Anlaut, `/a,i/` als Kern und keine Koda.
Dauer ist normal, Betonung und Ton fehlen. Bei exakt drei Silben existieren
64 Formen: vier mögliche erste Silben mit jeweils 16 Fortsetzungen.

Untersucht wurden **32 feste Seeds, 0 bis 31**, jeweils acht unterschiedliche
Namen mit exakt drei Silben. Als Anfangssilbe zählt die strukturierte
Phonemfolge der ersten Silbe, nicht ein Schriftpräfix und nicht eine
IPA-Zeichenanzahl. Prosodie und Dauer gehen in diese segmentale Kennzahl nicht ein.

| Kontrollkennzahl, Mittelwert über 32 Listen | Vorher | Nachher |
| --- | ---: | ---: |
| Unterschiedliche Anfangssilben pro Achterliste, maximal vier | 1,00000 | 3,78125 |
| Anteil des jeweils größten Anfangssilbenblocks | 100,00000 % | 42,578125 % |
| Benachbarte Namen mit gleicher Anfangssilbe | 100,00000 % | 23,214286 % |

Die Vorherursache ist nicht bloß ein unglücklicher Seed: Acht Ausgaben können
innerhalb der 16 Fortsetzungen einer einzigen Anfangssilbe bleiben. Der Iterator
behielt diesen Ast, bis dessen Fortsetzungen ausgeschöpft waren. Ein nachträgliches
Mischen der fertigen Liste hätte die einseitige Auswahlmenge nicht verändert.

### Änderung und Regression

Nach jeder zufälligen Wortausgabe wird wieder vom Anfang des festen Profils
aus gewählt. Eine flache Präfix-Arena hält bereits ausgegebene oder erschöpfte
Pfade fest. Es fasst **keine unterschiedlichen Wörter mit gleichem
Fortsetzungszustand** zusammen. Gleiche lokale Präfixe dürfen erneut gewählt
werden, solange dort noch unbesuchte Formen liegen.

Der Regressionstest mit Seed 7 schlug vor der Änderung an der alleinigen
Anfangssilbe fehl und bestand danach. Eine zweite kontrollierte Auswahlquelle
belegt ausdrücklich, dass wiederholte Wahl derselben Anfangssilbe erlaubt
bleibt: Es gibt keine erzwungene Abwechslung, Rundlaufquote oder neue
sprachliche Frequenzregel. Die bisherigen vollständigen Vier-/64-Form-Orakel,
Schriftkollisionen, Ressourcenfälle und Profilprüfungen bleiben grün.

Die lokalen Auswahlmöglichkeiten werden neu geordnet; eine Gleichverteilung
aller fertigen Wörter wird weiterhin nicht behauptet. Die 32 Seeds sind eine
begrenzte technische Messung, keine nachgewiesene allgemeine Verteilung.

**Kosten:** Das Merken untersuchter Präfixe benötigt zusätzlichen Speicher;
gemeinsame Präfixe können bei einer neuen Auswahl erneut geprüft werden.
Vollständige gesperrte Pfade werden nicht erneut als Wort realisiert.
Die Verarbeitung bleibt iterativ, einschließlich der Arena ohne rekursiven
Baumabbau. Ein Laufzeit-/Speicherbenchmark wurde damit nicht durchgeführt;
das bestehende Arbeitsbudget ist weiterhin keine harte Speicherobergrenze.

## Weitere Profile und konkrete Ausgaben

Je Profil wurden 16 Namen angefragt. Die gestalteten Profile verwenden
`Automatic`; das Anatomy-only-Profil exakt zwei Silben. Profilerstellung und
Sampling haben ausdrücklich gesetzte Arbeitsbudgets. Alle vier Anfragen waren
vollständig, alle **64 Ergebnisse wurden erneut gegen ihr unverändertes Profil
geprüft**. Die unterschiedlichen Anfragen erlauben keinen fairen direkten
Natürlichkeitsvergleich zwischen den Profilen.

| Inspektionsprofil | Phoneme | Verschiedene segmentale Anfangssilben vorher / nachher |
| --- | ---: | ---: |
| Offene CV-Silben | 13 | 2 / 12 |
| Anlautcluster, optionale Nasalkoda, `/n/ → [ŋ]` vor `/k/` | 9 | 5 / 14 |
| Wortweite Harmonie mit transparentem `/i/`, vorletzte Betonung | 7 | 2 / 9 |
| Nur Anatomie, Generierungsseed 17 | 57 | 1 / 15 |

Beispiele der Nachherausgabe, keine Namenstabelle:

- **Offen:** `rupatu`, `sitane`, `losaki`, `mimemi`, `nalama`, `rukasi`.
- **Cluster/Koda:** `klaklemtu`, `metenla`, `tlapentle`, `klukunmun`, `laplum`,
  `kamnenka`. Die IPA-Ausgabe zeigt zusätzlich die tatsächliche Realisierung.
- **Harmonie:** `pekemi`, `kiputu`, `mupu`, `mitite`, `pumu`, `kitipu`.
  Ein neutrales `i` setzt die Harmonie nicht zurück; die erneute Profilprüfung
  bestätigt die Regelkonformität, nicht angenehme Aussprache.

Diese Regeln sind an den Ausgaben erkennbar. Damit ist noch nicht geprüft,
wie eine konkrete Lesergruppe die Namen ausspricht oder welche sie als
stimmig beziehungsweise abwechslungsreich empfindet. Auch innere Wiederholung
wie in `meplanplan` ist nicht automatisch fehlerhaft oder unzulässig.

## Verbleibender Befund: technische Umschrift

Das Anatomy-only-Profil liefert trotz besserer segmentaler Streuung etwa:

```text
rle''''''r'''̆ar''̆
rl̆o'̆r'̆x'x''̆
```

In den 16 Nachherformen kommen bis zu **14 ASCII-Apostrophe pro Name** vor.
Das ist kein überzeugender Nachweis einer praktisch lesbaren Romanisierung.
Die Ursache liegt unter anderem im technischen
[Schreibungsfallback](src/language/system/spelling.rs): Phoneme mit verschiedenen
kanonischen Realisierungen können auf dieselbe vereinfachte Buchstabenfolge fallen;
Kollisionen werden durch zusätzliche Apostrophe unterschieden. Kombinierende
Dauermarken können weitere Zeichen hinzufügen. Dieser Mechanismus wurde hier
nicht verändert.

Die Marker pauschal zu entfernen wäre keine saubere Lösung: Dadurch könnte
sich die tatsächliche Namensgleichheit ändern und bekannte Schreibung verloren
gehen. Eine bessere generierte Schreibung muss bekannte Zuordnungen erhalten,
gewollte Homographien zulassen und ihre Unterscheidungen bewusst organisieren.

## Nächste fachliche Abnahme

1. Eine Ziel-Lesergruppe und den gewünschten Stil der praktischen Schreibung
   bestimmen; darauf eine verbesserte generierte Romanisierung ausrichten.
2. Repräsentative Listen mit Aussprachehilfen prüfen. Beobachtungen zu
   Lesbarkeit, Aussprache und Stil getrennt von struktureller Gültigkeit festhalten.
3. Erst danach entscheiden, welche zusätzlichen Wortschablonen oder
   Silbenformpräferenzen gebraucht werden. Kulturelle Namen und M6-Wortbildung
   werden durch diese Ausgabeprüfung nicht vorweggenommen.
