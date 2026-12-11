use name_generator::anatomy::{
    production::ProductionAssessment,
    speaker::{ContactCapability, LipControl, SpeakerAnatomy},
};
use name_generator::phonology::{system::*, *};
use name_generator::prosody::{Duration, Segment};
use rand::rngs::mock::StepRng;
use rand::{Error, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

fn p(id: &str) -> PhonemeId {
    PhonemeId::new(id).unwrap()
}
fn f(id: &str) -> FeatureId {
    FeatureId::new(id).unwrap()
}
fn c(id: &str) -> ClassId {
    ClassId::new(id).unwrap()
}
fn ids(names: &[&str]) -> BTreeSet<PhonemeId> {
    names.iter().map(|s| p(s)).collect()
}
fn sound(catalog: &SoundCatalog, ipa: &str) -> SoundId {
    catalog.find_ipa(ipa).unwrap().id().clone()
}
fn fixed(catalog: &SoundCatalog, ipas: &[&str]) -> PhonologyDraft {
    PhonologyDraft {
        id: Some(PhonologyId::new("test_language").unwrap()),
        phonemes: ipas
            .iter()
            .enumerate()
            .map(|(i, ipa)| {
                (
                    p(&format!("unit_{i}")),
                    PhonemeDraft {
                        canonical: Some(Realization::sound(sound(catalog, ipa))),
                        ..Default::default()
                    },
                )
            })
            .collect(),
        phoneme_ids: Some((0..ipas.len()).map(|i| p(&format!("unit_{i}"))).collect()),
        contrasts: Some(BTreeMap::new()),
        classes: Some(BTreeMap::new()),
        ..Default::default()
    }
}
fn run(d: PhonologyDraft, catalog: &SoundCatalog) -> Result<PhonemeInventory, PhonologyError> {
    d.complete_with_rng(
        &SpeakerAnatomy::human(),
        catalog,
        &mut ChaCha8Rng::seed_from_u64(9),
        CompletionOptions::default(),
    )
}
struct NoRandom;
impl RngCore for NoRandom {
    fn next_u32(&mut self) -> u32 {
        panic!("unexpected random choice")
    }
    fn next_u64(&mut self) -> u64 {
        panic!("unexpected random choice")
    }
    fn fill_bytes(&mut self, _: &mut [u8]) {
        panic!("unexpected random choice")
    }
    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Error> {
        panic!("unexpected random choice")
    }
}

#[test]
fn anatomy_only_completes_supported_inventories_without_lips_too() {
    let catalog = SoundCatalog::builtin();
    for lips in [LipControl::Flexible, LipControl::None] {
        let mut anatomy = SpeakerAnatomy::human();
        anatomy.lips = lips;
        let inventory = PhonologyDraft::default()
            .complete_with_rng(
                &anatomy,
                &catalog,
                &mut ChaCha8Rng::seed_from_u64(17),
                CompletionOptions::default(),
            )
            .unwrap();
        assert!(!inventory.phonemes().is_empty());
        for phoneme in inventory.phonemes().values() {
            for seg in &phoneme.canonical().segments {
                assert_eq!(
                    anatomy
                        .assess_sound(catalog.get(&seg.sound).unwrap())
                        .unwrap(),
                    ProductionAssessment::Possible
                );
            }
        }
        assert!(inventory
            .dependencies()
            .contains(&InventoryDependency::Phonotactics));
        assert!(inventory
            .dependencies()
            .contains(&InventoryDependency::RealizationRules));
        assert!(!inventory.classes()[&c("canonical_cores")]
            .members()
            .is_empty());
    }
}

#[test]
fn controlled_selection_reaches_two_distinct_admissible_inventories() {
    let builtin = SoundCatalog::builtin();
    let catalog = SoundCatalog::new([
        builtin.find_ipa("a").unwrap().clone(),
        builtin.find_ipa("i").unwrap().clone(),
    ])
    .unwrap();
    let draft = PhonologyDraft {
        id: Some(PhonologyId::new("choices").unwrap()),
        contrasts: Some(BTreeMap::new()),
        classes: Some(BTreeMap::new()),
        ..Default::default()
    };
    let a = draft
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut StepRng::new(0, 0),
            CompletionOptions::default(),
        )
        .unwrap();
    let b = draft
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut StepRng::new(1 << 63, 0),
            CompletionOptions::default(),
        )
        .unwrap();
    // Independently known possibilities: one or both of the only two core sounds.
    assert_eq!(a.phonemes().len(), 1);
    assert_eq!(b.phonemes().len(), 2);
    assert_eq!(a.physical_pool().possible_ids().count(), 2);
    assert_eq!(b.physical_pool().possible_ids().count(), 2);
}

