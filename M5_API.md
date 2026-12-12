# M5 — profilgebundenes Wort- und Namenssampling

**Status: endliche Anfragen, Grundform-Längenprofile und automatische Längenwahl
implementiert.** Vollständige Wortschablonen, gewichtete Silbenformen und
empirische Lesbarkeits-/Natürlichkeitsbewertung bleiben offen.

[`language::system::sampling`](src/language/system/sampling.rs) erzeugt neue
Formen aus einem festen [M4-Profil](M4_API.md). Wörter werden aus seinen Regeln
zusammengesetzt, nicht aus einer Tabelle fertiger Namen entnommen. Ein Ergebnis
ist weiterhin ein Namenskandidat ohne automatisch erfundene Bedeutung oder Kultur.

## Einstieg

```sh
cargo run --locked --example names
cargo test --locked --test sampling_contracts
```

Das [ausführbare Beispiel](examples/names.rs) definiert eine winzige CV-Sprache
und verlangt acht unterschiedliche Schreibungen mit automatisch gewählten
Längen. Zwei und drei Silben erhalten ausdrücklich vorgegebene Gewichte 3 und 7;
das ist keine harte Obergrenze und kein Bibliotheksdefault für Namenslängen.

Auf einem vorhandenen `CompletedLanguage`:

```rust
use name_generator::language::system::{CompletedLanguage,
    sampling::{SamplingOptions, SyllableCount}};

fn print_names(language: &CompletedLanguage) -> Result<(), Box<dyn std::error::Error>> {
    let words = language.sample_names_with_rng(
        8, SyllableCount::Automatic, &mut rand::thread_rng(),
        SamplingOptions { search_budget: Some(50_000), ..Default::default() },
    )?;
    for word in words {
        println!("{} /{}/ [{}]", word.spell()?, word.phonemic(), word.ipa());
    }
    Ok(())
}
```

Das explizite Beispielbudget ist eine Ressourcenentscheidung, kein Sprachlimit.
Nicht jedes gültige Profil muss jeden Ausgabeumfang erfüllen können. Bei einem
Fehler werden weder Regeln noch Inventar neu entworfen. Anatomie bleibt die
einzige fachliche Pflichteingabe bei der **Profilerstellung**; das neue
Längenprofil darf ebenfalls fehlen oder teilweise bekannt sein.

## Schnittstellen und Ergebnisse

| Methode auf `CompletedLanguage` | Ergebnisbedeutung |
| --- | --- |
| `sample_words(count, length)` | Unterschiedliche phonemische Wortformen ohne Zurücklegen; Homographen bleiben erhalten. |
| `sample_names(count, length)` | Zusätzlich unterschiedliche tatsächliche Schreibungen innerhalb dieses Aufrufs. |
| `sample_words_with_rng` / `sample_names_with_rng` | Dieselben Operationen mit vorgegebener Auswahlquelle und `SamplingOptions`. |
| `lengths()` | Das unveränderliche vervollständigte Grundform-Längenprofil. |

Erfolg ist `Ok(Vec<PronouncedWord>)` mit **genau** der verlangten Anzahl.
Die Wörter behalten ihre geprüfte Aussprache, Prosodie und Profilbindung.
`phonemic()`, `ipa()`, `spell()` und `to_description()` stammen aus M4.
Neue Aufrufe verändern weder Profil noch frühere Wörter.

Eine Wortform wird durch sprachqualifizierte Phoneme, Rollen/Silbengrenzen und
verwendete Dauer-, Betonungs- und Tonangaben unterschieden. Bloße freie
Allophonvarianten vervielfachen die Wortformkapazität nicht. Die konkrete
zulässige physische Ausgabe bleibt im Ergebnis erhalten.

## Anfragen und Grundformgrenzen

| `SyllableCount` | Bedeutung |
| --- | --- |
| `Automatic` | Länge nach dem festen Profil unter den M3/M4-realisierbaren Möglichkeiten auswählen. |
| `Exact(n)` | Genau diese positive Länge, zusätzlich zu Profil und Auswahlpolitik. |
| `Range { min, max }` | Inklusiver positiver, geordneter Bereich; Profilgewichte innerhalb des Bereichs anwenden. |

