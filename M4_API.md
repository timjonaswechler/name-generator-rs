# M4 — vollständige Profile und konkrete Wörter

[`language::system`](src/language/system.rs) verbindet die Produktionsschichten
[M2](M2_API.md) und [M3](M3_API.md) mit kontextabhängiger Aussprache,
phonembezogenen Dauerlizenzen, Betonung, Ton und getrennter Schreibung.
Die Umsetzung ist **auf den unten beschriebenen nichtkaskadierenden Umfang
begrenzt**, kein allgemeiner phonologischer Solver. Der darauf aufbauende
M5-Sampler mit endlichen und automatisch gewählten Längen ist separat in
[M5_API.md](M5_API.md) beschrieben.

## Einstieg

```sh
cargo run --locked --example profile
cargo test --locked --test profile_contracts
```

Das [ausführbare Beispiel](examples/profile.rs) vervollständigt zuerst ein
Profil mit Anatomie als einziger Domäneneingabe. Danach prüft es die ausdrücklich
vorgegebene Beispielsprache aus [M4_ENTWURF.md](M4_ENTWURF.md):

```text
Supplied example: /ˈpaːn.ka/ [ˈpaːŋ.ka] paanka
```

```rust
use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::language::system::LanguageDescription;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let language = LanguageDescription::default().complete(&SpeakerAnatomy::human())?;
    let witness = language.witness();
    println!("/{}/ [{}] {}", witness.phonemic(), witness.ipa(), witness.spell()?);
    Ok(())
}
```

Das ist ein Realisierbarkeitszeuge, kein zufällig gesampelter Name. Die vorhandenen
SoundId-basierten `language::LanguageDraft`/`LanguageProfile` bleiben separat;
der neue zusammengesetzte Profiltyp heißt `CompletedLanguage`.

## Eine Operation für beliebigen Informationsstand

`LanguageDescription::complete` nimmt immer Anatomie entgegen. Phonologie,
Phonotaktik, Aussprache, Prosodie und Schreibung dürfen fehlen, teilweise bekannt
oder vollständig sein. Es gibt keinen Leer-/Teil-/Vollständig-Modus und keine
zusätzliche Pflicht zur Benennung der Sprache.

Die M5-Erweiterung `LanguageDescription.lengths` wird inzwischen in derselben
Operation vervollständigt. Sie trennt harte Grundformgrenzen, relative
Längengewichte und einzeln unbekannte Restparameter. Der normale Wortzeuge
beachtet bekannte Grundformgrenzen; `complete_word` bleibt dagegen die
allgemeine M4-Wortprüfung und verbietet nicht pauschal längere Komposita.
Fakten, technische Ergänzungen und Auswahlsemantik stehen in [M5_API.md](M5_API.md).

- `complete_with_catalog` verwendet einen vorgegebenen physischen Katalog.
- `complete_with_rng` akzeptiert Auswahlquelle und `ProfileOptions`.
- `LanguageDescription::from_phonotactics` übernimmt ursprüngliche M2/M3-Fakten
  und stabile Referenz-/Klassenschemata, nicht alle erzeugten Zuordnungen als
  unveränderliche Fakten. Vorläufige Wortformen sind anschließend neu zu prüfen.
- `CompletedLanguage::reconsider_with_rng` kann unter zusätzlichen
  `InventoryRequirement`s erzeugte Entscheidungen erneut öffnen. Ursprüngliche
  Angaben und der Sprachkontext bleiben erhalten.
- `to_description()` friert dagegen die vervollständigten Entscheidungen bewusst
  als neue Eingabe ein. Serialisierte Beschreibungen werden beim Wiederaufbau
  erneut geprüft; fertige Profile und Wörter sind nicht direkt deserialisierbar.

Vollständig bestimmte gültige Angaben und eindeutig erzwungene Ergänzungen
benötigen keine freien Zufallsentscheidungen. Die Tests verwenden dafür eine
Auswahlquelle, die bei jedem unerwarteten Zugriff fehlschlägt. Eine identische
Seed-Ausgabe über verschiedene Bibliotheksversionen wird nicht versprochen.

### Fehlende Information ist kein Verbot

