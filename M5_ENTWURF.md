# M5 — Wörter und Namenskandidaten aus einem festen Profil

**Status: erster endlicher M5-Umfang implementiert und geprüft; automatische
Längenwahl ohne Vorgabe und Gewichtskonfiguration bleiben offen.**

M3/M4 sind in `bdcfda6` als begrenzte Produktionsbasis gesichert.
[M4](M4_API.md) vervollständigt Profile und konkrete Wörter; sein Wortzeuge ist
noch kein Sampler. Der [M5-Sampler](M5_API.md) erzeugt daraus inzwischen neue
Formen für exakte Silbenzahlen und endliche Bereiche, ohne die Sprache neu zu
entwerfen oder fertige Namen nachzuschlagen.

Die Eindeutigkeit nach tatsächlicher Schreibung und der erste endliche Schnitt
wurden nach Besprechung freigegeben. Die konkrete API steht in [M5_API.md](M5_API.md).
Weitergehende Längen- und Gewichtsvorschläge sind weiterhin **nicht umgesetzt**.
Keine Auswahlpolitik ist als empirisch kalibrierte Namensverteilung zu lesen.

## 1. Profil und Generierungsanfrage bleiben getrennt

- Ein unveränderliches `CompletedLanguage` bestimmt Inventar, Phonotaktik,
  Aussprache, Prosodie und Schreibung für sämtliche Ergebnisse einer Reihe.
- Anatomie bleibt die einzige fachliche Pflichteingabe bei der Erstellung
  dieses Profils. Ein gewünschter Ausgabeumfang oder eine Wortlänge ist eine
  Generierungsanfrage, keine zusätzliche Pflichtbeschreibung der Sprache.
- Fehlende Anfragepräferenzen verändern keine Profilfakten. Eine unerfüllbare
  Anfrage darf weder Anatomie noch Inventar oder Regeln neu auswählen.
- Zurückgegeben werden geprüfte Wortformen mit phonemischer Darstellung,
  phonetischer IPA und praktischer Schreibung. Allophonausgaben und bekannte
  prosodische Unterschiede bleiben über M4 nachvollziehbar.
- Die Bezeichnung „Namenskandidat“ verleiht einer Form noch keine Bedeutung,
  Kultur, Wortart oder grammatische Funktion. Das ist spätere Arbeit.

## 2. Längensemantik des ersten Schnitts

Die implementierte Anfrage zählt **Silben**, nicht Buchstaben oder IPA-Codepunkte.
Ein langes Phonem und eine Affrikate bekommen dadurch keine zusätzlichen Plätze.

| Anfrage | Bedeutung beziehungsweise Status |
| --- | --- |
| Exakt `n` Silben | Ausschließlich diese Länge; kein Kürzen bei fehlendem Treffer. |
| Inklusiver Bereich `min..max` | Nur innerhalb dieses Bereichs; unzulässige Längen werden nicht ausgewählt. |
| Keine Längenangabe | Noch offen: künftig variable Länge ohne versteckte feste Maximalzahl; kein erfundener Standardwert im endlichen Sampler. |

Die Silbenzahlen sind positiv; ein umgekehrter oder außerhalb dieses
Wortmodells liegender Bereich wird diagnostiziert, nicht still korrigiert.
Eine feste Betonung auf der zweiten Silbe macht eine Einsilbenanfrage
unvereinbar, nicht das Sprachprofil ungültig. Ein Bereich kann dagegen andere
realisierbare Längen enthalten.

Für die fehlende Längenangabe empfehle ich keine feste Zahl wie „immer zwei
Silben“ und keinen erfundenen Standarddeckel. Stattdessen werden mögliche
Wortabschlüsse und mögliche Fortsetzungen als Auswahlmöglichkeiten des
produktiven Wortgraphen betrachtet. Ihre Verzweigung erzeugt eine **technische
Längenverteilung**, keine Behauptung über natürliche Namen.

