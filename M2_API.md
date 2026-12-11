# M2 — Produktions-API und Grenzen

Die Bibliothek stellt unter [`phonology::system`](src/phonology/system.rs) eine
M2-Produktionsschicht bereit: vorläufige Phoneminventare aus Anatomie erzeugen,
partielle Angaben ergänzen und vollständige M2-Beschreibungen prüfen. Es gibt
keinen vom Aufrufer auszuwählenden Leer-/Teil-/Vollständig-Modus.

Das Ergebnis `PhonemeInventory` ist **kein vollständiges `LanguageProfile`**.
Die klassenbasierte phonemische Wortprüfung und Rückkopplung sind inzwischen
in [M3](M3_API.md) integriert. Kontextrealisierung, Prosodie, Schreibung und
Profilabschluss sind im begrenzten Umfang von [M4](M4_API.md) angebunden. Der bestehende SoundId-basierte Wortvalidator bleibt separat;
das alte isolierte Experiment wird nicht übernommen.

## Einstieg

Das [ausführbare Beispiel](examples/phonology.rs) verwendet nur menschliche
Anatomie und den physischen Katalog:

```sh
cargo run --locked --example phonology
cargo test --locked --test phoneme_inventory_contracts
```

`PhonologyDraft::default().complete(&anatomy)` verwendet den eingebauten physischen
Katalog und eine interne Zufallsquelle. `complete_with_catalog` erlaubt einen
eigenen Katalog. `complete_with_rng` nimmt zusätzlich eine vorhandene `rand::Rng`
und `CompletionOptions` entgegen. Eine bekannte vollständige M2-Beschreibung wird
ohne Zufallsaufruf geprüft; Felder des späteren M4 bleiben dabei bewusst offen.
Es gibt keine Zusage identischer Seed-Ausgaben über unterschiedliche Versionen.

## Bedeutung der Angaben

Alle IDs verwenden die validierte ASCII-ID-Syntax des Katalogs, sind aber
eigene Typen. Sie werden nicht aus IPA-Zeichen zerlegt. Anzeigenamen sind keine
Beweise für eine sprachliche Eigenschaft.

| Feld/Objekt | Bedeutung |
| --- | --- |
| `PhonologyDraft.id` | Sprachkontext. Fehlt er, wird eine technische 128-Bit-Zufallskennung erzeugt; kein globales Sprachregister oder linguistischer Parameter. |
| `phonemes` | Einzelne bekannte Phonemdatensätze. Eine leere Map macht noch keine Aussage über das vollständige Inventar. |
| `phoneme_ids` | Falls vorhanden die vollständige bekannte Mitgliedermenge. `Some(empty)` ist ungültig und wird nicht automatisch aufgefüllt. Außerhalb liegende Referenzen widersprechen dieser Menge. |
| `PhonemeDraft.canonical` | Fehlende kanonische Realisierung wird ergänzt. Eine angegebene wird nicht ersetzt. Leere Segmentfolgen sind ungültig. |
| `additional_realizations` | `None`: weitere Realisierungen bleiben M4-Arbeit. `Some([])`: nur die kanonische Realisierung ist zugelassen. Angegebene zusätzliche Realisierungen müssen ebenfalls M0 bestehen. |
| `features` | Endliche benutzerdefinierte Wertebereiche. Referenzierte unbekannte Wertebereiche sind `Unsupported`, keine automatisch erfundenen Merkmalsvokabulare. |
| Phonem-Merkmalszuordnung | Fehlender Map-Eintrag ist unbekannt. `FeatureValue::NotApplicable` ist eine ausdrückliche Nichtteilnahme; `Value` muss im definierten Wertebereich liegen. |
| `contrasts` | Fehlende Sammlung wird ergänzt; eine bekannte leere Sammlung bleibt leer. Ein Kontrast betrifft seinen Bereich, nicht automatisch alle Lautarten. Fehlende Bereiche werden aus teilnehmenden Merkmalszuordnungen ergänzt. |
| `classes` | Fehlende Sammlung erhält beschreibende kanonische Klassen. Bekannte leere Sammlungen bleiben leer. Eine Klasse hat direkte Mitglieder, kanonische Kriterien oder eine sprachliche Merkmalsbedingung. |
| `ClassDraft.memberships` | Einzelne bekannte positive/negative Mitgliedschaften. Fehlende Einträge sind unbekannt. Kriterien und Mitgliedschaftsfakten müssen zusammenpassen. |
| `requirements` | Bereits bekannte Anforderungen, etwa nichtleere Klassen oder ein geeigneter Kern. Dies sind optionale Bedingungen, keine neue Pflichtkonfiguration oder Herkunftszuordnung. |