Gezählt werden strukturierte Silben, nicht Schriftzeichen, IPA-Codepunkte oder
Segmentdauer. Eine Affrikate oder ein langer Vokal fügt keine Silbe hinzu.
Eine exakt unerfüllbare Länge wird nicht gekürzt. Ein Bereich kann andere
enthaltene zulässige Längen nutzen, ohne das Profil zu verändern.

Harte **Grundformgrenzen** gelten für die M5-Erzeugung, nicht für jedes
M4-Wort: `complete_word` kann eine phonotaktisch gültige längere Form prüfen.
Damit werden spätere Komposita oder flektierte Wörter nicht vorab durch eine
Grundformpräferenz verboten. Morphologie wird dadurch noch nicht implementiert.

Ausgabeumfang null liefert bei gültiger Anfrage `Ok([])` ohne Zufallsauswahl,
auch bei Arbeitsbudget null. Ungültige Längengrenzen bleiben Fehler.

## Längenprofil: Fakten, offene Teile und technische Ergänzung

[`LanguageDescription.lengths`](src/language/system/lengths.rs) ist ein
`LengthProfileDraft`. Seine Bestandteile bleiben unabhängig vervollständigbar:

| Bestandteil | Bedeutung fehlender beziehungsweise bekannter Information |
| --- | --- |
| `allowed: Option<LengthDomainDraft>` | Fehlend: keine bekannte zusätzliche Grundformbeschränkung; technisch alle positiven Längen, vorbehaltlich M3/M4. |
| `Range { min, max }` im Domänenentwurf | Beide Grenzen können unbekannt sein. Fehlendes Minimum wird technisch mit 1 ergänzt. `LengthMaximum::Inclusive(n)` legt eine Obergrenze fest; `Unbounded` erklärt ausdrücklich das Fehlen einer solchen Grenze. Fehlendes `max` bleibt in den ursprünglichen Fakten unbekannt. |
| `Values(set)` | Bekannte vollständige Menge erlaubter Grundformlängen. Leer ist nicht unbekannt und liefert `NoCompletion` bei der Profilvervollständigung. Null und umgekehrte Grenzen sind Konflikte. |
| `weights: BTreeMap<usize, Weight>` | Individuell bekannte relative Längenmassen. Ein Eintrag ersetzt die Restmasse dieser Länge. Fehlende Einträge sind nicht null. |
| `rest: Option<LengthRestDraft>` | Unbekannt oder ausdrücklich `Excluded` beziehungsweise `Geometric`. Auch Fortsetzungswahrscheinlichkeit und Skala einer geometrischen Restverteilung können einzeln fehlen. |

Die vollständigen Gegenstücke heißen `LengthProfile`, `LengthDomain` und
`LengthRest`. `Weight` akzeptiert endliche nichtnegative Werte;
`ContinuationProbability` verlangt einen endlichen Wert strikt zwischen 0 und 1.
Nicht unterstützte Werte werden nicht geklemmt. Unbekannte JSON-Felder werden
wie im übrigen Profil zurückgewiesen.

Die **dokumentierte technische Ergänzung**, keine empirische Sprachregel, ist:
keine zusätzliche Obergrenze und eine geometrische Restmasse mit Skala `s = 1`
und Fortsetzungswahrscheinlichkeit `r = 1/2`. Für positive Silbenzahl `n` gilt:

```text
w(n) = individuell bekanntes Gewicht, falls vorhanden
       sonst s · (1-r) · r^(n-1), bei geometrischem Rest
       sonst 0, bei ausdrücklich ausgeschlossenem Rest
```

Ohne Einzelangaben ist die Basis also `2^(-n)`. Diese deterministische Ergänzung
ersetzt keine behauptete natürliche Längenverteilung. Vorgegebene Parameter
bleiben erhalten; andere Werte von `r` und `s` sind unterstützt. Zusammen mit
individuellen Gewichten können insbesondere mittlere Längen bevorzugt werden,
ohne größere Längen hart abzuschneiden. Eine vollständige bevorzugte Liste
wird nicht als vollständige Zulässigkeitsdomäne interpretiert.