#[test]
fn complete_input_is_preserved_and_round_trips_without_randomness() {
    let catalog = SoundCatalog::builtin();
    let draft = fixed(&catalog, &["p", "t", "k", "a"]);
    let inventory = draft
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions {
                search_budget: Some(0),
            },
        )
        .unwrap();
    assert_eq!(inventory.to_draft(), draft);
    let json = serde_json::to_string(&inventory.to_draft()).unwrap();
    let recovered: PhonologyDraft = serde_json::from_str(&json).unwrap();
    let rebuilt = recovered
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(rebuilt.to_draft(), draft);
}

#[test]
fn partial_fields_are_filled_without_replacing_known_realizations() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["a", "i"]);
    let known = draft.phonemes[&p("unit_0")].canonical.clone();
    draft.phonemes.get_mut(&p("unit_1")).unwrap().canonical = None;
    let result = run(draft, &catalog).unwrap();
    assert_eq!(
        Some(result.phonemes()[&p("unit_0")].canonical().clone()),
        known
    );
    assert_eq!(result.phonemes().len(), 2);
    assert!(!result.phonemes()[&p("unit_1")]
        .canonical()
        .segments
        .is_empty());
}

#[test]
fn absent_and_explicitly_empty_collections_have_different_meanings() {
    let catalog = SoundCatalog::builtin();
    let empty: PhonologyDraft = serde_json::from_str("{}").unwrap();
    assert!(run(empty, &catalog).is_ok());
    let closed_empty: PhonologyDraft = serde_json::from_str(r#"{"phoneme_ids":[]}"#).unwrap();
    assert_eq!(
        run(closed_empty, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Conflict
    );
    let none = fixed(&catalog, &["a"]);
    assert!(run(none, &catalog).unwrap().classes().is_empty());
}

#[test]
fn voicing_contrasts_are_scoped_and_inventory_gaps_survive() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["p", "b", "t", "d", "k", "s", "a"]);
    draft.features.insert(
        f("voice"),
        FeatureDefinition {
            values: ["voiced", "voiceless"].map(str::to_owned).into(),
        },
    );
    for (i, value) in [
        "voiceless",
        "voiced",
        "voiceless",
        "voiced",
        "voiceless",
        "voiceless",
        "voiced",
    ]
    .iter()
    .enumerate()
    {
        draft
            .phonemes
            .get_mut(&p(&format!("unit_{i}")))
            .unwrap()
            .features
            .insert(f("voice"), FeatureValue::Value((*value).into()));
    }
    draft.contrasts.as_mut().unwrap().insert(
        ContrastId::new("stop_voice").unwrap(),
        ContrastDraft {
            feature: f("voice"),
            members: Some(ids(&["unit_0", "unit_1", "unit_2", "unit_3", "unit_4"])),
        },
    );
    draft.classes.as_mut().unwrap().insert(
        c("voiced_fricatives"),
        ClassDraft {
            definition: Some(ClassDefinition::Canonical(vec![
                SoundPredicate::Manner(Manner::SibilantFricative),
                SoundPredicate::Voicing(Voicing::Voiced),
            ])),
            ..Default::default()
        },
    );
    let result = draft
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(result.to_draft(), draft);
    assert!(result.classes()[&c("voiced_fricatives")]
        .members()
        .is_empty());
    assert_eq!(result.phonemes().len(), 7); // Neither /ɡ/ nor /z/ added.
    assert_eq!(
        result.physical_pool().assessment(&sound(&catalog, "ɡ")),
        Some(&ProductionAssessment::Possible)
    );
}

#[test]
fn allophone_candidates_do_not_create_independent_phonemes() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["n"]);
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .additional_realizations = Some(vec![Realization::sound(sound(&catalog, "ŋ"))]);
    let result = run(draft, &catalog).unwrap();
    assert_eq!(result.phonemes().len(), 1);
    assert_eq!(
        result.phonemes()[&p("unit_0")]
            .additional_realizations()
            .unwrap()
            .len(),
        1
    );
    assert_eq!(
        result.physical_pool().assessment(&sound(&catalog, "ŋ")),
        Some(&ProductionAssessment::Possible)
    );
}

