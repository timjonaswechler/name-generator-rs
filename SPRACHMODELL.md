# Arbeitsdokument: Sprachmodell und Regelsystem

## Zweck und Verbindlichkeit

Dieses Dokument hält den gemeinsamen fachlichen Arbeitsstand fest: Welche Art
von Sprachgenerator wir wollen, welche Bereiche getrennt bleiben und welche
Regeln das Datenmodell ausdrücken können soll. Es ist eine Grundlage für die
weitere Besprechung, **keine pauschale Implementierungsfreigabe für alle Etappen**.
M2, M3, der begrenzte M4-Umfang und der erste endliche M5-Schnitt wurden
inzwischen zur Umsetzung freigegeben. Ihre Produktions-APIs und Grenzen stehen
in [M2_API.md](M2_API.md), [M3_API.md](M3_API.md), [M4_API.md](M4_API.md) und
[M5_API.md](M5_API.md). Weitere Entwurfsstufen werden nicht automatisch freigegeben.

Wir unterscheiden:

- **Festgehaltene Ziele und Leitplanken:** die Richtung des Projekts.
- **Arbeitsvorschläge:** mögliche Modellbausteine und Regelbeschreibungen.
- **Offene Entscheidungen:** noch keine festgelegten Parameter oder Standardregeln.

Der bereits angelegte Ordner `prototypes/phonology/` ist ein isoliertes Experiment,
keine freigegebene Designvorlage. Seine Lautauswahl, Harmonieklassen, Gewichte,
Längenbeschränkungen, Silbenzahlen und Seed-Einstellungen sind keine vereinbarten
Projektanforderungen. Zuerst werden Modell und Regeln besprochen; ein weiterer
Prototyp oder die Übernahme von Teilen benötigt eine anschließende Abstimmung.

Die [englische Roadmap](ROADMAP.md) beschreibt Projektetappen und den Stand der
Bibliothek. Dieses Arbeitsdokument erklärt die fachliche Entwurfsrichtung und
setzt keine Meilensteine auf „erledigt“.

## 1. Festgehaltene Ziele

- Ein IPA-basiertes Lautsystem für konstruierte Welten erzeugen, nicht beliebige
  IPA-Zeichen aneinanderreihen. Fiktive Laute außerhalb von IPA bleiben zunächst
  zurückgestellt.
- Anatomie begrenzt die körperlichen Möglichkeiten **innerhalb des Modells**.
  Eine Sprache wählt und organisiert daraus ihr eigenes Lautsystem. Dieselbe
  Anatomie soll mehrere unterschiedliche Sprachen ermöglichen.
- Zuerst ein zusammenhängendes Sprachprofil entwerfen, anschließend daraus
  Silben, Wörter und Namenskandidaten bilden. Nicht für jeden Namen ein neues
  unabhängiges Lautsystem zusammenwürfeln.
- Namen sind die erste Anwendung. Die Grundlage soll später auch Wortschatz,
  Wortbildung und Grammatik unterstützen.
- Keine Tabellen fertiger Namen als Ersatz für Sprachregeln verwenden. Kataloge
  von Lauten, Merkmalen und Schreibzuordnungen sind damit vereinbar; später
  erzeugten Wortschatz zu speichern ebenfalls.
- IPA, praktische Schreibung und menschliche Aussprechbarkeit unterscheiden.
  Lesbare Buchstaben allein machen eine Lautfolge nicht leicht aussprechbar.
- Länge, Betonung und Ton berücksichtigen, aber nicht miteinander oder mit
  Sonorität gleichsetzen.
- Anatomische Möglichkeit, regelkonforme Softwareausgabe, Natürlichkeit,
  Wohlklang und leichte Aussprache sind verschiedene Aussagen. Tests des
  Datenmodells belegen nicht automatisch die anderen Eigenschaften.

### Vereinbarter Rahmen

Das Projekt soll von einem übergeordneten System aufgenommen und zur
Sprachgenerierung verwendet werden. Der Ablauf setzt kein manuelles
Zusammenstellen jeder Sprache voraus. Die konkrete technische Einbindung und
der vollständige Parameterkatalog sind noch nicht festgelegt.

- **Einzige Pflichteingabe:** die vorgegebene Anatomie. Der Generator muss
  selbst keine Anatomie annehmen oder erzeugen.
