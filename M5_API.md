# M5 — endliches Wort- und Namenssampling

**Status: erster endlicher M5-Umfang implementiert; automatische Längenwahl ohne
Vorgabe und konfigurierbare Gewichte noch offen.**

[`language::system::sampling`](src/language/system/sampling.rs) erzeugt neue
Formen aus einem festen [M4-Profil](M4_API.md). Wörter werden aus seinen Regeln
zusammengesetzt, nicht aus einer Tabelle fertiger Namen entnommen. Ein Ergebnis
ist weiterhin ein Namenskandidat ohne automatisch erfundene Bedeutung oder Kultur.

## Einstieg

```sh
cargo run --locked --example names
cargo test --locked --test sampling_contracts
```

Das [ausführbare Beispiel](examples/names.rs) definiert ausdrücklich eine winzige
CV-Sprache und fordert acht unterschiedliche Schreibungen mit zwei bis drei
Silben an. Inventar und Längen sind Beispielangaben, keine Bibliotheksdefaults.

Auf einem vorhandenen `CompletedLanguage`:

```rust
use name_generator::language::system::{CompletedLanguage, sampling::SyllableCount};

fn print_names(language: &CompletedLanguage) -> Result<(), Box<dyn std::error::Error>> {
    let words = language.sample_names(8, SyllableCount::Range { min: 2, max: 3 })?;
    for word in words {
        println!("{} /{}/ [{}]", word.spell()?, word.phonemic(), word.ipa());
    }
    Ok(())
}
```

Nicht jedes gültige Profil muss diese konkrete Anfrage erfüllen können.
Bei einem Fehler werden weder Regeln noch Inventar neu entworfen.
Anatomie bleibt die einzige fachliche Pflichteingabe bei der **Profilerstellung**;
Anzahl und Länge sind hier Angaben zu einer Generierungsanfrage.

## Schnittstellen und Ergebnisse

| Methode auf `CompletedLanguage` | Ergebnisbedeutung |
| --- | --- |
| `sample_words(count, length)` | Unterschiedliche phonemische Wortformen ohne Zurücklegen; Homographen bleiben erhalten. |
| `sample_names(count, length)` | Zusätzlich unterschiedliche tatsächliche Schreibungen innerhalb dieses Aufrufs. |
| `sample_words_with_rng` / `sample_names_with_rng` | Dieselben Operationen mit vorgegebener Auswahlquelle und `SamplingOptions`. |

Erfolg ist `Ok(Vec<PronouncedWord>)` mit **genau** der verlangten Anzahl.
Die Wörter behalten ihre geprüfte Aussprache, Prosodie und Profilbindung.
`phonemic()`, `ipa()`, `spell()` und `to_description()` stammen aus M4.
Neue Aufrufe verändern weder Profil noch frühere Wörter.

Eine Wortform wird durch sprachqualifizierte Phoneme, Rollen/Silbengrenzen und
verwendete Dauer-, Betonungs- und Tonangaben unterschieden. Bloße freie
Allophonvarianten vervielfachen die Wortformkapazität nicht. Die konkrete
zulässige physische Ausgabe bleibt im Ergebnis erhalten.

## Länge ohne versteckte Standardgrenze

`SyllableCount::Exact(n)` verlangt genau `n` Silben.
`Range { min, max }` bezeichnet einen inklusiven Bereich. Grenzen müssen positiv
und geordnet sein. Gezählt werden strukturierte Silben, nicht Schriftzeichen,
IPA-Codepunkte oder die Dauer eines Segments.

Die M3/M4-Existenzprüfung bestimmt zunächst die realisierbaren Längen im Bereich.
Eine feste Betonung kann eine zu kurze Länge ausschließen. Wird innerhalb eines
Bereichs eine andere enthaltene Länge benutzt, ist das keine Reparatur einer
exakten Anfrage. Eine exakt unerfüllbare Länge wird nicht gekürzt.

Der obere Bereichswert ist eine **Anfragegrenze**, kein allgemeines Sprachlimit.
Es gibt keinen eingebauten alten Prototypdeckel; eine positive Referenzanfrage
mit 17 Silben ist geprüft. Automatische variable Länge ohne vorgegebenen
Bereich ist noch nicht implementiert und erhält keinen erfundenen Standardwert.

