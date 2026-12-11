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

## Beispiele und Entwürfe

`examples/lang.rs`, `examples/phonology.rs`, `examples/phonotactics.rs` und `examples/profile.rs` sind die ausdrücklich registrierten Cargo-Beispiele. Die übrigen Dateien in `examples/` sind übernommene Architekturentwürfe, keine eigenständig kompilierbaren Programme. Deshalb bleibt die automatische Beispielerkennung in `Cargo.toml` deaktiviert.
