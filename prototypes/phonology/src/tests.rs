use super::*;
use name_generator::anatomy::{
    production::PossibleSoundSet,
    speaker::{LipControl, SpeakerAnatomy},
};
use name_generator::phonology::{SoundFeatures, TonguePosition, Voicing};
use name_generator::prosody::{StressRule, WordEdge};

// Hand-built inputs keep rule tests independent of the inventory-selection algorithm.
fn fixture(harmony: bool, shape: Shape) -> PrototypeLanguage {
    let catalog = SoundCatalog::builtin();
    let specs = [
        ("p", "p", Class::Stop, None, false),
        ("b", "b", Class::Stop, None, false),
        ("k", "k", Class::Stop, None, false),
        ("n", "n", Class::Nasal, None, false),
        ("l", "l", Class::Liquid, None, false),
        ("a", "a", Class::Vowel, Some(HarmonyClass::Front), true),
        ("ɑ", "á", Class::Vowel, Some(HarmonyClass::Back), true),
        ("i", "i", Class::Vowel, Some(HarmonyClass::Neutral), false),
    ];
    let phonemes = specs
        .into_iter()
        .enumerate()
        .map(
            |(i, (ipa, grapheme, class, harmony, long_allowed))| Phoneme {
                id: PhonemeId(i),
                canonical: catalog.find_ipa(ipa).unwrap().id().clone(),
                ipa: ipa.into(),
                grapheme: grapheme.into(),
                class,
                harmony,
                long_allowed,
            },
        )
        .collect();
    PrototypeLanguage::assemble(
        SpeakerAnatomy::human(),
        catalog,
        phonemes,
        shape,
        harmony,
        true,
        StressRule::Fixed {
            edge: WordEdge::Start,
            offset: 0,
            allow_secondary: false,
        },
    )
    .unwrap()
}

fn token(language: &PrototypeLanguage, ipa: &str) -> Token {
    Token::normal(
        language
            .phonemes()
            .iter()
            .find(|p| p.ipa == ipa)
            .unwrap()
            .id,
    )
}
fn syllable(
    language: &PrototypeLanguage,
    onset: &[&str],
    vowel: &str,
    coda: &[&str],
) -> DraftSyllable {
    DraftSyllable {
        onset: onset.iter().map(|ipa| token(language, ipa)).collect(),
        nucleus: token(language, vowel),
        coda: coda.iter().map(|ipa| token(language, ipa)).collect(),
    }
}
fn vowel_word(language: &PrototypeLanguage, vowels: &[&str]) -> DraftWord {
    DraftWord {
        syllables: vowels
            .iter()
            .map(|v| syllable(language, &["p"], v, &[]))
            .collect(),
    }
}

#[test]
fn neutral_front_vowel_does_not_trigger_or_reset_harmony() {
    let language = fixture(true, Shape::Moderate);
    let i = language.phonemes().iter().find(|p| p.ipa == "i").unwrap();
    assert!(
        matches!(language.catalog.get(&i.canonical).unwrap().features(),
        SoundFeatures::Vowel(f) if f.position == TonguePosition::Front)
    );
    for vowels in [
        &["ɑ", "i", "ɑ"][..],
        &["a", "i", "a"],
        &["i", "ɑ"],
        &["i", "i"],
    ] {
        assert!(
            language.render(&vowel_word(&language, vowels)).is_ok(),
            "{vowels:?}"
        );
    }
    for vowels in [&["a", "i", "ɑ"][..], &["ɑ", "i", "a"]] {
        assert_eq!(
            language.render(&vowel_word(&language, vowels)).unwrap_err(),
            PrototypeError::Word("front/back harmony violation")
        );
    }
}

#[test]
fn harmony_is_optional_not_a_universal_constraint() {
    let language = fixture(false, Shape::Moderate);
    assert!(language
        .render(&vowel_word(&language, &["a", "i", "ɑ"]))
        .is_ok());
}