#[test]
fn a_front_vowel_can_be_neutral_without_changing_the_catalogue() {
    let catalog = SoundCatalog::builtin();
    let before = catalog.find_ipa("i").unwrap().clone();
    let mut draft = fixed(&catalog, &["i", "a"]);
    draft.features.insert(
        f("harmony"),
        FeatureDefinition {
            values: ["neutral", "back"].map(str::to_owned).into(),
        },
    );
    for (i, value) in ["neutral", "back"].iter().enumerate() {
        draft
            .phonemes
            .get_mut(&p(&format!("unit_{i}")))
            .unwrap()
            .features
            .insert(f("harmony"), FeatureValue::Value((*value).into()));
    }
    draft.classes.as_mut().unwrap().insert(
        c("front"),
        ClassDraft {
            definition: Some(ClassDefinition::Canonical(vec![
                SoundPredicate::VowelPosition(TonguePosition::Front),
            ])),
            ..Default::default()
        },
    );
    draft.classes.as_mut().unwrap().insert(
        c("neutral"),
        ClassDraft {
            definition: Some(ClassDefinition::Feature {
                feature: f("harmony"),
                value: "neutral".into(),
            }),
            ..Default::default()
        },
    );
    let result = run(draft, &catalog).unwrap();
    assert!(result.classes()[&c("front")]
        .members()
        .contains(&p("unit_0")));
    assert_eq!(result.classes()[&c("neutral")].members(), &ids(&["unit_0"]));
    assert_eq!(catalog.find_ipa("i"), Some(&before));
}

#[test]
fn known_anatomically_impossible_information_is_not_repaired() {
    let catalog = SoundCatalog::builtin();
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.lips = LipControl::None;
    let err = fixed(&catalog, &["b"])
        .complete_with_rng(
            &anatomy,
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap_err();
    assert_eq!(err.kind, PhonologyErrorKind::Conflict);
    assert!(err.path.contains("unit_0"));
}

#[test]
fn unsupported_contact_is_not_reported_as_impossible() {
    let base = SoundCatalog::builtin();
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.oral_cavity.labiodental_contact = ContactCapability::Unspecified;
    let err = fixed(&base, &["f"])
        .complete_with_rng(&anatomy, &base, &mut NoRandom, CompletionOptions::default())
        .unwrap_err();
    assert_eq!(err.kind, PhonologyErrorKind::Unsupported);
}

#[test]
fn membership_facts_force_a_single_canonical_choice_without_randomness() {
    let builtin = SoundCatalog::builtin();
    let catalog = SoundCatalog::new([
        builtin.find_ipa("i").unwrap().clone(),
        builtin.find_ipa("u").unwrap().clone(),
    ])
    .unwrap();
    let mut draft = fixed(&catalog, &["u"]);
    draft.phonemes.get_mut(&p("unit_0")).unwrap().canonical = None;
    draft.classes.as_mut().unwrap().insert(
        c("front"),
        ClassDraft {
            definition: Some(ClassDefinition::Canonical(vec![
                SoundPredicate::VowelPosition(TonguePosition::Front),
            ])),
            memberships: [(p("unit_0"), true)].into(),
        },
    );
    let result = draft
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(result.canonical_sound(&p("unit_0")).unwrap().ipa(), "i");
}

#[test]
fn feature_membership_facts_complete_values_without_overriding_given_ones() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["i", "u"]);
    draft.features.insert(
        f("harmony"),
        FeatureDefinition {
            values: ["neutral", "back"].map(str::to_owned).into(),
        },
    );
    draft
        .phonemes
        .get_mut(&p("unit_1"))
        .unwrap()
        .features
        .insert(f("harmony"), FeatureValue::Value("back".into()));
    draft.classes.as_mut().unwrap().insert(
        c("neutral"),
        ClassDraft {
            definition: Some(ClassDefinition::Feature {
                feature: f("harmony"),
                value: "neutral".into(),
            }),
            memberships: [(p("unit_0"), true), (p("unit_1"), false)].into(),
        },
    );
    let result = draft
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(
        result.phonemes()[&p("unit_0")].features()[&f("harmony")],
        FeatureValue::Value("neutral".into())
    );
    assert_eq!(
        result.phonemes()[&p("unit_1")].features()[&f("harmony")],
        FeatureValue::Value("back".into())
    );
}

