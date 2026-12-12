# M3 — Phonemische Silben und Phonotaktik

[`phonotactics`](src/phonotactics.rs) ergänzt M2 um strukturierte phonemische
Wörter, klassenbasierte Positionsregeln, Sonorität, Silbengrenzprüfungen und
transparente Harmonie mit explizitem Bereich. Leere, partielle und vollständige
Regelbeschreibungen verwenden dieselbe Vervollständigung, keine Aufrufermodi.

**Das M3-Ergebnis allein ist noch kein vollständiges Sprachprofil.** Die
[M4-Schicht](M4_API.md) ergänzt inzwischen Kontextrealisierung, Prosodie,
Schreibung und gemeinsamen Profilabschluss. [M5](M5_API.md) ergänzt inzwischen
endliches Wort-/Namenssampling; der M3-Zeuge allein ist kein Sampler. Ein M3-Wortzeuge ist keine empirische Natürlichkeitsbewertung.
Das Beispielregelset F aus [M3_ENTWURF.md](M3_ENTWURF.md) ist eine Testkonfiguration,
kein eingebauter Standard für alle Sprachen.

## Einstieg

Das [ausführbare Beispiel](examples/phonotactics.rs) benötigt als Domäneneingabe
nur Anatomie:

```sh
cargo run --locked --example phonotactics
cargo test --locked --test phonotactics_contracts
```

`PhonotacticDraft::default().complete(&anatomy)` verwendet die M2-Vervollständigung
mit dem eingebauten Katalog. `complete_with_inventory` übernimmt ein vorhandenes
M2-Inventar, einschließlich seiner intern erhaltenen ursprünglichen Angaben.
`complete_with_rng` akzeptiert zusätzlich Zufallsquelle und `PhonotacticOptions`.
So können vorhandene M2- und M3-Angaben gemeinsam berücksichtigt werden, ohne
eine Zuständigkeit pro Eigenschaft vorzugeben.

Konkrete Phonem-IDs in einer M3-Beschreibung werden bei der Anatomie-only-
Vervollständigung als bekannte Einheiten an M2 weitergegeben. Ihre Existenz bleibt
auch bei späterer Neuplanung erhalten. Eine ID ist keine phonetische Definition:
`PhonemeId("t")` legt für sich keine kanonische Aussprache `[t]` fest. Eine solche
Angabe gehört in den M2-Entwurf. Fehlende Klassendefinitionen im übergebenen
Inventar werden nicht aus Klassennamen wie „Stopps“ erraten.

## Daten und bekannte Information

| Bestandteil | Bedeutung |
| --- | --- |
| `PhonemicSegment` | Sprachqualifizierter `PhonemeRef` und optionale Dauer. `None` hält Dauer für M4 offen, statt normal implizit festzulegen. |
| `PhonemicSyllable` | Geordnete Anlaut-, Kern- und Kodafolgen. Einheiten sind Phoneme, keine IPA-Codepunkte oder physischen Katalogeinträge. |
| `Selector` | Einzelnes Phonem, vorhandene M2-Klasse oder alle Inventarphoneme. Klassenmitglieder werden aus dem jeweiligen M2-Inventar gelesen. |
| `PositionDraft` | Optionale Rollenpräsenz und optionale Liste nichtleerer Klassen-/Phonemfolgen. Fehlende Angaben werden ergänzt. Eine ausdrücklich leere Auswahl einer erforderlichen Rolle ist ein Konflikt. |
| `PositionPattern` | Eine feste Folge von Selektoren und ihr Anker. Jeder Selektor belegt eine phonemische Position. Leere Ränder gehören in die Rollenpräsenz, nicht in leere Muster. |
| `SyllableShape` | Gemeinsame Anlaut-/Kern-/Kodagrößen. Ein Affrikatenphonem oder ein lang verwendetes Phonem wird nicht deshalb zu zwei Positionen. |
| Regelkollektionen | `None` ist offen; `Some([])` legt ausdrücklich keine Regeln dieser Art fest. Gegebene Regeln werden nicht durch generierte ersetzt. |
| `PhonemicWord` | Unveränderliches, gegen M3 geprüftes Ergebnis mit verbleibenden M4-Abhängigkeiten; nicht direkt deserialisierbar. |

Die M3-Entwurfsstrukturen weisen unbekannte JSON-Regelfelder zurück. Beispielsweise
werden unmodellierte Blockiereigenschaften nicht stillschweigend ignoriert.
Eine vollständige Momentaufnahme entsteht über `model.rules().to_draft()`;
zusammen mit dem M2-Entwurf wird sie beim Wiederaufbau erneut geprüft.

## Bereiche und Zusammenspiel

