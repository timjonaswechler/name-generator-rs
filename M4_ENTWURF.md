# M4 — Aussprache, Prosodie und vollständiges Sprachprofil

**Status: begrenzte nichtkaskadierende M4-Basis implementiert und geprüft.**

Die konkrete Schnittstelle, Auswahlpolitik und Grenzen stehen in [M4_API.md](M4_API.md).

M4 soll die vorläufigen [M2-Inventare](M2_API.md) und [M3-Regeln](M3_API.md)
mit konkreter Aussprache, Dauerlizenzen, Betonung, Ton und Schreibkonventionen
zu einem gemeinsam geprüften Profil verbinden. Diese Integration existiert nun
in [`language::system`](src/language/system.rs); der SoundId-basierte Pfad bleibt
als ältere, getrennte Schnittstelle bestehen.

Dieses Dokument unterscheidet den vereinbarten [M1-Vertrag](M1_VERTRAG.md)
von den unten erklärten Modellentscheidungen und noch offenen Erweiterungen.
Es ersetzt die konkrete API-Referenz nicht und legt keine allgemeine
phonologische Prozesssprache fest. Die Beispiele
sind bewusst gesetzte Testsprachen, keine Standards für alle Sprachen.

## 1. Was unverändert gilt

- **Nur Anatomie ist Pflichteingabe.** Alle sprachlichen Angaben dürfen fehlen,
  teilweise bekannt oder vollständig sein. Ein Anzeigename ist keine neue
  fachliche Eingabepflicht.
- Dieselbe Vervollständigung erhält bekannte Angaben, leitet Konsequenzen ab
  und wählt nur noch offene Alternativen. Vollständig bestimmte gültige
  Angaben werden nicht zufällig neu entworfen.
- Unbekannt, ausdrücklich verboten und eine bekannte abgeschlossene leere
  Sammlung bleiben verschieden, auch innerhalb der Prosodie oder Schreibung.
- Erzeugte M2/M3/M4-Entscheidungen dürfen erneut betrachtet werden; ursprüngliche
  Angaben und sprachqualifizierte Phonemidentitäten bleiben bindend.
- Ein Profil ist erst vollständig, wenn seine offenen Abhängigkeiten geprüft
  aufgelöst sind. Ein M3-Wortzeuge allein ist noch kein Aussprachenachweis.
- Softwaregültigkeit bedeutet weder empirisch bestätigte Physiologie noch
  Natürlichkeit, Wohlklang oder leichte Aussprache.

## 2. Vorhandene Unterstützung und Integrationslücken

| Vorhandener Baustein | Vor M4 implementiert | M4-Übergabe, inzwischen in der Basis angebunden |
| --- | --- | --- |
| [M2-System](src/phonology/system.rs) | Lokale Phoneme, kanonische und weitere physische Realisierungen, Klassen, Rollenunterstützung und Abhängigkeiten. | Kontextabhängig tatsächlich verwendete Ausgaben festlegen; offene und abgeschlossene Kandidatenmengen beachten. |
| [M3-Modell](src/phonotactics.rs) | Phonemische Wörter, Regelprüfung, Silbifizierung und erneute Ergänzung unter ursprünglichen Fakten. | Mit realer Aussprache und Prosodie gemeinsam prüfen, statt M3-Erfolg als M4-Erfolg zu übernehmen. |
| [M3-Suche](src/phonotactics/search.rs) | Wortzeugen und endliche Fortsetzungszustände für M3-Regeln. | M4-relevante Bedingungen in die Suche beziehungsweise ihre Zustandsäquivalenz aufnehmen. |
| [Prosodie](src/prosody.rs), [Regeln](src/prosody/rules.rs) | Dauerkategorien, feste/lexikalische Betonung, Tonkonturen und Register; anatomische Prüfung. | Dauer je sprachlichem Phonem beziehungsweise Position und Prosodie auf der neuen Wortebene. Die alten Dauermengen unterscheiden nur Vokale/Konsonanten. |
| [Schreibung](src/orthography.rs), [Prosodieschreibung](src/prosody/spelling.rs) | Getrenntes Rendering, Wiederholung/Affixe, explizites Weglassen und Fehler bei fehlenden Zuordnungen. | Zuordnungen zu sprachlichen Phonemen statt nur physischen SoundIds; vollständige beziehungsweise partielle Angaben unterscheiden. |
| [Bisheriges Sprachprofil](src/language/builder.rs) | Vollständig vorgegebene SoundId-Konfigurationen prüfen und Wörter rendern. | M2–M4 gemeinsam vervollständigen und validieren. Alte Serde-Defaults dürfen keine unbekannten Angaben in bekannte Nichtverwendung verwandeln. |

