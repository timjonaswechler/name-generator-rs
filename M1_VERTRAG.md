# M1: Vertrag zur Vervollständigung und Validierung

**Status: Spezifikation abgeschlossen; integrierte Laufzeitbasis im begrenzten
M2–M4-Umfang implementiert und geprüft.**

M1 liefert den fachlichen Verarbeitungsvertrag, ein Abhängigkeitsmodell und
prüfbare Abnahmefälle. Die heutige Laufzeitoperation und ihre Grenzen beschreibt
[M4_API.md](M4_API.md); dort sind C01–C13 den integrierten Prüfungen zugeordnet.
Dieses Dokument bleibt der fachliche Vertrag, keine unbegrenzte Solverzusage.
Grundlage sind der [vereinbarte Rahmen](SPRACHMODELL.md#vereinbarter-rahmen) und
[Meilenstein M1](ROADMAP.md#m1-complete-or-validate-a-language-description).

## 1. Ein Vorgang, beliebiger Informationsstand

Die Anatomie wird immer vorgegeben. Eine sprachliche Beschreibung darf fehlen,
teilweise bekannt oder vollständig sein. Der Aufrufer wählt dafür keinen Modus
und muss nicht festlegen, welches System welche Eigenschaft verantwortet.

Der Vorgang soll ein vollständiges, konsistentes Sprachprofil im unterstützten
Lautsystemmodell zurückgeben oder erklären, warum dies nicht gelingt.
Ergebnis-Pflichtangaben sind **keine zusätzlichen Eingabe-Pflichtangaben**.
Eine vollständige Grammatik, die Erzeugung einer Anatomie und kulturelle
Namenskonventionen gehören nicht zu M1.

| Vorhandene sprachliche Information | Verlangtes Verhalten |
| --- | --- |
| Keine | Fehlende Eigenschaften anhand der Regeln und anatomischen Möglichkeiten selbst ausarbeiten. |
| Teilweise | Vorhandene Angaben erhalten, Konsequenzen ableiten und die verbleibenden Lücken kompatibel schließen. |
| Vollständig und gültig | Prüfen und gegebenenfalls eindeutig ableitbare Darstellungen berechnen; keine zufällige Neugestaltung. |
| Widersprüchlich oder nicht unterstützt | Eine passende Diagnose liefern; nicht stillschweigend Angaben ändern. |

Die ersten drei Zeilen sind Beispiele desselben Vorgangs, keine
Konfigurationskategorien oder getrennten öffentlichen Schnittstellen.

## 2. Bedeutung unvollständiger Information

1. **Fehlend heißt unbekannt.** Eine fehlende Tonangabe bedeutet nicht
   automatisch „Töne verboten“. Ein fehlender Zahlenwert ist nicht null.
2. **Bekannte negative Angaben sind Information.** „Keine Töne“ oder „keine
   Koda“ darf nicht wie eine fehlende Angabe neu ausgewählt werden.
3. **Unvollständigkeit gilt auch innerhalb von Bausteinen.** Eine bekannte
   Betonungsregel legt nicht durch das Einsetzen eines Standardobjekts zugleich
   Dauer- und Tonregeln fest.
4. **Listen und Mengen dürfen nicht mehrdeutig werden.** Ein als vollständig
   bekannter Listenwert bleibt dieser Wert. Unbekannte Teile einer Sammlung
   müssen in der späteren fachlichen Repräsentation erkennbar sein. Eine leere
   bekannte Koda und ein unbekannter Auslaut sind unterschiedliche Angaben;
   ein ausdrücklich leeres vollständiges Inventar ist nicht „bitte generieren“.
5. **Normalisierung ist kein Neuentwurf.** Eine technische Darstellung darf
   vereinheitlicht werden, aber nicht die Bedeutung bekannter Angaben ändern.
6. **Keine verdeckten Eingabepflichten.** Fehlende Metadaten wie ein Anzeigename
   dürfen nicht zu verpflichtenden sprachlichen Vorgaben werden.

Wie diese Bedeutungen in Rust oder einem Dateiformat dargestellt werden, ist
keine in M1 festgelegte Syntax. Insbesondere wird keine generische
„muss enthalten / darf nicht enthalten / vollständig“-Bedienlogik eingeführt.
Die Bedeutung konkreter sprachlicher Sammlungen wird mit ihrem Fachmodell in
M2–M4 präzisiert, nicht aus der Reihenfolge oder Herkunft eines Aufrufs geraten.

## 3. Erfolgsbedingungen

Ein erfolgreiches Ergebnis erfüllt gleichzeitig:

- die vorgegebene Anatomie innerhalb des deklarierten Fähigkeitsmodells;
- sämtliche bereitgestellte sprachliche Angaben;
- die fachlichen Konsistenzregeln des unterstützten Sprachmodells;
- die für ein vollständiges Profil benötigten Angaben, einschließlich eindeutig
  beschriebener Nichtverwendung einer Eigenschaft.

Vorgegebenes bleibt bindend. Auch eine zufällig gewählte Eigenschaft darf diese
Bedingungen nicht umgehen. Falls eine vorläufig gewählte Ergänzung später in
eine Sackgasse führt, dürfen erzeugte Entscheidungen erneut betrachtet werden,
aber nicht dadurch die ursprünglichen Vorgaben abgeschwächt werden.

Eine vollständige gültige Eingabe wird inhaltlich erhalten. Abgeleitete
Darstellungen oder Prüfergebnisse sind keine zusätzlichen zufälligen
Sprachentscheidungen. Die Identität bekannter sprachlicher Einheiten darf nicht
unter dem Vorwand einer Neugenerierung ausgetauscht werden.

### Semantisches Modell

```text
A = vorgegebene Anatomie
I = bekannte sprachliche Information
V(A, I) = vollständige Profile, die im unterstützten Modell A und I erfüllen

Erfolg: Ergebnis liegt in V(A, I).
Keine Sprachangaben: I ist leer, nicht die Anatomie.
Zusätzliche Angaben: schränken passende Profile ein, überschreiben aber nichts.
Eindeutig bestimmtes Ergebnis: keine zufällige Entwurfsentscheidung nötig.
```

V ist eine Beschreibung des Vertrags, keine Anforderung, alle Sprachen
aufzuzählen oder einen bestimmten Solver einzusetzen. Aussagen über V beziehen
sich auf die deklarierte Modell-/Katalogabdeckung, nicht auf alle biologisch
möglichen Sprachen.

## 4. Ableiten und Auswählen

Zufall entscheidet nur zwischen verbleibenden zulässigen Alternativen. Sind
Werte bereits vorgegeben oder eindeutig aus anderen Angaben ableitbar, sind
sie keine freien Auswahlentscheidungen. M1 verlangt keine Gleichverteilung,
keine bestimmten Gewichte und keine Seed- oder Versionsgarantie.

Die sprachlichen Entscheidungen sind nicht unabhängig. „Jede fehlende
Eigenschaft einzeln würfeln und anschließend widersprechende Eingaben
überschreiben“ erfüllt den Vertrag nicht.

Ein mögliches fachliches Vorgehen lautet:

```text
Anatomie und bekannte Information prüfen
                    ↓
Möglichkeiten begrenzen und Konsequenzen ableiten
                    ↓
Sind noch echte Alternativen offen?
    ├─ nein → vollständiges Profil abschließend prüfen
    └─ ja   → kompatible Ergänzung wählen
                       ↓
              betroffene Abhängigkeiten erneut prüfen
                       ↓
              weiter vervollständigen oder Diagnose liefern
```

Das Diagramm schreibt keinen Algorithmus, keine feste Durchlaufzahl und keine
unwiderrufliche Filterreihenfolge vor. Eine vorläufig kompatible Ergänzung ist
noch kein Nachweis einer vollständigen Lösung; Rückkopplung und abschließende
Validierung bleiben nötig. Ein reines Verkleinern von Lautlisten reicht nicht:
physische Realisierungen und phonemische Einheiten bleiben verschiedene Objekte.

## 5. Abhängigkeitsmodell für den Übergang zu M2–M4

| Bekannte oder ermittelte Information | Was davon abhängt | Was nicht daraus folgt |
| --- | --- | --- |
| Anatomische Möglichkeiten aus M0 | Welche physischen Laute und prosodischen Ausprägungen unterstützt sind. | Dass die Sprache alle möglichen Laute verwenden muss. |
| Ein bereits feststehender sprachlicher Kontrast | Welche passenden phonemischen Unterscheidungen die Inventarbildung berücksichtigen muss. | Dass jede Reihe an jedem Artikulationsort vollständig symmetrisch sein muss. |
| Bekannte Silbenform ohne Auslaut | Dass die spätere Regelmenge keine Koda verlangen darf. | Dass alle übrigen Silben- oder Prosodieeigenschaften feststehen. |
| Geforderte Tonverwendung | Im vorhandenen Modell unter anderem die Verfügbarkeit passender Tonfähigkeiten und eines stimmhaften Kernanteils. | Dass dies erst nach einer unumkehrbaren Inventarauswahl geprüft werden darf. |
| Eine sprachliche Harmoniezuordnung | Welche Kernfolgen im jeweiligen Bereich zusammenpassen. | Dass Harmonieklassen allein aus physischer Vokalposition hervorgehen. |
| Eine kontextabhängige Aussprache | Dass ihre physischen Ausgaben unterstützt sein müssen. | Dass jede Ausgabe ein zusätzliches Phonem ist. |
| Ein vollständig bestimmtes gültiges Profil | Abschließende Validierung und eindeutig ableitbare Darstellungen. | Eine erneute zufällige Wahl bereits bekannter Eigenschaften. |

Frühe Anforderungen können spätere Kandidaten begrenzen; Erkenntnisse aus
Silben- oder Aussprachekontexten können vorläufige Entscheidungen zurückwirken
lassen. Eine einzige feste Reihenfolge aller möglichen Sprachentscheidungen
wird deshalb nicht vorausgesetzt. Den konkreten Entscheidungsgraphen liefern
die später ausgearbeiteten Fachregeln, nicht die Herkunft der Eingabedaten.

## 6. Diagnosen statt stiller Reparatur

Folgende Situationen müssen unterscheidbar bleiben; dies sind fachliche
Ergebnisbedeutungen, keine vorgeschriebenen Rust-Variantennamen:

- **Ungültige Anatomiebeschreibung:** Die anatomischen Angaben sind im Modell
  widersprüchlich. Es wird keine Ersatzanatomie erfunden.
- **Unvereinbare Angaben:** Bekannte Fakten können nicht gemeinsam erfüllt
  werden. Die betroffenen Angaben beziehungsweise Anforderungen werden benannt.
- **Nicht unterstützter Fall:** Eine benötigte Bewertung oder Regel fehlt.
  Ungeklärt wird weder als erlaubt noch als biologisch unmöglich ausgegeben.
- **Erfolglos oder begrenzt beendete Suche:** Noch kein gültiges Ergebnis ist
  gefunden. Das ist ohne Nachweis kein Beweis, dass es keine Lösung gibt.

Auch fehlende sprachliche Angaben sind für sich genommen **kein Fehler**.
Bei Anatomie ohne darstellbares Sprachprofil muss der Generator einen passenden
modellbezogenen Befund liefern, nicht eine ungültige Sprache als Erfolg.

Ein Suchverfahren und seine Ressourcenpolitik müssen später vereinbart werden.
Ein diagnostizierter Widerspruch darf nicht als bloße Sucherschöpfung kaschiert
werden; umgekehrt darf eine abgebrochene Suche nicht als Widerspruch ausgegeben
werden, wenn dieser nicht nachgewiesen wurde.

## 7. Laufzeit-Abnahmefälle

Die Soll-Ergebnisse folgen aus dem vereinbarten Vertrag und unabhängig
nachvollziehbaren Beispielen, nicht aus dem bestehenden Prototyp. Die Fälle
werden inzwischen durch die [M4-Profilprüfungen](tests/profile_contracts.rs)
im unterstützten Modell ausgeführt; die [Zuordnung](M4_API.md#laufzeitnachweise-und-m1-zuordnung)
benennt die Nachweisgruppen.

Die positiven `/ta/`-Referenzen mit und ohne Lippen sind unabhängig vom
getesteten Generator vorgegeben und geprüft. Ein unbegründetes „keine Lösung“
besteht C01 nicht. Die weiteren Erwartungswerte folgen den unten unverändert
festgehaltenen Bedingungen; Generatorausgaben sind keine Sollwertquelle.

| Fall | Eingabe beziehungsweise kontrollierte Situation | Erwartetes Ergebnis | Abgefangener Fehlansatz |
| --- | --- | --- | --- |
| C01 | Je eine unterstützte Referenzanatomie mit und ohne Lippen, keinerlei sprachliche Angaben. | Jeweils ein vollständiges gültiges Profil, soweit das unterstützte Modell eines zulässt. | Zusätzliche Pflichtfelder verlangen oder unabhängig von der Anatomie immer ein menschliches Standardprofil zurückgeben. |
| C02 | Anatomie und ausdrückliches Tonverbot; andere Eigenschaften offen. | Tonverbot bleibt erhalten; fehlende Eigenschaften werden kompatibel ergänzt. | Bei unvollständiger Eingabe alle Angaben durch einen neuen Zufallsentwurf ersetzen. |
| C03 | Vollständige gültige sprachliche Beschreibung. | Inhaltlich gleichwertiges validiertes Profil ohne zufällige Entwurfsentscheidung. | Trotz vollständiger Information Inventar oder Regeln neu wählen. |
| C04 | Nur die Betonungsregel ist bekannt; Ton- und Dauerangaben fehlen. | Die Betonung ist vorgegeben; die übrigen Angaben werden nicht durch ein Standardobjekt zu festen Eingaben. | Fehlende verschachtelte Information mit Default-Werten verwechseln. |
| C05 | Explizit keine Koda versus keine Angabe zur Koda. | Nur im ersten Fall ist Koda-Verwendung durch die Eingabe ausgeschlossen. | Bekanntes Nichtverwenden und unbekannte Information gleich behandeln. |
| C06 | Ausdrücklich vollständig bekanntes, aber leeres Inventar. | Ungültige Inventarangabe diagnostizieren; die bekannte leere Liste nicht als fehlend auffüllen. | Leere Werte pauschal als unbekannt behandeln. |
| C07 | Anatomie ohne Lippen und ein ausdrücklich vorgegebenes /p/. | Anatomische Unvereinbarkeit diagnostizieren; weder Lippen ergänzen noch /p/ still entfernen. | Vorhandene Angaben ändern, bis eine Ausgabe gültig aussieht. |
| C08 | Ein laut M0 nicht unterstützter Laut ist ausdrücklich verlangt. | Unterstützungslücke kenntlich machen, ohne Möglichkeit oder Unmöglichkeit zu behaupten. | Unbekanntes als bestätigt möglich oder definitiv unmöglich behandeln. |
| C09 | Ein kontrollierter Fall lässt nach Ableitung nur ein vollständiges Profil zu. | Dieses Profil ohne freie Zufallsentscheidung bestimmen. | Für bereits erzwungene Ergebnisse künstlich Auswahlmöglichkeiten erzeugen. |
| C10 | Bekannte CV-only-Regel zusammen mit einer verlangten Koda. | Widerspruch benennen, statt eine der Angaben zu überschreiben. | Konflikte durch letzte Zuweisung oder Defaults verdecken. |
| C11 | Suche endet kontrolliert vor einem Ergebnis oder Unmöglichkeitsnachweis. | Suchabbruch vom nachgewiesenen Widerspruch unterscheiden; kein ungültiger Erfolg. | Erfolglosigkeit als Beweis einer unmöglichen Sprache ausgeben. |
| C12 | Eine zufällig ergänzte Eigenschaft kollidiert später mit einer vorgegebenen. | Bei erneuter Ergänzung nur erzeugte Entscheidungen zurücknehmen; die vorgegebene bleibt bindend. | Rückkopplung durch Abschwächen der Eingaben lösen. |
| C13 | Ein kontrollierter Entscheidungsraum enthält genau eine offene Entscheidung mit zwei zulässigen, zur Auswahl stehenden Alternativen. Die Test-Auswahlquelle wählt einmal die erste, einmal die zweite. | Die Ergänzung folgt jeweils dieser Wahl; sämtliche bekannten Angaben bleiben erhalten. | Trotz freier Auswahl immer eine fest eingebaute Antwort liefern. |

C04 und C05 werden nicht allein durch einen bestimmten ausgegebenen Wert
bewertet: Eine offene Eigenschaft kann zufällig denselben Wert erhalten wie
eine explizite Vorgabe. Geprüft werden muss die unterschiedliche Bedeutung der
Eingabe im späteren Entscheidungs-/Abhängigkeitsmodell. C03 und C09 benötigen
entsprechend einen Nachweis, dass keine freie Entwurfsentscheidung angefordert
wurde; eine lediglich wiederholbare Ausgabe reicht nicht. Für C13 stammen die
zulässigen Alternativen und erwarteten Folgen aus einer vorab festgelegten
Testkonstellation, nicht aus aufgezeichneten Ausgaben des getesteten Generators.
Die kontrollierte Auswahl verlangt keine bestimmte öffentliche RNG-Schnittstelle
oder Wahrscheinlichkeitsverteilung.

## 8. Vorhandene Bausteine und Grenzen der Nachweise

- [`language::system`](src/language/system.rs) implementiert inzwischen die
  gemeinsame M2–M4-Profiloperation. Die [35 Profilprüfungen](tests/profile_contracts.rs)
  repräsentieren C01–C13 und M4-Fälle, innerhalb der in [M4_API.md](M4_API.md)
  benannten Modellgrenzen. Natürlichkeit und allgemeine Solvervollständigkeit
  werden daraus nicht abgeleitet.
- [LanguageDraft und LanguageProfile](src/language.rs) sowie der
  [Builder](src/language/builder.rs) prüfen bereits vollständig angegebene
  Konfigurationen. Sie implementieren nicht den hier beschriebenen
  Vervollständigungsvorgang.
- Bei einer direkten Übernahme von `LanguageDraft` als Teilbeschreibung ginge
  Unbekanntheit verloren: dessen Serde-Standard für Prosodie und die
  [Prosodie-Defaults](src/prosody/rules.rs) setzen konkrete Werte. Sie dürfen
  nicht ungeprüft als Aussagen einer unvollständigen Eingabe gelten.
- [Modelltests](tests/model_contracts.rs) decken unter anderem vollständige
  Revalidierung, Anatomieausschlüsse und Positionskonflikte ab.
  [Prosodietests](tests/prosody_contracts.rs) prüfen unter anderem
  Fähigkeitsgrenzen und Anforderungen an Töne.
- Die älteren Modell-/Prosodietests allein liefern nur Teilnachweise, keinen
  Ersatz für die integrierten C01–C13-Fälle. Das
  [isolierte Experiment](prototypes/phonology/README.md) ist ebenfalls kein
  Referenzgenerator oder festgelegter Algorithmus für diesen Vertrag.

## 9. Abschluss von M1 und Übergabe

Der **Spezifikationsanteil von M1 ist abgeschlossen**:

- Einzige Pflichteingabe, mögliche Informationsstände und Erfolg sind definiert.
- Erhalt bekannter Angaben, Bedeutung fehlender Information und Zufallsspielraum
  sind beschrieben, ohne Zuständigkeiten zwischen Systemen festzulegen.
- Abhängigkeiten, Rückkopplung und unterschiedliche Diagnosen sind abgegrenzt.
- Die Abnahmefälle benennen erwartetes Verhalten und plausible Gegenfehler.

Die Laufzeitverpflichtungen bleiben erhalten und haben jetzt die oben
verlinkten integrierten Nachweise im begrenzten M2–M4-Modell. Das ist keine
Freigabe für weitere Meilensteine oder beliebige neue Regelarten.
Die folgende Tabelle dokumentiert die ursprüngliche Übergabe; den aktuellen
Umsetzungsstand führen die jeweiligen M2–M4-API-Referenzen.

| Weiterer Meilenstein | Konkrete Übergabe aus M1 | Dort noch auszuarbeiten |
| --- | --- | --- |
| M2 | Bekannte Fakten bewahren und mögliche Inventare abhängig von Anatomie und Anforderungen vervollständigen. | Phonem-/Klassenmodell, konkrete Kontrastentscheidungen, Darstellung teilweise bekannter Sammlungen und Auswahlverfahren. |
| M3 | Bekannte Positions-/Musterangaben erhalten und fehlende Regeln realisierbar ergänzen. | Klassenmuster, Sonorität, Harmonie, Geltungsbereiche und Sonderfälle. |
| M4 | Bekannte prosodische und Ausspracheangaben erhalten; erst ein vollständiges konsistentes Profil akzeptieren. | Konkrete Datenrepräsentation, Realisierung, Prosodie-/Schreibregeln und gemeinsame Abschlussvalidierung. |
| M2–M4 gemeinsam | Widerspruch, Unterstützungslücke und erfolglose Suche nicht vermischen. | Implementierungsstrategie, technische Fehlerform und Such-/Ressourcenpolitik ohne erfundene Standardwerte. |

Es gibt keine offene Entscheidung darüber, **wer** bestimmte Sprachmerkmale
liefern muss. Offen bleiben die konkreten Fachmodelle und ihre technische
Umsetzung, nicht der hier festgelegte Verarbeitungsvertrag.