Ausgabeumfang null liefert bei gültiger Anfrage `Ok([])` ohne Zufallsauswahl,
auch bei Arbeitsbudget null. Ungültige Längengrenzen werden trotzdem nicht
stillschweigend akzeptiert.

## Eindeutigkeit folgt der wirklichen Schreibung

Die Reihenfolge lautet:

```text
phonemische Wortform und Prosodie
    → M3/M4-Prüfung und Aussprache
    → Schreibung nach dem festen Profil
    → NFC-Vergleichsschlüssel
    → Namensduplikatprüfung
```

Schreibt die Sprache Betonung nicht, können `/ˈa.a/` und `/a.ˈa/` beide `aa`
ergeben. Eine Namensliste enthält dann nur einmal `aa`; `sample_words` kann
beide Formen liefern. Schreibt sie Betonung als Präfix `'` der betonten Silbe,
sind `'aa` und `a'a` zwei verschiedene Namen.

Es wird **keine Betonung aus der Schreibung entfernt**. Ob sie geschrieben
wird, entscheidet bereits das Profil. Dasselbe gilt für Länge und Ton.
`/n/ → [ŋ]` erzeugt keine zusätzliche Namensschreibung, wenn das Profil weiterhin
`n` schreibt.

Unicode-NFC wird nur für den Vergleich verwendet. Die ausgegebene Schreibung
wird nicht umgeschrieben. Kanonisch gleiches `ä` und `a` mit kombinierendem
Trema gelten als gleich; Akzente, Groß-/Kleinschreibung und Interpunktion bleiben
unterscheidbar. Es gibt weder NFKC noch eine allgemeine optische Ähnlichkeitsprüfung.
Dafür wird `unicode-normalization` verwendet. Der lokale Root-Lock und der
versionierte Prototyp-Lock enthalten die neue gemeinsame Abhängigkeit. Der
Root-Lock bleibt entsprechend der vorhandenen `.gitignore` unversioniert;
beim Prototyp wurden nur diese Abhängigkeiten aktualisiert.

`SamplingOptions.excluded_spellings` schließt ebenso normalisierte Schreibungen
aus, bei beiden Operationen. Die Menge kann Ergebnisse früherer Aufrufe enthalten.
Ohne diese Angabe darf ein späterer Aufruf dieselben Namen liefern: Das Profil
enthält kein verstecktes globales Namensregister.

## Endlicher Traversierungs- und Auswahlalgorithmus

Der Sampler verwendet die bestehenden M3-Domänen und Fortsetzungsprüfungen sowie
die M4-Kontextrealisierung. Er führt keine zweite Sonoritäts- oder Harmonieprüfung
mit eigener Bedeutung ein.

1. Passende Silbenmuster werden als **Vereinigung ihrer Domänenprodukte** gelesen.
   Ein Präfixtrie vereinigt identische Möglichkeiten aus Klassenüberlappungen.
   Eine zusätzliche passende Analyse erhält keine zusätzliche Auswahlmasse.
2. Verschiedene Wortanfänge behalten ihre eigenen Pfade, auch wenn ihre
   zukünftigen Zustände gleichwertig werden. Eine Besuchsmenge aus der bloßen
   Existenzsuche darf nicht die anderen Wörter löschen.
3. Dauer-, Ton- und Betonungsmöglichkeiten werden ebenfalls verzögert durchlaufen.
   Lexikalische Haupt-/Nebenbetonung wird nicht vor einem Kapazitätsnachweis
   auf eine einzige Belegung reduziert.
4. Wortanfangs-/Endbedingungen, Grenzen und Harmonie werden während der
   Verlängerung geprüft. Eine offene physische Silbe wird mit bekanntem rechten
   Nachbarn geprüft; ein Ton benötigt den tatsächlich stimmhaften Kern.
5. Vor Rückgabe erfolgt die vollständige M3/M4-Prüfung. Ungültige Zweige werden
   verworfen, ohne die Anfrage oder Sprache abzuschwächen.

Eine deterministische Vorprüfung sucht bis zu zwei zulässige Wortformen, bevor
Zufall für die Traversierung verwendet wird. Ist tatsächlich nur eine Form
möglich, wird keine bedeutungslose Wortauswahl eingeführt. Ihre physische
Realisierung kann dennoch eigene echte Alternativen besitzen.

