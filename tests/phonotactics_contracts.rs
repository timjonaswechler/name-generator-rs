use name_generator::anatomy::speaker::{LipControl, SpeakerAnatomy};
use name_generator::phonology::{system::*, *};
use name_generator::phonotactics::*;
use name_generator::prosody::Duration;
use rand::{Error, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

fn p(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn c(s: &str) -> ClassId {
    ClassId::new(s).unwrap()
}
fn cls(s: &str) -> Selector {
    Selector::Class(c(s))
}
fn one(s: &str) -> Selector {
    Selector::Phoneme(p(s))
}
fn pattern(slots: Vec<Selector>) -> PositionPattern {
    PositionPattern::new(slots)
}
fn position(presence: Presence, patterns: Vec<PositionPattern>) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(patterns),
    }
}
struct NoRandom;
impl RngCore for NoRandom {
    fn next_u32(&mut self) -> u32 {
        panic!("unexpected random draw")
    }
    fn next_u64(&mut self) -> u64 {
        panic!("unexpected random draw")
    }
    fn fill_bytes(&mut self, _: &mut [u8]) {
        panic!("unexpected random draw")
    }
    fn try_fill_bytes(&mut self, _: &mut [u8]) -> Result<(), Error> {
        panic!("unexpected random draw")
    }
}
fn inventory_draft(catalog: &SoundCatalog, symbols: &[(&str, &str)]) -> PhonologyDraft {
    PhonologyDraft {
        id: Some(PhonologyId::new("fixture").unwrap()),
        phonemes: symbols
            .iter()
            .map(|(id, ipa)| {
                (
                    p(id),
                    PhonemeDraft {
                        canonical: Some(Realization::sound(
                            catalog.find_ipa(ipa).unwrap().id().clone(),
                        )),
                        additional_realizations: Some(vec![]),
                        features: BTreeMap::new(),
                    },
                )
            })
            .collect(),
        phoneme_ids: Some(symbols.iter().map(|(id, _)| p(id)).collect()),
        contrasts: Some(BTreeMap::new()),
        classes: Some(BTreeMap::new()),
        ..Default::default()
    }
}
fn put_class(d: &mut PhonologyDraft, name: &str, ids: &[&str]) {
    d.classes.as_mut().unwrap().insert(
        c(name),
        ClassDraft {
            definition: Some(ClassDefinition::Members(ids.iter().map(|s| p(s)).collect())),
            ..Default::default()
        },
    );
}
fn complete_inventory(d: PhonologyDraft, catalog: &SoundCatalog) -> PhonemeInventory {
    d.complete_with_rng(
        &SpeakerAnatomy::human(),
        catalog,
        &mut NoRandom,
        CompletionOptions::default(),
    )
    .unwrap()
}
fn units(i: &PhonemeInventory, ids: &[&str]) -> Vec<PhonemicSegment> {
    ids.iter()
        .map(|id| i.reference(&p(id)).unwrap().into())
        .collect()
}
// All shorthand fixture symbols are single ASCII letters, not an IPA parser.
fn syl(i: &PhonemeInventory, onset: &str, nucleus: &str, coda: &str) -> PhonemicSyllable {
    let part = |s: &str| {
        s.chars()
            .map(|ch| i.reference(&p(&ch.to_string())).unwrap().into())
            .collect()
    };
    PhonemicSyllable {
        onset: part(onset),
        nucleus: part(nucleus),
        coda: part(coda),
    }
}
fn bare() -> PhonotacticDraft {
    PhonotacticDraft {
        onset: position(Presence::Forbidden, vec![]),
        nucleus: position(Presence::Required, vec![pattern(vec![Selector::Any])]),
        coda: position(Presence::Forbidden, vec![]),
        shapes: Some(vec![SyllableShape {
            onset: 0,
            nucleus: 1,
            coda: 0,
        }]),
        sonority: Some(vec![]),
        boundaries: Some(vec![]),
        harmony: Some(vec![]),
    }
}
fn model(d: PhonotacticDraft, i: PhonemeInventory) -> PhonotacticModel {
    d.complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
        .unwrap()
}
fn fixture() -> (PhonemeInventory, PhonotacticDraft) {
    let catalog = SoundCatalog::builtin();
    let mut d = inventory_draft(
        &catalog,
        &["p", "t", "k", "s", "m", "n", "l", "r", "a", "e", "i", "u"].map(|s| (s, s)),
    );
    for (name, ids) in [
        ("consonants", vec!["p", "t", "k", "s", "m", "n", "l", "r"]),
        ("cores", vec!["a", "e", "i", "u"]),
        ("stops", vec!["p", "t", "k"]),
        ("fricatives", vec!["s"]),
        ("nasals", vec!["m", "n"]),
        ("liquids", vec!["l", "r"]),
        ("front", vec!["e"]),
        ("back", vec!["a", "u"]),
        ("neutral", vec!["i"]),
    ] {
        put_class(&mut d, name, &ids);
    }
    let i = complete_inventory(d, &catalog);
    let mut r = bare();
    r.onset = position(
        Presence::Optional,
        vec![
            pattern(vec![cls("consonants")]),
            pattern(vec![cls("consonants"), cls("consonants")]),
        ],
    );
    r.nucleus = position(Presence::Required, vec![pattern(vec![cls("cores")])]);
    r.coda = r.onset.clone();
    r.shapes = Some(
        (0..=2)
            .flat_map(|onset| {
                (0..=2).map(move |coda| SyllableShape {
                    onset,
                    nucleus: 1,
                    coda,
                })
            })
            .collect(),
    );
    r.sonority = Some(vec![SonorityDraft {
        ranks: Some(
            [
                ("stops", 0),
                ("fricatives", 1),
                ("nasals", 2),
                ("liquids", 3),
                ("cores", 5),
            ]
            .map(|(s, rank)| RankGroup {
                members: vec![cls(s)],
                rank,
            })
            .into(),
        ),
        onset: Some(SonorityOrder::Strict),
        coda: Some(SonorityOrder::Strict),
        exceptions: Some(vec![SonorityException {
            margin: Margin::Onset,
            left: one("s"),
            right: cls("stops"),
            anchor: Anchor::WordInitial,
        }]),
    }]);
    r.boundaries = Some(vec![BoundaryRule {
        left: one("t"),
        right: one("t"),
        scope: BoundaryScope::SyllableEdge,
    }]);
    r.harmony = Some(vec![HarmonyDraft {
        groups: vec![
            HarmonyGroup {
                name: "front".into(),
                members: vec![cls("front")],
            },
            HarmonyGroup {
                name: "back".into(),
                members: vec![cls("back")],
            },
        ],
        neutral: Some(vec![cls("neutral")]),
        domain: Some(HarmonyDomain::Word),
    }]);
    (i, r)
}