Bei einem endlichen produktiven Graphen mit erreichbaren Abschlüssen und
positiven Auswahlchancen kann eine solche zufällige Fortsetzung mit
Wahrscheinlichkeit eins enden. Daraus folgt weder eine feste Laufzeit noch eine
Garantie für eine beliebige fehlerhafte Auswahlquelle. Ein explizites
Arbeitsbudget darf abbrechen; sein Ende ist kein Unmöglichkeitsnachweis.
Die konkrete Graph- und Ressourcenstrategie ist vor der Umsetzung zu bestätigen.

## 3. Auswahlhäufigkeiten sind keine Sprachregeln

**Umgesetzte technische Basis:** zufällige Permutationen unterschiedlicher
Silbenformen, Phonem- und Prosodiedomänen in einer verzögerten Tiefensuche;
aktive realisierbare Längen werden ausgewählt. Es gibt noch keine
konfigurierbaren Gewichte und **keine Gleichverteilung fertiger Wörter oder
Namensschreibungen**. Verzweigung und Präfixreihenfolge beeinflussen die Ausgabe.

Eine erste Gewichtserweiterung kann sich auf die bereits typisierten
`SyllableShape`s beziehen. Dabei gilt als Vorschlag:

- Ein positives relatives Gewicht bevorzugt zulässige Möglichkeiten; es darf
  keine verbotene Position, Harmonie oder M4-Unvereinbarkeit legalisieren.
- Gewicht null nimmt eine Möglichkeit aus dieser Auswahlpolitik, nicht aus der
  Sprache. Eine leere Auswahl ist kein Beweis einer ungültigen Sprache.
- Fehlende Gewichte erhalten eine dokumentierte technische Basis, keine aus
  PHOIBLE oder dem alten Prototyp behaupteten Häufigkeiten.
- Negative, nichtendliche oder numerisch nicht unterstützte Gewichte werden
  diagnostiziert, nicht geklemmt oder unbemerkt zu null gemacht.

Der vorhandene [Weight-Typ](src/weights.rs) prüft einzelne endliche,
nichtnegative Werte. Er implementiert noch keine Verteilung und löst weder
Summenüberlauf noch die Behandlung überlappender Muster. Gewichtseinheit und
konkreter numerischer Auswahlalgorithmus sind deshalb noch abzustimmen.

## 4. Was als unterschiedliches Ergebnis zählt

Eine phonemische Wortform umfasst hier Phonemfolge, gelieferte Silbengrenzen
und die verwendeten Dauer-, Betonungs- und Tonangaben. Andere Allophone allein
machen daraus nicht automatisch eine andere zugrunde liegende Wortform.

**Umgesetzter Standard für Namenslisten:** innerhalb einer Anfrage
unterschiedliche tatsächliche Schreibungen verlangen. Verglichen wird nach Unicode-NFC, zunächst
mit beibehaltener Groß-/Kleinschreibung. Der Vergleichsschlüssel verändert die
vorgegebene Schreibung nicht. Eine sprach- oder gebietsspezifische
Groß-/Kleinschreibungsvereinheitlichung wird nicht ungefragt eingeführt.

Zwei verschiedene phonemische Formen dürfen dieselbe Schreibung besitzen und
sind dann für diese Namensliste nur ein sichtbarer Kandidat. Eine andere
Aussprachevariante desselben geschriebenen Namens erhöht die Anzahl nicht.
Dauer und Ton können dagegen unterschiedliche Kandidaten ergeben, wenn die
Schreibkonvention sie unterscheidet.

Eindeutigkeit soll zunächst **anfragebezogen**, nicht ein verstecktes globales
Register sein. Eine optionale Ausschlussmenge kann bereits verwendete Namen
über mehrere Aufrufe berücksichtigen. Sie verändert das Sprachprofil nicht.
`sample_words` liefert stattdessen unterschiedliche phonemische Wortformen
und behält Homographen. Auch dort gibt es innerhalb des Aufrufs kein erneutes
Ziehen derselben Form. Dies ist eine andere Ausgabeanforderung, kein anderer
Sprachvervollständigungsmodus.