Danach werden aktive, realisierbare Längen ausgewählt und ihre Wortpfade in
zufällig geordneten Domänen iterativ in Tiefensuchreihenfolge durchlaufen. Besuchte
vollständige Wortformen werden innerhalb des Aufrufs nicht erneut gewürfelt.
Damit kann ein endlicher Raum wirklich erschöpft werden, auch wenn viele Formen
dieselbe Schreibung besitzen. Es gibt keine feste Zahl von Wiederholungsversuchen.

**Diese technische Politik ist keine Gleichverteilung fertiger Wörter oder
Namensschreibungen.** Präfixe können in der Traversierung zusammen auftreten;
Verzweigung, Längenauswahl und Schriftkollisionen beeinflussen die Reihenfolge.
Konfigurierbare Häufigkeiten, empirische Gewichte und Namenästhetik sind noch
nicht implementiert. Die alten Prototypgewichte werden nicht übernommen.
Eine versionsübergreifend identische Seed-Ausgabe wird nicht versprochen.

## Arbeitsbudget und Diagnosen

`SamplingOptions.search_budget: None` setzt keinen willkürlichen numerischen
Deckel. `Some(n)` begrenzt gemeinsam gezählte Suchschritte: unter anderem
Längenprüfungen, Muster-/Präfixarbeit und Wortvarianten. Es ist weder eine
Silbenzahlgrenze noch eine garantierte Laufzeit- oder Speicherobergrenze.
Vorprüfung und tatsächliche Auswahl teilen das Budget; Schrittzahlen sind kein
versionsstabiles Protokoll.

Große Bereiche, Inventare oder Mengen ungeschriebener prosodischer Varianten
können teuer sein. Der Sampler materialisiert nicht alle Wörter im Voraus,
muss für einen Erschöpfungsnachweis aber gegebenenfalls den ganzen endlichen
Raum untersuchen. Für große oder nichtvertrauenswürdige Anfragen ist ein
explizites Budget sinnvoll.

`SamplingError` enthält `kind`, `path`, `message`, `requested` und `partial`.
Teilergebnisse sind gültig, aber der Fehler ist **kein erfolgreicher kürzerer
Listenaufruf**. Die deterministische Vorprüfung zählt noch nicht als fertige
Auswahl und kann deshalb vor Rückgabe erster Ergebnisse am Budget enden.

| `SamplingErrorKind` | Bedeutung |
| --- | --- |
| `InvalidRequest` | Nichtpositive oder umgekehrte Silbengrenzen. |
| `NoCompletion` | Im vollständig untersuchten endlichen Anfrageraum fehlen genügend zulässige Ergebnisse, gegebenenfalls nach Ausschlüssen und Schriftgleichheit. Keine Aussage über die Unmöglichkeit der Sprache. |
| `SearchExhausted` | Arbeitsbudget endet bei noch offenen Möglichkeiten. Kein Kapazitätsbeweis. |
| `Unsupported` | Benötigte gemeinsame Modellbewertung oder Darstellung ist nicht unterstützt; keine erfundene Ersatzform. |

## Nachweise und noch offener Umfang

Die [23 Vertragsprüfungen](tests/sampling_contracts.rs) verwenden unabhängig
festgelegte kleine Regelsprachen: G mit genau vier Einsilbern beziehungsweise
64 Dreisilbern, G′ mit vier Formen und zwei Schreibungen sowie K mit nur einem
zulässigen Einsilber. Hinzu kommen Stress-/Ton-/Dauer-, Unicode-, Allophonie-,
Harmonie-, Wortanfangs-, Ressourcen- und Profilstabilitätsfälle.

Eine gezielte Negativkontrolle ersetzte in einer entfernten Kopie die
Schreibungsidentität durch phonemische Identität. Der Test für ungeschriebene
Betonung erkannte die dann fälschlich als zwei Namen zurückgegebenen Formen.
Das ist ein Nachweis für diesen Fehlerfall, keine allgemeine Fehlerfreiheit.

Automatische unbegrenzte Längenwahl, konfigurierbare Gewichte, weitergehende
Namenskonventionen und eine Bewertung für eine konkrete Lesergruppe bleiben
weitere M5-Arbeit. Der vorhandene Sampler setzt die M4-Modellgrenzen nicht außer
Kraft und garantiert noch keine gut lesbaren oder natürlich klingenden Namen.