- **Optionale sprachliche Beschreibung:** Sie darf vollständig fehlen, teilweise
  ausgefüllt oder bereits vollständig sein. Es wird nicht vorab zugeordnet,
  welche sprachlichen Eigenschaften das äußere System festlegen muss oder darf.
- **Einheitliche Verarbeitung:** Ohne sprachliche Angaben erzeugt der Generator
  das Profil selbst; teilweise vorhandene Angaben ergänzt er passend; eine
  vollständige gültige Beschreibung prüft er, ohne weitere zufällige
  Entwurfsentscheidungen treffen zu müssen. Diese Fälle sind keine vom Aufrufer
  auszuwählenden Modi.
- **Festgelegte Eigenschaften:** werden nicht erneut zufällig bestimmt oder
  stillschweigend überschrieben.
- **Abgeleitete Einschränkungen:** Anatomie, Festlegungen und bereits getroffene
  Entscheidungen begrenzen die weiteren Möglichkeiten. Ergibt sich daraus nur
  eine zulässige Möglichkeit, besteht dort kein zufälliger Wahlspielraum.
- **Freie Eigenschaften:** zwischen den verbleibenden zulässigen Alternativen
  wählt der Generator zufällig. Die Entscheidungen werden zu einem
  zusammenhängenden Profil abgestimmt, nicht unabhängig voneinander gewürfelt.
- **Ergebnis dieser ersten Stufe:** ein vollständiges, validiertes Sprachprofil
  im jeweils vereinbarten Umfang. Die spätere Wort- und Namensgenerierung
  verwendet dieses Profil; eine vollständige Grammatik ist damit noch nicht gemeint.

**Festlegungen begrenzen den Zufall; Zufall überschreibt keine Festlegungen.**
Sie können ihrerseits keine anatomische Unmöglichkeit aufheben. Unvereinbare
Vorgaben dürfen nicht durch eine ungültige Ausgabe oder unbemerkte Lockerung
verdeckt werden. Zu beschreiben sind die sprachlichen Eigenschaften und ihre
Abhängigkeiten sowie das Ableiten und Ergänzen fehlender Information – nicht
feste Zuständigkeiten zwischen dem Aufrufer und diesem Projekt.

Weiche Präferenzen und gewichtete Zufallswahl bleiben von Gültigkeitsregeln
getrennt. Für M5-Längen ist inzwischen eine begrenzte technische Familie
implementiert; weitere Entwurfspräferenzen und empirische Gewichte bleiben
offen. Eine manuelle Dreistufenauswahl pro Eigenschaft ist keine Voraussetzung.

Der [M1-Vertrag](M1_VERTRAG.md) konkretisiert fehlende und vorhandene Information,
Abhängigkeiten und Abnahmefälle. Im begrenzten [M2–M4-Umfang](M4_API.md) und für
die [M5-Längenprofile](M5_API.md) existiert inzwischen eine integrierte
Vervollständigungsoperation; eine unbegrenzte Solverzusage folgt daraus nicht.

## 2. Zwei verschiedene Entwurfsaufgaben

**Inventarbildung:** Welche Phoneme und Kontraste besitzt die Sprache?
Beispielsweise können gemeinsam verwendete Artikulationsorte und Lautserien
bevorzugt werden. Symmetrie ist dabei eine mögliche Präferenz, keine Pflicht.

**Phonotaktik:** Wie dürfen die ausgewählten Phoneme kombiniert werden?
Dazu gehören Silbenmuster, zugelassene Cluster, Positionen und Übergänge.
Sonorität hilft bei dieser Aufgabe; sie ersetzt nicht die Inventarauswahl.

Das Inventar bestimmt die Silbenregeln nicht vollständig. Zwei Sprachen können
ähnliche Inventare haben und dennoch unterschiedliche Lautfolgen erlauben.
Beide Entwurfsaufgaben müssen anschließend aufeinander abgestimmt werden.

