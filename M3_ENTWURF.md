# M3 — Silben und bereichsbezogene Phonotaktik

**Status: fachlicher Entwurf in Bearbeitung; keine neue Laufzeitimplementierung.**

Dieser Entwurf bearbeitet [M3](ROADMAP.md#m3-syllables-and-domain-aware-phonotactics)
unter dem [M1-Vertrag](M1_VERTRAG.md) und mit den vorläufigen Beziehungen aus
[M2](M2_ENTWURF.md). Für M2 existiert inzwischen eine [Produktionsschicht](M2_API.md);
ihre Integration mit diesen Regeln bleibt offen. Die hier ausdrücklich
festgelegten Beispielinventare dienen weiterhin der Modellbesprechung und
werden nicht zu Generatorvorgaben.

Die folgenden Datenbeziehungen und Regelbedeutungen sind **Arbeitsvorschläge**.
Sie sind keine freigegebene Rust-API oder universelle Regelsprache. Anatomie
bleibt die einzige Pflichteingabe der späteren Profilvervollständigung; die hier
beschriebenen Strukturen sind mögliche Ergebnisbestandteile, keine zusätzlichen
vom Aufrufer auszufüllenden Pflichtfelder.

## 1. Struktur und Darstellungsebene

| Bestandteil | Bedeutung im Vorschlag |
| --- | --- |
| Strukturierter Wortkandidat | Geordnete Silben mit Verweisen auf sprachliche Phoneme aus M2. IPA-Text ist eine Darstellung, nicht die Strukturquelle. |
| Silbe | Anlaut, ein zusammenhängender Kern und Koda. Anlaut und Koda können gemäß Sprachregel fehlen; dieses Silbenmodell verlangt einen Kern. |
| Positionsregel | Erlaubte Besetzungen einer Rolle durch einzelne Phoneme oder sprachliche Klassenfolgen, einschließlich erforderlicher oder verbotener Ränder. |
| Grenzinformation | Tatsächliche Silben- und Wortgrenzen; spätere andere Bereiche benötigen eigene, begründete Grenzinformation. |
| Regelbezug | Darstellungsebene, betroffene Einheiten, Bereich und konkrete Prüfbedingung. |

Die erste Besprechungsebene ist **phonemisch**. Eine Regel über physische
Oberflächenlaute wäre gesondert als solche zu beschreiben und mit M4
abzustimmen. Eine Ausspracheänderung repariert nicht automatisch eine Verletzung
einer phonemischen Regel; beide können verschiedene Formen betreffen.

Positionen zählen die in dieser Ebene definierten Einheiten, keine
Unicode-Codepunkte. Eine Affrikate kann als ein Phonem definiert sein, eine
ähnlich geschriebene Folge als zwei. Dauer vervielfacht keine Musterposition.
Der bisherige Wortvalidator zählt dagegen seine konkreten `Segment`-Einträge
mit `SoundId`. Die separate M2-Phonemebene ist inzwischen vorhanden; ihre
Anbindung an phonemische Wortformen ist eine noch offene M3-Aufgabe.

Ein Kern ist nicht gleichbedeutend mit „ein beliebiges Zeichen aus einer
Vokalliste“. Seine Besetzung muss sprachlich zugelassen und in M4 passend
realisierbar sein. Ein silbischer Konsonant ist möglich, wenn diese Bedingungen
und M0 erfüllt sind; ein nichtsilbischer Gleitlaut allein liefert nicht deshalb
schon einen Kern. Die technische C/V-Notation der Bibliothek wird nicht als
allgemeine phonologische Analyse übernommen [Q1].

## 2. Regelumfang und Zusammenspiel

Für die zunächst benötigten Regelarten genügt ein fachlicher Rahmen:

| Angabe | Zu klärende Bedeutung |
| --- | --- |
| Regelidentität und Art | Positionsbesetzung, Sonoritätsprüfung, Grenzprüfung oder bereichsbezogene Harmonie. Eine Aussprachetransformation gehört zu M4. |
| Darstellungsebene | Phonemische Struktur oder ausdrücklich eine andere Ebene; keine stillschweigende Vermischung. |
| Bezugsobjekte und Bereich | Phoneme/Klassen sowie Rolle, einzelne Silbe, konkrete Grenze oder ganzes Wort. |
| Bedingung | Wann die Regel greift und was dann erfüllt sein muss. |
| Gezielte Ausnahme | Welche Prüfung an welchen Stellen unter welchen Bedingungen ausgesetzt oder ersetzt wird. |
| Entwurfspräferenz | Falls gewünscht eine getrennte Bewertung zulässiger Alternativen; kein Ersatz für die Gültigkeitsbedingung. |

Alle anwendbaren verbindlichen Bedingungen müssen gemeinsam erfüllt sein.
Alternativen innerhalb einer Positionsregel bedeuten dagegen „eine dieser
Besetzungen“. Eine passende Alternative oder Ausnahme ist kein allgemeines
„Wort akzeptiert“ und beendet nicht die übrigen Prüfungen.

Bei noch unvollständiger Information kann eine Bedingung ungeklärt sein.
Das ist weder ein nachgewiesener Verstoß noch die Erlaubnis, ein vollständiges
Profil als gültig zurückzugeben. Die Vervollständigung bearbeitet die betroffene
Abhängigkeit gemäß M1 weiter.

Allgemeine Lautklassen dürfen sich überlappen. Verlangt eine konkrete Prüfung
aber eine eindeutige Rang- oder Harmoniezuordnung, muss diese für ihre betroffenen
Einheiten eindeutig auflösbar sein. Mehrdeutige Zuordnungen werden nicht durch
eine zufällige Reihenfolge von Klassennamen entschieden.

### Verschiedene Anker und Grenzen

- **Wortanfang** bezeichnet den tatsächlichen linken Wortrand. Ein Kern in der
  ersten Silbe ist nicht wortinitial, wenn noch ein Anlaut vor ihm steht.
  „In der ersten Silbe“ wäre ein anderer Anker.
- Eine allgemeine **Nachbarprüfung an einer Silbengrenze** betrachtet die letzte
  Einheit der linken und die erste der rechten Silbe, auch bei leerer Koda oder
  leerem Anlaut. Eine ausdrücklich auf Koda–Anlaut begrenzte Regel hätte einen
  engeren Bezug; sie darf nicht stillschweigend mit der allgemeinen verwechselt
  werden.
- Eine **Wortregel** wird durch innere Silbengrenzen nicht zurückgesetzt.
  Eine wirkliche Wortgrenze beendet ihren Bereich. Andere Grenzen, etwa in
  Komposita, erhalten ohne eigene Regel keine erfundene Wirkung.
- Bereits vorgegebene Silbengrenzen werden nicht heimlich verschoben. Sind die
  Grenzen noch offen, kann die Vervollständigung beziehungsweise spätere
  Wortbildung eine zulässige Struktur suchen. Eine abgelehnte Silbifizierung
  beweist nicht, dass die unsegmentierte Phonemfolge unmöglich ist [Q1].

## 3. Ein konkret festgelegtes Beispielregelset

Dieses **künstliche Regelset F** dient nur der Besprechung und den Prüffällen.
Es ist weder eine Finnischbeschreibung noch eine Standardkonfiguration. Seine
kleinen Positionsmengen setzen kein allgemeines Generierungslimit. Prosodie und
Schreibung bleiben hier offen; „zulässig“ bedeutet ausschließlich unter F.

Für die beteiligten Laute wird passende Unterstützung durch M0 vorausgesetzt.
Es werden keine neuen Mess- oder Laufzeitergebnisse über Anatomie behauptet.
Die Klassen sind für das Beispiel vollständig angegeben:

| Klasse | Phoneme |
| --- | --- |
| Konsonanten | `/p t k s m n l r/` |
| Stopps | `/p t k/` |
| Frikative | `/s/` |
| Nasale | `/m n/` |
| Liquide | `/l r/` |
| Kerne | `/a e i u/` |
| Harmonierend vorne | `/e/` |
| Harmonierend hinten | `/a u/` |
| Harmonisch neutral | `/i/` |

### F-Rollen: Besetzungen

- Anlaut: leer, ein Konsonant oder eine Folge zweier Konsonanten.
- Kern: genau ein Mitglied der Kernklasse.
- Koda: leer, ein Konsonant oder eine Folge zweier Konsonanten.
- Alle nichtleeren Randfolgen unterliegen zusätzlich F-Sonorität.

Ein gesondertes Vergleichsregelset **CV** verwendet dieselben passenden Klassen,
verlangt aber genau einen Anlautkonsonanten und verbietet die Koda. Die Ergebnisse
von CV werden nicht mit den Regeln von F vermischt.

### F-Sonorität: je Silbe, nicht über das ganze Wort

Für F wird bewusst diese ordinale Ordnung gewählt:

```text
Stopps < Frikative < Nasale < Liquide < Kernvokale
```

Regulär steigt die Ordnung zum Kern streng an und fällt danach streng ab;
Gleichstände in Randclustern sind in F nicht zugelassen. Bei jeder Silbe beginnt
die Prüfung neu. Es ist keine Tonhöhenregel und kein universeller Zahlenwert.
Die allgemeine Entwurfsfrage nach anderen Rangfolgen oder Gleichständen bleibt
offen. Die Forschung motiviert solche Skalen, beschreibt aber auch Muster,
die nicht einem ausnahmslosen Anstieg folgen [Q2].

**Gezielte Ausnahme F-S:** Ein `/s/` unmittelbar vor einem Stopp im wortinitialen
Anlaut darf für genau diesen Vergleich vom strengen Anstieg abweichen. Diese
Ausnahme gilt nicht im Wortinneren und setzt weder Rollenbesetzung noch
Grenzprüfung oder Harmonie außer Kraft. Das ist eine gewählte Modellierung
des Beispiels, keine Behauptung, alle natürlichen `/s/`-Cluster so zu analysieren.

Damit sind etwa `/plan/`, `/plan.ta/` und `/ant/` unter diesen Bedingungen
zulässig, `/lpan/` mit Anlaut `/lp/` sowie `/atn/` mit Koda `/tn/` nicht.
Eine offene Silbe braucht keinen abschließenden Sonoritätsabfall.

### F-Grenze: verbotene unmittelbare Folge

Innerhalb eines Wortes ist `/t.t/` über einer Silbengrenze verboten.
`/pat/` und `/ta/` sind einzeln möglich, `/pat.ta/` aber nicht. Auch
`/skat.ta/` bleibt verboten, obwohl sein erster Anlaut F-S nutzen darf.

Bei einer Variante von F mit einer zusätzlichen Grenzregel gegen `/a.a/` wäre
auch `/a.a/` mit leeren Rändern betroffen, `/a.ta/` dagegen weiter zulässig.
Die Bedingung schaut auf die benachbarten Einheiten an der Grenze, nicht
ausschließlich auf gefüllte Koda–Anlaut-Paare. Diese zusätzliche Regel gehört
nicht zum Hauptregelset F.

### F-Harmonie: Wortbereich mit transparentem Neutralvokal

Die Prüfung geht über alle Kernvokale des Wortes von links nach rechts:

1. Vor dem ersten harmonierenden Vokal ist die Harmonieklasse noch unbestimmt.
2. Der erste nichtneutrale Vokal bestimmt vorne oder hinten.
3. Ein weiterer nichtneutraler Vokal muss derselben Klasse angehören.
4. Neutrales `/i/` setzt diese Information weder neu noch zurück; Konsonanten
   und Silbengrenzen tun das ebenfalls nicht.
5. Ein Wort aus ausschließlich neutralen Kernen ist für diese Regel zulässig.
   Eine wirkliche Wortgrenze beendet den Bereich.

Daraus folgen `/e.ti.ke/` als zulässig und `/e.ti.ku/` als unzulässig. Auch
`/i.ke/` und `/i.ti/` sind zulässig; ein anfängliches neutrales `/i/` erzwingt
keine erfundene Standardklasse. `/e.ti/ # /ku/` ist als Folge zweier Wörter
anders zu behandeln als das eine Wort `/e.ti.ku/`. `#` ist hier ein erklärender
Grenzmarker, kein Phonem und keine vom Generator zur Reparatur erfundene Grenze.

„Blockierend“ ist nicht einfach ein anderer Name für diese transparente
Neutralität. Dafür wären eigene Wirkung, Richtung und Weitergabe festzulegen;
F definiert eine solche Variante noch nicht. Auch die Klassen werden nicht
automatisch aus der physischen Vorder-/Hinterzungenlage abgeleitet.

## 4. Unabhängig festgelegte Prüffälle

Die Soll-Ergebnisse sind aus den erklärten Regeln von Hand abgeleitet.
Die Fälle sind **spezifiziert, nicht als neue Laufzeittests implementiert oder
ausgeführt**. Sie belegen keine Natürlichkeit oder leichte Aussprache.

| Fall | Eingabe und Soll-Ergebnis | Abgefangener Fehlansatz |
| --- | --- | --- |
| M3-01 | Im separaten CV-Regelset ist `/pa/` zulässig; `/pta/` und `/pat/` sind es nicht. | Inventarmitgliedschaft mit zulässiger Rollenbesetzung gleichsetzen. |
| M3-02 | In einem eigenständigen CV-Fall mit zugelassenen Anlautphonemen `/p/` und `/t͡ʃ/` sowie Kern `/a/` hat `/t͡ʃa/` eine Anlaut- und eine Kernposition. Bei eigens lizenzierter Dauer bleibt auch der Kern von `/paː/` eine Position. | IPA-Text oder Dauer statt strukturierter Einheiten zählen. |
| M3-03 | In einem gesonderten, im Prüffall ausdrücklich festgelegten Kernregelset kann `/m/` als `[m̩]` allein einen Kern bilden, wenn M0 und M4 dies unterstützen. Eine abschließend nur nichtsilbisch festgelegte Besetzung reicht nicht. | Jeden Konsonanten als Kern verbieten oder jede beliebige Einheit ungeprüft als Kern zulassen. |
| M3-04 | Unter F sind `/plan/`, `/plan.ta/` und `/ant/` zulässig; einsilbiges `/lpan/` mit Anlaut `/lp/` und `/atn/` mit Koda `/tn/` nicht. | Sonoritätsrichtung verwechseln oder mehrere Silbengipfel im Wort verbieten. |
| M3-05 | Unter F ist `/skat/` zulässig, vorgegebenes `/a.skat/` nicht; `/as.kat/` dagegen ist zulässig. Die vorgegebene ungültige Struktur wird nicht heimlich umsegmentiert. | Wortinitiale Ausnahme ins Wortinnere übertragen oder eine einzelne Silbifizierung mit der gesamten Phonemfolge gleichsetzen. |
| M3-06 | Unter F ist `/pa.ta/` zulässig; `/pat.ta/` und `/skat.ta/` scheitern an F-Grenze. | Nur Einzelsilben prüfen oder F-S als allgemeine Prüfungsbefreiung behandeln. |
| M3-07 | In der Variante von F mit zusätzlichem Verbot von `/a.a/` scheitert `/a.a/` auch bei leeren Rändern; `/a.ta/` bleibt zulässig. | Grenzprüfungen überspringen, sobald Koda oder Anlaut leer sind. |
| M3-08 | Unter F sind `/e.ti.ke/`, `/i.ke/` und `/i.ti/` zulässig; `/e.ti.ku/` nicht. | Harmonie an neutralen Vokalen zurücksetzen, eine Standardklasse erfinden oder nur direkte Nachbarn vergleichen. |
| M3-09 | Unter F ist `/e.ti/ # /ku/` als zwei Wörter zulässig, das einzelne Wort `/e.ti.ku/` nicht. | Tatsächliche Bereichsgrenzen ignorieren oder neue Grenzen zur Reparatur erfinden. |
| M3-10 | Eine erforderliche Rolle mit abschließend bekannter leerer Auswahl kann nicht erfüllt werden. Eine noch unbekannte Auswahl ist dagegen eine offene Abhängigkeit. | Leere und unvollständige Klassen gleichsetzen oder fehlende Information als Widerspruch ausgeben. |
| M3-11 | Im unten beschriebenen Kleinstregelset bleibt das Einsilbenwort `/tat/` möglich, obwohl kein Zweisilbenwort möglich ist. | Nichterfüllbarkeit einer einzelnen Anfrage mit der Nichtexistenz einer Sprache verwechseln. |

Für M3-11 erlaubt ein eigenständiges Kleinstregelset nur die Silbe `/tat/` und
verbietet `/t.t/` über Silbengrenzen. Ein Wort aus zwei dieser Silben müsste die
verbotene Grenze enthalten; das beweist nichts gegen das erlaubte Einsilbenwort.
Die Länge ist hier nur Teil der Prüffrage, keine neue öffentliche Anfrageoption
oder allgemeine Generierungsgrenze.

## 5. Vervollständigung und Rückkopplung

Der vorgeschlagene fachliche Ablauf ist kein festgelegter Suchalgorithmus:

1. Vorhandene Rollen-, Klassen- und Bereichsangaben aus M1–M2 übernehmen.
   Fehlende Harmonie- oder Randinformation bleibt offen, statt stillschweigend
   als deaktiviert zu gelten.
2. Passende Besetzungen und noch offene Sprachregeln gemeinsam ergänzen.
   Auch erforderliche Muster brauchen tatsächlich passende Einheiten; ein
   syntaktisch lesbares Muster allein ist kein Realisierbarkeitsnachweis.
3. Lokale Silbenbedingungen und ganze Wörter gegen sämtliche anwendbaren
   Regeln prüfen. Lokale Beispiele ersetzen keinen Beleg dafür, dass die
   Bedingungen auch gemeinsam erfüllbar sind.
4. Mindestens einen passenden strukturierten Wortkandidaten als Zeugen für die
   M3-Regeln festhalten. Er belegt weder eine ausreichende Namensvielfalt noch
   die noch offene anatomische, prosodische und phonetische Gesamtprüfung in M4.
5. Bei Konflikten vorläufig erzeugte Entscheidungen in M2 oder M3 überarbeiten;
   feststehende Eingabe nicht ändern. Bei fehlender Unterstützung oder begrenzter
   Suche M1s entsprechende Diagnose liefern, nicht unbelegte Unmöglichkeit.

Erforderliche Tonverwendung oder andere bekannte M4-Anforderungen dürfen nicht
erst nach einem unwiderruflich eingefrorenen Kerninventar berücksichtigt werden.
Welche Kernrealisierungen dafür geeignet sind, wird mit M0 und M4 geprüft,
nicht allein aus dem Namen einer M2-Klasse geschlossen.

**Übergabe:** Rollen- und Klassenmuster, explizite Regelbereiche, gezielte
Ausnahmen, erlaubte/verbotene Beispiele und verbleibende M2/M4-Abhängigkeiten.
Kein vollständiges Sprachprofil behaupten, solange diese Abhängigkeiten offen
sind. Eine Präferenz oder ein hohes Auswahlgewicht kann keinen Verstoß heilen.

## 6. Vorhandene Unterstützung und offene Entscheidungen

Am Quellstand zu Commit `0ccad64` wurden folgende bestehende Bausteine gelesen:

- [Silbenstrukturen](src/syllables.rs) speichern konkrete SoundId-basierte
  Sequenzen, Rollenpräsenz, Wortpositionsangaben und Grenzpaare.
- Der [Musterparser](src/syllables/patterns.rs) zählt die Rollenpositionen und
  verlangt einen zusammenhängenden Kern. Seine Klammernotation gruppiert feste
  Komponenten; sie bedeutet **nicht** automatisch Optionalität wie in manchen
  linguistischen Beschreibungen [Q1].
- Die [Validierung](src/syllables/builder.rs) prüft unter anderem Rollen,
  erreichbare Musterkontexte, konkrete Sequenzen und Nachbarn an Silbengrenzen.
  Sie ist kein allgemeiner Klassen-, Sonoritäts- oder Harmoniegenerator.
- [Bestehende Modelltests](tests/model_contracts.rs) enthalten unter anderem
  CV-/Grenzfälle, wortinitiale Sequenzen, Codepunktabgrenzung und ein mit
  `Syllabic`-Merkmal als Kern zugelassenes Konsonantensegment. Sie implementieren
  nicht die neuen M3-Prüffälle. In diesem dokumentationsbezogenen Schritt wurden
  keine Rust-Tests neu ausgeführt.

Noch festzulegen sind die konkrete Kodierung von Klassenmustern und Regelbezügen,
der Umgang mit mehrteiligen Kernen und alternativen Silbifizierungen, die
Auswahl sprachspezifischer Sonoritätsprofile sowie weitergehende Harmonieformen
und Grenzen. F legt nur seine eigenen Fälle fest, keine Standards für alle
Sprachen. Das Produktions-Suchverfahren und seine Gewichte bleiben offen.

M3 ist damit begonnen, aber nicht als vollständig implementiert oder fachlich
abschließend entschieden markiert. Die Integration mit M2 und Abstimmung mit M4
bleibt nötig, bevor ein weiterer Prototyp oder die Integration vereinbart wird.

## 7. Quellen und Reichweite

Neu abgerufen und gelesen am **2026-12-11**:

- **Q1 — WALS, [Syllable Structure](https://wals.info/chapter/12), insbesondere §1–2 und §4.**
  Grundlage für die Unterscheidung von Inventar und Kombination, mögliche
  Silbifizierungen, Klassenmuster und die Grenzen der groben typologischen
  Zusammenhänge. Weder die Größenklassen noch ihre Stichprobenhäufigkeiten werden
  hier zu Generatorparametern oder universellen Pflichten für fiktive Sprachen.
- **Q2 — [The relative harmony of s-stop onsets: obstruent clusters and the Sonority Sequencing Principle](https://www.cambridge.org/core/books/abs/syllable-in-optimality-theory/relative-harmony-of-sstop-onsets-obstruent-clusters-and-the-sonority-sequencing-principle/E12AC7921847644489201B7AF376493A), Introduction.**
  Gelesen wurde die bereitgestellte Einleitung, nicht der vollständige
  Buchbeitrag. Sie erläutert die vereinfachte Skala und problematische
  Frikativ-Stopp-Muster. Die konkrete Ausnahme F-S ist unser Entwurf, nicht eine
  aus dieser Einleitung nachgewiesene allgemeine Analyse.

Die im [Arbeitsdokument](SPRACHMODELL.md#fachliche-referenzen) früher dokumentierte
Finnisch-Referenz, Abschnitt 6.1.2, S. 51–54, ließ sich heute wegen HTTP 403 nicht
erneut abrufen. Es wird keine neue Volltextprüfung behauptet. F-Harmonie ist ein
ausdrücklich künstliches Regelbeispiel, keine neue Aussage über das Finnische.