| Eingabe | Bedeutung |
| --- | --- |
| `realizations: None` | Aussprachezuordnung darf ergänzt werden. |
| `realizations: Some([])` | Keine kontextuellen Sonderregeln; nicht durch automatische ersetzt. |
| `stress: None` | Betonungsregel unbekannt. |
| `stress: Some(StressRule::None)` | Betonung ausdrücklich nicht verwendet. |
| `tone.presence: None` | Verwendung unbekannt; ein bekannt leeres Toninventar kann daraus eindeutig `Forbidden` machen. |
| `tone.presence: Some(Forbidden)` | Bekannte Nichtverwendung, keine offene Auswahl. |
| `PhonemeTable.entries` | Einzelne bekannte Zuordnungen; fehlende Einträge sind unbekannt. |
| `PhonemeTable.ids: Some(set)` | Bekannte vollständige Schlüsseldomäne. Weil jedes Inventarphonem eine solche Eigenschaft bekommt, begrenzt sie zugleich die Inventarmenge. Eine bekannte leere Domäne wird nicht aufgefüllt. |

Dies gilt für `timing`, `notation` und die Phonem-Schreibtabelle. Einzelne
Prosodieschreibungen sind bekannte Markierungsfakten; `WrittenMark::Omit` ist
bewusstes Weglassen, ein fehlender Eintrag noch keine solche Konvention.
Unbekannte Felder der neuen Regeltypen und relevanten gemeinsam verwendeten
Beschreibungen werden bei der Deserialisierung zurückgewiesen.

## Kontextrealisierung ohne Kaskaden

Eine `RealizationRule` benennt Zielphoneme oder M2-Klassen, gegebenenfalls eine
Silbenrolle, linken/rechten Nachbarn, Bereich und Anker.

- `Neighbor::{Any, Edge, Matches}` unterscheiden fehlende Einschränkung,
  Bereichsrand und einen passenden Nachbarn.
- `ContextDomain::Word` erlaubt Nachbarschaft über innere Silbengrenzen;
  `Syllable` nicht. Kein Aufruf übergeht die Grenze zu einem anderen Wort.
- `Anchor` betrifft tatsächlichen Wortanfang/-ende beziehungsweise erste/letzte
  Silbe. Regeln lesen die **ursprünglichen Phoneme**, keine zuvor ersetzten Laute.
- `outputs` ist eine nichtleere Liste exakter physischer Alternativen mit
  SoundIds und Dauern. Jede Ausgabe muss unabhängig M0 und Anatomie bestehen.
- Gemeinsam passende Regeln müssen eine gemeinsame Ausgabe erlauben. Ihre
  Schnittmenge bestimmt die Möglichkeiten; eine leere Schnittmenge ist ein
  Konflikt am Vorkommen, keine implizite Listenpriorität.
- Ohne Sonderregel bleibt die kanonische Lautqualität Grundlage. Bekannte
  geschlossene M2-Realisierungsmengen werden nicht erweitert. Bei offenen Mengen
  können unterstützte Dauervarianten derselben Qualität hinzukommen.

Jede Ausgabe behält ihre Herkunft im `RealizedUnit`. Mehrere physische Segmente
sind nicht automatisch mehrere Phoneme oder neue M3-Musterplätze. Aussprache
und Silbifizierung werden nicht über IPA-Stringersetzung miteinander vermischt.

## Dauer, Betonung und Ton

`TimingRule::Scalar` lizenziert Dauerkategorien je Phonem und nennt bei Bedarf
mit `carrier` den nullbasierten physischen Träger. Bei genau einem physischen
Segment ist dessen Index eindeutig. Mehrteilige Ausgaben benötigen eine
explizite Trägerabbildung; Länge wird nicht auf alle Teile verteilt.

`TimingRule::Reference` erhält stattdessen die erklärte physische Zeitfolge
und behauptet keine einzelne skalare Dauer. Ein dazu verlangter M3-Dauerwert
ist ohne entsprechende Abbildung `Unsupported`. Das ist nicht stillschweigend
normale Dauer. Geschlossene M2-Ausgaben und Sprachlizenz werden geschnitten.
Die gröbere M2-Anforderung `InventoryRequirement::Timing` kann auch eine noch
unbekannte kanonische Dauer begrenzen, ohne bekannte Realisierungen zu ändern.

Die vorhandenen `StressRule`- und `Tone`-Typen werden weiterverwendet. Feste
Betonung wird eindeutig abgeleitet; zu kurze Wörter und anders festgelegte
Betonung werden nicht repariert. Lexikalische Hauptbetonung darf nur noch
offene Positionen wählen. Sekundärbetonung benötigt die entsprechende Erlaubnis
und eine Hauptbetonung.