Die Tabelle erklärt die Übergabe aus den bestehenden Grundlagen. Die neue
[M4-Suite](tests/profile_contracts.rs) prüft die Integration. Vorhandene Typen
werden dort wiederverwendet, wo ihre Bedeutung passt; unterschiedliche Ebenen
werden nicht durch bloßes Umbenennen zusammengelegt.

## 3. Umgesetzter Verarbeitungsvertrag

```text
vorgegebene Anatomie + beliebig vollständige sprachliche Angaben
                           ↓
              M2/M3/M4 gemeinsam vervollständigen
              und sämtliche bekannten Fakten erhalten
                           ↓
              unveränderliches geprüftes Sprachprofil
                           ↓
       strukturierte phonemische Wortform + Wortangaben
          ├─ phonemische Darstellung
          ├─ Kontextrealisierung → physische Form → phonetische IPA
          └─ phonembezogene Schreibkonvention → praktische Schreibung
```

Profilentwurf und die Bearbeitung eines Wortes sind verschiedene Aufgaben.
Ein fertiges Profil wird nicht für jedes neue Wort neu entworfen. Fehlende
Wortangaben dürfen innerhalb seiner Regeln ergänzt werden; vorhandene Grenzen,
Dauern, Betonungen oder Töne werden nicht stillschweigend geändert.

Die physische Ausgabe soll ihre Herkunft behalten: Welche Phonemverwendung
hat welche physischen Segmente erzeugt? Eine mehrteilige Realisierung erzeugt
nicht automatisch neue Phoneme oder zusätzliche M3-Musterpositionen. Die
gegebene Silbifizierung bleibt erhalten; Prozesse mit neuer Silbifizierung
bedürfen eines eigenen unterstützten Modells.

Phonemische Anzeigenotation und praktische Schreibung sind ebenfalls keine
Identitäten. Phonem-IDs werden weder als IPA gelesen noch mit SoundIds gleichgesetzt.

## 4. Erste Aussprache-Regelsemantik

Die begrenzte Produktionsschicht verwendet folgenden Ablauf:

1. Eine Regel benennt Zielphoneme oder M2-Klassen, ihre Silbenrolle und einen
   expliziten phonemischen Nachbarkontext. Wort-/Silbenränder sind eigene
   Bedingungen, keine Zeichen in einem IPA-String.
2. Der Kontext wird auf der unveränderten phonemischen Eingabe geprüft.
   Direkte Nachbarschaft kann innerhalb eines Wortes eine Silbengrenze
   überschreiten; eine Wortgrenze wird nicht übergangen.
3. Die Regel wählt eine physische Realisierung für die betreffende
   Phonemverwendung. Ohne passende Sonderregel gilt die kanonische Grundlage,
   soweit sie mit Dauer, Rolle und den übrigen Regeln vereinbar ist.
4. Jede verwendete Ausgabe muss M0 und die anatomischen Dauerbedingungen
   bestehen. Ein möglicher Oberflächenlaut muss kein Inventarphonem sein.
5. Zugleich passende Regeln mit unvereinbaren Ausgaben sind kein implizites
   „erste/letzte gewinnt“. Der betroffene Kontext benötigt eine Diagnose.

**Diese Semantik ist nach Freigabe als Produktionsbasis umgesetzt.** Sie
unterstützt kontextabhängige Allophonauswahl, aber noch keine Kaskaden, bei denen
Ausgabe A erst den physischen Kontext für Prozess B erzeugt. Solche Kaskaden
benötigen ausdrücklich definierte Stufen, Eingabeebenen und Reihenfolge.
Mehrstufige Prozesse, Tilgung, Epenthese und Verschiebungen zwischen Silbenrollen
werden im ersten Schritt nicht durch einen allgemeinen String-Ersetzer simuliert.

## 5. Dauer, Betonung und Ton

### Dauer: physische Möglichkeit ist keine Sprachlizenz

Die Sprache kann für `/a/` nur normale Dauer und für `/e/` normale sowie lange
Dauer erlauben, obwohl die Anatomie beide verlängern könnte. Diese Beispielwahl
ist nicht universell. Ein langes Phonemvorkommen zählt weiterhin als eine
phonemische Position.