#[test]
fn allophones_cross_syllables_without_creating_phonemes_or_changing_spelling() {
    let language = fixture(true, Shape::Moderate);
    assert!(!language
        .phonemes()
        .iter()
        .any(|p| p.ipa == "ŋ" || p.ipa == "m"));
    for (following, expected_surface, expected_spelling) in [
        ("k", "[ˈpaŋka]", "panka"),
        ("b", "[ˈpamba]", "panba"),
        ("l", "[ˈpanla]", "panla"),
    ] {
        let word = DraftWord {
            syllables: vec![
                syllable(&language, &["p"], "a", &["n"]),
                syllable(&language, &[following], "a", &[]),
            ],
        };
        let result = language.render(&word).unwrap();
        assert_eq!(result.surface_ipa, expected_surface);
        assert_eq!(result.romanization, expected_spelling);
        assert_eq!(result.phonemic_ipa, format!("/ˈpan{following}a/"));
    }
}

#[test]
fn long_vowels_are_licensed_per_phoneme_not_globally() {
    let language = fixture(true, Shape::Moderate);
    let mut short_only = vowel_word(&language, &["i"]);
    assert!(language.render(&short_only).is_ok());
    short_only.syllables[0].nucleus.duration = Duration::Long;
    assert_eq!(
        language.render(&short_only).unwrap_err(),
        PrototypeError::Word("duration not licensed for this phoneme")
    );
    let mut long_allowed = vowel_word(&language, &["a"]);
    long_allowed.syllables[0].nucleus.duration = Duration::Long;
    let rendered = language.render(&long_allowed).unwrap();
    assert_eq!(rendered.romanization, "paa");
    assert_eq!(rendered.surface_ipa, "[ˈpaː]");
    long_allowed.syllables[0].onset[0].duration = Duration::Long;
    assert!(language.render(&long_allowed).is_err());
}

#[test]
fn clusters_use_stop_liquid_classes_not_every_two_consonants() {
    let language = fixture(true, Shape::Moderate);
    let accepted = DraftWord {
        syllables: vec![syllable(&language, &["p", "l"], "a", &[])],
    };
    assert_eq!(language.render(&accepted).unwrap().romanization, "pla");
    for onset in [["n", "p"], ["l", "p"], ["p", "k"]] {
        let rejected = DraftWord {
            syllables: vec![syllable(&language, &onset, "a", &[])],
        };
        assert_eq!(
            language.render(&rejected).unwrap_err(),
            PrototypeError::Word("onset or coda sequence is not licensed")
        );
    }
}

#[test]
fn open_profile_rejects_codas_and_clusters() {
    let language = fixture(true, Shape::Open);
    for s in [
        syllable(&language, &["p"], "a", &["n"]),
        syllable(&language, &["p", "l"], "a", &[]),
    ] {
        assert_eq!(
            language
                .render(&DraftWord { syllables: vec![s] })
                .unwrap_err(),
            PrototypeError::Word("syllable shape is not licensed")
        );
    }
}

#[test]
fn identical_boundary_consonants_are_rejected_without_forbidding_nasal_stop_pairs() {
    let language = fixture(true, Shape::Moderate);
    let word = DraftWord {
        syllables: vec![
            syllable(&language, &["p"], "a", &["n"]),
            syllable(&language, &["n"], "a", &[]),
        ],
    };
    assert_eq!(
        language.render(&word).unwrap_err(),
        PrototypeError::Word("identical consonants across syllable boundary")
    );
}

#[test]
fn malformed_words_fail_before_rendering_or_indexing() {
    let language = fixture(true, Shape::Moderate);
    assert!(language.render(&DraftWord { syllables: vec![] }).is_err());
    let mut unknown = vowel_word(&language, &["a"]);
    unknown.syllables[0].nucleus.phoneme = PhonemeId(9999);
    assert_eq!(
        language.render(&unknown).unwrap_err(),
        PrototypeError::Word("unknown phoneme ID")
    );
    let mut wrong_role = vowel_word(&language, &["a"]);
    wrong_role.syllables[0].nucleus = token(&language, "p");
    assert_eq!(
        language.render(&wrong_role).unwrap_err(),
        PrototypeError::Word("nucleus must be a vowel in this experiment")
    );
}

