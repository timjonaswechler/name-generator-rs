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

## Beispiele und Entwürfe

`examples/lang.rs` und `examples/phonology.rs` sind die ausdrücklich registrierten Cargo-Beispiele. Die übrigen Dateien in `examples/` sind übernommene Architekturentwürfe, keine eigenständig kompilierbaren Programme. Deshalb bleibt die automatische Beispielerkennung in `Cargo.toml` deaktiviert.