#[test]
fn cv_roles_reject_extra_margins_and_do_not_count_inventory_membership_as_legality() {
    let (i, mut r) = fixture();
    r.onset = position(Presence::Required, vec![pattern(vec![cls("consonants")])]);
    r.coda = position(Presence::Forbidden, vec![]);
    r.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    let m = model(r, i);
    for (o, n, c, expected) in [
        ("p", "a", "", true),
        ("pt", "a", "", false),
        ("p", "a", "t", false),
    ] {
        assert_eq!(
            m.validate_word(vec![syl(m.inventory(), o, n, c)]).is_ok(),
            expected
        );
    }
}
#[test]
fn affricates_and_duration_preserve_one_phonemic_slot() {
    let catalog = SoundCatalog::builtin();
    let i = complete_inventory(
        inventory_draft(&catalog, &[("ch", "t͡s"), ("p", "p"), ("a", "a")]),
        &catalog,
    );
    let mut r = bare();
    r.onset = position(Presence::Required, vec![pattern(vec![Selector::Any])]);
    r.nucleus = position(Presence::Required, vec![pattern(vec![one("a")])]);
    r.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    let m = model(r, i);
    let s = PhonemicSyllable {
        onset: units(m.inventory(), &["ch"]),
        nucleus: units(m.inventory(), &["a"]),
        coda: vec![],
    };
    assert!(m.validate_word(vec![s]).is_ok());
    let mut long = syl(m.inventory(), "p", "a", "");
    long.nucleus[0].duration = Some(Duration::Long);
    let result = m.validate_word(vec![long]).unwrap();
    assert_eq!(result.syllables()[0].nucleus.len(), 1);
    assert!(result.dependencies().contains(&WordDependency::Prosody));
}
#[test]
fn explicit_syllabic_allophone_can_supply_a_core_without_becoming_a_phoneme() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("m").unwrap().features().clone();
    let SoundFeatures::Consonant(ref mut f) = features else {
        unreachable!()
    };
    f.modifiers = vec![Modifier::Syllabic].into();
    let syllabic =
        SoundDefinition::new(SoundId::from_static("syllabic_m"), "m̩".into(), features).unwrap();
    let mut sounds: Vec<_> = builtin.iter().cloned().collect();
    sounds.push(syllabic.clone());
    let catalog = SoundCatalog::new(sounds).unwrap();
    let mut d = inventory_draft(&catalog, &[("m", "m")]);
    d.phonemes.get_mut(&p("m")).unwrap().additional_realizations =
        Some(vec![Realization::sound(syllabic.id().clone())]);
    let m = model(bare(), complete_inventory(d.clone(), &catalog));
    assert!(m
        .validate_word(vec![syl(m.inventory(), "", "m", "")])
        .is_ok());
    assert_eq!(m.inventory().phonemes().len(), 1);
    d.phonemes.get_mut(&p("m")).unwrap().additional_realizations = Some(vec![]);
    assert!(bare()
        .complete_with_rng(
            complete_inventory(d, &catalog),
            &mut NoRandom,
            PhonotacticOptions::default()
        )
        .is_err());
}
#[test]
fn nonsyllabic_vowel_can_participate_but_cannot_be_the_only_core() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("i").unwrap().features().clone();
    let SoundFeatures::Vowel(ref mut f) = features else {
        unreachable!()
    };
    f.modifiers = vec![Modifier::NonSyllabic].into();
    let glide =
        SoundDefinition::new(SoundId::from_static("glide_i"), "i̯".into(), features).unwrap();
    let catalog =
        SoundCatalog::new([builtin.find_ipa("a").unwrap().clone(), glide.clone()]).unwrap();
    let mut d = inventory_draft(&catalog, &[("a", "a")]);
    d.phonemes.insert(
        p("g"),
        PhonemeDraft {
            canonical: Some(Realization::sound(glide.id().clone())),
            additional_realizations: Some(vec![]),
            features: BTreeMap::new(),
        },
    );
    d.phoneme_ids.as_mut().unwrap().insert(p("g"));
    let i = complete_inventory(d, &catalog);
    let mut r = bare();
    r.nucleus
        .patterns
        .as_mut()
        .unwrap()
        .push(pattern(vec![Selector::Any, Selector::Any]));
    r.shapes.as_mut().unwrap().push(SyllableShape {
        onset: 0,
        nucleus: 2,
        coda: 0,
    });
    let m = model(r, i);
    assert!(m
        .validate_word(vec![syl(m.inventory(), "", "g", "")])
        .is_err());
    assert!(m
        .validate_word(vec![syl(m.inventory(), "", "ag", "")])
        .is_ok());
}
#[test]
fn sonority_is_per_syllable_and_falls_in_codas_not_onsets() {
    let (i, r) = fixture();
    let m = model(r, i);
    for (o, n, c, expected) in [
        ("pl", "a", "n", true),
        ("lp", "a", "n", false),
        ("", "a", "nt", true),
        ("", "a", "tn", false),
    ] {
        let result = m.validate_word(vec![syl(m.inventory(), o, n, c)]);
        assert_eq!(result.is_ok(), expected);
        if !expected {
            assert!(result.unwrap_err().path.contains("sonority"));
        }
    }
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "pl", "a", "n"),
            syl(m.inventory(), "t", "a", "")
        ])
        .is_ok());
}
#[test]
fn targeted_exception_does_not_escape_its_position_or_skip_other_rules() {
    let (i, r) = fixture();
    let m = model(r, i);
    assert!(m
        .validate_word(vec![syl(m.inventory(), "sk", "a", "t")])
        .is_ok());
    let fixed = vec![
        syl(m.inventory(), "", "a", ""),
        syl(m.inventory(), "sk", "a", "t"),
    ];
    assert!(m
        .validate_word(fixed.clone())
        .unwrap_err()
        .path
        .contains("sonority"));
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "", "a", "s"),
            syl(m.inventory(), "k", "a", "t")
        ])
        .is_ok());
    for o in ["p", "sk"] {
        assert!(m
            .validate_word(vec![
                syl(m.inventory(), o, "a", "t"),
                syl(m.inventory(), "t", "a", "")
            ])
            .unwrap_err()
            .path
            .contains("boundaries"));
    }
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "p", "a", ""),
            syl(m.inventory(), "t", "a", "")
        ])
        .is_ok());
    assert_eq!(fixed[0].coda.len(), 0); // No silent repair of supplied syllabification.
}
#[test]
fn syllabification_infers_only_missing_boundaries_and_preserves_input() {
    let (i, mut r) = fixture();
    r.coda
        .patterns
        .as_mut()
        .unwrap()
        .retain(|p| p.slots.len() == 1);
    r.shapes.as_mut().unwrap().retain(|s| s.coda <= 1);
    let m = model(r, i);
    let mut input = units(m.inventory(), &["a", "s", "k", "a", "t"]);
    input[0].duration = Some(Duration::Long);
    let result = m.syllabify(input.clone(), None).unwrap();
    assert_eq!(result.syllables().len(), 2);
    assert_eq!(result.syllables()[0].coda, units(m.inventory(), &["s"]));
    assert_eq!(
        result
            .syllables()
            .iter()
            .flat_map(|s| s.segments().cloned())
            .collect::<Vec<_>>(),
        input
    );
    assert!(m.validate_word(result.syllables().to_vec()).is_ok());
}
#[test]
fn general_edges_still_work_when_coda_and_onset_are_empty() {
    let (i, mut r) = fixture();
    r.boundaries = Some(vec![BoundaryRule {
        left: one("a"),
        right: one("a"),
        scope: BoundaryScope::SyllableEdge,
    }]);
    let m = model(r.clone(), i.clone());
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "", "a", ""),
            syl(m.inventory(), "", "a", "")
        ])
        .unwrap_err()
        .path
        .contains("boundaries"));
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "", "a", ""),
            syl(m.inventory(), "t", "a", "")
        ])
        .is_ok());
    r.boundaries.as_mut().unwrap()[0].scope = BoundaryScope::CodaOnset;
    let narrow = model(r, i);
    assert!(narrow
        .validate_word(vec![
            syl(narrow.inventory(), "", "a", ""),
            syl(narrow.inventory(), "", "a", "")
        ])
        .is_ok());
}
#[test]
fn transparent_neutral_vowels_do_not_start_or_reset_word_harmony() {
    let (i, r) = fixture();
    let m = model(r, i);
    for (cores, expected) in [
        (vec!["e", "i", "e"], true),
        (vec!["e", "i", "u"], false),
        (vec!["i", "e"], true),
        (vec!["i", "i"], true),
        (vec!["a", "i", "u"], true),
    ] {
        let word = cores
            .iter()
            .map(|n| syl(m.inventory(), "", n, ""))
            .collect();
        let result = m.validate_word(word);
        assert_eq!(result.is_ok(), expected);
        if !expected {
            assert!(result.unwrap_err().path.contains("harmony"));
        }
    }
}
#[test]
fn harmony_scope_resets_at_real_words_not_inner_syllables() {
    let (i, mut r) = fixture();
    let m = model(r.clone(), i.clone());
    assert!(m
        .validate_word(vec![
            syl(m.inventory(), "", "e", ""),
            syl(m.inventory(), "t", "i", "")
        ])
        .is_ok());
    assert!(m
        .validate_word(vec![syl(m.inventory(), "k", "u", "")])
        .is_ok());
    let word = vec![
        syl(m.inventory(), "", "e", ""),
        syl(m.inventory(), "t", "i", ""),
        syl(m.inventory(), "k", "u", ""),
    ];
    assert!(m.validate_word(word.clone()).is_err());
    r.harmony.as_mut().unwrap()[0].domain = Some(HarmonyDomain::Syllable);
    assert!(model(r, i).validate_word(word).is_ok());
}
#[test]
fn explicit_empty_required_patterns_are_not_unknown() {
    let (i, mut r) = fixture();
    r.nucleus.patterns = Some(vec![]);
    assert_eq!(
        r.complete_with_rng(i.clone(), &mut NoRandom, PhonotacticOptions::default())
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::Conflict
    );
    let mut partial = bare();
    partial.nucleus = PositionDraft::default();
    partial.shapes = None;
    let result = partial
        .complete_with_rng(
            i,
            &mut ChaCha8Rng::seed_from_u64(2),
            PhonotacticOptions::default(),
        )
        .unwrap();
    assert_eq!(result.rules().nucleus.presence, Presence::Required);
    assert!(!result.rules().nucleus.patterns.is_empty());
}
#[test]
fn a_specific_impossible_length_does_not_make_the_language_empty() {
    let catalog = SoundCatalog::builtin();
    let i = complete_inventory(
        inventory_draft(&catalog, &[("t", "t"), ("a", "a")]),
        &catalog,
    );
    let mut r = bare();
    r.onset = position(Presence::Required, vec![pattern(vec![one("t")])]);
    r.coda = r.onset.clone();
    r.nucleus = position(Presence::Required, vec![pattern(vec![one("a")])]);
    r.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 1,
    }]);
    r.boundaries = Some(vec![BoundaryRule {
        left: one("t"),
        right: one("t"),
        scope: BoundaryScope::SyllableEdge,
    }]);
    let m = model(r, i);
    assert_eq!(m.witness().syllables().len(), 1);
    assert_eq!(
        m.find_word(WordQuery::Syllables(2), None).unwrap_err().kind,
        PhonotacticErrorKind::NoCompletion
    );
    assert_eq!(
        m.find_word(WordQuery::Syllables(2), Some(0))
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::SearchExhausted
    );
}
#[test]
fn search_has_no_hidden_maximum_word_length() {
    let catalog = SoundCatalog::builtin();
    let i = complete_inventory(inventory_draft(&catalog, &[("a", "a")]), &catalog);
    let m = model(bare(), i);
    assert_eq!(
        m.find_word(WordQuery::Syllables(17), None)
            .unwrap()
            .syllables()
            .len(),
        17
    );
    assert_eq!(
        m.find_word(WordQuery::Syllables(0), None).unwrap_err().kind,
        PhonotacticErrorKind::Conflict
    );
}
#[test]
fn complete_rule_data_round_trips_without_random_design_choices() {
    let (i, r) = fixture();
    let m = model(r, i);
    let snapshot = m.rules().to_draft();
    let json = serde_json::to_string(&snapshot).unwrap();
    let decoded: PhonotacticDraft = serde_json::from_str(&json).unwrap();
    let rebuilt = model(decoded, m.inventory().clone());
    assert_eq!(rebuilt.rules(), m.rules());
    assert_eq!(rebuilt.rules().to_draft(), snapshot);
    let reconsidered = m
        .reconsider_with_rng(
            [InventoryRequirement::Nucleus],
            &mut NoRandom,
            PhonotacticOptions::default(),
        )
        .unwrap();
    assert_eq!(reconsidered.rules(), m.rules());
}
#[test]
fn ambiguous_ranks_and_harmony_membership_do_not_depend_on_list_order() {
    let (i, mut r) = fixture();
    r.sonority.as_mut().unwrap()[0]
        .ranks
        .as_mut()
        .unwrap()
        .push(RankGroup {
            members: vec![one("p")],
            rank: 99,
        });
    assert!(r
        .complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
        .unwrap_err()
        .path
        .contains("ranks"));
    let (i, mut r) = fixture();
    r.harmony.as_mut().unwrap()[0].neutral = Some(vec![cls("front")]);
    assert!(r
        .complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
        .unwrap_err()
        .path
        .contains("harmony"));
}
#[test]
fn equal_rank_policy_is_a_language_rule_not_a_universal_rejection() {
    let (i, mut r) = fixture();
    let strict = model(r.clone(), i.clone());
    let word = vec![syl(strict.inventory(), "pt", "a", "")];
    assert!(strict.validate_word(word.clone()).is_err());
    r.sonority.as_mut().unwrap()[0].onset = Some(SonorityOrder::Plateaus);
    assert!(model(r, i).validate_word(word).is_ok());
}
#[test]
fn word_initial_means_word_edge_not_just_first_syllable() {
    let (i, mut r) = fixture();
    r.onset.presence = Some(Presence::Forbidden);
    r.onset.patterns = Some(vec![]);
    r.coda = r.onset.clone();
    r.shapes = Some(vec![SyllableShape {
        onset: 0,
        nucleus: 1,
        coda: 0,
    }]);
    r.nucleus.patterns.as_mut().unwrap()[0].anchor = Anchor::WordInitial;
    let edge = model(r, i.clone());
    assert!(edge
        .validate_word(vec![syl(edge.inventory(), "", "a", "")])
        .is_ok());
    let mut r = bare();
    r.onset = position(Presence::Required, vec![pattern(vec![one("p")])]);
    r.nucleus.patterns.as_mut().unwrap()[0].anchor = Anchor::WordInitial;
    r.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    assert!(r
        .complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
        .is_err());
}
#[test]
fn open_m4_realizations_stay_pending_instead_of_proving_impossibility() {
    let catalog = SoundCatalog::builtin();
    let mut d = inventory_draft(&catalog, &[("p", "p")]);
    d.phonemes.get_mut(&p("p")).unwrap().additional_realizations = None;
    let m = model(bare(), complete_inventory(d, &catalog));
    assert!(m
        .witness()
        .dependencies()
        .contains(&WordDependency::Core { syllable: 0 }));
    assert!(m.witness().dependencies().iter().any(|d| matches!(
        d,
        WordDependency::Realization {
            role: RealizationRole::Nucleus,
            ..
        }
    )));
}
#[test]
fn foreign_language_references_and_impossible_durations_are_rejected() {
    let (i, r) = fixture();
    let m = model(r, i);
    let mut foreign = syl(m.inventory(), "p", "a", "");
    foreign.nucleus[0].phoneme.phonology = PhonologyId::new("other").unwrap();
    assert!(m
        .validate_word(vec![foreign.clone()])
        .unwrap_err()
        .path
        .contains("phonemes"));
    assert!(m
        .syllabify(foreign.segments().cloned().collect(), None)
        .is_err());
    let catalog = SoundCatalog::builtin();
    let d = inventory_draft(&catalog, &[("a", "a")]);
    let mut anatomy = SpeakerAnatomy::human();
    anatomy.prosody.durations = vec![Duration::Normal];
    let i = d
        .complete_with_rng(
            &anatomy,
            &catalog,
            &mut NoRandom,
            CompletionOptions::default(),
        )
        .unwrap();
    let m = model(bare(), i);
    let mut s = syl(m.inventory(), "", "a", "");
    s.nucleus[0].duration = Some(Duration::Long);
    assert!(m
        .validate_word(vec![s])
        .unwrap_err()
        .path
        .contains("duration"));
}
#[test]
fn whole_word_witness_checks_harmony_not_only_local_role_shapes() {
    let catalog = SoundCatalog::builtin();
    let i = complete_inventory(
        inventory_draft(&catalog, &[("e", "e"), ("u", "u")]),
        &catalog,
    );
    let mut r = bare();
    r.nucleus.patterns = Some(vec![pattern(vec![one("e"), one("u")])]);
    r.shapes = Some(vec![SyllableShape {
        onset: 0,
        nucleus: 2,
        coda: 0,
    }]);
    r.harmony = Some(vec![HarmonyDraft {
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
        neutral: Some(vec![]),
        domain: Some(HarmonyDomain::Word),
    }]);
    assert_eq!(
        r.complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::NoCompletion
    );
}
#[test]
fn missing_m2_classes_are_unsupported_not_inferred_from_their_names() {
    let (i, mut r) = fixture();
    r.nucleus.patterns = Some(vec![pattern(vec![cls("unknown_core")])]);
    assert_eq!(
        r.complete_with_rng(i, &mut NoRandom, PhonotacticOptions::default())
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::Unsupported
    );
}
#[test]
fn generated_rule_sets_have_recheckable_witnesses_without_requiring_linguistic_inputs() {
    let catalog = SoundCatalog::builtin();
    for seed in 0..6 {
        let mut rng = ChaCha8Rng::seed_from_u64(seed);
        let mut anatomy = SpeakerAnatomy::human();
        if seed % 2 == 1 {
            anatomy.lips = LipControl::None;
        }
        let i = PhonologyDraft::default()
            .complete_with_rng(&anatomy, &catalog, &mut rng, CompletionOptions::default())
            .unwrap();
        let m = PhonotacticDraft::default()
            .complete_with_rng(
                i,
                &mut rng,
                PhonotacticOptions {
                    search_budget: Some(100_000),
                    ..Default::default()
                },
            )
            .unwrap();
        assert!(m.validate_word(m.witness().syllables().to_vec()).is_ok());
        assert_eq!(m.input_facts(), &PhonotacticDraft::default());
        assert_eq!(
            model(m.rules().to_draft(), m.inventory().clone()).rules(),
            m.rules()
        );
    }
}
#[test]
fn m2_feedback_can_fill_core_classes_and_roles_without_replacing_fixed_phonemes() {
    let builtin = SoundCatalog::builtin();
    let catalog =
        SoundCatalog::new(["p", "a", "t"].map(|ipa| builtin.find_ipa(ipa).unwrap().clone()))
            .unwrap();
    for definition in [
        ClassDefinition::Canonical(vec![SoundPredicate::SyllabicCore]),
        ClassDefinition::Members([p("x")].into()),
    ] {
        let mut d = inventory_draft(&catalog, &[("x", "p"), ("fixed", "t")]);
        d.phonemes.get_mut(&p("x")).unwrap().canonical = None;
        d.classes.as_mut().unwrap().insert(
            c("cores"),
            ClassDraft {
                definition: Some(definition),
                ..Default::default()
            },
        );
        // Select a deterministic initial branch which lacks a core; /a/ is the independently known repair.
        let initial = (0..32)
            .find_map(|seed| {
                let i = d
                    .clone()
                    .complete_with_rng(
                        &SpeakerAnatomy::human(),
                        &catalog,
                        &mut ChaCha8Rng::seed_from_u64(seed),
                        CompletionOptions::default(),
                    )
                    .unwrap();
                (i.realization_support(&p("x"), RealizationRole::Core)
                    == Some(RealizationSupport::Unavailable))
                .then_some(i)
            })
            .unwrap();
        let mut r = bare();
        r.nucleus.patterns = Some(vec![pattern(vec![cls("cores")])]);
        let m = model(r, initial.clone());
        assert_eq!(m.inventory().id(), initial.id());
        assert_eq!(
            m.inventory().canonical_sound(&p("fixed")).unwrap().ipa(),
            "t"
        );
        assert_eq!(m.inventory().canonical_sound(&p("x")).unwrap().ipa(), "a");
        assert!(!m.inventory().classes()[&c("cores")].members().is_empty());
        let mut frozen = initial.to_draft();
        frozen
            .classes
            .as_mut()
            .unwrap()
            .get_mut(&c("cores"))
            .unwrap()
            .definition = Some(ClassDefinition::Members(BTreeSet::new()));
        let mut r = bare();
        r.nucleus.patterns = Some(vec![pattern(vec![cls("cores")])]);
        assert!(r
            .complete_with_rng(
                complete_inventory(frozen, &catalog),
                &mut NoRandom,
                PhonotacticOptions::default()
            )
            .is_err());
    }
}