## 5. Vollständigkeit der Ausgabe und Fehler

Ein erfolgreicher Listenaufruf soll genau die verlangte Anzahl zurückgeben.
Ein Ausgabeumfang null liefert eine leere erfolgreiche Liste ohne
Zufallsauswahl; das ist kein leeres Phoneminventar.

Wenn die Anzahl nicht erreicht wird, darf eine kürzere Liste nicht heimlich
als vollständiger Erfolg erscheinen. `SamplingError` enthält deshalb die
Diagnose, die angeforderte Anzahl und bereits ausgewählte gültige Teilergebnisse:

| Situation | Verlangte Unterscheidung |
| --- | --- |
| Anfrage verletzt die definierte Eingabesemantik | Ungültige Anfrage; nicht normalisieren, bis etwas passt. |
| Kein Wort erfüllt Länge und Auswahlbedingungen | Unerfüllbare Anfrage im untersuchten Modell; Profil bleibt gültig. |
| Vollständig geprüfter endlicher Raum bietet zu wenige verschiedene Schreibungen | Nachgewiesen zu kleiner Namensraum, mit gültigen Teilergebnissen. |
| Arbeitsbudget endet bei noch offenen Möglichkeiten | Sucherschöpfung, nicht bewiesene Unerfüllbarkeit. |
| Ein benötigtes Modell oder eine Bewertung fehlt | Unterstützungslücke, kein erlaubter Ersatz und keine biologische Behauptung. |

Es gibt keinen stillen Rückfall auf andere Längen, schwächere Regeln,
doppelte Namen oder einen neu erzeugten Sprachentwurf. Auch eine feste
pauschale Wiederholungszahl wird nicht zur vermeintlichen Sprachgrenze.

## 6. Vorhandene Infrastruktur und nötiger neuer Kern

Die [M3-Suche](src/phonotactics/search.rs) kann unter einem zusätzlichen
Beobachter endliche Fortsetzungszustände prüfen. Der [M4-Beobachter](src/language/system/realize.rs)
berücksichtigt eine offene Silbe, Nachbarn, relevante Ränder, Mindestlänge und
Realisierungsanforderungen. Der Existenznachweis allein erzeugt noch keine
Wortauswahl. Der neue [Sampler](src/language/system/sampling.rs) verwendet
zusätzlich Domänenvereinigung, beschriftete Pfade und explizite Wortvarianten.

Für M5 sind zwei unterschiedliche Zusammenfassungen wichtig:

1. **Gleicher Fortsetzungszustand ist nicht dasselbe Wort.** Verschiedene
   Wortanfänge dürfen denselben Folgezustand teilen. Ihre beschrifteten Pfade
   bleiben dennoch getrennte Wortmöglichkeiten. Die bisherige Besuchsmenge
   darf nicht einfach zum Generator umbenannt werden.
2. **Verschiedene Analysen sind nicht automatisch verschiedene Wörter.**
   Überlappende Klassen oder doppelte Muster können dieselbe Folge erzeugen.
   Solche identischen Übergänge dürfen ihre Auswahlchance nicht versehentlich
   vervielfachen.

Umgesetzter endlicher Kern:

```text
festes M4-Profil + Anfrage
        ↓
gemeinsame Realisierbarkeit angefragter Längen prüfen
        ↓
unterschiedliche beschriftete Wortpfade auswählen
        ↓
zulässige Dauer-/Betonungs-/Tonbelegung berücksichtigen
        ↓
M4-Ausgabe vervollständigen und abschließend prüfen
        ↓
Schreibung bilden, Namensgleichheit/Ausschlüsse anwenden
        ↓
vollständige Ausgabe oder passende Diagnose
```