#[test]
fn selected_stop_series_share_places_and_requested_voicing_contrasts() {
    let catalog = SoundCatalog::builtin();
    for seed in 0..12 {
        let request = DesignRequest {
            seed,
            ..DesignRequest::default()
        };
        let language = PrototypeLanguage::design(SpeakerAnatomy::human(), &request).unwrap();
        let stops: Vec<_> = language
            .phonemes()
            .iter()
            .filter(|p| p.class == Class::Stop)
            .map(|p| match catalog.get(&p.canonical).unwrap().features() {
                SoundFeatures::Consonant(f) => f,
                _ => panic!("stop must be consonantal"),
            })
            .collect();
        assert_eq!(stops.len(), 2 * request.places);
        for stop in &stops {
            assert!(stops
                .iter()
                .any(|other| other.place == stop.place && other.voicing != stop.voicing));
        }
        assert!(
            language.phonemes().len()
                < PossibleSoundSet::derive(&catalog, &SpeakerAnatomy::human())
                    .unwrap()
                    .possible_ids()
                    .count()
        );
    }
}

#[test]
fn single_voicing_series_is_an_explicit_design_choice() {
    let request = DesignRequest {
        voicing_contrast: false,
        ..DesignRequest::default()
    };
    let language = PrototypeLanguage::design(SpeakerAnatomy::human(), &request).unwrap();
    let stops: Vec<_> = language
        .phonemes()
        .iter()
        .filter(|p| p.class == Class::Stop)
        .collect();
    assert_eq!(stops.len(), request.places);
    for stop in stops {
        assert!(
            matches!(language.catalog.get(&stop.canonical).unwrap().features(),
            SoundFeatures::Consonant(f) if f.voicing == Voicing::Voiceless)
        );
    }
}

#[test]
fn one_anatomy_supports_distinct_language_inventories() {
    let first = PrototypeLanguage::design(
        SpeakerAnatomy::human(),
        &DesignRequest {
            places: 1,
            ..DesignRequest::default()
        },
    )
    .unwrap();
    let second = PrototypeLanguage::design(
        SpeakerAnatomy::human(),
        &DesignRequest {
            places: 4,
            ..DesignRequest::default()
        },
    )
    .unwrap();
    assert_ne!(
        first
            .phonemes()
            .iter()
            .map(|p| &p.canonical)
            .collect::<Vec<_>>(),
        second
            .phonemes()
            .iter()
            .map(|p| &p.canonical)
            .collect::<Vec<_>>()
    );
}

#[test]
fn changing_seed_can_change_the_inventory_without_changing_anatomy_or_preferences() {
    let mut inventories = std::collections::BTreeSet::new();
    for seed in 0..8 {
        let language = PrototypeLanguage::design(
            SpeakerAnatomy::human(),
            &DesignRequest {
                seed,
                ..DesignRequest::default()
            },
        )
        .unwrap();
        // Normalize order: merely shuffling identical sounds is not inventory diversity.
        let inventory: std::collections::BTreeSet<_> = language
            .phonemes()
            .iter()
            .map(|p| p.canonical.clone())
            .collect();
        inventories.insert(inventory);
    }
    assert!(
        inventories.len() > 1,
        "seed must influence actual sound selection"
    );
}

#[test]
fn anatomy_limits_canonical_sounds_and_allophones() {
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.lips = LipControl::None;
    let language = PrototypeLanguage::design(anatomy.clone(), &DesignRequest::default()).unwrap();
    let possible = PossibleSoundSet::derive(&language.catalog, &anatomy).unwrap();
    for id in language
        .phonemes()
        .iter()
        .map(|p| &p.canonical)
        .chain(language.allophones.iter().map(|a| &a.realization))
    {
        assert_eq!(
            possible.assessment(id),
            Some(&name_generator::anatomy::production::ProductionAssessment::Possible)
        );
        assert_ne!(language.catalog.get(id).unwrap().ipa(), "p");
        assert_ne!(language.catalog.get(id).unwrap().ipa(), "m");
        if let SoundFeatures::Vowel(f) = language.catalog.get(id).unwrap().features() {
            assert_eq!(f.roundness, name_generator::phonology::Roundness::Unrounded);
        }
    }
}