#[test]
fn inconsistent_and_unproductive_anatomies_have_different_diagnoses() {
    let mut unproductive = SpeakerAnatomy::human();
    unproductive.larynx.voicing.voiced = false;
    unproductive.larynx.voicing.voiceless = false;
    assert_eq!(
        PhonotacticDraft::default()
            .complete(&unproductive)
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::NoCompletion
    );
    // Controllable velic closure without a soft palate is an actual M0 contradiction.
    let mut inconsistent = SpeakerAnatomy::human();
    inconsistent.oral_cavity.has_soft_palate = false;
    assert_eq!(
        PhonotacticDraft::default()
            .complete(&inconsistent)
            .unwrap_err()
            .kind,
        PhonotacticErrorKind::InvalidAnatomy
    );
}

#[test]
fn missing_exceptions_can_be_completed_from_declared_cluster_patterns() {
    let (i, mut r) = fixture();
    r.onset = position(
        Presence::Required,
        vec![PositionPattern {
            slots: vec![one("s"), cls("stops")],
            anchor: Anchor::WordInitial,
        }],
    );
    r.coda = position(Presence::Forbidden, vec![]);
    r.shapes = Some(vec![SyllableShape {
        onset: 2,
        nucleus: 1,
        coda: 0,
    }]);
    r.sonority.as_mut().unwrap()[0].exceptions = None;
    let m = r
        .complete_with_rng(
            i,
            &mut ChaCha8Rng::seed_from_u64(7),
            PhonotacticOptions::default(),
        )
        .unwrap();
    assert!(!m.rules().sonority[0].exceptions.is_empty());
    assert!(m
        .validate_word(vec![syl(m.inventory(), "sk", "a", "")])
        .is_ok());
    assert!(m.rules().sonority[0]
        .exceptions
        .iter()
        .all(|e| e.margin == Margin::Onset && e.anchor == Anchor::WordInitial));
}