M2-`Realization` enthält schon eine Lautfolge **mit Dauern**. Daher darf M4 eine
bekannte abgeschlossene Realisierungsliste nicht stillschweigend als frei
veränderliche Lautschablone umdeuten. Die Umsetzung schneidet die
Dauerlizenz mit diesen bekannten physischen Möglichkeiten; bei
offenen Realisierungen dürfen unterstützte Varianten ergänzt werden. Eine
Änderung dieser Bedeutung müsste vorher ausdrücklich festgelegt werden.

Bei einer mehrteiligen physischen Ausgabe ist eine einzelne M3-Dauerangabe
nicht automatisch auf alle Bestandteile zu kopieren. Eine solche Angabe
benötigt eine eindeutige Abbildung beziehungsweise einen erklärten Träger;
fehlt die unterstützte Bedeutung, ist der Fall ungeklärt statt beliebig gelöst.
`TimingRule::Scalar` beschreibt dafür Lizenz und Träger; `Reference` erhält
eine erklärte physische Zeitfolge ohne unbegründete skalare Dauerannahme.

### Betonung

Feste randbezogene und lexikalische Betonung bleiben unterscheidbar. Ein für
seinen festgelegten Abstand zu kurzes Wort wird abgewiesen, nicht umbetont.
Fehlende Wortbetonung darf dagegen durch eine eindeutige feste Regel abgeleitet
werden. Bekannte Betonung an anderer Stelle ist kein fehlender Wert.

### Ton

Verbotene, optionale und erforderliche Töne bleiben verschieden. Fehlende
Toninformation wird nicht durch das alte Defaultobjekt zu „verboten“.
Kontur und Register müssen zur Anatomie passen. Im vorhandenen Modell braucht
ein tatsächlich verwendeter Ton einen **stimmhaften Anteil im realisierten
Kern**, nicht nur einen kanonisch stimmhaften Phonemdatensatz. Ein
Entstimmungsallophon kann deshalb eine zusätzliche Unvereinbarkeit erzeugen.
Sonoritätsränge werden dafür nicht als Tonhöhen verwendet.

## 6. Schreibung und durchgerechnetes Beispiel

Die erste umgesetzte praktische Schreibung bezieht sich auf Phoneme.
Sie muss deshalb nicht bei jedem Allophon wechseln. Bewusst nicht geschriebene
Länge, Betonung oder Töne benötigen eine ausdrückliche Konvention; fehlende
Zuordnungen werden beim Rendern nicht übergangen. Während der
Profilvervollständigung dürfen dagegen tatsächlich unbekannte Zuordnungen
kompatibel ergänzt werden. Die spätere Eingabeform muss einzelne bekannte
Zuordnungen von ausdrücklich abgeschlossenen Tabellen unterscheiden.

Eine native Schrift ist keine Voraussetzung. Die Auswahl einer gut lesbaren
Romanisierung für die Zielgruppe bleibt eine eigene Gestaltungsentscheidung,
kein durch IPA oder einen grünen Test bereits gelöstes Problem.

**Künstliches Referenzbeispiel, keine Generatorvorgabe:**

- Phoneme `/p a n k/`; zulässige Wortstruktur ergibt `/pan.ka/`.
- `/a/` hat die bekannten physischen Varianten `[a]` und `[aː]`; beide Dauern
  sind sprachlich lizenziert. Die anderen Phoneme verwenden normale Dauer.
- `/n/` hat `[n]` und `[ŋ]` als physische Kandidaten. Die Regel wählt `[ŋ]`
  unmittelbar vor `/k/` innerhalb eines Wortes, auch über die Silbengrenze.
- Das erste `/a/` ist ausdrücklich lang, das zweite ausdrücklich normal.
  Hauptbetonung liegt fest auf der ersten Silbe; Töne sind verboten.
- Schreibung: `p`, `a`, `n`, `k`; langes `a` wird `aa`, Betonung bleibt
  ausdrücklich ungeschrieben.

Daraus folgen, mit zur Erklärung sichtbar gemachten Silbengrenzen:

| Ebene | Erwartete Darstellung |
| --- | --- |
| Phonemisch | `/ˈpaːn.ka/` |
| Phonetisch | `[ˈpaːŋ.ka]` |
| Praktische Schreibung | `paanka` |

`[ŋ]` führt hier weder ein `/ŋ/`-Phonem noch automatisch die Schreibung `ng`
ein. Die Oberflächenform und ihre Dauer müssen unabhängig M0 bestehen.
Die Erwartung ist von Hand aus den angegebenen Regeln abgeleitet und inzwischen
im [Cargo-Beispiel](examples/profile.rs) sowie den M4-Vertragsprüfungen bestätigt.
Das ist kein Natürlichkeits- oder Lesbarkeitsnachweis.