Alle anwendbaren verbindlichen Bedingungen gelten gemeinsam. Eine passende
Position oder Ausnahme ist kein vorzeitiges „Wort gültig“.

- **Anker:** Wortanfang/-ende betreffen den tatsächlichen Wortumfang; erste/letzte
  Silbe sind eigene Anker. Ein Kern hinter einem Anlaut ist nicht wortinitial.
- **Sonorität:** Tabellen beziehen sich auf Phoneme. Strenge Ordnung oder erlaubte
  Plateaus sind pro Rand festlegbar. Geprüft werden Anlaut→erster Kernbestandteil
  und letzter Kernbestandteil→Koda, je Silbe neu. Die innere Organisation eines
  mehrteiligen Kerns wird dadurch nicht zu einer universellen Bergregel.
- **Ränge:** Explizite Ranggruppen müssen für verwendete Phoneme eindeutig sein;
  widersprechende Überschneidungen sind keine Zufallsentscheidung. Eine gelieferte
  Tabelle muss die für ihre aktiven Prüfungen benötigten Phoneme abdecken.
- **Ausnahmen:** gelten nur für passende Vergleiche innerhalb des angegebenen
  Randes und unter ihrem Anker. Sie setzen weder Kernprüfung noch Form,
  Grenzregeln oder Harmonie außer Kraft.
- **Grenzen:** `SyllableEdge` prüft die tatsächlichen Nachbarn an einer Silbengrenze
  auch bei leeren Rändern. `CodaOnset` ist absichtlich enger und verlangt beide
  Ränder. Wortgrenzen entstehen nicht durch Umdeuten einer inneren Silbengrenze.
- **Harmonie:** explizite Gruppen und transparente neutrale Einheiten werden
  über Kernfolgen geprüft. Der erste nichtneutrale Teilnehmer bestimmt die Gruppe;
  ein Neutralvokal setzt sie nicht zurück. Neutral am Anfang und rein neutrale
  Wörter sind erlaubt. `Word` trägt die Information über Silben hinweg,
  `Syllable` setzt sie an jeder Silbe zurück. Neue Wörter starten stets neu.

Überlappende allgemeine M2-Klassen bleiben zulässig. Eine konkrete Harmonieregel
muss ihre betroffenen Kernphoneme dagegen eindeutig klassifizieren. Fehlt bei der
Vervollständigung nur ihre neutrale Menge, wird die nicht von den deklarierten
Gruppen erfasste Kernmenge als transparente Ergänzung verwendet — nicht etwa
jeder physisch vordere Vokal als neutral eingestuft.

## Vervollständigungspolitik

Die [Vervollständigung](src/phonotactics/complete.rs) verwendet einen begrenzten,
explorativen Kandidatenraum, keine kalibrierte Natursprachverteilung:

1. Unbekannte Ränder erhalten passende Präsenz- und Klassenmusterkandidaten aus
   M2. Ohne vorgegebene Längen erzeugt diese Basispolitik einstellige Muster;
   ausdrücklich vorgegebene mehrstellige Folgen und Formen sind unterstützt.
   Daraus folgt keine allgemeine Cluster- oder Silbenzahlgrenze.
2. Fehlende gemeinsame Formen werden aus den verträglichen Rollenlängen
   abgeleitet. Vorgegebene Formen werden erhalten.
3. Unbekannte Sonoritätsverwendung kann entfallen oder eine generierte
   kanonische Ranghypothese mit strenger beziehungsweise plateauzulassender
   Prüfung erhalten. Diese Hypothese ist kein universelles Gesetz. Bei
   mehrteiligen kanonischen Realisierungen benötigt eine verlangte Rangtabelle
   explizite Angaben.
4. Sind nur Ausnahmen offen, werden zusätzlich gezielte Kandidaten aus bereits
   deklarierten Randmustern betrachtet. Es gibt keine globale `/s/`-Sonderregel.
   Eine ausdrücklich bekannte Ausnahmeliste bleibt unverändert.
5. Fehlende Grenzregeln können leer bleiben oder eine Wiederholungsgrenze
   ausschließen. Fehlende Harmonie kann entfallen oder vorhandene sprachliche
   M2-Merkmalsgruppen in einen angegebenen Bereich übernehmen. Es werden weder
   feste Vokalbestände noch Neutralvokale oder Häufigkeitsgewichte vorgegeben.
6. Eine Kombination wird erst mit einem gegen alle M3-Regeln geprüften Wortzeugen
   übernommen. Scheitert sie, können andere generierte Kombinationen und
   unterstützte M2-Rückkopplungen versucht werden.