Töne werden auf dem **tatsächlich realisierten Kern** geprüft. Ein kanonisch
stimmhafter Vokal garantiert nach einer Entstimmung keinen Tonträger.
Verfügbarkeit von Konturen, Register und Tonstufen kommt weiterhin aus Anatomie.

## Wortangaben, Ergebnisse und Schreibung

`complete_word(WordDescription)` vervollständigt ein Wort innerhalb des
unveränderten Profils. `complete_word_with_rng` kontrolliert verbleibende
Wortalternativen, entwirft aber nicht die Sprache neu.

- `syllables` enthält M3-Phonemreferenzen und vorhandene Dauerangaben.
- `prosody: None` lässt Wortprosodie offen. Eine vorhandene Liste muss zur
  Silbenzahl passen; ihre Einträge können wiederum teilweise bekannt sein.
- `SyllableProsodyDraft.tone: None` ist unbekannt, `ToneAnnotation::Absent`
  ausdrücklich tonlos. Ein angegebener Ton bleibt dieser Ton.
- `outputs` kann einzelne physische Wortausgaben festlegen: pro Silbe eine Liste
  über ihre Phonempositionen, jeweils unbekannt oder mit exakter `Realization`.
  Vorgegebenes muss zu Kontextregeln, M0 und Dauerlizenz passen.

`PronouncedWord::{phonemic, ipa, spell}` liefern getrennte Darstellungen.
Schreibung arbeitet mit Phonem-IDs: `/n/` kann deshalb trotz `[ŋ]` weiterhin `n`
bleiben. Rendern lässt weder fehlende Phonemzuordnungen noch fehlende Markierungen
lautlos weg. Die Zusammenstellung ergänzt unbekannte Schreibkonventionen vorher.

Ein fertiges Wort hält seine unveränderliche Profilbasis intern. Neue Wörter
oder eine Neuplanung des Sprachprofils verändern alte Ergebnisse nicht.
`PronouncedWord::to_description()` enthält auch die gewählten Allophone und
kann ohne erneute Auswahl wieder geprüft werden.

## Gemeinsame Suche und Kontrastnachweise

Die M3-Suche wird um endlichen M4-Zustand erweitert: eine noch offene Silbe,
ihren linken Nachbarn, Randkontext, die bis zur nötigen Betonungslänge begrenzte
Tiefeninformation und gegebenenfalls eine erfüllte Realisierungsanforderung.
Damit werden nur für M3 gleichwertige, aber für M4 unterschiedliche Wortanfänge
nicht zusammengelegt. Es gibt keinen versteckten Maximalwert für Wortlänge.

`witness()` ist ein gemeinsam geprüftes Wort. Explizite Anforderungen an einen
stimmhaften Kern oder eine konkrete Rollenrealisierung erhalten zusätzliche
`capability_witnesses()`. Eine globale Existenzanforderung bedeutet nicht,
dass jedes Wort beziehungsweise jede Silbe stimmhaft sein muss.

Bei `SharedCanonical` werden keine Phoneme zusammengelegt und keine Kontraste
allein durch Schrift behauptet. Unterstützt ist ein konservativer
Kontextnachweis: Ein legaler Rahmen bleibt beim Austausch der beiden Einheiten
legal und führt zu unterschiedlichen physischen Formen mit disjunkten
Ausgabemengen am betreffenden Vorkommen. Der normale Zeuge wird geprüft;
weitere unabhängig festgelegte Rahmen können als `contrast_evidence` angegeben
werden. Gleichartige Varianten in anderer Listenreihenfolge genügen nicht.
Eine allgemeine phonologische Äquivalenzanalyse ist nicht implementiert.

`ProfileOptions.search_budget` begrenzt die gemeinsam gezählten M3/M4-Schritte;
M2 hat ein separates `inventory_options`-Budget. `None` bedeutet keinen
willkürlichen numerischen Standarddeckel. Die endlichen Räume können groß sein.

| Diagnose | Bedeutung |
| --- | --- |
| `InvalidAnatomy` | Widersprüchliche Anatomie, nicht bloß ein reduzierter Lautraum. |
| `Conflict` | Unvereinbare konkrete Angaben oder Wortbedingungen. Ein gescheiterter erzeugter Reparaturzweig darf keine erfundene Eingabekollision melden. |
| `Unsupported` | Benötigte Bewertung, Dauerabbildung oder Kontrastanalyse fehlt im unterstützten Modell. |
| `NoCompletion` | Kein Wort im fixierten endlichen gemeinsamen Zustandsraum; keine biologische Unmöglichkeitsbehauptung. |
| `SearchExhausted` | Budget oder unterstützte Ergänzungsalternativen beendet; andere mögliche Ergänzungen sind nicht widerlegt. |