Die Profilvervollständigung prüft harte Grundformgrenzen gemeinsam mit M3/M4
und liefert einen passenden Wortzeugen. `input_facts()` behält unbekannte
Teilfelder als unbekannt; `to_description()` friert dagegen auch die
technischen Ergänzungen ein. Eine vollständige gültige Beschreibung erfordert
keinen neuen Zufallsentwurf des Längenprofils. Reconsideration nutzt weiter die
ursprünglichen Fakten.

**Nullgewicht ist eine ausdrückliche Auswahlentscheidung:** Die Länge bleibt
gegebenenfalls sprachlich gültig, wird aber unter dieser Politik nicht gezogen.
Das gilt auch bei `Exact(n)`: Eine Anfrage überschreibt weder ein bekanntes
Nullgewicht noch `Excluded`. Fehlt deshalb Auswahlmasse, folgt `NoCompletion`
für diesen Auftrag, keine Behauptung anatomischer Unmöglichkeit. Ein Profil
mit gültigen Wörtern, aber vollständig ausgeschlossener Auswahlmasse wird
nicht heimlich durch eine neue Verteilung ersetzt.

## Automatische Auswahl ohne versteckten Maximalwert

Die Gewichtseinheit ist die **Länge**, nicht jede einzelne Wortmöglichkeit.
Vier Einsilber und 64 Dreisilber erhalten bei gleichen Längengewichten nicht
allein wegen dieser Kapazität unterschiedliche erste Längenchancen.

Für `Automatic` wird der endliche M3/M4-Fortsetzungsgraph vollständig unter dem
Arbeitsbudget aufgebaut. M3-Zustand und **M4-Beobachterzustand** unterscheiden
weiterhin unterschiedliche Zukunftsmöglichkeiten. Die erreichbaren Mengen
von Graphzuständen nach jeder weiteren Silbe bilden eine schließlich
periodische Menge akzeptierter Längen. So sind etwa nur ungerade Längen,
Mindestlängen durch feste Betonung und ein tatsächlich endlicher Raum ohne
willkürlichen Zähldeckel darstellbar.

Die Auswahl zerlegt diese Längen in einen endlichen Anfang und arithmetische
Fortsetzungen. Grundformgrenzen, Einzelgewichte, Nullgewichte und erschöpfte
Längen werden berücksichtigt. Die geometrischen Restmassen dieser Teile lassen
sich normieren; anschließend wird eine Länge und dann eine Wortform gewählt.
Exakte und endliche Bereichsanfragen nutzen weiterhin die gezielte M3/M4-Suche.

Massen werden logarithmisch kombiniert, damit etwa zwei Gewichte `1e308` nicht
an einer Summenüberlaufgrenze scheitern. Die Zufallsauswahl kann auch sehr kleine
positive Komponenten erreichen. Geometrische Fortsetzung wird nicht aus einem
einzigen 53-Bit-Gleitkommawert in eine dadurch versteckt begrenzte Länge umgerechnet.
Wiederholte Fortsetzungsentscheidungen und nötige zusätzliche Zufallsbits zählen
zum Budget. Die Berechnung verwendet weiterhin endliche Gleitkommagenauigkeit;
sie verspricht keine beliebig exakte symbolische Wahrscheinlichkeitsrechnung.
Eine nicht darstellbare Silbenzahl führt zu `Unsupported`, nicht zu Abschneiden.

Die Wortauswahl selbst behält den bisherigen verzögerten Präfixtrie und die
Domänenvereinigung: Überlappende Muster schaffen keine zusätzliche Auswahlmasse,
verschiedene Wortanfänge gehen nicht durch Zusammenlegen ihrer Zukunftszustände
verloren. Dauer-, Ton- und Betonungsmöglichkeiten bleiben eigene Varianten.
M3/M4-Kontexte werden früh und fertige Wörter abschließend geprüft.