Das [M2-Modell](M2_ENTWURF.md) konkretisiert die Inventarseite mit Identitäten,
Merkmalszuordnungen, Kontrastbereichen, Klassen und Beispielen. Dazu existiert
jetzt eine [Produktionsschicht](M2_API.md), die Anatomie-only-, partielle und
vollständige M2-Beschreibungen verarbeitet. Ihre Ausgabe bleibt ein vorläufiges
Inventar; Natürlichkeit und empirische Auswahlgewichte sind nicht nachgewiesen.
Der [M3-Entwurf](M3_ENTWURF.md) konkretisiert die Phonotaktikseite mit Rollen,
Regelbereichen, gezielten Ausnahmen und einem künstlichen Beispielregelset.
Dazu existiert jetzt eine [Produktionsschicht](M3_API.md) mit Vervollständigung,
Wortprüfung, Silbifizierung und M2-Rückkopplung. Die M4-Realisations- und
Prosodieregeln sowie die gemeinsame Profilabschlussprüfung sind inzwischen im
begrenzten Umfang von [M4](M4_API.md) angebunden. Der [M4-Entwurf](M4_ENTWURF.md)
erklärt die fachlichen Beispiele und weiterhin offenen Erweiterungen.

### Konzeptioneller Ablauf

```text
IPA-Lautkatalog + Anatomie
            ↓
anatomisch bewerteter Lautraum
            ↓
vorhandene Festlegungen + Zufallswahl freier Eigenschaften
            ↓
Phoneminventar + sprachliche Lautklassen
            ↓
Phonotaktik + Ausspracheprozesse + Prosodie + Schreibkonventionen
            ↓
validierte Sprachbeschreibung
            ↓
später: daraus Wörter und Namen erzeugen
```

Das ist eine fachliche Übersicht, kein festgelegter Ausführungsalgorithmus.
Insbesondere können Entscheidungen zum Inventar und zu seinen Regeln eine
gegenseitige Überprüfung erfordern.

## 3. Arbeitsvorschlag für die Modellbausteine

Die Bezeichnungen sind fachliche Platzhalter, keine beschlossenen Rust-Typen.

| Baustein | Aufgabe und Abgrenzung |
| --- | --- |
| Entwurfsauftrag | Vorgegebene Anatomie und eine optionale, beliebig weit ausgefüllte sprachliche Beschreibung; vorhandene Information erhalten und fehlende ergänzen. Getrennt vom fertigen validierten Sprachprofil. |
| Physischer Laut | IPA-Darstellung, artikulatorische Merkmale und Produktionsanforderungen; unabhängig von einer bestimmten Sprache. |
| Anatomisch bewerteter Lautraum | Mögliche, unmögliche und noch nicht unterstützte Fälle unterscheiden. Unbekanntes nicht stillschweigend als möglich behandeln. |
| Sprachliches Phonem | Sprachlokale Identität und Organisation bedeutungsunterscheidender Kontraste; mit kanonischer und gegebenenfalls kontextabhängiger Aussprache. Nicht mit einer globalen `SoundId` gleichsetzen. |
| Lautklasse | Mitglieder oder Auswahl über Merkmale; etwa Stopps, Liquide oder sprachspezifische Harmoniegruppen. Einzelne Phoneme müssen weiterhin direkt referenzierbar bleiben. |
| Phonotaktik | Silbenformen, Rollen, Klassenmuster, Positionsbeschränkungen und Regeln über Silbengrenzen hinweg. |
| Grundform-Längenprofil | Sprachspezifische harte Grenzen und relative Silbenzahlpräferenzen für zunächst unanalysierte M5-Grundformen; implementiert. Vollständige Wortmuster und spätere Wortbildung bleiben weiterer Umfang. |
| Sonoritätsprofil | Arbeitsrangfolge über Klassen und die darauf bezogenen Beschränkungen; kein absoluter Messwert an jedem IPA-Zeichen. |
| Ausspracheprozess | Bedingungen, Kontext und resultierende physische Laute beschreiben. Allophone werden nicht automatisch zu zusätzlichen Phonemen. |
| Prosodie | Dauer, Betonung und Ton mit sprachlichen Verwendungsregeln und anatomischen Fähigkeitsgrenzen. |
| Schreibkonvention | Bewusste Darstellung der sprachlichen Formen, getrennt von IPA und Ausspracheprozessen. Eine praktische Romanisierung ist noch keine kultureigene Schrift. |
| Entwurfspräferenzen und Auswahlhäufigkeiten | Den Entwurf beziehungsweise das spätere Ziehen von Formen steuern; nicht mit der Gültigkeit einer Sprachform vermischen. |

