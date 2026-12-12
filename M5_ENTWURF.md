# M5 — Wörter und Namenskandidaten aus einem festen Profil

**Status: endliche Anfragen, Grundform-Längenprofile und automatische Auswahl
implementiert und geprüft.** Vollständige Wortschablonen, gewichtete
Silbenformen und empirische Bewertung bleiben offen.

M3/M4 sind in `bdcfda6` als begrenzte Produktionsbasis gesichert.
[M4](M4_API.md) vervollständigt Profile und konkrete Wörter; sein Wortzeuge ist
noch kein Sampler. Der [M5-Sampler](M5_API.md) erzeugt daraus inzwischen neue
Formen für exakte Silbenzahlen und endliche Bereiche, ohne die Sprache neu zu
entwerfen oder fertige Namen nachzuschlagen.

Die Eindeutigkeit nach tatsächlicher Schreibung und der erste endliche Schnitt
wurden nach Besprechung freigegeben. Die konkrete API steht in [M5_API.md](M5_API.md).
Das vereinbarte sprachspezifische [Längenprofil für Grundformen](#längenprofil-für-grundformen)
ist inzwischen in dieselbe Profilvervollständigung eingebunden. Die
[aktuelle API](M5_API.md) beschreibt Darstellung und technische Auswahlpolitik.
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
| `Automatic` ohne numerische Längenvorgabe | Aus dem festen Grundform-Längenprofil auswählen; kein versteckter Maximalwert. |

Die Silbenzahlen sind positiv; ein umgekehrter oder außerhalb dieses
Wortmodells liegender Bereich wird diagnostiziert, nicht still korrigiert.
Eine feste Betonung auf der zweiten Silbe macht eine Einsilbenanfrage
unvereinbar, nicht das Sprachprofil ungültig. Ein Bereich kann dagegen andere
realisierbare Längen enthalten.

### Längenprofil für Grundformen

**Vereinbarte Richtung; Silbenzahlprofil jetzt implementiert:** Typische
Grundwortlängen beziehungsweise Wortmuster gehören zum zusammenhängenden
Sprachentwurf. Vollständige Wortmuster sind noch ein weiterer Ausbau. Sie
werden nicht für jeden Namen neu gewählt und nicht durch eine universelle
Abschlusswahrscheinlichkeit ersetzt. Anatomie bleibt die einzige fachliche
Pflichteingabe; typische Grundwortlängen lassen sich aus ihr nicht eindeutig
ableiten.

Mit **Grundformen** sind hier zunächst die ohne weitere Wortbildungsanalyse
erzeugten M5-Formen gemeint. Das sind noch keine Lexikoneinträge mit Bedeutung,
keine festgestellte Wortart und kein ausgearbeitetes Morphemmodell. Ein solches
Profil darf später nicht ungeprüft alle Komposita oder flektierten Wörter
beschränken; deren Aufbau gehört zu M6.

Drei Bedeutungen bleiben getrennt:

| Information | Wirkung | Was daraus nicht folgt |
| --- | --- | --- |
| Harte Grundformbeschränkung und bestehende M3/M4-Regeln | Schränken die zulässigen Formen im angegebenen Geltungsbereich ein. | Eine seltene Länge ist deshalb noch nicht verboten. |
| Typische Längen oder bevorzugte Wortmuster | Steuern die Auswahl unter zulässigen Möglichkeiten. | Eine Liste häufiger Längen ist keine vollständige Liste erlaubter Längen. |
| Exakte Länge oder Bereich einer Generierungsanfrage | Schränkt diesen Auftrag zusätzlich ein. | Das Sprachprofil wird weder neu entworfen noch still gelockert. |

Fehlende Angaben werden nach dem [M1-Vertrag](M1_VERTRAG.md) ergänzt: Bekannte
Fakten bleiben erhalten, fehlende Einträge sind nicht null, und eine bekannte
vollständige Sammlung wird nicht geöffnet. Dabei zählt die bezeichnete
Information: Eine vollständige Liste **bevorzugter** Längen ist noch keine
vollständige Liste **erlaubter** Längen. Eine vollständige gültige Beschreibung
wird geprüft, nicht erneut zufällig entworfen. Das Ergebnis soll ein festes
Profil mit nachvollziehbaren vorgegebenen, abgeleiteten und technisch gewählten
Angaben sein. Dafür braucht der Aufrufer keinen zusätzlichen Eingabemodus.

**Künstliches Beispiel:** In der Referenzsprache G können zwei- und dreisilbige
Grundformen bevorzugt werden. Das verbietet weder einen Einsilber noch eine
17-silbige Form. Erst eine ausdrücklich bekannte Grundformgrenze oder eine
andere tatsächliche Regel schließt eine Länge aus. Weder diese Präferenz noch
die Beispielsilbenzahlen sind Bibliotheksdefaults.

### Umgesetzte Auswahl

Der erste Ausbau verwendet Präferenzen über **Silbenzahlen**. Bevorzugte
vollständige Wortschablonen können später über die bestehenden Phoneme,
Klassen und M3-Muster angebunden werden; eine zweite Phonotaktik oder fertige
Wortliste wird daraus nicht.

Die implementierte Gewichtseinheit ist **eine Länge**, nicht jede einzelne
Wortform dieser Länge:

1. Mit harten Grundformregeln, M3/M4 und der Anfrage vereinbare Längen bestimmen.
2. Unter diesen Längen nach dem festen Längenprofil auswählen.
3. Innerhalb der Länge zulässige Wortformen mit der bestehenden
   Unterscheidung beschrifteter Pfade und überlappender Analysen auswählen.
4. Aussprache und Schreibung prüfen; Namensgleichheit und Ausschlüsse anwenden.

Eine Länge mit mehr möglichen Wörtern erhält dadurch nicht allein wegen ihrer
höheren Kapazität mehr Längengewicht. Ausschlüsse, Schriftkollisionen und Auswahl
ohne Zurücklegen können die Zusammensetzung einer fertigen Liste dennoch
verändern; relative Gewichte versprechen keine exakten Ausgabequoten.

Wenn keine harte Obergrenze bekannt ist, schneidet eine endliche Liste
bevorzugter Längen den Rest nicht durch fehlende Einträge ab. Die implementierte
Familie kombiniert einzelne relative Längenmassen mit einem geometrischen Rest.
Einzelmassen ersetzen die Restmasse derselben Länge. Die dokumentierte
technische Ergänzung ist Restskala 1 und Fortsetzungschance 1/2; sie wird im
Profil gespeichert, nicht pro Name neu gewählt. Das ist keine empirische
Verteilung und keine universelle sprachliche Stopprate. Andere vorgegebene
Parameter bleiben erhalten. Die genaue [Formel und Informationssemantik](M5_API.md#längenprofil-fakten-offene-teile-und-technische-ergänzung)
stehen in der API-Referenz.

Der automatische Sampler bestimmt die schließlich periodischen zulässigen
Längen aus dem gemeinsamen M3/M4-Graphen und normiert die verbleibenden Massen.
Nullgewichte schließen eine Länge ausdrücklich aus der Auswahlpolitik aus,
auch bei einer exakten Anfrage, ohne sie als gewöhnliches M4-Wort zu verbieten.
Es gibt weder einen festen Zähldeckel noch eine Gleichverteilung über unendlich
viele Längen.

„Wort beenden oder weiterbauen“ ist damit eine mögliche Betrachtung der
technischen geometrischen Restwahl, nicht die sprachliche Begründung. Positive
Chancen versprechen keine feste Laufzeit und keine Terminierung mit einer
beliebigen fehlerhaften Auswahlquelle. Ein Arbeitsbudget darf abbrechen;
sein Ende ist kein Kapazitäts- oder Unmöglichkeitsnachweis.

### Quellenbezug und Grenzen

Die folgenden geprüften Stellen motivieren die Trennung von Grundformen,
Wortbildung und technischer Auswahl, aber keine universellen Zahlenwerte:

- [Lalűta, §17.1](https://silvermunbit.github.io/html/la/laluta.html#17_1):
  Einfache Begriffe werden neu gebildet, komplexere unter anderem durch
  Ableitung und Zusammensetzung. Das liefert keine gemessene Längenverteilung.
- [Paimaõ: My first conlang was uhhhh, etwa 14:07](https://www.youtube.com/watch?v=WK3FVKY3t0w&t=847s):
  Überlange Zusammensetzungen motivieren zusätzliche einsilbige
  Kompositionsstämme. Das ist seine konkrete, selbst kritisch besprochene
  Wortbildungsentscheidung, keine allgemeine Einsilbigkeitsregel. Grundlage ist
  die Transkriptstelle, keine neue vollständige audiovisuelle Sichtung.
- [Gen-Hilfe, „The controls“ und „Don't be cheap!“](https://www.zompist.com/genhelp.html):
  Der Einsilberanteil ist einstellbar; lange Zufallsformen sollen nicht
  wahllos unabhängige Wurzeln ersetzen. Wortbildung bleibt ein eigener Schritt.
- [Lexifer, „Words“ und „Macros“](https://lingweenie.org/conlang/lexifer.html),
  Dokumentation mit Changelog-Version 3.0:
  Wortschablonen werden unterschiedlich häufig gewählt; sehr kurze und sehr
  lange Formen können beide seltener sein. Die dokumentierte Zipf-Auswahl ist
  eine Werkzeugpolitik, kein Nachweis einer universellen Silbenzahlverteilung.

Die Werkzeugdokumentationen wurden gelesen, die Programme nicht ausgeführt.
Die Richtung des Längenprofils ist unsere daraus abgeleitete und besprochene
Entwurfsentscheidung. Konkrete Wahrscheinlichkeiten wurden nicht aus diesen
Quellen oder allein aus Anatomie gewonnen.

## 3. Auswahlhäufigkeiten sind keine Sprachregeln

**Umgesetzte technische Basis:** neue zufällige lokale Permutationen von
Silbenformen, Phonem- und Prosodiedomänen für jede Wortausgabe. Eine verzögerte
Suche mit gemerkten abgeschlossenen Präfixpfaden verhindert, dass zunächst ein
ganzer Ast entleert werden muss. Aktive realisierbare Längen werden nach ihren
Profilgewichten ausgewählt.
Konfigurierbare Längengewichte sind implementiert; Silbenformgewichte noch
nicht. Es gibt **keine Gleichverteilung fertiger Wörter oder Namensschreibungen**. Verzweigung und Präfixreihenfolge beeinflussen die Ausgabe.

Für die Wortauswahl innerhalb einer Länge können zusätzliche Gewichte auf den
bereits typisierten `SyllableShape`s liegen. Sie ersetzen nicht das Gewicht
der Silbenzahl. Dabei gilt als Vorschlag:

- Ein positives relatives Gewicht bevorzugt zulässige Möglichkeiten; es darf
  keine verbotene Position, Harmonie oder M4-Unvereinbarkeit legalisieren.
- Gewicht null nimmt eine Möglichkeit aus dieser Auswahlpolitik, nicht aus der
  Sprache. Eine leere Auswahl ist kein Beweis einer ungültigen Sprache.
- Fehlende Gewichte erhalten eine dokumentierte technische Basis, keine aus
  PHOIBLE oder dem alten Prototyp behaupteten Häufigkeiten.
- Negative, nichtendliche oder numerisch nicht unterstützte Gewichte werden
  diagnostiziert, nicht geklemmt oder unbemerkt zu null gemacht.

Der vorhandene [Weight-Typ](src/weights.rs) prüft einzelne endliche,
nichtnegative Werte. Die [Längenauswahl](src/language/system/sampling/selection.rs)
kombiniert diese Massen inzwischen logarithmisch und behandelt auch sehr kleine
positive Komponenten. Für zusätzliche Silbenformgewichte bleiben Bezugsobjekt,
Überlappungssemantik und konkrete Einbindung noch abzustimmen.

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
Auswahl ohne erneute Realisierung derselben vollständigen Wortform implementiert. So kann der
Sampler den Raum bei Bedarf tatsächlich ausschöpfen, statt dieselben Wörter
bis zu einer erfundenen Versuchsgrenze wiederzuwürfeln. Dabei dürfen bislang
nicht betrachtete Ton-, Dauer- oder lexikalische Betonungsvarianten nicht
als bereits erschöpft gelten.

Die endliche Traversierung prüft Bedingungen möglichst früh und jede fertige
Form abschließend in M3/M4. Sie baut nicht den vollständigen produktiven Graphen
aller Wortvarianten im Voraus auf. Ein gemeinsames Arbeitsbudget erfasst
Vorprüfung und Auswahl; die genaue Politik ist in M5_API.md beschrieben.

Die automatische Auswahl analysiert inzwischen auch produktive Zyklen und
Abschlüsse ohne numerischen Längenbereich. Sie verwendet denselben endlichen
Wortiterator pro ausgewählter Länge. Ein Budgetende ist kein Kapazitätsbeweis;
eine Gleichverteilung über unendlich viele Wörter wird nicht behauptet.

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

Die bisherigen endlichen Fälle und der Längenprofil-Ausbau sind inzwischen in
[41 Sampler-Vertragsprüfungen](tests/sampling_contracts.rs) umgesetzt und ausgeführt,
ergänzt um fünf numerische Unitprüfungen und einen erweiterten M4-Profilvertrag.
Bei M5-12 sind kontrollierte Grundauswahl und Längengewichte geprüft;
konfigurierbare Silbenformgewichte bleiben offen. Zahlen sind Fixtureeigenschaften,
keine allgemeinen Grenzen.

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

### Zusätzliche Abnahmefälle für das Längenprofil

**Jetzt durch Laufzeitprüfungen abgedeckt.** Die Sollwerte folgen aus den
angegebenen Profilfakten, kontrollierten Auswahlquellen und den kleinen
Referenzsprachen, nicht aus akzeptierten Samplerausgaben oder zufälligen
Häufigkeitsmessungen. Hinzu kommen Fälle für einzeln unbekannte Grenzen und
Restparameter, extreme Gewichte und M4-abhängige periodische Längen.

| Fall | Unabhängig vorgegebene Situation | Erwartung / abgefangener Fehler |
| --- | --- | --- |
| M5-L01 | G, bevorzugt zwei und drei Silben, keine harte Grundformobergrenze. | Einsilber und 17-silbige Formen bleiben zulässig und bei positiver Auswahlmasse erreichbar; Präferenz wird nicht zum versteckten Deckel. |
| M5-L02 | G, ausdrücklich nur ein bis drei Silben für Grundformen erlaubt; Anfrage nach vier. | Diagnose für diesen Auftrag, kein Lockern. Die Grundformregel wird nicht automatisch zum Verbot längerer späterer Komposita. |
| M5-L03 | Teilbeschreibung mit bekannten relativen Längengewichten und offenen weiteren Einträgen. | Bekannte Verhältnisse bleiben erhalten, offene Einträge werden nicht als null gelesen; Ergänzungen sind nachvollziehbar. |
| M5-L04 | K, bekannte positive Gewichte 1 für eine und 9 für zwei Silben. | Nur eine Silbe ist realisierbar. Hohes Gewicht erlaubt nicht die verbotene Grenze `/t.t/` und verändert K nicht. |
| M5-L05 | G, vollständig vorgegebene Längenauswahl aus einer oder drei Silben mit gleichen Gewichten. | Die erste Längenwahl wird nicht durch vier gegenüber 64 Wortmöglichkeiten verzerrt; keine zusätzliche Auswahlmasse durch überlappende Muster. |
| M5-L06 | Mehrere automatische Aufrufe auf demselben vervollständigten Profil. | Längenprofil und ursprüngliche Fakten bleiben gleich; keine neue Sprachpräferenz pro Name. |
| M5-L07 | Ausdrücklich leere vollständige Grundformdomäne. | Nicht als fehlend auffüllen; fehlende Generierungsmöglichkeit passend diagnostizieren, nicht als anatomische Unmöglichkeit ausgeben. |
| M5-L08 | Arbeitsbudget endet bei noch offenen weiteren Längen. | Gültige Teilergebnisse behalten, kein angeblicher endlicher Kapazitätsnachweis und kein versteckter Längendeckel. |

## 9. Nächster Umsetzungsschnitt

Der endliche Sampler ist jetzt Teil der Produktionsbibliothek und verwendet
die vorhandenen M3/M4-Prüfungen, keinen zweiten Validator oder isolierten
Prototyp. Erschöpfungsnachweise, Unicode-Schreibungsidentität und Unterschiede
zwischen Wort- und Namenslisten haben Laufzeitnachweise. Eine gezielte
Negativkontrolle erkannte den Fehler, phonemische statt geschriebene Identität
für Namensduplikate zu verwenden.

Das Grundform-Längenprofil ist jetzt in die M1-konforme Profilvervollständigung
und die automatische Auswahl eingebunden. Die genaue technische Politik,
Grenzen und Fehlerfälle stehen in [M5_API.md](M5_API.md). Eine Negativkontrolle
in einer entfernten Kopie bestätigte, dass der neue Längengraph den
M4-Beobachterzustand nicht verlieren darf: Der erweiterte Profiltest erkannte
den dadurch falschen Ausschluss gültiger Längen.

Eine erste [Ausgabeprüfung](M5_AUSGABEPRUEFUNG.md) vergleicht drei gestaltete
Profile und ein Anatomy-only-Profil. Der bestätigte Traversierungseffekt wurde
behoben; die technische generierte Umschrift bleibt ein konkretes
Lesbarkeitsproblem. Das ist noch keine abgeschlossene Leserbewertung.

**Als Nächstes offen:** praktische Schreibung für eine Ziel-Lesergruppe
verbessern und abnehmen; danach gegebenenfalls vollständige Grundwortschablonen
und Silbenformgewichte abgrenzen. Empirische Längenpräferenzen werden durch die technische geometrische
Ergänzung nicht behauptet. M5 ist damit weiterhin kein abgeschlossener
Natürlichkeits- oder Lesbarkeitsnachweis.
Native Schrift, kulturelle Namensregeln, Wortbedeutungen und Grammatik sind
keine stillen Voraussetzungen. Die technische M4-Umschrift bleibt bis zu einer
eigenen Bewertung kein Lesbarkeitsnachweis.