#[test]
fn impossible_requests_fail_explicitly_instead_of_retrying_or_weakening_them() {
    for request in [
        DesignRequest {
            places: 0,
            ..DesignRequest::default()
        },
        DesignRequest {
            vowel_pairs: 0,
            ..DesignRequest::default()
        },
    ] {
        assert!(matches!(
            PrototypeLanguage::design(SpeakerAnatomy::human(), &request),
            Err(PrototypeError::Request(_))
        ));
    }
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.lips = LipControl::None;
    assert!(matches!(
        PrototypeLanguage::design(
            anatomy,
            &DesignRequest {
                vowel_pairs: 4,
                ..DesignRequest::default()
            }
        ),
        Err(PrototypeError::Candidates(_))
    ));
    let language = fixture(true, Shape::Moderate);
    for count in [0, 9] {
        assert!(matches!(
            language.generate(count, &mut PrototypeLanguage::word_rng(0)),
            Err(PrototypeError::Request(_))
        ));
    }
}

#[test]
fn missing_anatomical_prosody_capabilities_are_not_granted_by_the_generator() {
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.prosody.can_stress = false;
    anatomy.prosody.durations = vec![Duration::Normal];
    let language = PrototypeLanguage::design(anatomy, &DesignRequest::default()).unwrap();
    assert!(!language.phonemes().iter().any(|p| p.long_allowed));
    let result = language
        .generate(3, &mut PrototypeLanguage::word_rng(4))
        .unwrap();
    assert!(!result.surface_ipa.contains('ˈ'));
    assert!(!result.surface_ipa.contains('ː'));
}

#[test]
fn generation_is_reproducible_and_does_not_redesign_the_profile() {
    let request = DesignRequest::default();
    let language = PrototypeLanguage::design(SpeakerAnatomy::human(), &request).unwrap();
    let before = serde_json::to_value(language.summary()).unwrap();
    let mut a = PrototypeLanguage::word_rng(request.seed);
    let mut b = PrototypeLanguage::word_rng(request.seed);
    for _ in 0..20 {
        assert_eq!(
            serde_json::to_value(language.generate(3, &mut a).unwrap()).unwrap(),
            serde_json::to_value(language.generate(3, &mut b).unwrap()).unwrap()
        );
    }
    assert_eq!(before, serde_json::to_value(language.summary()).unwrap());
}

#[test]
fn generated_words_satisfy_rules_across_designs_and_anatomies() {
    for no_lips in [false, true] {
        for seed in 0..12 {
            let mut anatomy = SpeakerAnatomy::human();
            if no_lips {
                anatomy.lips = LipControl::None;
            }
            let language = PrototypeLanguage::design(
                anatomy,
                &DesignRequest {
                    seed,
                    ..DesignRequest::default()
                },
            )
            .unwrap();
            let mut rng = PrototypeLanguage::word_rng(seed);
            for length in 1..=4 {
                for _ in 0..10 {
                    let word = language.generate(length, &mut rng).unwrap();
                    assert_eq!(word.underlying.syllables.len(), length);
                    let groups: std::collections::BTreeSet<_> = word
                        .underlying
                        .syllables
                        .iter()
                        .filter_map(|s| match language.phonemes()[s.nucleus.phoneme.0].harmony {
                            Some(HarmonyClass::Front) => Some(0),
                            Some(HarmonyClass::Back) => Some(1),
                            _ => None,
                        })
                        .collect();
                    assert!(
                        groups.len() <= 1,
                        "harmonic vowels must belong to one group"
                    );
                    assert!(!word.romanization.is_empty());
                }
            }
        }
    }
}