`ClassDefinition::Canonical` verknüpft seine Prädikate mit **und** und betrachtet
nur kanonische Realisierungen aus genau einem physischen Segment. Mehrteilige
Realisierungen werden dadurch nicht heimlich nach einem ihrer Bestandteile
klassifiziert. Sprachliche Klassen können sich überlappen: Ein physisch vorderes
`/i/` kann zugleich einer ausdrücklich neutralen Harmonieklasse angehören.
Die Harmonieregel selbst ist noch keine M2-Funktion.

Phonem-IDs deklarieren beabsichtigte sprachliche Einheiten. Die Kontrastliste
beschreibt **benannte Merkmalskontraste**, keine zwingend vollständige
Merkmalsanalyse aller Phoneme. Eine leere Liste verbietet nicht jede
Unterscheidung zwischen den deklarierten Einheiten; eine vollständige
phonologische Analyse wird daraus nicht behauptet.

`Realization` enthält eine oder mehrere bestehende `Segment`-Strukturen mit
SoundId und Dauer. Alle physischen Segmente werden gegen die vorgegebene Anatomie
und deren Dauermöglichkeiten geprüft. Spracheigene Dauerlizenzen und kontextuelle
Prozessbedingungen bleiben M4-Aufgaben. Zusätzliche Realisierungen erzeugen
keine zusätzlichen Phoneme.

## Ergänzungsverfahren

Der [Sampler](src/phonology/system/sample.rs) implementiert eine **technische
Explorationsregel, keine kalibrierte Natursprachverteilung**:

1. Nur durch M0 als `Possible` bewertete Kataloglaute sind Auswahlkandidaten.
2. Konsonanten werden nach gemeinsamen Grundmerkmalen wie Luftstrom, Lautart,
   Phonation, Aspiration und Modifikatoren gruppiert; Vokale ebenfalls nach
   gemeinsamen Grundmerkmalen. Innerhalb solcher Familien variieren etwa Orte,
   Stimmhaftigkeit oder Vokalqualitäten.
3. Es werden Familien und Teilserien gewählt, nicht für jedes IPA-Zeichen
   unabhängig Einschlussmünzen geworfen. Offene Anzahlen werden gleichberechtigt
   aus dem jeweiligen endlichen Bereich gewählt. Das ist weder eine Gleichverteilung
   über alle Inventare noch ein aus PHOIBLE abgeleiteter Prior.
4. Wo verfügbar wird eine mögliche Kernrealisierung berücksichtigt, nicht eine
   universelle Mindestzahl von Vokalen. Bekannte vollständige Inventare werden
   dafür nicht erweitert. Zusätzliche Einheiten können als Zeugen bekannter
   Klassen- oder Kontrastanforderungen erzeugt werden, wenn die Mitgliedermenge
   noch offen ist.
5. Fehlende Kontrastbeschreibungen erhalten pro passender Familie eine gewählte,
   tatsächlich variierende Unterscheidung. Nicht alle physischen Unterschiede
   werden dadurch automatisch zu aktiven phonologischen Merkmalen. Fehlende
   Klassen erhalten kanonische Vokal-/Konsonanten-/Kern- und Lautart-Sichten.

Die [Vervollständigung](src/phonology/system/complete.rs) durchsucht fehlende
kanonische und Merkmalszuordnungen mit Rücknahme unpassender Entscheidungen.
Es gibt keine fest eingebaute Inventargröße, Vokalzahl oder numerische
Generierungsobergrenze. `search_budget: Some(n)` begrenzt die geprüften
Zuweisungskandidaten; es ist keine Grenze für Phoneme oder Silben. `None`
setzt für diese endliche Zuweisungssuche keine willkürliche Knotengrenze.
Die vorangehende Inventarwahl wird dadurch nicht zu einer vollständigen Suche
über alle möglichen Inventare.

Natürlichkeit, Wohlklang und einfache menschliche Aussprache sind damit nicht
nachgewiesen. Empirische Gewichte und eine weitergehende Auswahlpolitik bleiben
eigene Arbeit; die Parameter des alten Prototyps sind keine Vorgaben.

## Rückkopplung und Identität

`reconsider_with_rng` ergänzt Anforderungen unter Verwendung der **ursprünglich
übergebenen Fakten**. Erzeugte Entscheidungen dürfen neu bestimmt werden;
ursprünglich angegebene nicht. Der Sprachkontext bleibt dabei erhalten.
So kann M3 eine bisher nicht erfüllte bekannte Klasse verlangen, ohne eine vom
Aufrufer festgelegte kanonische Realisierung umzuschreiben. Vorläufige Wortformen
und abgeleitete Caches müssen nach einer Neuplanung erneut geprüft werden;
erzeugte Zuordnungen sind vor dem Abschluss des Profils noch nicht bindend.