Die Beispiele des Entwurfs und die früheren Prototypgewichte sind keine
Vorgaben dieser Auswahlpolitik. Weitere linguistische Präferenzen, alternative
Sonoritätsanalysen und empirische Kalibrierung bleiben offen.

## Suche und Silbifizierung

Die [Suche](src/phonotactics/search.rs) unterscheidet zwei Fragen:

- `find_word(WordQuery::Any, budget)` sucht einen beliebigen M3-Wortzeugen.
  Der Fortsetzungszustand besteht aus linker Grenzinformation, Harmoniegedächtnis
  und Anfangskontext. Gleiche Zustände werden nicht unbegrenzt erneut verfolgt.
  Es gibt keine versteckte maximale Wort- oder Silbenzahl.
- `find_word(WordQuery::Syllables(n), budget)` prüft eine konkrete endliche
  Längenfrage. Kein Treffer für diese Frage widerlegt nicht die Sprache; ein
  erlaubtes Einsilbenwort kann trotz fehlender Zweisilbenwörter bestehen.

`syllabify(segments, budget)` sucht Grenzen für eine **unveränderte** Phonemfolge.
IDs, Reihenfolge und vorhandene Dauern bleiben erhalten. Bereits strukturierte
Eingabe geht dagegen in `validate_word`; eine ungültige vorgegebene Grenze wird
nicht heimlich durch eine andere ersetzt.

Die Suche ist ein Realisierbarkeitsnachweis, kein zufälliger M5-Wort- oder
Namenssampler. `PhonotacticOptions.search_budget` begrenzt M3-Arbeitsschritte;
`inventory_options` begrenzt M2 separat. `None` setzt keinen willkürlichen
numerischen Standarddeckel. Die endlichen Räume können dennoch groß sein;
für nichtvertrauenswürdige oder große Anfragen ist ein Budget sinnvoll.

## Rückkopplung, Diagnosen und M4

Ursprüngliche Angaben bleiben intern erhalten: `input_facts()` zeigt den
M3-Ausgangsentwurf. `reconsider_with_rng` verwendet ihn erneut, statt das letzte
Ergebnis als unveränderliche Vorgabe zu behandeln. Die M2-Rückkopplung kann
nichtleere Klassen oder konkrete Rollenrealisierungen verlangen. Benannte
Phoneme aus M3-Referenzen bleiben dabei gebunden. Einzeln nachweislich
widersprüchliche M2-Reparaturen werden nicht in ihren Obermengen erneut ausprobiert.
Das ist kein universeller gemeinsamer IPA-/Regel-SAT-Solver.

| Diagnose | Aussage |
| --- | --- |
| `InvalidAnatomy` | M0 meldet eine widersprüchliche Anatomie. Reduzierte, aber konsistente Anatomie ist davon verschieden. |
| `Conflict` | Konkrete Angaben oder Prüfbedingungen widersprechen sich; der Pfad benennt die betroffene Stelle. |
| `Unsupported` | Eine benötigte Klasse, Rangangabe oder Bewertung fehlt im unterstützten Modell. |
| `SearchExhausted` | Budget oder unterstützte Ergänzungs-/Rückkopplungssuche beendet; andere mögliche M2/M3-Ergänzungen sind nicht widerlegt. |
| `NoCompletion` | Im fixierten endlichen M3-Fortsetzungsraum existiert kein Wort für die konkrete Frage. Keine Aussage über alle denkbaren Sprachen. |

Unentschiedene Realisierungen sind weder automatisch erlaubt noch bewiesen
unmöglich: Ein M3-Wort kann deshalb explizite `Realization`-/`Core`-Abhängigkeiten
tragen. Sind alle physischen Kandidaten abschließend nichtsilbisch, kann ein Kern
nicht erfolgreich geprüft werden. Mindestens eine mögliche physische Kern-
realisierung beweist umgekehrt noch keine passende M4-Kontextregel.

Kontextrealisierung ohne Kaskaden, Dauerlizenzen der Sprache, Betonung,
Ton und Schreibung übernimmt die [M4-Schicht](M4_API.md).
`PhonemicWord.dependencies()` hält die außerhalb von M3 nötige Arbeit sichtbar;
`None` bei einer Segmentdauer wird nicht nachträglich als normal behauptet. Der bisherige SoundId-basierte `LanguageProfile`-Pfad bleibt separat.

Die [28 neuen Vertragsprüfungen](tests/phonotactics_contracts.rs) setzen die
M3-01–M3-11-Fälle und zusätzliche Identitäts-, Quellen-, Budget-, Parser- und
Rückkopplungsfälle um. Sie prüfen Softwareverhalten, keine physiologische
Genauigkeit, Natürlichkeit oder leichte Aussprache.
