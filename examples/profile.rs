use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::language::system::*;
use name_generator::phonology::{system::*, SoundCatalog};
use name_generator::phonotactics::*;
use name_generator::prosody::{Duration, StressRule, WordEdge};
use std::collections::BTreeMap;

fn id(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn position(presence: Presence, slots: Vec<Vec<Selector>>) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(slots.into_iter().map(PositionPattern::new).collect()),
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let anatomy = SpeakerAnatomy::human();
    let automatic = LanguageDescription::default().complete(&anatomy)?;
    println!(
        "Anatomy-only profile, witness (not a sampled name): /{}/ [{}] {}",
        automatic.witness().phonemic(),
        automatic.witness().ipa(),
        automatic.witness().spell()?
    );

    // A deliberately supplied tiny language, not a universal generator default.
    let catalog = SoundCatalog::builtin();
    let sound = |ipa: &str| Realization::sound(catalog.find_ipa(ipa).unwrap().id().clone());
    let phones = ["p", "a", "n", "k"];
    let mut phonology = PhonologyDraft {
        id: Some(PhonologyId::new("example")?),
        phoneme_ids: Some(phones.iter().map(|s| id(s)).collect()),
        phonemes: phones
            .iter()
            .map(|s| {
                (
                    id(s),
                    PhonemeDraft {
                        canonical: Some(sound(s)),
                        additional_realizations: Some(vec![]),
                        ..Default::default()
                    },
                )
            })
            .collect(),
        contrasts: Some(BTreeMap::new()),
        classes: Some(BTreeMap::new()),
        ..Default::default()
    };
    let mut long_a = sound("a");
    long_a.segments[0].duration = Duration::Long;
    phonology
        .phonemes
        .get_mut(&id("a"))
        .unwrap()
        .additional_realizations = Some(vec![long_a]);
    phonology
        .phonemes
        .get_mut(&id("n"))
        .unwrap()
        .additional_realizations = Some(vec![sound("ŋ")]);
    let description = LanguageDescription {
        phonology,
        phonotactics: PhonotacticDraft {
            onset: position(Presence::Required, vec![vec![Selector::Any]]),
            nucleus: position(Presence::Required, vec![vec![Selector::Phoneme(id("a"))]]),
            coda: position(Presence::Optional, vec![vec![Selector::Any]]),
            shapes: Some(vec![
                SyllableShape {
                    onset: 1,
                    nucleus: 1,
                    coda: 0,
                },
                SyllableShape {
                    onset: 1,
                    nucleus: 1,
                    coda: 1,
                },
            ]),
            sonority: Some(vec![]),
            boundaries: Some(vec![]),
            harmony: Some(vec![]),
        },
        realizations: Some(vec![RealizationRule {
            target: Selector::Phoneme(id("n")),
            role: None,
            previous: Neighbor::Any,
            next: Neighbor::Matches(Selector::Phoneme(id("k"))),
            domain: ContextDomain::Word,
            anchor: Anchor::Anywhere,
            outputs: vec![sound("ŋ")],
        }]),
        timing: PhonemeTable {
            entries: phones
                .iter()
                .map(|s| {
                    (
                        id(s),
                        TimingRule::Scalar {
                            allowed: if *s == "a" {
                                [Duration::Normal, Duration::Long].into()
                            } else {
                                [Duration::Normal].into()
                            },
                            carrier: None,
                        },
                    )
                })
                .collect(),
            ids: None,
        },
        stress: Some(StressRule::Fixed {
            edge: WordEdge::Start,
            offset: 0,
            allow_secondary: false,
        }),
        tone: ToneDraft {
            presence: Some(Presence::Forbidden),
            inventory: Some(vec![]),
        },
        spelling: SpellingDraft {
            mappings: PhonemeTable {
                entries: phones.iter().map(|s| (id(s), s.to_string())).collect(),
                ids: None,
            },
            ..Default::default()
        },
        ..Default::default()
    };
    let language = description.complete_with_catalog(&anatomy, &catalog)?;
    let units = |ids: &[&str]| {
        ids.iter()
            .map(|s| language.inventory().reference(&id(s)).unwrap().into())
            .collect()
    };
    let mut input = WordDescription {
        syllables: vec![
            PhonemicSyllable {
                onset: units(&["p"]),
                nucleus: units(&["a"]),
                coda: units(&["n"]),
            },
            PhonemicSyllable {
                onset: units(&["k"]),
                nucleus: units(&["a"]),
                coda: vec![],
            },
        ],
        ..Default::default()
    };
    input.syllables[0].nucleus[0].duration = Some(Duration::Long);
    input.syllables[1].nucleus[0].duration = Some(Duration::Normal);
    let word = language.complete_word(input)?;
    println!(
        "Supplied example: /{}/ [{}] {}",
        word.phonemic(),
        word.ipa(),
        word.spell()?
    );
    Ok(())
}