## Technische Ergänzungspolitik und Grenzen

Die automatische Politik ist ausweisbar, nicht empirisch kalibriert:

- M2/M3 verwenden ihre dokumentierten Familien-/Musterkandidaten weiter.
- Unbekannte Dauerlizenzen erhalten Kandidaten aus nichtleeren Teilmengen der
  anatomisch verfügbaren Kategorien, an geschlossene Angaben angepasst.
  Gleichwertige resultierende Timingtabellen erzeugen keine künstlichen
  Zufallsentscheidungen.
- Fehlende Betonung wählt aus Nichtverwendung, erster/letzter Silbe und den
  unterstützten lexikalischen Basispolitiken. Gelieferte größere feste Abstände
  bleiben unterstützt; der Sampler schreibt keine allgemeine Abstandsschranke vor.
- Fehlende Töne können Nichtverwendung oder ausgewählte verfügbare Leveltöne
  erhalten. Vorgegebene Konturen und Register sind zusätzlich unterstützt.
- Fehlende Ausspracheprozesse bleiben grundsätzlich kanonisch. Aus bereits
  angegebenen passenden Kandidaten können notwendige Kern-/Stimmhaftigkeits-
  Zuordnungen ergänzt werden. Es werden nicht beliebige Assimilationsregeln erfunden.
- Fehlende Schreibung erhält eine technische IPA-abgeleitete Lateinumschrift;
  erzeugte Kollisionen werden mit Apostrophen unterschieden. Dauerzeichen und
  explizite Nichtschreibung von Betonung/Ton werden als konkrete Konventionen
  festgehalten. Das ist **noch keine gut lesbare oder wohlklingende Namensorthografie**.
- Mehrteilige oder gemeinsam kanonische Einheiten können technische
  Gruppen-/ID-Zusätze in ihrer Anzeigenotation brauchen. Das sind keine neuen
  IPA-Laute und keine Beweise für ihre phonologische Unterscheidung.

Kaskaden auf phonetischer Ausgabe, Tilgung, Epenthese, neue Silbifizierung,
komplexe Prosodieprozesse, native Schrift und universelle Kontrastanalyse bleiben
außerhalb dieser Basis. [M5](M5_API.md) hat inzwischen eigene Laufzeitprüfungen
für endliche und automatische Längenwahl. Zielgruppenlesbarkeit und linguistische
Natürlichkeit sind dadurch nicht erledigt.

## Laufzeitnachweise und M1-Zuordnung

Die [35 Vertragsprüfungen](tests/profile_contracts.rs) decken M4-01–M4-14 und
die folgenden M1-Konstellationen ab. Die Sollwerte des `/pan.ka/`-Beispiels und
der positiven `/ta/`-Referenzen sind unabhängig von der Generierung festgelegt.

| M1-Fälle | Nachweisgruppe in `profile_contracts.rs` |
| --- | --- |
| C01 | `anatomy_only_profiles_have_independent_positive_references_without_lips_too` |
| C02 | `language_description_preserves_partial_linguistic_facts` |
| C03 | `complete_profiles_and_words_round_trip_without_random_design_choices` |
| C04–C05 | `nested_unknown_prosody_and_explicit_coda_absence_stay_distinct` |
| C06 | `known_empty_tables_inventories_and_required_roles_are_not_filled` |
| C07, C10 | `integrated_conflicts_preserve_anatomy_phonemes_and_known_cv_rules` |
| C08 | `allophone_outputs_obey_anatomy_and_closed_candidate_sets` |
| C09 | `semantically_forced_timing_completion_does_not_draw_for_equivalent_policies`, `missing_canonical_duration_can_be_forced_without_redesigning_known_facts` |
| C11 | `bounded_search_and_invalid_anatomy_have_distinct_diagnoses` |
| C12 | `generated_choices_can_be_reconsidered_without_changing_original_facts_or_old_words` |
| C13 | `controlled_choice_reaches_both_admissible_tone_presence_alternatives` |

Eine gezielte Negativkontrolle in einer entfernten Kopie ließ den M4-Anteil
beim Vergleich besuchter Zustände weg. Der entsprechende gemeinsame Suchtest
schlug dann an der fälschlich als unmöglich gemeldeten gültigen Referenzsprache
fehl. Das belegt Erkennung dieses Fehlers, keine allgemeine Fehlerfreiheit.