fn odd_cycle(catalog: &SoundCatalog) -> PhonologyDraft {
    let mut draft = fixed(catalog, &["a", "i", "u"]);
    draft.features.insert(
        f("binary"),
        FeatureDefinition {
            values: ["0", "1"].map(str::to_owned).into(),
        },
    );
    for (i, pair) in [
        ["unit_0", "unit_1"],
        ["unit_1", "unit_2"],
        ["unit_0", "unit_2"],
    ]
    .iter()
    .enumerate()
    {
        draft.contrasts.as_mut().unwrap().insert(
            ContrastId::new(format!("pair_{i}")).unwrap(),
            ContrastDraft {
                feature: f("binary"),
                members: Some(ids(pair)),
            },
        );
    }
    draft
}

#[test]
fn finite_unsatisfiable_assignment_is_distinct_from_search_exhaustion() {
    let catalog = SoundCatalog::builtin();
    // Three pairwise-distinct units cannot be coloured with only two values.
    let draft = odd_cycle(&catalog);
    let no_solution = run(draft.clone(), &catalog).unwrap_err();
    assert_eq!(no_solution.kind, PhonologyErrorKind::NoCompletion);
    let limited = draft
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions {
                search_budget: Some(0),
            },
        )
        .unwrap_err();
    assert_eq!(limited.kind, PhonologyErrorKind::SearchExhausted);
}

#[test]
fn closed_non_syllabic_outputs_conflict_but_unresolved_realizations_stay_pending() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["t"]);
    draft.requirements.push(InventoryRequirement::Nucleus);
    let pending = run(draft.clone(), &catalog).unwrap();
    assert!(pending
        .dependencies()
        .contains(&InventoryDependency::Nucleus));
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .additional_realizations = Some(vec![]);
    assert_eq!(
        run(draft, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Conflict
    );
}

#[test]
fn physical_quantity_and_phoneme_identity_are_separate() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["a"]);
    let physical = sound(&catalog, "a");
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .additional_realizations = Some(vec![Realization {
        segments: vec![Segment::new(physical.clone(), Duration::Long)],
    }]);
    let result = run(draft, &catalog).unwrap();
    let unit = &result.phonemes()[&p("unit_0")];
    assert_eq!(unit.canonical().segments[0].sound, physical);
    assert_eq!(
        unit.additional_realizations().unwrap()[0].segments[0].sound,
        physical
    );
    assert_eq!(result.phonemes().len(), 1);
}

#[test]
fn references_are_language_local_and_shared_canonicals_remain_unresolved() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["a", "a"]);
    let a = run(draft.clone(), &catalog).unwrap();
    draft.id = Some(PhonologyId::new("other_language").unwrap());
    let b = run(draft, &catalog).unwrap();
    let reference = a.reference(&p("unit_0")).unwrap();
    assert!(a.resolve(&reference).is_some());
    assert!(b.resolve(&reference).is_none());
    assert!(a
        .dependencies()
        .iter()
        .any(|d| matches!(d, InventoryDependency::SharedCanonical { .. })));
}

#[test]
fn explicit_empty_required_class_cannot_be_filled_even_in_an_open_inventory() {
    let catalog = SoundCatalog::builtin();
    let mut draft = PhonologyDraft {
        classes: Some(
            [(
                c("required"),
                ClassDraft {
                    definition: Some(ClassDefinition::Members(BTreeSet::new())),
                    ..Default::default()
                },
            )]
            .into(),
        ),
        ..Default::default()
    };
    draft
        .requirements
        .push(InventoryRequirement::NonEmptyClass(c("required")));
    assert_eq!(
        draft
            .complete_with_rng(
                &SpeakerAnatomy::human(),
                &catalog,
                &mut NoRandom,
                CompletionOptions::default()
            )
            .unwrap_err()
            .kind,
        PhonologyErrorKind::Conflict
    );
}

#[test]
fn closed_collections_reject_outside_references_and_unknown_feature_domains() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["a"]);
    draft.classes.as_mut().unwrap().insert(
        c("bad"),
        ClassDraft {
            definition: Some(ClassDefinition::Members(ids(&["outside"]))),
            ..Default::default()
        },
    );
    assert_eq!(
        run(draft, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Conflict
    );
    let mut draft = fixed(&catalog, &["a"]);
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .features
        .insert(f("undefined"), FeatureValue::Value("x".into()));
    assert_eq!(
        run(draft, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Unsupported
    );
    let mut draft = fixed(&catalog, &["a"]);
    draft
        .requirements
        .push(InventoryRequirement::NonEmptyClass(c("outside")));
    assert_eq!(
        run(draft, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Conflict
    );
}

#[test]
fn multi_sound_realizations_are_not_split_into_extra_phonemes() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["t"]);
    draft.phonemes.get_mut(&p("unit_0")).unwrap().canonical = Some(Realization {
        segments: vec![sound(&catalog, "t").into(), sound(&catalog, "ʃ").into()],
    });
    let result = run(draft, &catalog).unwrap();
    assert_eq!(result.phonemes().len(), 1);
    assert_eq!(
        result.phonemes()[&p("unit_0")].canonical().segments.len(),
        2
    );
    assert!(result.canonical_sound(&p("unit_0")).is_none());
}

