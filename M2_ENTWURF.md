# M2 — Phoneme, Lautklassen und Inventarbildung

**Status: M2-Produktionsschicht im dokumentierten Umfang implementiert;
M3 und die begrenzte M4-Basis sind angebunden; empirische Kalibrierung bleibt offen.**

Dieses Dokument konkretisiert den [M2-Meilenstein](ROADMAP.md#m2-coherent-phoneme-inventory-and-language-specific-classes)
unter dem [M1-Vertrag](M1_VERTRAG.md). Nach ausdrücklicher Umsetzungsfreigabe
existiert dafür eine Produktionsschicht. Die konkrete API und ihre Grenzen
stehen in [M2_API.md](M2_API.md). Die folgenden fachlichen Leitplanken bleiben
von neuen Modellvorschlägen und geprüften Quellen getrennt.

## 1. Ausgangspunkt

Bereits festgehalten sind:

- Anatomie ist die einzige Pflichteingabe. Sprachliche Information darf fehlen,
  teilweise vorhanden oder vollständig sein; der Generator erhält vorhandene
  Information und ergänzt nur offene Entscheidungen.
- Physische Laute, sprachliche Phoneme und kontextabhängige Realisierungen sind
  verschiedene Objekte. Jedes physische Ergebnis muss durch M0 gedeckt sein.
- Kontraste und Serien dürfen die Auswahl organisieren. Sie erzwingen keine
  universelle Symmetrie, Vokalzahl oder Inventargröße.
- Phonotaktik, Ausspracheprozesse und Prosodie können Rückmeldung an die
  Inventarbildung geben. Vorläufig erzeugte Entscheidungen sind revidierbar;
  vorgegebene Information wird dadurch nicht verhandelbar.

**Arbeitsvorschlag:** Die Auswahl organisiert sprachliche Unterscheidungen und
zugehörige Einheiten gemeinsam. Sie würfelt weder jedes IPA-Zeichen unabhängig
noch einen Satz globaler Kontrastschalter unabhängig vom Inventar.

## 2. Vorgeschlagene Datenbeziehungen

Die folgenden Bezeichnungen sind fachliche Platzhalter, keine Typdefinitionen.

| Objekt | Benötigte Information | Abgrenzung |
| --- | --- | --- |
| Physischer Laut | Globale `SoundId`, IPA und physische Merkmale aus dem Katalog. | Beschreibt eine mögliche Realisierung, nicht ihre sprachliche Funktion. |
| Sprachliches Phonem | Sprachlokale Identität, beabsichtigte Unterscheidungen und Verweise auf seine Realisationsbeschreibung. | Die Identität hängt weder am IPA-Text noch unmittelbar an einer `SoundId`. |
| Kontrastbeschreibung | Welche Einheiten sich in welcher sprachlich relevanten Eigenschaft unterscheiden; etwa Stimmhaftigkeit innerhalb eines Stoppteilsystems. | Kein globaler Schalter, der alle Konsonanten zu Paaren verpflichtet. |
| Sprachliche Lautklasse | Sprachlokale Identität sowie eindeutig beschriebene Mitglieder oder ein Auswahlkriterium. | Eine Gruppe von Phonemen; nicht automatisch eine Gruppe aller ähnlich aussehenden Kataloglaute. |
| Vorläufiges Inventar | Die gewählten Phoneme, ihre Beziehungen und noch offene Abhängigkeiten zu M3–M4. | Nicht bloß eine Teilmenge globaler Laut-IDs und noch kein vollständiges Sprachprofil. |

### Konkreterer Darstellungsrahmen

Als erster Schema-Vorschlag werden folgende Beziehungen getrennt:

| Bestandteil | Inhalt und Invariante |
| --- | --- |
| Phonemreferenz | Sprachkontext und darin eindeutige lokale ID. Ein Anzeigename ist keine Identität. |
| Sprachliche Eigenschaft | Lokale Eigenschafts-ID und definierter Wertebereich; gegebenenfalls ein begründeter Bezug auf physische Merkmale. Keine automatisch übernommene universelle Merkmalsliste. |
| Eigenschaftszuordnung | Bezug auf Phonem, Eigenschaft und Wert. Eine noch unbekannte Zuordnung ist kein negativer Wert. |
| Kontrastbereich | Die betroffenen Einheiten und die unterscheidende Eigenschaft. Ein als vorhanden beschriebener Kontrast benötigt dort mindestens zwei unterschiedene Werte, nicht sämtliche Kombinationen mit anderen Eigenschaften. |
| Klassendefinition | Eine nachvollziehbare Mengendefinition über Phoneme. Eine daraus abgeleitete Mitgliederliste ist keine zweite unabhängige Quelle. |
| Realisationsverweis | Bezug auf die kanonische Beschreibung und auf kontextabhängige Beschreibungen in M4; deren physische Bestandteile verweisen auf M0-geprüfte Laute. |

Beispielsweise kann ein Stimmhaftigkeitskontrast die Einheiten `/p b t d/`
betreffen, mit den Zuordnungen `/p t/` → stimmlos und `/b d/` → stimmhaft.
Daraus entsteht kein Anspruch auf eine parallele Zuordnung für alle Frikative
oder Sonoranten. Die physischen Eigenschaften einer konkreten Aussprache und
diese sprachlichen Zuordnungen bleiben getrennt: Eine kontextuelle Entstimmung
kann einen Kontrast im betreffenden Kontext neutralisieren, ohne die Phoneme
im gesamten Inventar zusammenzulegen.

Die Mengen- und Beziehungsangaben dürfen während der Vervollständigung noch
Lücken haben. Widersprechen vorgegebene Beziehungen später vollständig bekannten
Einheiten oder Werten, gilt M1s Konfliktbehandlung; der Generator darf nicht eine
der Angaben durch eine passendere Kopie ersetzen. Dieser Darstellungsrahmen ist
kein zusätzlicher vom Aufrufer auszufüllender Konfigurationskatalog.

### Identität und Realisierung

Ein `/n/` in Sprache A und ein `/n/` in Sprache B sind unterschiedliche sprachliche
Einheiten, auch wenn beide kanonisch auf denselben Kataloglaut `[n]` verweisen.
Umgekehrt kann eine Einheit mehrere Realisierungen haben. Phonemische Symbole
stehen hier in `/…/`, physische Realisierungen in `[…]`.

Eine kanonische Referenz ist im einfachen Fall ein Kataloglaut. Sie darf jedoch
nicht bereits festlegen, dass die gesamte spätere Aussprache durch genau eine
`SoundId` beschrieben ist. Realisationsbedingungen, gegebenenfalls Folgen und
prosodische Angaben gehören in die Abstimmung mit M4. Eine zweite Dauerstufe
bekommt insbesondere nicht allein deshalb einen neuen physischen Katalogeintrag.

Aus zwei verschiedenen sprachlichen IDs folgt noch kein nachgewiesener
Kontrast. Ebenso beweist eine gemeinsame kanonische Realisierung nicht, dass
zwei Einheiten zusammengelegt werden dürfen: Unterschiede können an anderem
Kontext oder anderem Regelverhalten sichtbar werden. Ungeklärte Fälle bleiben
als Abhängigkeit zur Realisationsbeschreibung sichtbar.

Für konstruierte Sprachen beschreibt das Inventarmodell **beabsichtigte**
Unterscheidungen. Es braucht keinen vorab erzeugten Wortschatz, aus dem es erst
Phoneme erschließt. Das ist keine empirische Phonemanalyse einer Natursprache.

### Merkmale und Klassen

Physische Merkmale bleiben am Kataloglaut. Daraus lassen sich Klassen
vorschlagen; ob eine Eigenschaft sprachlich unterscheidend oder für eine Regel
aktiv ist, folgt nicht allein aus ihrer phonetischen Existenz.

Beispielsweise kann `/i/` zugleich zur Klasse kanonisch vorderer Vokale und zur
sprachlichen Harmonieklasse „neutral“ gehören. Es wird dadurch nicht physisch
zentral. „Neutral“ legt für sich auch noch nicht fest, ob der Vokal transparent
oder blockierend wirkt; das ist eine Regelentscheidung in M3.

Klassen dürfen sich überlappen. Ihre Namen erzeugen keine Mitgliedschaft.
Bei einem vollständigen Auswahlkriterium wird die gesamte passende Menge im
betreffenden Inventar abgeleitet. Unbekannte Mitgliedschaft wird nicht als
Nichtmitgliedschaft behandelt. Nicht jede technische Regelgruppe wird als
phonologisch **natürliche Klasse** bezeichnet; dieser Begriff verlangt eine
Merkmalsbegründung, nicht nur einen gemeinsamen Namen [Q4].

Als Datenbasis dienen die Phonemdefinitionen und sprachlichen Zuordnungen.
Daraus ableitbare Kontrastübersichten und Klassenlisten sollen berechnete
Sichten sein, keine unabhängig gepflegten widersprüchlichen Kopien. Gibt die
Eingabe nur eine solche Beziehung vor, bleibt sie eine zu erfüllende Information;
der Generator ergänzt die noch fehlenden Einheiten oder Zuordnungen passend.
Die konkrete Darstellung partieller Sammlungen bleibt eine Entwurfsentscheidung.

## 3. Auswahl und Abhängigkeiten

Der anatomische Lautraum und die sprachlichen Kandidaten werden getrennt geführt:

```text
Katalog + vorgegebene Anatomie
          ↓
M0-bewerteter physischer Lautraum P
          ├── Kandidaten für kanonische Realisierungen
          │           ↓
          │   Phoneme + Kontraste + sprachliche Klassen
          │           ↕
          │   Silben-, Realisations- und Prosodieanforderungen
          │           ↓
          │   vorläufig abgestimmtes Inventar
          └── weiterhin verfügbare Kandidaten für Allophone
```

Für die Auswahl bezeichnet `P` nur die als `Possible` bewerteten Laute. Andere
Bewertungen bleiben für Diagnosen erhalten. Das Entfernen eines
**Phonemkandidaten** entfernt keinen physisch möglichen Laut aus `P`.
Ausspracheprozesse dürfen später auf andere unterstützte Laute in `P` zugreifen,
ohne diese automatisch zu selbständigen Phonemen zu machen. `Impossible` und
`Unsupported` werden nicht als verfügbare Ausgaben behandelt. Das Diagramm ist
kein unumkehrbarer Ausführungsplan.

| Entscheidung | Benötigte Information | Konsequenz und Rückmeldung |
| --- | --- | --- |
| Physische Kandidaten bewerten | M0, Katalog und Anatomie. | Sprachliche Präferenzen können keine unmögliche oder nicht unterstützte Realisierung freigeben. |
| Kontraste und Einheiten gemeinsam ergänzen | Vorhandene sprachliche Fakten und passende physische Kandidaten. | Unterscheidungen werden innerhalb relevanter Teilbereiche organisiert; kein automatisches Kreuzprodukt aller Merkmale. |
| Serien und Lücken beurteilen | Gewählte Einheiten und betroffene Kontraste. | Wiederverwendete Unterscheidungen können bevorzugt werden; ein fehlendes Gegenstück ist ohne konkrete Sprachregel kein Widerspruch. |
| Sprachliche Klassen ergänzen | Phoneme, Merkmalskriterien und bekannte Regelzuordnungen. | Physische Beschreibungen werden nicht verändert, um eine Harmonie- oder andere Regelgruppe zu erhalten. |
| Verwendbarkeit rückkoppeln | Bekannte Silbenrollen, Realisierungen und Prosodiebedingungen aus M3–M4. | Unpassende erzeugte Entscheidungen revidieren; fehlende Information nicht voreilig als Unmöglichkeit auslegen. |
| Inventar übergeben | Erhaltene Eingabe, ergänzte Einheiten und dokumentierte Restabhängigkeiten. | Noch offene Realisations- oder Kernfragen verhindern die Behauptung eines vollständigen validierten Profils. |

**Umgesetzte technische Auswahl:** Die Produktionsschicht wählt Familien und
Teilserien und ergänzt dazu passende Kontrastbeschreibungen; Einzelheiten und
Suchgrenzen sind in [M2_API.md](M2_API.md) festgehalten. Die Auswahl ist keine
empirisch kalibrierte Natursprachverteilung. Merkmalswiederverwendung ist durch
die Forschung motivierbar [Q1], aber keine Pflicht zur maximalen Symmetrie.
Menschliche Vergleichsdaten [Q2, Q3] liefern keine ungeprüften harten Grenzen
für fiktive Anatomien. Weitergehende Auswahlpräferenzen bleiben eigene Arbeit.

## 4. Durchgearbeitetes Beispiel

Für diesen künstlichen Beispielausschnitt sei durch M0 geprüft, dass die
benötigten Realisierungen `[p b t d k ɡ s m n ŋ a i u]` möglich sind. Das ist
weder ein Standardlautraum noch das vollständige Inventar einer Referenzsprache.

| Kandidat | Phoneme | Beobachtung auf Inventarebene |
| --- | --- | --- |
| A | `/p t k s m n a i u/` | Kein Stimmhaftigkeitsgegensatz innerhalb der Stopps. Das verbietet nicht allgemein stimmhafte Realisierungen. |
| B | `/p b t d k ɡ s m n a i u/` | Stimmhaftigkeit unterscheidet mehrere Stopppaare; daraus folgt kein benötigtes `/z/` neben `/s/`. |
| C | `/p b t d k s m n a i u/` | Die Stoppserie hat eine Lücke. Ohne weitere Vorgabe ist das kein allgemeiner Gültigkeitsfehler und erzwingt kein `/ɡ/`. |

Diese Listen sind von Hand gebildete **Inventarkandidaten**, keine ausgeführten
Generatorausgaben oder bereits validierten vollständigen Sprachprofile. Ohne
weitere Einschränkungen sollen unterschiedliche solche Entwürfe möglich bleiben;
es wird keine Häufigkeit für A, B oder C festgelegt.

Ergänzt man für A ausdrücklich eine Nasalassimilation vor `/k/`, kann `/n/`
dort als `[ŋ]` realisiert werden. Unter zusätzlich passenden Silbenregeln wäre
etwa `/an.ka/` → `[aŋ.ka]` ein erklärendes Beispiel. Dafür gilt:

- `/n/` behält seine sprachliche Identität.
- `[ŋ]` benötigt eine eigene unterstützte physische Definition.
- Das Inventar erhält dadurch nicht automatisch ein zusätzliches Phonem `/ŋ/`.
- Die Zulässigkeit der Folge und die Prozessbeschreibung werden erst durch
  M3 beziehungsweise M4 festgelegt, nicht durch diese Inventarliste.

## 5. Prüffälle für den Entwurf

Die Soll-Ergebnisse folgen aus den genannten Leitplanken und den von Hand
festgelegten Beispielen, nicht aus Ausgaben des alten Prototyps. Die M2-Anteile
werden inzwischen durch [26 Vertragsprüfungen](tests/phoneme_inventory_contracts.rs)
abgedeckt. Die konkrete Ausführung kontextueller Prozesse und vollständiger
Sprachprofile bleibt M3/M4-Arbeit. Die allgemeinen Fälle für fehlende
Information, Widersprüche und Suchabbruch stehen bereits in M1.

| Fall | Gezieltes Beispiel und Soll-Ergebnis | Dadurch erkennbarer Fehler |
| --- | --- | --- |
| M2-01 | Bei unveränderter passender Anatomie und ohne zusätzliche Einschränkung lassen sich unterschiedliche Inventarkandidaten wie A und B zulassen. Der physische Lautraum bleibt derselbe. | Anatomischen Lautraum mit einer einzigen fest verdrahteten Sprache gleichsetzen. |
| M2-02 | B besitzt Stimmhaftigkeitskontraste bei Stopps, ohne deshalb `/z/` als Gegenstück zu `/s/` zu benötigen. | Einen Kontrast global auf alle Lautarten ausrollen. |
| M2-03 | Ist C als vollständiges Phoneminventar angegeben, bleibt die Lücke bestehen; `/ɡ/` wird nicht aus Symmetriegründen hinzugefügt. | Eine Präferenz wie eine verbindliche Regel behandeln. |
| M2-04 | Im Assimilationsbeispiel bleibt `/n/` dasselbe Phonem und `[ŋ]` ein zusätzlich genutzter physischer Laut, nicht automatisch ein zusätzliches Phonem. | Phoneme und Realisierungen mit derselben ID-Menge modellieren. |
| M2-05 | Ein kanonisch vorderes `/i/` kann ausdrücklich harmonisch neutral sein. Seine physischen Merkmale bleiben unverändert. | Harmoniegruppen ausschließlich aus der Zungenposition ableiten oder dafür den Katalog verändern. |
| M2-06 | Eine verbindlich verlangte `[b]`-Realisierung bei Anatomie ohne erforderlichen Lippenverschluss wird diagnostiziert, nicht durch `[d]` ersetzt. | Anatomische Grenzen umgehen oder vorhandene Angaben stillschweigend ändern. |
| M2-07 | Eine ausdrücklich als ein Phonem angelegte Affrikate und eine ausdrücklich angelegte Folge zweier Phoneme behalten ihre unterschiedliche Einheitenstruktur, unabhängig von der Zahl ihrer IPA-Codepunkte [Q3]. | Phoneme durch Zerlegen des IPA-Texts bestimmen. |
| M2-08 | Stehen alle Einheiten und Realisierungen abschließend fest und erlaubt keine einen von M3 verlangten Silbenkern, darf kein vollständiges Profil erfolgreich werden. Sind die betroffenen Entscheidungen noch offen, wird die Abhängigkeit weiterbearbeitet statt voreilig Unmöglichkeit zu behaupten. | Nur eine nichtleere ID-Liste prüfen oder fehlende Angaben als Verbote behandeln. |
| M2-09 | Werden unterschiedliche Dauern desselben physischen Lauts verwendet, bleibt dessen Katalogidentität erhalten. Ihre phonologische Organisation wird mit M4 abgestimmt. | Für jede Dauer einen neuen physischen Laut einführen. |

M2-01 prüft zunächst die Zulässigkeit verschiedener Ergebnisse. Der spätere
Generator muss zusätzlich zeigen, dass seine Auswahl tatsächlich verschiedene
zulässige Alternativen erreichen kann; dafür gilt M1s kontrollierter Auswahlfall
C13. Eine Liste zulässiger Beispiele allein beweist keinen funktionierenden
Sampler.

## 6. Produktionsumsetzung und verbleibende Übergabe

Das [physische Lautmodell](src/phonology/phonemes.rs) und das bisherige
[LanguageInventory](src/phonology/builder.rs) bleiben erhalten. Daneben stellt
[`phonology::system`](src/phonology/system.rs) jetzt die unabhängige M2-Schicht
bereit: sprachlokale Phoneme, kanonische und zusätzliche physische Beschreibungen,
endliche sprachliche Merkmale, bereichsbezogene Kontraste und berechnete Klassen.
Der [Vervollständiger](src/phonology/system/complete.rs) erhält bekannte Fakten,
prüft Anatomie und Beziehungen und ergänzt offene Zuordnungen. Der
[Sampler](src/phonology/system/sample.rs) arbeitet mit möglichen Lautfamilien,
nicht mit Tabellen fertiger Namen oder den alten Prototypparametern.

`reconsider_with_rng` hält die ursprünglichen Vorgaben intern fest und lässt
nur erzeugte Entscheidungen erneut bestimmen. `to_draft()` kann die fertigen
M2-Entscheidungen dagegen ausdrücklich als neue vollständige Angaben einfrieren.
Der M0-Lautraum bleibt in beiden Fällen getrennt vom Phoneminventar.

Die [API-Referenz](M2_API.md) erklärt Eingabesemantik, Auswahlpolitik,
Suchdiagnosen und Grenzen; das [Cargo-Beispiel](examples/phonology.rs) erzeugt
ein vorläufiges Inventar aus Anatomie allein. Die neuen Tests belegen
Softwareverhalten, keine physiologische Genauigkeit oder Natürlichkeit.

Phonemische Wortformen, Silbenregeln und Rückkopplung sind inzwischen in
[M3](M3_API.md) angebunden. [M4](M4_API.md) verbindet Kontextrealisierung,
spracheigene Dauerlizenzen, Prosodie und Schreibung zu einem geprüften Profil.
Ein M2-Ergebnis allein bleibt vorläufig und gibt seine Abhängigkeiten mit;
es wird nicht als vollständiges Profil ausgegeben.
Empirische Gewichte und weitergehende Auswahlregeln sind nicht kalibriert.

## 7. Geprüfte Quellen und Grenzen

Abruf und Prüfung: **2026-12-04**. Diese Quellen begründen Begriffe und
Entwurfsrichtungen, nicht die Gültigkeit unserer Software oder die Natürlichkeit
der künstlichen Beispiele.

- **Q1 — Clements (2003), [Feature economy in sound systems](https://www.cambridge.org/core/journals/phonology/article/abs/feature-economy-in-sound-systems/92564226892C68403A5C9F0624D55F29), Abstract.**
  Gelesen wurde der vollständige Abstract, nicht der zugangsbeschränkte
  Haupttext. Der Autor beschreibt die Tendenz zur wirksamen Wiederverwendung
  phonologischer Merkmale und berichtet eine entsprechende Untersuchung.
  Nicht unabhängig reproduziert; daraus werden hier keine Zahlen, universellen
  Paarpflichten oder Generatorgewichte abgeleitet.
- **Q2 — Moran & McCloy (Hrsg., 2019), [PHOIBLE 2.0](https://phoible.org/), Einleitung und Merkmalsbeschreibung.**
  Die Projektseite bezeichnet die Sammlung als „convenience sample“, nennt
  unterschiedliche Analysen derselben Sprache und erläutert ihr
  sprachübergreifendes Merkmalsmodell. Die Daten sind deshalb nicht automatisch
  eine kalibrierte Verteilung für neue Sprachen oder deren eigenes aktives
  phonologisches Merkmalsinventar.
- **Q3 — WALS, [Consonant Inventories](https://wals.info/chapter/1), §1 und §3.**
  Gelesen wurden insbesondere die Kriterien für Inventarentscheidungen, das
  Beispiel Affrikate gegenüber Phonemfolge sowie die theoretischen Fragen zu
  Inventargröße und Lautarten. Die Kategorisierung wird nicht als universelle
  Mindestgröße oder Generierungsverteilung übernommen.
- **Q4 — SIL, [Natural Class](https://glossary.sil.org/term/natural-class), Definition und Beispiele.**
  Institutionelle Begriffsreferenz mit weiterführenden Quellen, keine hier
  reproduzierte empirische Studie. Die Definition begründet die Unterscheidung
  zwischen merkmalsbegründeter natürlicher Klasse und beliebiger technischer
  Regelgruppe.