Nach jeder zufälligen Ausgabe beginnt die lokale Auswahl erneut am Wortanfang,
statt zunächst alle Fortsetzungen desselben Präfixes abzuarbeiten. Eine flache
Präfix-Arena merkt ausgegebene und erschöpfte beschriftete Pfade; vollständige
gesperrte Formen werden nicht erneut realisiert. Gemeinsame Präfixe können neu
geprüft werden, und der Speicherbedarf wächst mit den untersuchten Pfaden.
Diese Streuungsverbesserung erzwingt keine Präfixquoten und ändert weder
Sprachregeln noch Längengewichte. [Messung und Beispielausgaben](M5_AUSGABEPRUEFUNG.md)
trennen diesen technischen Effekt von einer noch offenen Leserbewertung.

Eine geordnete Vorprüfung sucht bis zu zwei zulässige Wortformen, bevor Zufall
für die Wortauswahl verwendet wird. Eine tatsächlich einzelne Form benötigt
keine bedeutungslose Auswahl; echte physische Realisierungsalternativen können
weiterhin Zufall erfordern. Pro Länge wird ein endlicher Iterator ohne erneute
Besuche derselben Wortform behalten. Erschöpfte Längen werden aus der Auswahl
genommen, ohne das gespeicherte Sprachprofil zu verändern.

**Keine Gleichverteilung fertiger Wörter oder Namensschreibungen:** Präfixe
können zusammen auftreten, Ausschlüsse und Schriftkollisionen verändern die
Listenzusammensetzung. Relative Gewichte sind keine Ausgabequoten. Eine
versionsübergreifend identische Seed-Ausgabe wird nicht versprochen.

## Eindeutigkeit folgt der wirklichen Schreibung

Die Reihenfolge bleibt: zulässige Wortform und Prosodie → M4-Aussprache →
Profil-Schreibung → NFC-Vergleichsschlüssel → Duplikat-/Ausschlussprüfung.

Schreibt die Sprache Betonung nicht, können `/ˈa.a/` und `/a.ˈa/` beide `aa`
ergeben. Eine Namensliste enthält dann nur einmal `aa`; `sample_words` kann
beide Formen liefern. Schreibt sie Betonung als Präfix `'` der betonten Silbe,
sind `'aa` und `a'a` zwei Namen. Es wird keine Betonung aus der Schreibung entfernt.
Dasselbe gilt für Länge und Ton; ein Allophon erzeugt nicht automatisch eine
neue Namensschreibung.

NFC wird nur für den Vergleich verwendet; die ausgegebene Schreibung bleibt
unverändert. Kanonisch gleiches `ä` und `a` mit kombinierendem Trema gelten als
gleich, aber Akzente, Groß-/Kleinschreibung und Interpunktion bleiben erhalten.
Es gibt weder NFKC noch eine allgemeine optische Ähnlichkeitsprüfung.
Dafür dient `unicode-normalization`; der lokale, weiter ignorierte Root-Lock
und der versionierte Prototyp-Lock enthalten die Abhängigkeit.

`SamplingOptions.excluded_spellings` schließt ebenso normalisierte Schreibungen
aus, bei beiden Operationen. Die Menge kann Ergebnisse früherer Aufrufe enthalten.
Ohne diese Angabe darf ein späterer Aufruf dieselben Namen liefern: Das Profil
enthält kein verstecktes globales Namensregister.

## Arbeitsbudget und Diagnosen

`SamplingOptions.search_budget: None` setzt keinen willkürlichen numerischen
Deckel. `Some(n)` begrenzt gemeinsam gezählte Suchschritte: unter anderem
Graph-/Längenanalyse, Muster-/Präfixarbeit und Wortvarianten. Es ist weder eine
Silbenzahlgrenze noch eine garantierte Laufzeit- oder Speicherobergrenze.
Vorprüfung und Auswahl teilen das Budget; Schrittzahlen sind kein
versionsstabiles Protokoll.

Der automatische Graph und seine erreichbaren Zustandsmengen können groß sein;
auch ungeschriebene Prosodie kann viele Varianten erzeugen. Ein explizites
Budget ist für große oder nichtvertrauenswürdige Anfragen sinnvoll. Es werden
nicht alle Wörter im Voraus materialisiert. Für einen Erschöpfungsnachweis kann
aber der ganze betroffene endliche Wort-/Schreibungsraum zu untersuchen sein.