Produktiv heißt: Es existiert noch ein erlaubter Abschluss unter den
Anfragebedingungen. „Die nächste Silbe ist lokal gültig“ genügt nicht. Die
Aufbereitung muss deshalb auch wortfinale Bedingungen und M4-Kontexte beachten.

Für einen endlichen Längenraum ist eine verzögerte, zufällig geordnete
Auswahl ohne erneute Besuche derselben vollständigen Wortform implementiert. So kann der
Sampler den Raum bei Bedarf tatsächlich ausschöpfen, statt dieselben Wörter
bis zu einer erfundenen Versuchsgrenze wiederzuwürfeln. Dabei dürfen bislang
nicht betrachtete Ton-, Dauer- oder lexikalische Betonungsvarianten nicht
als bereits erschöpft gelten.

Die endliche Traversierung prüft Bedingungen möglichst früh und jede fertige
Form abschließend in M3/M4. Sie baut nicht den vollständigen produktiven Graphen
aller Wortvarianten im Voraus auf. Ein gemeinsames Arbeitsbudget erfasst
Vorprüfung und Auswahl; die genaue Politik ist in M5_API.md beschrieben.

Bei noch nicht implementierter unbegrenzter Länge müssen produktive Zyklen,
Abschlüsse und Namensgleichheit zusätzlich behandelt werden. Auch dort darf ein
Budgetende nicht als Kapazitätsbeweis erscheinen. Es wird kein gleichverteilter
Sampler über unendlich viele Wörter behauptet.

## 7. Unabhängige kleine Referenzsprachen

**G ist ein künstliches Testprofil, keine Generatorvorgabe:**

- Anlaut genau `/p/` oder `/t/`, Kern genau `/a/` oder `/i/`, keine Koda.
- Normale Dauer, keine Betonung oder Töne, keine weiteren Grenzbedingungen.
- Phonembezogene Schreibung `p`, `t`, `a`, `i`.

Eine Silbe ergibt genau `pa`, `pi`, `ta`, `ti`. Drei Silben ergeben 64
verschiedene phonemische Formen und hier ebenso viele Schreibungen. Die
Erwartung folgt aus den angegebenen Kombinationen, nicht aus Samplerausgaben.
Die kleinen Sollmengen sind Testorakel, keine Namenstabelle für die Produktion.

**G′** ersetzt `/i/` durch `/e/`, schreibt aber beide Vokale als `a`.
Bei einer Silbe bestehen weiterhin vier phonemische Formen, aber nur zwei
verschiedene Namensschreibungen: `pa` und `ta`.

**K** erlaubt als einzige Silbe `/tat/` und verbietet `/t.t/` an inneren
Silbengrenzen. Ein Einsilbenwort ist möglich, ein Zweisilbenwort nicht.
Das widerlegt nicht K als Sprache.

## 8. Abnahmefälle und Nachweise

Der endliche Umfang ist inzwischen in [23 Vertragsprüfungen](tests/sampling_contracts.rs)
umgesetzt und ausgeführt. Bei M5-12 ist die kontrollierte Grundauswahl geprüft;
konfigurierbare Formgewichte sind weiterhin offen. Automatische unbegrenzte
Länge wird durch diese Fälle nicht als implementiert ausgegeben. Zahlen sind
Fixtureeigenschaften, keine allgemeinen Grenzen.

