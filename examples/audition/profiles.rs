//! Explicit inspection fixtures, not linguistic defaults or calibrated languages.
use name_generator::language::system::*;
use name_generator::phonology::{system::*, SoundCatalog};
use name_generator::phonotactics::*;
use name_generator::prosody::{Duration, StressRule, WordEdge};
use name_generator::weights::Weight;
use std::collections::BTreeMap;

pub fn id(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn class(s: &str) -> Selector {
    Selector::Class(ClassId::new(s).unwrap())
}
fn one(s: &str) -> Selector {
    Selector::Phoneme(id(s))
}
fn position(presence: Presence, slots: Vec<Vec<Selector>>) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(slots.into_iter().map(PositionPattern::new).collect()),
    }
}
fn base(c: &SoundCatalog, name: &str, consonants: &[&str], vowels: &[&str]) -> LanguageDescription {
    let phones: Vec<_> = consonants.iter().chain(vowels).copied().collect();
    let classes = [("C", consonants), ("V", vowels)]
        .into_iter()
        .map(|(name, ids)| {
            (
                ClassId::new(name).unwrap(),
                ClassDraft {
                    definition: Some(ClassDefinition::Members(
                        ids.iter().map(|s| id(s)).collect(),
                    )),
                    ..Default::default()
                },
            )
        })
        .collect();
    LanguageDescription {
        phonology: PhonologyDraft {
            id: Some(PhonologyId::new(name).unwrap()),
            phoneme_ids: Some(phones.iter().map(|s| id(s)).collect()),
            phonemes: phones
                .iter()
                .map(|s| {
                    (
                        id(s),
                        PhonemeDraft {
                            canonical: Some(Realization::sound(
                                c.find_ipa(s).unwrap().id().clone(),
                            )),
                            additional_realizations: Some(vec![]),
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            classes: Some(classes),
            contrasts: Some(BTreeMap::new()),
            ..Default::default()
        },
        phonotactics: PhonotacticDraft {
            onset: position(Presence::Required, vec![vec![class("C")]]),
            nucleus: position(Presence::Required, vec![vec![class("V")]]),
            coda: position(Presence::Forbidden, vec![]),
            shapes: Some(vec![SyllableShape {
                onset: 1,
                nucleus: 1,
                coda: 0,
            }]),
            sonority: Some(vec![]),
            boundaries: Some(vec![]),
            harmony: Some(vec![]),
        },
        timing: PhonemeTable {
            entries: phones
                .iter()
                .map(|s| {
                    (
                        id(s),
                        TimingRule::Scalar {
                            allowed: [Duration::Normal].into(),
                            carrier: None,
                        },
                    )
                })
                .collect(),
            ids: None,
        },
        notation: PhonemeTable {
            entries: phones.iter().map(|s| (id(s), s.to_string())).collect(),
            ids: None,
        },
        spelling: SpellingDraft {
            mappings: PhonemeTable {
                entries: phones.iter().map(|s| (id(s), s.to_string())).collect(),
                ids: None,
            },
            ..Default::default()
        },
        lengths: LengthProfileDraft {
            weights: [
                (2, Weight::try_from(3.0).unwrap()),
                (3, Weight::try_from(7.0).unwrap()),
            ]
            .into(),
            ..Default::default()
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
        realizations: Some(vec![]),
        ..Default::default()
    }
}
pub fn control(c: &SoundCatalog) -> LanguageDescription {
    let mut d = base(c, "audition_control", &["p", "t"], &["a", "i"]);
    d.stress = Some(StressRule::None);
    d
}
pub fn open(c: &SoundCatalog) -> LanguageDescription {
    base(
        c,
        "audition_open",
        &["p", "t", "k", "m", "n", "l", "r", "s"],
        &["a", "e", "i", "o", "u"],
    )
}
pub fn clusters(c: &SoundCatalog) -> LanguageDescription {
    let mut d = base(
        c,
        "audition_clusters",
        &["p", "t", "k", "m", "n", "l"],
        &["a", "e", "u"],
    );
    d.phonotactics.onset = position(
        Presence::Required,
        vec![
            vec![class("C")],
            vec![one("p"), one("l")],
            vec![one("t"), one("l")],
            vec![one("k"), one("l")],
        ],
    );
    d.phonotactics.coda = position(Presence::Optional, vec![vec![one("m")], vec![one("n")]]);
    d.phonotactics.shapes = Some(
        [1, 2]
            .into_iter()
            .flat_map(|onset| {
                [0, 1].map(move |coda| SyllableShape {
                    onset,
                    nucleus: 1,
                    coda,
                })
            })
            .collect(),
    );
    d.phonology
        .phonemes
        .get_mut(&id("n"))
        .unwrap()
        .additional_realizations = Some(vec![Realization::sound(
        c.find_ipa("ŋ").unwrap().id().clone(),
    )]);
    d.realizations = Some(vec![RealizationRule {
        target: one("n"),
        role: Some(Role::Coda),
        previous: Neighbor::Any,
        next: Neighbor::Matches(one("k")),
        domain: ContextDomain::Word,
        anchor: Anchor::Anywhere,
        outputs: vec![Realization::sound(c.find_ipa("ŋ").unwrap().id().clone())],
    }]);
    d
}
pub fn harmony(c: &SoundCatalog) -> LanguageDescription {
    let mut d = base(
        c,
        "audition_harmony",
        &["p", "t", "k", "m"],
        &["e", "u", "i"],
    );
    d.phonotactics.harmony = Some(vec![HarmonyDraft {
        groups: vec![
            HarmonyGroup {
                name: "front".into(),
                members: vec![one("e")],
            },
            HarmonyGroup {
                name: "back".into(),
                members: vec![one("u")],
            },
        ],
        neutral: Some(vec![one("i")]),
        domain: Some(HarmonyDomain::Word),
    }]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::End,
        offset: 1,
        allow_secondary: false,
    });
    d
}