`SamplingError` enthält `kind`, `path`, `message`, `requested` und `partial`.
Teilergebnisse sind gültig, aber der Fehler ist kein erfolgreicher kürzerer
Listenaufruf. Die geordnete Vorprüfung zählt noch nicht als fertige Auswahl und
kann vor Rückgabe erster Ergebnisse am Budget enden.

| `SamplingErrorKind` | Bedeutung |
| --- | --- |
| `InvalidRequest` | Nichtpositive oder umgekehrte Anfragegrenzen. |
| `NoCompletion` | Der untersuchte zulässige Auswahlraum liefert nicht genügend Ergebnisse, gegebenenfalls nach Nullgewichten, Ausschlüssen und Schriftgleichheit. Ein bewiesener endlicher Kapazitätsmangel wird nicht mit einer ungültigen Sprache gleichgesetzt. |
| `SearchExhausted` | Arbeitsbudget endet bei noch offenen Möglichkeiten. Kein Kapazitätsbeweis. |
| `Unsupported` | Benötigte Bewertung, Darstellung oder numerische Repräsentation wird nicht unterstützt; keine erfundene Ersatzform. |

## API-Erweiterung

`LanguageDescription` besitzt das zusätzliche Feld `lengths`;
`SyllableCount` zusätzlich die Variante `Automatic`. Explizite Rust-Structliterale
und erschöpfende Enum-Matches müssen gegebenenfalls angepasst werden. Alte
JSON-Beschreibungen ohne Längenangaben bleiben zulässig und erhalten die
dokumentierte technische Ergänzung. Endliche Bereichsanfragen verwenden jetzt
die festen Längengewichte statt einer generell gleichen Chance aller Längen.

## Nachweise und noch offener Umfang

[41 Sampler-Vertragsprüfungen](tests/sampling_contracts.rs) verwenden unabhängig
festgelegte kleine Regelsprachen: G mit genau vier Einsilbern beziehungsweise
64 Dreisilbern, G′ mit vier Formen und zwei Schreibungen sowie K mit nur einem
zulässigen Einsilber. Sie prüfen außerdem Teilinformation und Snapshots,
Grundformgrenzen, Nullgewichte, gleiche Längenmassen trotz unterschiedlicher
Wortkapazität, periodische M4-abhängige Längen, große Betonungsabstände,
Unicode/Ausschlüsse und Ressourcenende mit gültigen Teilergebnissen. Der
Präfix-Regressionsfall schlug vor der Neuauswahl fehl und besteht danach; eine
konstante Auswahlquelle schützt zusätzlich gegen erzwungene Abwechslungsquoten.

[Fünf zusätzliche numerische Unitprüfungen](src/language/system/sampling/selection.rs)
verwenden handgerechnete Massen und kontrollierte Zufallsbits für bedingte
geometrische Auswahl, sehr kleine Komponenten, mehr als 53 Fortsetzungen und
Budgetabbruch einer pathologischen Auswahlquelle.

Eine Negativkontrolle in einer anschließend entfernten Kopie ließ den
M4-Beobachterzustand aus der neuen Längenanalyse verschwinden. Der erweiterte
[Profilvertrag](tests/profile_contracts.rs) erkannte die falsche `NoCompletion`
für tatsächlich mögliche automatische Längen. Die frühere Negativkontrolle
zur phonemischen statt geschriebenen Namensidentität bleibt davon unabhängig.
Das sind Nachweise für diese Fehlerfälle, keine allgemeine Fehlerfreiheit.

Vollständige Grundwortschablonen, Gewichte für Silbenformen, empirisch begründete
Längenpräferenzen, kulturelle Namensregeln und eine Bewertung für eine konkrete
Lesergruppe bleiben weitere Arbeit. Morphologie und Grammatik sind weiterhin
M6. Die technischen Ergänzungen garantieren keine natürlich klingenden oder
gut lesbaren Namen.