| Fall | Kontrollierte Anfrage | Erwartung / abgefangener Fehler |
| --- | --- | --- |
| M5-01 | G, eine Silbe, vier unterschiedliche Namen. | Genau die vier vorgegebenen Schreibungen in einer zulässigen Auswahlreihenfolge; kein Nachschlagen fertiger Namen. |
| M5-02 | G, drei Silben, alle 64 Formen. | Kein Verlust verschiedener Wortanfänge durch Zusammenlegen ihrer Fortsetzungszustände. |
| M5-03 | G mit zwei überlappenden Mustern für dieselbe Folge. | Die identische Wortmöglichkeit wird nicht durch doppelte Analyse häufiger gezählt. |
| M5-04 | K, einmal exakt eine und einmal exakt zwei Silben. | Erste Anfrage erfolgreich, zweite nachgewiesen unerfüllbar; keine Verkürzung und kein neues Profil. |
| M5-05 | K, Bereich eine bis zwei Silben. | Nur die tatsächlich realisierbare Länge auswählen. |
| M5-06 | G′, drei verschiedene Namensschreibungen bei einer Silbe. | Endlichen Raum mit nur zwei sichtbaren Namen korrekt erkennen; keine Duplikate als dritter Erfolg. |
| M5-07 | G′, gewöhnliche Wortformen statt eindeutiger Namensliste. | Phonemisch verschiedene Formen trotz gleicher Schrift nicht automatisch zusammenlegen. |
| M5-08 | Erlaubte Ton-/Dauervarianten, einmal geschrieben und einmal ausdrücklich ungeschrieben. | Unterschiedliche Namenskapazität richtig aus der Schreibung ableiten; nicht nur Phonemfolgen zählen. |
| M5-09 | Das M4-Entstimmungsbeispiel mit erforderlichem Ton. | Nur gemeinsam realisierbare Wörter; ein lokal gültiger M3-Pfad genügt nicht. |
| M5-10 | Wortinitiales Sondermuster und wortweite transparente Harmonie. | Keine medialen Ausnahmelecks und kein Harmonieneustart an jeder Silbe. |
| M5-11 | Unterstützte Sprache aus einer Silbe `/a/`, Anfrage exakt 17 Silben. | Gültige lange Form ohne alten Prototypdeckel; kein statistisches Wohlklangversprechen. |
| M5-12 | Unterschiedliche gültige Zweige, kontrollierte Auswahlquelle; gegebenenfalls Formgewichte. | Freie Auswahl tatsächlich erreichbar; hohe Gewichte legalisieren keine verbotenen Formen. |
| M5-13 | Eine eindeutig bestimmte Form versus Ausgabeumfang null. | Keine bedeutungslose Zufallsentscheidung; bei null leere vollständige Ausgabe. |
| M5-14 | Kleines Arbeitsbudget vor Erschöpfungsnachweis. | Sucherschöpfung von zu kleinem endlichen Namensraum unterscheiden; Teilergebnisse sind nicht vollständiger Erfolg. |
| M5-15 | Vergleichskanonisch gleiche Schreibungen und Ausschlüsse aus vorherigem Aufruf. | Vorgeschlagene NFC-Gleichheit und anfragebezogene Ausschlüsse einhalten, Profil nicht verändern. |
| M5-16 | Mehrere Wörter aus demselben Profil, anschließend erneute Profilprüfung. | Inventar, Regeln und ursprüngliche Angaben bleiben unverändert; jede Ausgabe ist gegen dieses Profil geprüft. |

## 9. Nächster Umsetzungsschnitt

Der endliche Sampler ist jetzt Teil der Produktionsbibliothek und verwendet
die vorhandenen M3/M4-Prüfungen, keinen zweiten Validator oder isolierten
Prototyp. Erschöpfungsnachweise, Unicode-Schreibungsidentität und Unterschiede
zwischen Wort- und Namenslisten haben Laufzeitnachweise. Eine gezielte
Negativkontrolle erkannte den Fehler, phonemische statt geschriebene Identität
für Namensduplikate zu verwenden.

**Als Nächstes offen:** automatische variable Länge ohne angegebene Obergrenze,
konfigurierbare Gewichtseinheit und numerisch robuste Verteilung sowie
praktische Bewertung für eine konkrete Lesergruppe. Der erste endliche Schnitt
macht den gesamten M5-Meilenstein noch nicht vollständig.
Native Schrift, kulturelle Namensregeln, Wortbedeutungen und Grammatik sind
keine stillen Voraussetzungen. Die technische M4-Umschrift bleibt bis zu einer
eigenen Bewertung kein Lesbarkeitsnachweis.
