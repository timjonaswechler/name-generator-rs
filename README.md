# Name Generator

Experimentelle Rust-Bibliothek für validierte Sprachkonfigurationen als Grundlage einer Namensgenerierung. Anatomie, Phonologie und Silbenstruktur sind getrennte Module. Das Projekt ist unabhängig vom `star_sim`-Workspace.

## Lokal verwenden

Voraussetzungen: Rust mit Cargo und ein C-Compiler für das mitgebaute Lua.

Im Projektverzeichnis:

```sh
cargo check --locked
cargo test --locked
cargo run --locked --example lang
```

Das Beispiel `lang` erstellt und validiert eine vorgegebene Sprachkonfiguration; es generiert keine Namen.

Die Produktionsschicht für **M2** ergänzt inzwischen ein vorläufiges Phoneminventar aus Anatomie und optionalen sprachlichen Angaben:

```sh
cargo run --locked --example phonology
```

Sie trennt Phoneme, physische Realisierungen, Kontraste und Klassen. Das Ergebnis ist noch kein vollständiges Sprachprofil oder Namensgenerator. Verwendung, Eingabesemantik und Grenzen stehen in [M2_API.md](M2_API.md).

Die **M3-Schicht** ergänzt und prüft darauf aufbauend Silbenregeln, Sonorität, Grenzbedingungen und bereichsbezogene Harmonie. Sie liefert einen strukturierten Wortzeugen und kann fehlende Silbengrenzen bestimmen:

```sh
cargo run --locked --example phonotactics
```

[M3_API.md](M3_API.md) beschreibt Regeln, Rückkopplung zu M2 und noch offene M4-Abhängigkeiten. Das ist noch kein zufälliger Wort-/Namenssampler oder vollständiges Sprachprofil.

Die **M4-Schicht** vervollständigt daraus ein gemeinsam geprüftes Profil und setzt phonemische Wörter in Aussprache, Prosodie und Schreibung um:

```sh
cargo run --locked --example profile
```

Das Beispiel zeigt Anatomie-only-Vervollständigung und anschließend `/ˈpaːn.ka/` → `[ˈpaːŋ.ka]` → `paanka` für ein ausdrücklich vorgegebenes Regelset. API, Informationssemantik, Auswahlpolitik und Grenzen stehen in [M4_API.md](M4_API.md). Wort-/Namenssampling bleibt M5; automatische Schreibung ist noch kein Lesbarkeitsnachweis.

Der **M5-Sampler** erzeugt Wortformen und Namenslisten für exakte Silbenzahlen, endliche Bereiche oder automatische Längen aus einem festen Grundform-Längenprofil:

```sh
cargo run --locked --example names
```

Namensduplikate werden nach der tatsächlichen Schreibung des Profils verglichen, nicht durch pauschales Entfernen von Betonung. Innerhalb eines Aufrufs werden Wortformen ohne Zurücklegen durchlaufen; ein zu kleiner Namensraum und ein Budgetende bleiben unterscheidbar. Harte Grundformgrenzen, relative Längengewichte und eine ausdrücklich dokumentierte technische Restverteilung werden gemeinsam im Profil vervollständigt. Automatische Auswahl verwendet keinen versteckten Maximalwert. Details und Grenzen stehen in [M5_API.md](M5_API.md). Das ist kein Nachweis natürlicher oder kulturell passender Namen.

Für eine reproduzierbare technische Ausgabeprüfung mit drei gestalteten Profilen und einem Anatomy-only-Profil:

```sh
cargo run --locked --example audition
```

[Messung und Grenzen](M5_AUSGABEPRUEFUNG.md) dokumentieren die behobene Präfixhäufung und verbleibende Probleme der automatisch erzeugten Schreibung. Das ist keine menschliche Lesbarkeitsstudie.

## Beispiele und Entwürfe

`examples/lang.rs`, `examples/phonology.rs`, `examples/phonotactics.rs`, `examples/profile.rs`, `examples/names.rs` und `examples/audition.rs` sind die ausdrücklich registrierten Cargo-Beispiele. Die übrigen Dateien in `examples/` sind übernommene Architekturentwürfe, keine eigenständig kompilierbaren Programme. Deshalb bleibt die automatische Beispielerkennung in `Cargo.toml` deaktiviert.