## 7. Gemeinsame Prüfung und Rückkopplung

**Nur den ersten M3-Wortzeugen auszuprobieren reicht nicht.** Ein Einsilbenwort
scheitert etwa an einer festen Betonung auf der zweiten Silbe; daraus folgt
nicht, dass eine Sprache mit gültigen Zweisilbenwörtern unmöglich ist. Ebenso
kann eine andere Phonemwahl bei gleicher Silbenzahl realisierbar bleiben.

Eine M4-Suche muss deshalb ihre eigenen Bedingungen berücksichtigen. Zwei
Wortanfänge können für M3 denselben Fortsetzungszustand haben, sich für
kontextabhängige Aussprache oder Prosodie aber unterscheiden. Ein bloßer
Endprüfungs-Callback hinter unveränderter M3-Zustandszusammenfassung ist dafür
kein allgemeiner Vollständigkeitsnachweis. Die Umsetzung ergänzt deshalb den
Suchzustand um eine offene Silbe, linken Nachbarn, relevante Rand-/Tiefenangaben
und gegebenenfalls erfüllte Realisierungsanforderungen. Eine gezielte
Negativkontrolle bestätigt die Erkennung einer unzulässigen Zusammenfassung.
Es gibt keine erfundene Standardgrenze für Wortlänge oder Wiederholungsversuche.

Erzeugte Entscheidungen dürfen über die vorhandene M2/M3-Rückkopplung revidiert
werden. Erzeugte Entscheidungen dürfen nicht durch `to_draft()` versehentlich
zu ursprünglichen Vorgaben eingefroren werden; bekannte Fakten dürfen beim
Neubauen nicht verloren gehen. Nach einer Änderung müssen
Wortzeugen, Klassensichten und davon abhängige Darstellungen neu geprüft werden.

Auch `SharedCanonical` aus M2 darf nicht einfach gelöscht werden: Zwei IDs mit
gleicher kanonischer Aussprache werden weder automatisch zusammengelegt noch
allein durch unterschiedliche Schreibungen als phonologisch erklärt betrachtet.
Eine unterstützte Kontext-/Kontrastanalyse muss die Abhängigkeit klären;
andernfalls bleibt die Modelllücke sichtbar, kein angeblich fertiges Profil.

Konflikt, ungültige Anatomie, fehlende Modellunterstützung und erschöpfte Suche
bleiben verschieden. Ein Scheitern der betrachteten Ergänzungen beweist nicht
die Unmöglichkeit aller anderen Sprachen.

## 8. Abnahmefälle und Laufzeitnachweise

Die folgenden Fälle sind inzwischen in [35 Vertragsprüfungen](tests/profile_contracts.rs)
umgesetzt und ausgeführt. Erwartungswerte stammen aus den erklärten Regeln und
dem M1-Vertrag, nicht aus aufgezeichneten Generatorausgaben.