#[test]
fn generated_contrasts_reuse_features_inside_families_not_globally() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["p", "b", "t", "d", "s", "a", "i"]);
    draft.contrasts = None;
    let result = run(draft, &catalog).unwrap();
    let stop_ids = ids(&["unit_0", "unit_1", "unit_2", "unit_3"]);
    let vowel_ids = ids(&["unit_5", "unit_6"]);
    assert_eq!(result.contrasts().len(), 2);
    for contrast in result.contrasts().values() {
        assert!(contrast.members == stop_ids || contrast.members == vowel_ids);
        let values: BTreeSet<_> = contrast
            .members
            .iter()
            .map(
                |id| match &result.phonemes()[id].features()[&contrast.feature] {
                    FeatureValue::Value(value) => value.clone(),
                    FeatureValue::NotApplicable => panic!("scope includes a nonparticipant"),
                },
            )
            .collect();
        assert_eq!(values.len(), 2);
        assert_eq!(
            result.phonemes()[&p("unit_4")].features()[&contrast.feature],
            FeatureValue::NotApplicable
        );
    }
}

#[test]
fn a_syllabic_consonant_can_be_the_only_generated_core_without_random_choice() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("m").unwrap().features().clone();
    let SoundFeatures::Consonant(ref mut f) = features else {
        unreachable!()
    };
    f.modifiers = vec![Modifier::Syllabic].into();
    let syllabic =
        SoundDefinition::new(SoundId::from_static("syllabic_nasal"), "m̩".into(), features).unwrap();
    let catalog = SoundCatalog::new([syllabic]).unwrap();
    let draft = PhonologyDraft {
        id: Some(PhonologyId::new("forced").unwrap()),
        ..Default::default()
    };
    let result = draft
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(result.phonemes().len(), 1);
    assert!(result.classes()[&c("canonical_vowels")]
        .members()
        .is_empty());
    assert_eq!(result.classes()[&c("canonical_cores")].members().len(), 1);
    assert!(!result
        .dependencies()
        .contains(&InventoryDependency::Nucleus));
}

#[test]
fn no_physical_candidates_distinguishes_unsupported_assessment_from_exhaustive_absence() {
    let builtin = SoundCatalog::builtin();
    let catalog = SoundCatalog::new([builtin.find_ipa("f").unwrap().clone()]).unwrap();
    let mut draft = fixed(&catalog, &["f"]);
    draft.phonemes.get_mut(&p("unit_0")).unwrap().canonical = None;
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.oral_cavity.labiodental_contact = ContactCapability::Unspecified;
    let error = draft
        .complete_with_rng(
            &anatomy,
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap_err();
    assert_eq!(error.kind, PhonologyErrorKind::Unsupported);
    let empty = SoundCatalog::new([]).unwrap();
    assert_eq!(
        run(PhonologyDraft::default(), &empty).unwrap_err().kind,
        PhonologyErrorKind::NoCompletion
    );
}

#[test]
fn additional_outputs_and_duration_also_obey_anatomy() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["n"]);
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .additional_realizations = Some(vec![Realization::sound(sound(&catalog, "b"))]);
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.lips = LipControl::None;
    assert_eq!(
        draft
            .complete_with_rng(
                &anatomy,
                &catalog,
                &mut NoRandom,
                CompletionOptions::default()
            )
            .unwrap_err()
            .kind,
        PhonologyErrorKind::Conflict
    );
    let mut draft = fixed(&catalog, &["a"]);
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .canonical
        .as_mut()
        .unwrap()
        .segments[0]
        .duration = Duration::Long;
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.prosody.durations = vec![Duration::Normal];
    assert_eq!(
        draft
            .complete_with_rng(
                &anatomy,
                &catalog,
                &mut NoRandom,
                CompletionOptions::default()
            )
            .unwrap_err()
            .kind,
        PhonologyErrorKind::Conflict
    );
}