#[test]
fn unknown_rule_properties_are_rejected_instead_of_silently_dropped() {
    assert!(serde_json::from_str::<PhonotacticDraft>(r#"{"harmony_blockers":["i"]}"#).is_err());
    assert!(serde_json::from_str::<PhonotacticDraft>(
        r#"{"sonority":[{"ignore_all_other_rules":true}]}"#
    )
    .is_err());
}

#[test]
fn literal_phoneme_references_survive_generation_and_feedback() {
    let mut raw = bare();
    raw.nucleus.patterns = Some(vec![pattern(vec![one("named")])]);
    let m = raw.complete(&SpeakerAnatomy::human()).unwrap();
    assert!(m.inventory().phonemes().contains_key(&p("named")));
    assert_eq!(
        m.witness().syllables()[0].nucleus[0].phoneme.phoneme,
        p("named")
    );

    let builtin = SoundCatalog::builtin();
    let catalog =
        SoundCatalog::new(["a", "i"].map(|ipa| builtin.find_ipa(ipa).unwrap().clone())).unwrap();
    let d = PhonologyDraft {
        id: Some(PhonologyId::new("transient").unwrap()),
        classes: Some(BTreeMap::new()),
        contrasts: Some(BTreeMap::new()),
        ..Default::default()
    };
    let i = d
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &catalog,
            &mut rand::rngs::mock::StepRng::new(1 << 63, 0),
            CompletionOptions::default(),
        )
        .unwrap();
    assert_eq!(i.phonemes().len(), 2);
    let chosen = i.phonemes().keys().next_back().unwrap().clone();
    let mut r = bare();
    r.nucleus.patterns = Some(vec![pattern(vec![Selector::Phoneme(chosen.clone())])]);
    let m = model(r, i);
    let revised = m
        .reconsider_with_rng(
            [],
            &mut rand::rngs::mock::StepRng::new(0, 0),
            PhonotacticOptions::default(),
        )
        .unwrap();
    assert!(revised.inventory().phonemes().contains_key(&chosen));
    assert_eq!(
        revised.witness().syllables()[0].nucleus[0].phoneme.phoneme,
        chosen
    );
}

#[test]
fn partial_class_exclusions_do_not_close_the_inventory_during_feedback() {
    let builtin = SoundCatalog::builtin();
    let catalog = SoundCatalog::new([builtin.find_ipa("a").unwrap().clone()]).unwrap();
    let mut d = inventory_draft(&catalog, &[("original", "a")]);
    d.phoneme_ids = None;
    d.classes.as_mut().unwrap().insert(
        c("partial"),
        ClassDraft {
            definition: None,
            memberships: [(p("original"), false)].into(),
        },
    );
    let i = complete_inventory(d, &catalog);
    assert!(i.classes()[&c("partial")].members().is_empty());
    let mut r = bare();
    r.nucleus.patterns = Some(vec![pattern(vec![cls("partial")])]);
    let m = model(r, i);
    assert!(!m.inventory().classes()[&c("partial")].members().is_empty());
    assert!(!m.inventory().classes()[&c("partial")]
        .members()
        .contains(&p("original")));
    assert_eq!(
        m.inventory().canonical_sound(&p("original")).unwrap().ipa(),
        "a"
    );
}