Viele Klassen lassen sich aus vorhandenen Lautmerkmalen vorschlagen. Andere
Zuordnungen sind sprachspezifisch: Ein phonetisch vorderer Vokal kann zum Beispiel
in einer bestimmten Sprache harmonisch neutral sein. Seine physische Definition
wird dadurch nicht geändert.

### Sprachliche Form und Ausgabe auseinanderhalten

```text
strukturierte Wortform: Phoneme + Silben + prosodische Angaben
    ├─ phonemische Darstellung → phonemische IPA
    ├─ Ausspracheprozesse → Oberflächenlaute → phonetische IPA
    └─ Schreibkonvention → praktische Romanisierung / Schreibung
```

Schreibung darf sich auf die zugrunde liegenden Phoneme beziehen, ohne jede
Aussprachevariante eigens auszuschreiben. Alle verwendeten physischen
Realisierungen müssen innerhalb des Anatomiemodells unterstützt sein.

## 4. Regelarten, die wir unterscheiden wollen

Die Beispiele erklären mögliche Regeln; sie sind **keine Standardvorgaben für
alle erzeugten Sprachen**.

| Regelart | Arbeitsbeispiel | Bedeutung |
| --- | --- | --- |
| Anatomische Grenze | Ein Laut benötigt bewegliche Lippen. | Harte Grenze innerhalb des definierten Fähigkeitsmodells. |
| Inventarpräferenz | Zusammengehörige Stoppserien bevorzugen. | Hilft beim Sprachentwurf; fehlende Gegenstücke sind nicht allgemein verboten. |
| Silben- und Positionsbeschränkung | Nur CV; oder Cluster nur aus Stopp + Liquid. | Legt fest, welche Formen eine konkrete Sprache erlaubt. |
| Sonoritätsbeschränkung | Im Anlaut zum Kern hin ansteigen. | Sprachlich festzulegende Beschränkung, nicht universelle Unaussprechbarkeit anderer Folgen. |
| Silbenübergreifende Beschränkung | Bestimmte Koda–Anlaut-Paare ausschließen. | Einzeln erlaubte Silben dürfen nicht ungeprüft kombiniert werden. |
| Harmonieregel | Harmonierende Vokale eines Bereichs gehören derselben Klasse an. | Benötigt Klassenzuordnung und Geltungsbereich; nicht bloß direkte Nachbarpaare. |
| Ausspracheprozess | Ein Nasal übernimmt vor bestimmten Stopps deren Artikulationsort. | Verändert eine Realisierung im Kontext, nicht automatisch das Phoneminventar. |
| Prosodische Regel | Bestimmte Längen zulassen oder eine Betonungsposition festlegen. | Organisiert prosodische Unterschiede und ihre Verteilung. |
| Auswahlhäufigkeit | CV häufiger als CCVC auswählen. | Unterscheidet häufige und seltene **erlaubte** Formen. |

Eine Entwurfspräferenz entscheidet nicht automatisch über die Gültigkeit eines
Wortes. Eine seltene Form ist nicht deshalb verboten. Umgekehrt dürfen hohe
Gewichte keine verbindlichen Beschränkungen oder anatomischen Grenzen umgehen.

## 5. Sonorität und die erinnerte „Tief–Hoch–Tief“-Regel

Die Beschreibung aus dem noch nicht identifizierten Video passt wahrscheinlich
zum **Sonoritätsprinzip**. Dass genau diese Videostelle gemeint war, ist nicht
bestätigt. Tonhöhe ist davon zu unterscheiden; aus Sonorität folgt kein allgemeines
Verbot wechselnder Tonhöhen.

Eine verbreitete, vereinfachte Arbeitsrangfolge lautet:

```text
niedrig                                                     hoch
Stopps < Frikative < Nasale < Liquide < Gleitlaute < Vokale
```