| Fall | Kontrollierte Konstellation | Erwartung / abgefangener Fehler |
| --- | --- | --- |
| M4-01 | Das vollständige Referenzbeispiel aus Abschnitt 6. | Getrennte phonemische/phonetische Darstellung und `paanka`; `[ŋ]` erzeugt kein neues Phonem. |
| M4-02 | `/n/` vor `/k/` innerhalb einer Silbe, über eine innere Silbengrenze, vor `/p/` und über eine Wortgrenze. | Nur die beiden deklarierten `/k/`-Kontexte lösen die Wortregel aus; kein globales Ersetzen von `n`. |
| M4-03 | Verlangte physische Allophonausgabe ist unmöglich beziehungsweise laut M0 nicht unterstützt. | Passende unterschiedliche Diagnose; keine stille Rückkehr zur kanonischen Aussprache. |
| M4-04 | Zwei am selben Vorkommen passende Regeln verlangen unterschiedliche Ausgaben; Listenreihenfolge wird vertauscht. | Unter der vorgeschlagenen nichtkaskadierenden Semantik bleibt die Unvereinbarkeit sichtbar; keine zufällige Priorität. |
| M4-05 | `/a/` ist sprachlich nur normal, `/e/` normal/lang; beide sind anatomisch verlängerbar. | Langes `/a/` ablehnen, langes `/e/` erlauben. Die Länge belegt keinen zweiten M3-Platz. |
| M4-06 | Geschlossene M2-Ausgaben ohne benötigte Dauervariante versus offene Ausgaben; mehrteilige Ausgabe ohne eindeutige Dauerabbildung. | Geschlossene Fakten nicht erweitern; offene Lücken dürfen ergänzt werden. Mehrdeutige Dauer nicht auf alle Teile verteilen. |
| M4-07 | Feste Betonung auf der zweiten Silbe: ein und zwei Silben; zusätzlich eine abweichend vorgegebene Wortbetonung. | Zu kurzes Wort und widersprechende bekannte Betonung ablehnen; fehlende Betonung im passenden Wort eindeutig ableiten. |
| M4-08 | Erforderlicher Ton, kanonisch stimmhafter Kern, aber entstimmte konkrete Ausgabe; passende stimmhafte Gegenform. | Nicht bloß den kanonischen Datensatz prüfen. Die passende stimmhafte Form kann gültig bleiben. |
| M4-09 | Nur Betonung bekannt; daneben explizites Tonverbot sowie unbekannte Tonangaben in getrennten Fällen. | Verschachtelte Unbekanntheit erhalten und echtes Verbot bewahren; kein pauschales Prosodie-Default. |
| M4-10 | Fehlende Schreibzuordnung versus ausdrückliches Weglassen einer prosodischen Markierung. | Renderfehler und bewusste Konvention unterscheiden; keine lautlose Auslassung. Partielle Profilangaben sind noch zu vervollständigen. |
| M4-11 | Erster M3-Zeuge scheitert an M4, ein unabhängig vorgegebener anderer Zeuge derselben Sprache erfüllt alles. | Die gültige Sprache finden beziehungsweise ein Suchlimit melden; nicht anhand des ersten Fehlers Unmöglichkeit behaupten. |
| M4-12 | Zwei verschiedene Phoneme teilen ihre kanonische Ausgabe; nur die Schreibung unterscheidet sich. | Keine automatische Verschmelzung und keine durch Schrift vorgetäuschte Auflösung von `SharedCanonical`. Eine echte unterstützte Kontextunterscheidung ist gesondert positiv zu prüfen. |
| M4-13 | Vollständiges Profil und vollständig bestimmte Wortangaben, anschließend erneute Prüfung/Serialisierungsrunde. | Bekannte Einheiten, Regeln und Darstellungen erhalten; keine freie Zufallsentscheidung und keine Veränderung des fertigen Profils durch weitere Wörter. |
| M4-14 | Anatomie-only, partielle und vollständige Beschreibung samt M1-Fällen C01–C13. | Dieselbe vollständige Profiloperation ohne zusätzliche fachliche Pflichtfelder. Gültige positive Referenzprofile werden unabhängig festgelegt; unbegründete Fehlermeldungen bestehen den Fall nicht. |

Konkrete Fixtures liegen in der verlinkten Suite. Die [M4-API-Referenz](M4_API.md#laufzeitnachweise-und-m1-zuordnung)
ordnet auch C01–C13 den integrierten Nachweisgruppen zu. Die Tabellen ersetzen
weder den M1-Vertrag noch erweitern sie die implementierte Modellabdeckung.

## 9. Umgesetzte Basis und nächste Erweiterungen

Die nichtkaskadierende Kontextrealisierung, Herkunftsabbildung,
phonembezogenen Dauerlizenzen und getrennte Schreibung sind in der
Produktionsbibliothek umgesetzt, nicht in einem weiteren isolierten Prototyp.
Vorhandene Betonungs-/Tontypen sind ohne Prosodie-Defaults als Eingabefakten
angebunden. Gemeinsame Vervollständigung und M4-bewusste Suche liefern ein
geprüftes Profil und konkrete Wörter; M1/M4-Fälle werden im integrierten Pfad
geprüft. Ein einzelnes Aussprachebeispiel ist nicht der einzige Nachweis.

**Offen bleiben:** Kaskaden, stressabhängige oder reichere Prozesskontexte,
Tilgung, Epenthese, neue Silbifizierung, umfassendere Kontrastanalyse und
empirisch bewertete Schreibkonventionen. Die in M4_API.md dokumentierte
Ergänzungspolitik ist technisch, nicht empirisch kalibriert.

Als Nächstes folgt die M5-Modellbesprechung: Wort-/Namenssampling aus einem
unveränderten Profil mit vereinbarter Anfrage-, Häufigkeits- und Fehlersemantik.
Lesbarkeit und Natürlichkeit werden dabei nicht aus grünen Strukturtests abgeleitet.