#[test]
fn open_inventory_can_add_a_witness_without_changing_known_class_exclusions() {
    let builtin = SoundCatalog::builtin();
    let catalog = SoundCatalog::new([builtin.find_ipa("i").unwrap().clone()]).unwrap();
    let mut draft = fixed(&catalog, &["i"]);
    draft.phoneme_ids = None;
    draft.features.insert(
        f("harmony"),
        FeatureDefinition {
            values: ["back", "neutral"].map(str::to_owned).into(),
        },
    );
    draft
        .phonemes
        .get_mut(&p("unit_0"))
        .unwrap()
        .features
        .insert(f("harmony"), FeatureValue::Value("back".into()));
    draft.classes.as_mut().unwrap().insert(
        c("neutral"),
        ClassDraft {
            definition: Some(ClassDefinition::Feature {
                feature: f("harmony"),
                value: "neutral".into(),
            }),
            memberships: [(p("unit_0"), false)].into(),
        },
    );
    draft
        .requirements
        .push(InventoryRequirement::NonEmptyClass(c("neutral")));
    let result = run(draft, &catalog).unwrap();
    assert!(!result.classes()[&c("neutral")].members().is_empty());
    assert!(!result.classes()[&c("neutral")]
        .members()
        .contains(&p("unit_0")));
    assert_eq!(
        result.phonemes()[&p("unit_0")].features()[&f("harmony")],
        FeatureValue::Value("back".into())
    );
}

#[test]
fn missing_contrast_scope_is_completed_from_applicable_assignments() {
    let catalog = SoundCatalog::builtin();
    let mut draft = fixed(&catalog, &["p", "t", "k"]);
    draft.features.insert(
        f("binary"),
        FeatureDefinition {
            values: ["0", "1"].map(str::to_owned).into(),
        },
    );
    draft.contrasts.as_mut().unwrap().insert(
        ContrastId::new("open_scope").unwrap(),
        ContrastDraft {
            feature: f("binary"),
            members: None,
        },
    );
    let result = run(draft, &catalog).unwrap();
    let contrast = &result.contrasts()[&ContrastId::new("open_scope").unwrap()];
    assert!(contrast.members.len() >= 2);
    let values: BTreeSet<_> = contrast
        .members
        .iter()
        .map(|id| match &result.phonemes()[id].features()[&f("binary")] {
            FeatureValue::Value(value) => value.clone(),
            FeatureValue::NotApplicable => panic!("scope includes a nonparticipant"),
        })
        .collect();
    assert_eq!(values, ["0", "1"].map(str::to_owned).into());
    let completed = result.to_draft();
    assert_eq!(
        completed
            .clone()
            .complete_with_rng(
                &SpeakerAnatomy::human(),
                &catalog,
                &mut NoRandom,
                CompletionOptions::default()
            )
            .unwrap()
            .to_draft(),
        completed
    );
}

#[test]
fn reconsideration_revisits_generated_choices_but_preserves_original_facts() {
    let builtin = SoundCatalog::builtin();
    let catalog =
        SoundCatalog::new(["p", "i", "u"].map(|ipa| builtin.find_ipa(ipa).unwrap().clone()))
            .unwrap();
    let mut draft = fixed(&catalog, &["p", "i"]);
    draft.phonemes.get_mut(&p("unit_1")).unwrap().canonical = None;
    for (name, predicate) in [
        ("front", TonguePosition::Front),
        ("back", TonguePosition::Back),
    ] {
        draft.classes.as_mut().unwrap().insert(
            c(name),
            ClassDraft {
                definition: Some(ClassDefinition::Canonical(vec![
                    SoundPredicate::VowelPosition(predicate),
                ])),
                ..Default::default()
            },
        );
    }
    let first = run(draft, &catalog).unwrap();
    // Request a currently absent class, so retaining every generated choice fails.
    let target = if first.classes()[&c("front")].members().is_empty() {
        c("front")
    } else {
        c("back")
    };
    assert!(first.classes()[&target].members().is_empty());
    let requirement = InventoryRequirement::NonEmptyClass(target.clone());
    let revised = first
        .reconsider_with_rng(
            [requirement.clone()],
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(first.id(), revised.id());
    assert_eq!(revised.canonical_sound(&p("unit_0")).unwrap().ipa(), "p");
    assert!(!revised.classes()[&target].members().is_empty());
    assert_ne!(
        first.phonemes()[&p("unit_1")].canonical(),
        revised.phonemes()[&p("unit_1")].canonical()
    );
    let mut frozen = first.to_draft();
    frozen.requirements.push(requirement);
    assert_eq!(
        run(frozen, &catalog).unwrap_err().kind,
        PhonologyErrorKind::Conflict
    );
}