Im entsprechenden Silbenmodell liegt der lokale Gipfel am Kern. Davor steigt die
Sonorität, danach fällt sie, soweit Anlaut und Auslaut vorhanden sind. Eine offene
Silbe benötigt keinen abschließenden Abfall. Auch silbische Konsonanten können
einen Kern bilden. [Fachlicher Hintergrund: Sonority Sequencing Principle](https://www.cambridge.org/core/books/abs/syllable-in-optimality-theory/relative-harmony-of-sstop-onsets-obstruent-clusters-and-the-sonority-sequencing-principle/E12AC7921847644489201B7AF376493A), Einleitung.

```text
Schematische Folge /plan.ta/:

p ↗ l ↗ a ↘ n  |  t ↗ a
        Kern1         Kern2
```

| Beispiel | Was es für die Modellierung zeigt |
| --- | --- |
| `/plan/` | Passt zu einem strengen Anstieg zum Vokal mit anschließendem Abfall. |
| `/lpan/` als eine Silbe mit `/a/` als Kern | Ein Tal im Anlaut würde die strenge Beispielregel verletzen; keine allgemeine Aussage über körperliche Unmöglichkeit. |
| `/plan.ta/` | Mehrere Silben haben mehrere Kerne; kein einziger Sonoritätsberg für das ganze Wort. |
| Deutsch „Skat“, `/skaːt/` | Besondere `/s/`-Stopp-Muster zeigen die Grenzen einer ausnahmslosen Bergregel. |
| Schematisches `/kr̩k/` | Der lokale Gipfel kann ein silbischer Konsonant sein. |

**Noch offen:** konkrete Klasseneinteilung, Rangordnung, Gleichstände,
Mindestabstände, Verbindlichkeit und Behandlung besonderer Randmuster. Eine
Ausnahme soll gezielt beschrieben werden, nicht als Schalter „alle Regeln
ignorieren“. Die Sonoritätsskala ist kein neu festgelegtes biologisches Gesetz.

## 6. Welche Angaben eine Regelbeschreibung braucht

Als Arbeitsvorschlag soll für eine Regel nachvollziehbar sein:

1. **Regelart und Zweck:** Inventarentwurf, Gültigkeitsprüfung,
   Ausspracheprozess oder Auswahlhäufigkeit?
2. **Bezugsobjekte:** bestimmte Phoneme, Klassen oder Merkmale?
3. **Darstellungsebene:** zugrunde liegende phonemische Struktur oder
   phonetische Realisierung?
4. **Geltungsbereich und Kontext:** Anlaut, Kern, Auslaut, Silbe, Wort oder
   Grenze; gegebenenfalls vorhergehender/nachfolgender Laut und Richtung?
5. **Bedingung und Wirkung:** Was wird geprüft, bevorzugt oder verändert?
6. **Verbindlichkeit und Sonderfälle:** Welche Abweichungen sind erlaubt und
   auf welche konkrete Beschränkung beziehen sie sich?
7. **Zusammenspiel:** Wie werden Konflikte behandelt? Bei Ausspracheprozessen
   außerdem: in welcher Reihenfolge oder gleichzeitig auf welcher Eingabe?

Das ist noch kein Auftrag für eine universelle Regelsprache. Ob dafür konkrete
Regeltypen, deklarative Ausdrücke oder eine andere Darstellung geeignet sind,
entscheiden wir erst anhand eines überschaubaren Regelsets.

Jede besprochene Regel sollte ein erlaubtes Beispiel, einen Gegenfall und
gegebenenfalls einen Sonderfall erhalten. Ihre Begründung wird als belegtes
Sprachmuster, bewusste Gestaltungsentscheidung oder noch ungeprüfte Annahme
kenntlich gemacht.

## 7. Weitere Regeln, deren Ausgestaltung offen ist

### Silben und Positionen

- Anlaut und Auslaut können je nach Sprache verboten, optional oder erforderlich
  sein. Das bisherige Silbenmodell verlangt einen Kern.
- Festlegen, welche Klassen und Cluster in welcher Rolle und am Wortanfang,
  im Wortinneren oder am Wortende zulässig sind.
- Kernfolgen und Diphthonge nicht mit einer bloßen Zeichenanzahl verwechseln.
  Im technischen C/V-Schema bezeichnet `V` eine Nukleusposition; auch ein
  ausdrücklich silbischer Konsonant kann sie besetzen.
- Silbeninterne Regeln und Übergänge zwischen Silben getrennt prüfen. Ein
  Wort ist nicht automatisch gültig, weil seine Silben einzeln gültig sind.

### Grundformlängen

Als Richtung ist ein **Längenprofil pro Sprache** vereinbart, nicht eine neue
Längenpräferenz pro Name. Anatomie bleibt die einzige fachliche Pflichteingabe;
bekannte Längenangaben werden erhalten und fehlende passend ergänzt. Eine
häufige Länge ist keine Pflichtlänge, eine seltene Länge kein Verbot. Eine
vollständige Liste bevorzugter Längen schließt andere Längen nicht allein
durch deren Fehlen aus.

Der [M5-Entwurf](M5_ENTWURF.md#längenprofil-für-grundformen) erklärt die fachliche
Abgrenzung; die [API](M5_API.md) setzt inzwischen Silbenzahlpräferenzen,
verschachtelte Teilinformation und automatische Auswahl unter den tatsächlich
zulässigen Längen um. Es gibt keine versteckte globale Maximalzahl. Das gilt
zunächst für unanalysierte Grundformen, nicht pauschal für spätere Komposita
oder flektierte Wörter.

Einzelne Längengewichte und ein geometrischer Rest bilden die implementierte
technische Familie. Fehlende Restparameter werden deterministisch mit Skala 1
und Fortsetzungschance 1/2 ergänzt und im Profil gespeichert. Das ist keine
behauptete natürliche Längenverteilung; bekannte Parameter werden nicht ersetzt.
Eine ausdrücklich ausgeschlossene Auswahlmasse bleibt auch bei einer exakten
Anfrage ausgeschlossen, ohne das entsprechende M4-Wort sprachwidrig zu machen.
Vollständige Wortmuster, Silbenformgewichte und empirische Kalibrierung bleiben offen.

### Harmonie und Aussprache

- Welche Harmonieeigenschaften sind überhaupt Teil einer Sprache, etwa
  Vorder-/Hinterzungenlage, Rundung oder Zungenwurzelposition?
- Welche Phoneme harmonieren, welche sind transparent und welche blockieren
  beziehungsweise beginnen einen neuen Bereich?
- Wo endet der Geltungsbereich, besonders bei späteren Komposita oder Affixen?
- Welche kontextabhängigen Aussprachen gibt es, und auf welcher Ebene werden
  anschließend welche Beschränkungen geprüft?

Finnisch liefert ein Beispiel für vordere, aber harmonisch neutrale `/i, e/`.
Daraus folgt **keine** universelle Neutralität dieser Vokale und keine Beschränkung
auf kurze Aussprache. Klassen und Ausnahmen müssen für die jeweilige Sprache
beschrieben werden. Siehe Suomi et al., Abschnitt 6.1.2 in den Quellen.

### Prosodie und Schreibung

- Zulässige Dauerunterschiede gegebenenfalls pro Phonem, Klasse oder Position
  beschreiben, statt automatisch alle Vokale gleich zu behandeln.
- Länge nicht durch duplizierte physische Kataloglaute darstellen; ein langer
  Vokal belegt weiterhin einen Segmentplatz.
- Feste oder lexikalische Betonung, Nebenbetonung und erlaubte Tonkonturen
  sprachspezifisch organisieren. Sonorität gehört nicht in das Toninventar.
- Festlegen, welche Unterschiede die Romanisierung markiert. Nicht geschriebene
  prosodische Merkmale müssen eine ausdrückliche Konvention sein, kein stiller
  Informationsverlust.
- Die Entwicklung einer kultureigenen Schrift ist für erste Namen nicht nötig.
  Umfang und Zeitpunkt eines solchen Systems bleiben offen.

## 8. Anschluss an die vorhandene Bibliothek

[Lautkatalog und Merkmale](src/phonology.rs), [Anatomiebewertung](src/anatomy/production.rs),
[Phonotaktik](src/syllables.rs), [Prosodie](src/prosody.rs) und
[Schreibung](src/orthography.rs) bleiben verwendbare Grundlagen.

Das [Produktionsmodell](src/language.rs) führt das Inventar derzeit als
`SoundId`-Auswahl; seine Phonotaktik enthält konkrete Sequenzen. Eine eigenständige
sprachliche Phonem-/Klassenschicht und Regeln darüber sind davon zu unterscheiden.
[Die aktuellen Dauerregeln](src/prosody/rules.rs) trennen Vokale und Konsonanten,
aber noch keine individuellen phonemischen Längenbeschränkungen.

Die vorgesehene Erweiterung liegt deshalb vor allem **über dem physischen
Lautkatalog**. Sie bedeutet nicht, dass alle vorhandenen Lautdefinitionen neu
angelegt oder Prosodie und Anatomie zusammengeführt werden sollen. Konkrete
Rust-Typen, Schemaänderungen und ein Integrationsplan bleiben Gegenstand einer
späteren Entscheidung.

## 9. Nächste Besprechungsschritte

Der [Eingabe- und Ausgaberahmen](#vereinbarter-rahmen) ist festgehalten. Darauf
bauen die nächsten Entwurfsrunden auf. Der Verarbeitungsvertrag ist in
[M1](M1_VERTRAG.md) spezifiziert und im begrenzten [M2–M4-Umfang](M4_API.md)
inzwischen als integrierte Laufzeitoperation umgesetzt.

1. **M2 weiterverwenden:** die [Produktions-API](M2_API.md) liefert vorläufige
   Phoneme, Klassen und Kontraste. Bekannte Vorgaben bleiben intern erhalten;
   spätere Anforderungen dürfen nur erzeugte Entscheidungen erneut öffnen.
   Empirische Kalibrierung ist noch keine Eigenschaft dieses Samplers.
2. **M3 weiterverwenden:** die [Produktionsschicht](M3_API.md) ergänzt Regeln,
   prüft strukturierte Wörter und sucht fehlende Silbengrenzen. Die Fälle des
   Entwurfs sind als Vertragsprüfungen abgedeckt, keine universellen Standards.
3. **M4 weiterverwenden:** die [Produktionsschicht](M4_API.md) verbindet
   Kontextaussprache, Dauer, Prosodie und Schreibung mit gemeinsamen Wortzeugen.
   Ursprüngliche Angaben bleiben erhalten. Kaskaden und umfassendere Analysen
   werden dadurch nicht als bereits unterstützt ausgegeben.
4. **Endliches M5 weiterverwenden:** der [Sampler](M5_API.md) erzeugt auf einem
   festen Profil Wortformen und unterschiedliche Namensschreibungen. Verschiedene
   Wortpfade bleiben erhalten; ein Wortzeuge allein ist weiterhin kein Sampler.
5. **M5 weiterverwenden und ausbauen:** das Grundform-Längenprofil wird jetzt
   unter M1 vervollständigt und für automatische Auswahl ohne versteckte globale
   Maximalzahl verwendet. Weitere Wortmuster, Silbenformgewichte und die Bewertung
   für eine konkrete Lesergruppe bleiben abzustimmen; die technische Basis ist
   kein Natürlichkeitsnachweis.

Die konkreten technischen M2–M4-Politiken sind in ihren API-Referenzen
festgehalten, nicht als universelle Standardinventare oder empirische Gewichte.
M5 implementiert jetzt exakte/endliche Silbenanfragen, Eindeutigkeit nach
wirklicher Schreibung und nachvollziehbare Erschöpfungs-/Budgetdiagnosen.
Längenprofile, automatische Auswahl ohne Bereichsvorgabe und relative
Längengewichte sind jetzt Laufzeitverhalten im dokumentierten Umfang.
Weitergehende Formgewichte und empirische Verteilungen bleiben offen.
Es gibt keine neue Seed-Garantie oder versteckte Silbenzahlgrenze. Eine ungültige
Form darf nicht als erfolgreicher Ausweg erscheinen.

Eine erste [technische Ausgabeprüfung](M5_AUSGABEPRUEFUNG.md) mit konkreten
Profilen ist durchgeführt. Die Traversierung erzeugt nicht mehr zwangsläufig
zusammenhängende Präfixblöcke; es werden keine Abwechslungsquoten erzwungen.
Die automatisch erzeugte technische Schreibung zeigte dagegen weiterhin
auffällige Markerkollisionen. Empirische Kalibrierung und menschliche Bewertung
bleiben eigene Arbeit; Ziel-Lesergruppe und Aussprachehilfen sind noch zu
konkretisieren. PHOIBLE und WALS können Referenzen liefern, nicht unmittelbar
fertige, unverzerrte Wahrscheinlichkeitsregeln. Lautwandel, Wortbildung und Grammatik
benötigen später jeweils einen abgegrenzten Entwurf; sie sind hier nicht bereits
spezifiziert.

## 10. Quellen und Grenzen der bisherigen Recherche

### Fachliche Referenzen

- [Offizielles IPA-Chart](https://www.internationalphoneticassociation.org/content/ipa-chart):
  Lautnotation und Merkmale, kein Nachweis des Anatomiemodells.
- [Sonority Sequencing Principle und besondere Frikativ-Stopp-Muster](https://www.cambridge.org/core/books/abs/syllable-in-optimality-theory/relative-harmony-of-sstop-onsets-obstruent-clusters-and-the-sonority-sequencing-principle/E12AC7921847644489201B7AF376493A):
  geprüft wurde die Einleitung, nicht der vollständige Buchbeitrag.
- [Suomi, Toivanen & Ylitalo (2008): Finnish Sound Structure](https://oulurepo.oulu.fi/bitstream/handle/10024/36099/isbn978-951-42-8984-2.pdf?isAllowed=y&sequence=1),
  Abschnitt 6.1.2, S. 51–54: Klassen, Geltungsbereiche und Ausnahmen der Vokalharmonie.
- [WALS, Kapitel 12: Syllable Structure](https://wals.info/chapter/12),
  Abschnitte 2 und 4: Klassenbeschränkungen und Grenzen typologischer Zusammenhänge.
- [PHOIBLE FAQ](https://phoible.org/faq): Unterschiede zwischen Beschreibungen und
  Anforderungen an die Auswahl einer Datenstichprobe.

### Ergänzende Quellen zum Längenprofil

Der [M5-Quellenbezug](M5_ENTWURF.md#quellenbezug-und-grenzen) hält die geprüften
Lalűta-Wortbildungsregeln sowie die Dokumentationen von Gen und Lexifer fest.
Sie motivieren die Trennung von Grundformen, Wortbildung und Auswahlpräferenzen;
eine universelle Längenverteilung wurde daraus nicht nachgewiesen. Die
Werkzeuge wurden für diese Recherche nicht ausgeführt.

### Besprochene Videos

- [Lexis: Phonology](https://www.youtube.com/watch?v=-LxUDEa5gHg&t=1923s):
  Inventarentwurf ab 32:03, Symmetrie ab 36:54.
- [Paimaõ: Lalűta](https://www.youtube.com/watch?v=Vhq-41ICD3A&t=393s):
  kontextabhängige Aussprache und Lautkombinationen ab etwa 6:33.
- [K Klein: So I Invented Another Language…](https://www.youtube.com/watch?v=Ki1ChimXMCA):
  Sprachentwurf und historische Erklärungen für Inventareigenschaften.
- [K Klein: Vowel Harmony Is Very Interesting](https://www.youtube.com/watch?v=A6c3iQKIBwg):
  Harmonie ab 1:46, asymmetrische Systeme ab 8:03, neutrale Vokale ab 10:36.
- [Lexis: Orthography](https://www.youtube.com/watch?v=Y9pdLqjZAME):
  Korrektur Allophonie/Allomorphie ab 0:14, ungeschriebene Sprachen ab 1:50,
  Transkription ab 3:36 und Transliteration ab 5:52.
- [Paimaõ: My first conlang was uhhhh](https://www.youtube.com/watch?v=WK3FVKY3t0w):
  Neuansätze ab 4:08, Wortschatz ohne Herleitung ab 7:19 und Wortbildungsprobleme
  ab 14:07.

Die ursprünglichen drei Videos wurden anhand relevanter Transkriptstellen
bewertet. Bei den drei Zusatzvideos wurden die vollständigen englischen
Untertitel und 35 ausgewählte Videobilder geprüft, nicht eine lückenlose
audiovisuelle Sichtung durchgeführt. Automatische Transkripte können insbesondere
IPA-Symbole verwechseln; die finnischen Klassen wurden zusätzlich mit Grafik und
Buch abgeglichen. Die genaue Quelle der später erinnerten „Tief–Hoch–Tief“-Aussage
ist weiterhin offen.
