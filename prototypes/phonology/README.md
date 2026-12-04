# Phonologie-Prototyp

Isolierter Versuchsaufbau für **Anatomie → Phoneminventar → Phonotaktik →
Wort-/Namenskandidaten**. Er verwendet den vorhandenen Lautkatalog und die
Anatomie-/Wortvalidierung, ändert aber weder die Produktions-API noch deren
Konfigurationsschema. Das ist kein fertiger Conlang-Generator.

## Ausführen

Vom Repository-Stamm, mit Rust und den bereits gecachten Projektabhängigkeiten:

```sh
cargo run --manifest-path prototypes/phonology/Cargo.toml \
  --locked --offline --target-dir target -- \
  --seed 42 --shape moderate --count 8
```

Die Ausgabe enthält **ein** Sprachprofil, dessen Romanisierungsschlüssel und
anschließend daraus erzeugte Kandidaten mit phonemischer und phonetischer
IPA-Darstellung. Beispiel aus diesem Lauf:

```text
pirnupu  /pirnuˈpu/  [pirnuˈpu]
```

Optionen:

- `--seed N`: reproduzierbarer Entwurf und getrennte Wort-Zufallsfolge;
  garantiert wird Wiederholbarkeit mit derselben Konfiguration und Lockdatei.
- `--shape open|moderate`: nur CV oder zusätzlich realisierbare CVC-/CCV-/CCVC-Muster.
  Ohne Angabe wird eine dieser beiden Möglichkeiten ausgewählt.
- `--no-lips`: menschliches Referenzmodell ohne Lippenkontrolle, keine neue Spezies.
- `--no-harmony`, `--no-length`: Harmonie beziehungsweise Längenpräferenz abschalten.
- `--syllables 1..8`, `--count 1..1000`: Versuchsgrenzen, keine linguistischen Gesetze.
- `--json`: Profil und zugrunde liegende Wortstrukturen maschinenlesbar ausgeben.

Weitere Entwurfsparameter stehen in [`DesignRequest`](src/lib.rs). Anzahl der
Artikulationsorte, vollständige Stoppreihen und Vokalpaare sind hier explizite
Anforderungen. Nicht erfüllbare Anfragen ergeben Fehler; sie werden nicht durch
endloses Neuziehen oder stilles Abschwächen ersetzt. Ein fehlgeschlagener Versuch
belegt nicht, dass diese Anatomie grundsätzlich keine Sprache zulässt.

## Was der Versuch trennt

- **Physische Möglichkeiten:** ausschließlich als `Possible` bewertete Kataloglaute.
- **Phoneme:** sprachlokale `PhonemeId` mit einer kanonischen Aussprache,
  Lautklasse, Harmonieklasse und erlaubter Länge.
- **Phonotaktik:** einfache Konsonanten; Cluster nur Stopp + Liquid;
  Kodas nur Nasale/Liquide; optionales Verbot gleicher Konsonanten an Silbengrenzen.
- **Harmonie:** ein Front-/Back-Bereich pro unzusammengesetztem Wort.
  Neutral klassifiziertes /i/ ist transparent, obwohl es phonetisch vorne liegt.
- **Allophonie:** /n/ übernimmt vor einem Stopp dessen Artikulationsort, sofern
  der entsprechende Nasallaut im Anatomiemodell möglich ist.
- **Prosodie:** normale/lange Vokale mit phonemspezifischer Freigabe;
  feste Anfangs-/Endbetonung, wenn die Anatomie Betonung unterstützt.
- **Romanisierung:** aus zugrunde liegenden Phonemen, nicht aus Allophonen.
  Länge wird durch Verdopplung geschrieben; Betonung wird bewusst nicht geschrieben.
  Diakritika im Schlüssel kennzeichnen teilweise Vokalqualität, nicht Betonung.

Die handgebaute Testsprache demonstriert beispielsweise
`/ˈpanka/ → [ˈpaŋka]`, geschrieben `panka`, ohne /ŋ/ als zusätzliches
Phonem einzuführen. Ihr neutrales /i/ ist absichtlich nur kurz zugelassen:
**Das ist eine erfundene Testbeschränkung, keine Regel des Finnischen.**

Intern dient ein kompiliertes `LanguageProfile` als **breiter
Oberflächen-Validator**, einschließlich möglicher Allophone. Dessen
`LanguageInventory` ist deshalb ausdrücklich nicht das Phoneminventar des
Prototyps. Harmonie, phonemspezifische Länge und Aussprachekontexte werden davor
separat geprüft; eine reine SoundId-Liste wäre dafür nicht ausreichend.

## Quellen und daraus abgeleitete Entscheidungen

Geprüft am 2026-11-20:

- [K Klein: Vowel Harmony Is Very Interesting](https://www.youtube.com/watch?v=A6c3iQKIBwg):
  1:46 Harmonie über benachbarte Laute hinaus; 8:03 asymmetrische Systeme;
  10:36 neutrale Vokale. **Konsequenz:** Harmonie braucht sprachspezifische
  Klassen und einen Geltungsbereich, nicht bloß verbotene Nachbarpaare.
- [Lexis: Orthography](https://www.youtube.com/watch?v=Y9pdLqjZAME):
  0:14 Korrektur Allophonie/Allomorphie; 1:50 ungeschriebene Sprachen;
  3:36 Transkription, 5:52 Transliteration.
  **Konsequenz:** Aussprache und praktische Romanisierung bleiben getrennt.
  Eine kultureigene Schrift ist keine Voraussetzung für generierte Namen.
- [Paimaõ: My first conlang was uhhhh](https://www.youtube.com/watch?v=WK3FVKY3t0w):
  4:08 wiederholte Neuansätze; 7:19 umfangreicher Wortschatz ohne Herleitung;
  9:03 einseitige Konzentration auf Klang; 14:07 Probleme der Wortbildung.
  **Unsere Schlussfolgerung:** zuerst ein kleiner überprüfbarer Durchstich,
  keine riesige Zufallswortliste als vermeintlich fertige Sprache.
- [Suomi, Toivanen & Ylitalo (2008), *Finnish Sound Structure*](https://oulurepo.oulu.fi/bitstream/handle/10024/36099/isbn978-951-42-8984-2.pdf?isAllowed=y&sequence=1),
  Abschnitt 6.1.2, S. 51–54: /i, e/ sind trotz vorderer Artikulation neutral;
  Komposita, Entlehnungen und Ausnahmen begrenzen einfache Harmonieregeln.
  Der Prototyp übernimmt nur die Idee transparenter Klassen, nicht Finnisch.
- [WALS, Kapitel 12](https://wals.info/chapter/12), Abschnitte 2 und 4:
  Silbenkomplexität betrifft auch zugelassene Kombinationen und Lautklassen;
  Zusammenhänge mit Inventargröße sind keine festen Einzelfallregeln.
- [PHOIBLE FAQ](https://phoible.org/faq), Abschnitte zu Inventaren und Sampling:
  Beschreibungen einer Sprache können voneinander abweichen. Eine spätere
  statistische Kalibrierung braucht eine begründete Stichprobe und Quellenwahl.

**Zugriffsgrenze:** Alle drei englischen Untertitel wurden über die gesamte
Laufzeit gelesen; zusätzlich wurden 35 ausgewählte Videobilder einschließlich
relevanter Tabellen geprüft. Das ist keine lückenlose audiovisuelle Sichtung.
Die automatische Transkription von Klein verwechselt teils Vokalsymbole; die
finnischen Klassen wurden deshalb mit Grafik und Buch abgeglichen.
Vom Buch wurde der genannte Abschnitt geprüft, nicht das gesamte Werk.

## Was noch nicht belegt oder umgesetzt ist

Die Auswahl von Artikulationsorten, Vokalpaaren und Mustern sowie deren Gewichte
sind **unkalibrierte Engineering-Heuristiken**. Symmetrische Reihen sind eine
bewusste Beschränkung dieses ersten Versuchs, keine allgemeine
Natürlichkeitsbedingung. Mechanische Konsistenz beweist weder natürliche
Sprachverteilung noch biologische Richtigkeit, Wohlklang oder leichte Aussprache.

Nicht enthalten: beliebige IPA-Inventare, inhaltliche Namenskonventionen,
Bedeutungen, Wortbildung/Grammatik, Lautwandel, Allomorphie, Entlehnungen,
Komposita, opake oder ATR-Harmonie, Tonzuweisung, freie Allophonieregeln und
kultureigene Schriftsysteme. Auch Eindeutigkeit und Rücktranskribierbarkeit der
Romanisierung werden nicht garantiert.

Die nächste Entscheidung ist, welche Entwurfspräferenzen und Klassen sich an
den erzeugten Profilen bewähren und mit Inventardaten begründen lassen.
Erst danach sollten tragfähige Teile in das Produktionsmodell wandern.

## Tests

Der Prototyp ist ein eigenes Cargo-Paket. Die Tests im Repository-Stamm allein
führen seine Tests **nicht** aus:

```sh
cargo test --manifest-path prototypes/phonology/Cargo.toml \
  --locked --offline --target-dir target
cargo clippy --manifest-path prototypes/phonology/Cargo.toml \
  --locked --offline --target-dir target --all-targets -- -D warnings
```

Die [Regeltests](src/tests.rs) verwenden zusätzlich handgebaute Inventare mit
unabhängig festgelegten Ergebnissen, insbesondere für transparente Vokale,
Allophone ohne neue Phoneme, phonemspezifische Länge und unzulässige Cluster.
[CLI-Tests](tests/cli.rs) prüfen JSON-Ausgabe, Wiederholbarkeit und Fehlerstatus.