`to_draft()` macht dagegen die abgeschlossenen M2-Entscheidungen zu einem neuen,
vollständig bekannten bearbeitbaren Entwurf. Wer damit erneut vervollständigt,
fordert keine freie Neuplanung dieser Werte an. Ungeklärte M4-Realisierungen
bleiben weiterhin ungeklärt.

`PhonemeRef` enthält Sprachkontext und lokale Phonem-ID. `resolve` lehnt fremde
Sprachkontexte ab. Gleichlautende lokale IDs allein sind keine globale Identität.
Gleiche kanonische Realisierungen verschiedener Phoneme werden nicht automatisch
zusammengelegt; eine `SharedCanonical`-Abhängigkeit hält die noch nötige Prüfung
der sprachlichen Unterscheidung in M4 sichtbar.

M3 kann zusätzlich `InventoryRequirement::Phoneme` zur Erhaltung benannter
Einheiten und `Realizes` für eine konkrete Rolle verwenden. `realization_support`
unterscheidet verfügbare, noch ungeklärte und unter abgeschlossenen Beschreibungen
nicht verfügbare Rollen. Es liefert keine fehlende M4-Kontextregel nach.
`anatomy()` gibt die unveränderte Anatomie lesend zurück; `has_open_choices()`
hält offene ursprüngliche M2-Entscheidungen von bereits bekannten Vorgaben getrennt.

M4 kann mit `InventoryRequirement::Timing` gröber eine erlaubte Dauer begrenzen;
konkreter Träger und Kontext werden erst in M4 geprüft. `catalog()` und
`requirements()` sind lesende Zugriffe. `input_facts()` erhält den ursprünglichen
Entwurf; `reconsideration_draft()` ergänzt daraus nur stabile Referenz- und
Klassenschemata, statt alle erzeugten Zuordnungen einzufrieren.

## Ergebnisse und Diagnosen

Das unveränderliche Ergebnis enthält Phoneme, Wertebereiche, Kontraste,
berechnete Klassenmitglieder und den unveränderten M0-Lautraum. Es ist nicht
direkt deserialisierbar; über `to_draft()` serialisierte Daten werden beim
Wiederaufbau vollständig geprüft.

| Diagnose | Aussage |
| --- | --- |
| `InvalidAnatomy` | Die Anatomiebeschreibung ist im bestehenden Modell ungültig. |
| `Conflict` | Bekannte Angaben widersprechen sich oder einer bewerteten anatomischen Möglichkeit. Es gibt keine stille Ersatzrealisation. |
| `Unsupported` | Eine benötigte Bewertung, ein Kataloglaut oder ein benutzerdefinierter Wertebereich fehlt. Das ist keine physiologische Unmöglichkeitsbehauptung. |
| `SearchExhausted` | Das Zuweisungsbudget ist ausgeschöpft oder für den gewählten offenen Inventarzweig wurde keine Lösung gefunden. Andere Inventare sind damit nicht widerlegt. |
| `NoCompletion` | Der abgeschlossene endliche Zuweisungsraum wurde erfolglos geprüft oder es gibt im vollständig bewerteten Katalog keine Kandidaten. Das ist eine Aussage über das begrenzte Modell, nicht alle denkbaren Sprachen. |

M3/M4-Aufgaben werden in `dependencies()` ausgewiesen. Fehlt ein Kern und sind
weitere Realisierungen noch offen, bleibt das ungeklärt. Fordert eine Regel einen
Kern, während alle angegebenen Einheiten und Realisierungen abschließend
nichtsilbisch sind, wird ein Konflikt diagnostiziert. Auch ein kerngeeignetes
M2-Inventar ist noch kein validiertes Gesamtprofil.

## Verifikation

Die [26 neuen Vertragsprüfungen](tests/phoneme_inventory_contracts.rs) decken die
M2-Anteile der Fälle M2-01 bis M2-09 und zusätzliche Übergabe-/Fehlerfälle ab:
kontrollierte Inventaralternativen, vollständige Daten ohne Zufallsaufruf,
fehlende/ausdrücklich leere Information, Teilinventarkontraste und Lücken,
Allophonkandidaten, neutrale Klassen, Anatomie und Dauer, begrenzte Suche versus
endliche Nichterfüllbarkeit sowie Rücknahme ausschließlich erzeugter Entscheidungen.
Die Harmonieausführung wird separat durch M3 geprüft. Kontextuelle Allophonie
und vollständige Wortprofile werden durch die eigene [M4-Suite](tests/profile_contracts.rs)
geprüft; die M2-Suite allein belegt sie nicht.
