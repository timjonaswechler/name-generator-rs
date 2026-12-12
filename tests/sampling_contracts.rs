use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::language::system::{sampling::*, *};
use name_generator::phonology::{system::*, *};
use name_generator::phonotactics::*;
use name_generator::prosody::{
    spelling::{DurationSpelling, ToneSpelling, WrittenMark},
    *,
};
use rand::{Error, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

fn p(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn class(s: &str) -> ClassId {
    ClassId::new(s).unwrap()
}
fn one(s: &str) -> Selector {
    Selector::Phoneme(p(s))
}
fn position(presence: Presence, slots: Vec<Vec<Selector>>) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(slots.into_iter().map(PositionPattern::new).collect()),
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
struct Constant(u64);
impl RngCore for Constant {
    fn next_u32(&mut self) -> u32 {
        self.0 as u32
    }
    fn next_u64(&mut self) -> u64 {
        self.0
    }
    fn fill_bytes(&mut self, b: &mut [u8]) {
        b.fill(self.0 as u8);
    }
    fn try_fill_bytes(&mut self, b: &mut [u8]) -> Result<(), Error> {
        self.fill_bytes(b);
        Ok(())
    }
}
fn output(c: &SoundCatalog, s: &str) -> Realization {
    Realization::sound(c.find_ipa(s).unwrap().id().clone())
}
fn description(c: &SoundCatalog, phones: &[(&str, &str)]) -> LanguageDescription {
    LanguageDescription {
        phonology: PhonologyDraft {
            id: Some(PhonologyId::new("sampling_fixture").unwrap()),
            phonemes: phones
                .iter()
                .map(|(id, ipa)| {
                    (
                        p(id),
                        PhonemeDraft {
                            canonical: Some(output(c, ipa)),
                            additional_realizations: Some(vec![]),
                            features: BTreeMap::new(),
                        },
                    )
                })
                .collect(),
            phoneme_ids: Some(phones.iter().map(|(id, _)| p(id)).collect()),
            contrasts: Some(BTreeMap::new()),
            classes: Some(BTreeMap::new()),
            ..Default::default()
        },
        phonotactics: PhonotacticDraft {
            onset: position(Presence::Forbidden, vec![]),
            nucleus: position(Presence::Required, vec![vec![Selector::Any]]),
            coda: position(Presence::Forbidden, vec![]),
            shapes: Some(vec![SyllableShape {
                onset: 0,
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
                .map(|(id, _)| {
                    (
                        p(id),
                        TimingRule::Scalar {
                            allowed: [Duration::Normal].into(),
                            carrier: None,
                        },
                    )
                })
                .collect(),
            ids: None,
        },
        stress: Some(StressRule::None),
        tone: ToneDraft {
            presence: Some(Presence::Forbidden),
            inventory: Some(vec![]),
        },
        realizations: Some(vec![]),
        notation: PhonemeTable {
            entries: phones
                .iter()
                .map(|(id, ipa)| (p(id), ipa.to_string()))
                .collect(),
            ids: None,
        },
        spelling: SpellingDraft {
            mappings: PhonemeTable {
                entries: phones
                    .iter()
                    .map(|(id, _)| (p(id), id.to_string()))
                    .collect(),
                ids: None,
            },
            ..Default::default()
        },
        ..Default::default()
    }
}
fn build(d: LanguageDescription, c: &SoundCatalog) -> CompletedLanguage {
    d.complete_with_rng(
        &SpeakerAnatomy::human(),
        c,
        &mut NoRandom,
        ProfileOptions::default(),
    )
    .unwrap()
}
fn g(c: &SoundCatalog) -> LanguageDescription {
    let mut d = description(c, &[("p", "p"), ("t", "t"), ("a", "a"), ("i", "i")]);
    for (name, ids) in [("C", vec!["p", "t"]), ("V", vec!["a", "i"])] {
        d.phonology.classes.as_mut().unwrap().insert(
            class(name),
            ClassDraft {
                definition: Some(ClassDefinition::Members(ids.iter().map(|s| p(s)).collect())),
                ..Default::default()
            },
        );
    }
    d.phonotactics.onset = position(Presence::Required, vec![vec![Selector::Class(class("C"))]]);
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![Selector::Class(class("V"))]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    d
}
fn names(
    m: &CompletedLanguage,
    count: usize,
    length: SyllableCount,
) -> Result<Vec<PronouncedWord>, SamplingError> {
    m.sample_names_with_rng(
        count,
        length,
        &mut ChaCha8Rng::seed_from_u64(7),
        SamplingOptions::default(),
    )
}
fn spellings(words: &[PronouncedWord]) -> BTreeSet<String> {
    words.iter().map(|w| w.spell().unwrap()).collect()
}
fn checked(m: &CompletedLanguage, words: &[PronouncedWord]) {
    for w in words {
        let checked = m
            .complete_word_with_rng(w.to_description(), &mut NoRandom)
            .unwrap();
        assert_eq!(checked.ipa(), w.ipa());
        assert_eq!(checked.phonemic(), w.phonemic());
        assert_eq!(checked.spell(), w.spell());
    }
}

#[test]
fn finite_cv_oracle_is_sampled_without_replacement_not_from_a_name_table() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let before = m.to_description();
    let result = names(&m, 4, SyllableCount::Exact(1)).unwrap();
    assert_eq!(
        spellings(&result),
        ["pa", "pi", "ta", "ti"].map(str::to_string).into()
    );
    assert_eq!(result.len(), 4);
    checked(&m, &result);
    assert_eq!(before, m.to_description());
    let e = names(&m, 5, SyllableCount::Exact(1)).unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.requested, 5);
    assert_eq!(e.partial.len(), 4);
    checked(&m, &e.partial);
}
#[test]
fn converging_future_states_do_not_erase_distinct_word_paths() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let syllables = ["pa", "pi", "ta", "ti"];
    let mut expected = BTreeSet::new();
    for a in syllables {
        for b in syllables {
            for c in syllables {
                expected.insert(format!("{a}{b}{c}"));
            }
        }
    }
    assert_eq!(expected.len(), 64);
    let result = names(&m, 64, SyllableCount::Exact(3)).unwrap();
    assert_eq!(spellings(&result), expected);
    assert!(result.iter().all(|w| w.syllables().len() == 3));
    checked(&m, &result);
}
#[test]
fn overlapping_patterns_do_not_multiply_paths_or_bias_seeded_selection() {
    let c = SoundCatalog::builtin();
    let original = g(&c);
    let mut aliases = original.clone();
    aliases
        .phonotactics
        .onset
        .patterns
        .as_mut()
        .unwrap()
        .push(PositionPattern::new(vec![one("p")]));
    aliases
        .phonotactics
        .nucleus
        .patterns
        .as_mut()
        .unwrap()
        .push(PositionPattern::new(vec![one("a")]));
    aliases
        .phonotactics
        .shapes
        .as_mut()
        .unwrap()
        .push(SyllableShape {
            onset: 1,
            nucleus: 1,
            coda: 0,
        });
    let a = build(original, &c);
    let b = build(aliases, &c);
    let seq = |m: &CompletedLanguage| {
        names(m, 16, SyllableCount::Exact(2))
            .unwrap()
            .iter()
            .map(|w| w.spell().unwrap())
            .collect::<Vec<_>>()
    };
    assert_eq!(seq(&a), seq(&b));
    assert_eq!(
        names(&b, 17, SyllableCount::Exact(2))
            .unwrap_err()
            .partial
            .len(),
        16
    );
}
fn k(c: &SoundCatalog) -> LanguageDescription {
    let mut d = description(c, &[("t", "t"), ("a", "a")]);
    d.phonotactics.onset = position(Presence::Required, vec![vec![one("t")]]);
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![one("a")]]);
    d.phonotactics.coda = position(Presence::Required, vec![vec![one("t")]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 1,
    }]);
    d.phonotactics.boundaries = Some(vec![BoundaryRule {
        left: one("t"),
        right: one("t"),
        scope: BoundaryScope::SyllableEdge,
    }]);
    d
}
#[test]
fn impossible_length_is_not_replaced_or_reported_as_an_impossible_language() {
    let c = SoundCatalog::builtin();
    let m = build(k(&c), &c);
    let one = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(1),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(one[0].spell().unwrap(), "tat");
    let e = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(2),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert!(e.partial.is_empty());
    let range = m
        .sample_names_with_rng(
            1,
            SyllableCount::Range { min: 1, max: 2 },
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(range[0].syllables().len(), 1);
    assert_eq!(m.witness().ipa(), "tat");
}
#[test]
fn names_count_written_forms_while_words_retain_homographs() {
    let c = SoundCatalog::builtin();
    let mut d = g(&c);
    d.spelling.mappings.entries.insert(p("i"), "a".into());
    let m = build(d, &c);
    let e = names(&m, 3, SyllableCount::Exact(1)).unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(
        spellings(&e.partial),
        ["pa", "ta"].map(str::to_owned).into()
    );
    let words = m
        .sample_words_with_rng(
            4,
            SyllableCount::Exact(1),
            &mut ChaCha8Rng::seed_from_u64(5),
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(words.len(), 4);
    assert_eq!(spellings(&words).len(), 2);
    assert_eq!(
        words
            .iter()
            .map(PronouncedWord::phonemic)
            .collect::<BTreeSet<_>>()
            .len(),
        4
    );
}
#[test]
fn actual_stress_spelling_determines_name_uniqueness() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Lexical {
        require_primary: true,
        allow_secondary: false,
    });
    d.spelling.prosody.primary_stress = Some(WrittenMark::Omit);
    let unmarked = build(d.clone(), &c);
    let e = names(&unmarked, 2, SyllableCount::Exact(2)).unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.partial.len(), 1);
    assert_eq!(e.partial[0].spell().unwrap(), "aa");
    let words = unmarked.sample_words(2, SyllableCount::Exact(2)).unwrap();
    assert_eq!(
        words
            .iter()
            .map(PronouncedWord::ipa)
            .collect::<BTreeSet<_>>(),
        ["ˈa.a", "a.ˈa"].map(str::to_owned).into()
    );
    d.spelling.prosody.primary_stress = Some(WrittenMark::Text("'".into()));
    let marked = build(d, &c);
    let result = names(&marked, 2, SyllableCount::Exact(2)).unwrap();
    assert_eq!(spellings(&result), ["'aa", "a'a"].map(str::to_owned).into());
}
#[test]
fn all_lexical_and_secondary_stress_variants_are_in_the_finite_space() {
    let c = SoundCatalog::builtin();
    for (required, secondary, capacity) in [
        (false, false, 3),
        (false, true, 5),
        (true, false, 2),
        (true, true, 4),
    ] {
        let mut d = description(&c, &[("a", "a")]);
        d.stress = Some(StressRule::Lexical {
            require_primary: required,
            allow_secondary: secondary,
        });
        let m = build(d, &c);
        let e = m
            .sample_words(capacity + 1, SyllableCount::Exact(2))
            .unwrap_err();
        assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
        assert_eq!(e.partial.len(), capacity);
        assert_eq!(
            e.partial
                .iter()
                .map(PronouncedWord::ipa)
                .collect::<BTreeSet<_>>()
                .len(),
            capacity
        );
        checked(&m, &e.partial);
    }
}
#[test]
fn tone_and_quantity_variants_are_not_discarded_before_capacity_is_proved() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    let mut long = output(&c, "a");
    long.segments[0].duration = Duration::Long;
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = Some(vec![long]);
    d.timing.entries.insert(
        p("a"),
        TimingRule::Scalar {
            allowed: [Duration::Normal, Duration::Long].into(),
            carrier: None,
        },
    );
    let high = Tone::level(PitchLevel::High);
    let low = Tone::level(PitchLevel::Low);
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![high.clone(), low.clone()]),
    };
    d.spelling.prosody.tones = vec![
        ToneSpelling {
            tone: high.clone(),
            mark: WrittenMark::Text("H".into()),
        },
        ToneSpelling {
            tone: low.clone(),
            mark: WrittenMark::Text("L".into()),
        },
    ];
    let marked = build(d.clone(), &c);
    assert_eq!(
        spellings(&names(&marked, 4, SyllableCount::Exact(1)).unwrap()),
        ["aH", "aL", "aaH", "aaL"].map(str::to_owned).into()
    );
    d.spelling
        .prosody
        .duration
        .insert(Duration::Long, DurationSpelling::Omit);
    for mark in &mut d.spelling.prosody.tones {
        mark.mark = WrittenMark::Omit;
    }
    let unmarked = build(d, &c);
    let e = names(&unmarked, 2, SyllableCount::Exact(1)).unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.partial.len(), 1);
    assert_eq!(e.partial[0].spell().unwrap(), "a");
    assert_eq!(
        unmarked
            .sample_words(4, SyllableCount::Exact(1))
            .unwrap()
            .len(),
        4
    );
}
#[test]
fn optional_tone_absence_is_a_real_variant_not_a_missing_value() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    let t = Tone::level(PitchLevel::High);
    d.tone = ToneDraft {
        presence: Some(Presence::Optional),
        inventory: Some(vec![t.clone()]),
    };
    d.spelling.prosody.tones = vec![ToneSpelling {
        tone: t,
        mark: WrittenMark::Text("H".into()),
    }];
    let m = build(d, &c);
    assert_eq!(
        spellings(&names(&m, 2, SyllableCount::Exact(1)).unwrap()),
        ["a", "aH"].map(str::to_owned).into()
    );
}
#[test]
fn unicode_canonical_equivalence_is_only_a_comparison_key() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a"), ("e", "e")]);
    d.spelling.mappings.entries.insert(p("a"), "ä".into());
    d.spelling
        .mappings
        .entries
        .insert(p("e"), "a\u{0308}".into());
    let m = build(d, &c);
    let before = m.to_description();
    let e = names(&m, 2, SyllableCount::Exact(1)).unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.partial.len(), 1);
    assert!(["ä", "a\u{0308}"].contains(&e.partial[0].spell().unwrap().as_str()));
    let e = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(1),
            &mut NoRandom,
            SamplingOptions {
                excluded_spellings: ["ä".into()].into(),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert!(e.partial.is_empty());
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(m.to_description(), before);
}
#[test]
fn normalization_does_not_remove_accents_fold_case_or_use_nfkc() {
    let c = SoundCatalog::builtin();
    for (a, e) in [("A", "a"), ("a", "á"), ("ﬁ", "fi")] {
        let mut d = description(&c, &[("a", "a"), ("e", "e")]);
        d.spelling.mappings.entries.insert(p("a"), a.into());
        d.spelling.mappings.entries.insert(p("e"), e.into());
        let m = build(d, &c);
        assert_eq!(
            spellings(&names(&m, 2, SyllableCount::Exact(1)).unwrap()),
            [a.to_owned(), e.to_owned()].into()
        );
    }
}
#[test]
fn exclusions_are_batch_local_and_do_not_create_a_hidden_registry() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let before = m.to_description();
    let first = names(&m, 2, SyllableCount::Exact(1)).unwrap();
    let excluded = spellings(&first);
    let second = m
        .sample_names_with_rng(
            2,
            SyllableCount::Exact(1),
            &mut ChaCha8Rng::seed_from_u64(7),
            SamplingOptions {
                excluded_spellings: excluded.clone(),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(excluded.is_disjoint(&spellings(&second)));
    assert_eq!(excluded.union(&spellings(&second)).count(), 4);
    assert_eq!(
        spellings(&names(&m, 2, SyllableCount::Exact(1)).unwrap()),
        excluded
    );
    assert_eq!(m.to_description(), before);
}
#[test]
fn zero_and_forced_singleton_batches_do_not_consume_randomness() {
    let c = SoundCatalog::builtin();
    let m = build(description(&c, &[("a", "a")]), &c);
    assert!(m
        .sample_names_with_rng(
            0,
            SyllableCount::Exact(1),
            &mut NoRandom,
            SamplingOptions {
                search_budget: Some(0),
                ..Default::default()
            }
        )
        .unwrap()
        .is_empty());
    let one = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(1),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(one[0].spell().unwrap(), "a");
    let e = m
        .sample_names_with_rng(
            2,
            SyllableCount::Exact(1),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.partial.len(), 1);
}
#[test]
fn controlled_choices_reach_distinct_admissible_forms() {
    let c = SoundCatalog::builtin();
    let m = build(description(&c, &[("a", "a"), ("i", "i")]), &c);
    let a = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(1),
            &mut Constant(0),
            SamplingOptions::default(),
        )
        .unwrap();
    let b = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(1),
            &mut Constant(0x8000_0000_8000_0000),
            SamplingOptions::default(),
        )
        .unwrap();
    assert_ne!(a[0].spell().unwrap(), b[0].spell().unwrap());
    assert!(["a", "i"].contains(&a[0].spell().unwrap().as_str()));
    assert!(["a", "i"].contains(&b[0].spell().unwrap().as_str()));
}
#[test]
fn budgets_and_invalid_requests_never_become_false_capacity_proofs() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let e = m
        .sample_names_with_rng(
            2,
            SyllableCount::Exact(2),
            &mut NoRandom,
            SamplingOptions {
                search_budget: Some(0),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::SearchExhausted);
    assert!(e.partial.is_empty());
    for length in [
        SyllableCount::Exact(0),
        SyllableCount::Range { min: 2, max: 1 },
        SyllableCount::Range { min: 0, max: 1 },
    ] {
        let e = m
            .sample_names_with_rng(1, length, &mut NoRandom, SamplingOptions::default())
            .unwrap_err();
        assert_eq!(e.kind, SamplingErrorKind::InvalidRequest);
    }
}
#[test]
fn budget_exhaustion_preserves_already_selected_valid_results() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let run = |budget| {
        m.sample_names_with_rng(
            8,
            SyllableCount::Exact(2),
            &mut ChaCha8Rng::seed_from_u64(7),
            SamplingOptions {
                search_budget: Some(budget),
                ..Default::default()
            },
        )
    };
    // Locate an input boundary, not a golden implementation-specific step count.
    let mut low = 0usize;
    let mut high = 1usize;
    loop {
        match run(high) {
            Ok(_) => break,
            Err(e) => {
                assert_eq!(e.kind, SamplingErrorKind::SearchExhausted);
                low = high;
                high = high.checked_mul(2).expect("finite fixture must finish");
            }
        }
    }
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if run(mid).is_ok() {
            high = mid
        } else {
            low = mid
        }
    }
    assert_eq!(run(high).unwrap().len(), 8);
    let error = run(low).unwrap_err();
    assert_eq!(error.kind, SamplingErrorKind::SearchExhausted);
    assert!(!error.partial.is_empty() && error.partial.len() < 8);
    assert_eq!(spellings(&error.partial).len(), error.partial.len());
    checked(&m, &error.partial);
}

#[test]
fn iterative_traversal_has_no_legacy_word_length_cap() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::End,
        offset: 16,
        allow_secondary: false,
    });
    let m = build(d, &c);
    let words = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(17),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(words[0].syllables().len(), 17);
    assert_eq!(words[0].syllables()[0].prosody.stress, Stress::Primary);
    assert_eq!(words[0].spell().unwrap(), "a".repeat(17));
    assert_eq!(
        names(&m, 1, SyllableCount::Exact(16)).unwrap_err().kind,
        SamplingErrorKind::NoCompletion
    );
}
#[test]
fn sampled_words_apply_cross_syllable_allophony_but_spell_underlying_phonemes() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("p", "p"), ("k", "k"), ("a", "a"), ("n", "n")]);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations = Some(vec![output(&c, "ŋ")]);
    d.phonotactics.onset = position(Presence::Required, vec![vec![one("p")], vec![one("k")]]);
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![one("a")]]);
    d.phonotactics.coda = position(Presence::Optional, vec![vec![one("n")]]);
    d.phonotactics.shapes = Some(vec![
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
    ]);
    d.realizations = Some(vec![RealizationRule {
        target: one("n"),
        role: None,
        previous: Neighbor::Any,
        next: Neighbor::Matches(one("k")),
        domain: ContextDomain::Word,
        anchor: Anchor::Anywhere,
        outputs: vec![output(&c, "ŋ")],
    }]);
    let m = build(d, &c);
    let words = names(&m, 16, SyllableCount::Exact(2)).unwrap();
    checked(&m, &words);
    let w = words
        .iter()
        .find(|w| w.spell().unwrap() == "panka")
        .unwrap();
    assert_eq!(w.phonemic(), "pan.ka");
    assert_eq!(w.ipa(), "paŋ.ka");
    assert_eq!(m.inventory().phonemes().len(), 4);
}
#[test]
fn a_forced_tonal_word_is_found_among_m3_valid_unvoiced_dead_ends_without_rng() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("a").unwrap().features().clone();
    if let SoundFeatures::Vowel(f) = &mut features {
        f.voicing = Voicing::Voiceless;
    }
    let unvoiced = SoundDefinition::new(
        SoundId::from_static("sampling_unvoiced_a"),
        "ḁ".into(),
        features,
    )
    .unwrap();
    let mut sounds: Vec<_> = builtin.iter().cloned().collect();
    sounds.push(unvoiced.clone());
    let c = SoundCatalog::new(sounds).unwrap();
    let mut d = description(&c, &[("p", "p"), ("k", "k"), ("a", "a")]);
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = Some(vec![Realization::sound(unvoiced.id().clone())]);
    d.phonotactics.onset = position(Presence::Required, vec![vec![one("p")], vec![one("k")]]);
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![one("a")]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![Tone::level(PitchLevel::ExtraHigh)]),
    };
    d.realizations = Some(vec![RealizationRule {
        target: one("a"),
        role: None,
        previous: Neighbor::Matches(one("p")),
        next: Neighbor::Any,
        domain: ContextDomain::Word,
        anchor: Anchor::Anywhere,
        outputs: vec![Realization::sound(unvoiced.id().clone())],
    }]);
    let m = build(d, &c);
    let words = m
        .sample_names_with_rng(
            1,
            SyllableCount::Exact(2),
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(words[0].ipa(), "ka˥.ka˥");
    assert_eq!(words[0].spell().unwrap(), "kaka");
    assert_eq!(
        m.sample_names_with_rng(
            2,
            SyllableCount::Exact(2),
            &mut NoRandom,
            SamplingOptions::default()
        )
        .unwrap_err()
        .partial
        .len(),
        1
    );
}
#[test]
fn word_harmony_keeps_neutral_vowels_transparent_during_sampling() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("e", "e"), ("u", "u"), ("i", "i")]);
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
    let m = build(d, &c);
    let words = names(&m, 15, SyllableCount::Exact(3)).unwrap();
    let mut expected = BTreeSet::new();
    for a in ["e", "u", "i"] {
        for b in ["e", "u", "i"] {
            for c in ["e", "u", "i"] {
                let w = format!("{a}{b}{c}");
                if !(w.contains('e') && w.contains('u')) {
                    expected.insert(w);
                }
            }
        }
    }
    assert_eq!(expected.len(), 15);
    assert_eq!(spellings(&words), expected);
    assert!(spellings(&words).contains("eie"));
    assert!(!spellings(&words).contains("eiu"));
    checked(&m, &words);
}
#[test]
fn initial_only_clusters_never_leak_into_medial_syllables() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("p", "p"), ("t", "t"), ("a", "a")]);
    let mut initial = PositionPattern::new(vec![one("p"), one("t")]);
    initial.anchor = Anchor::WordInitial;
    d.phonotactics.onset = PositionDraft {
        presence: Some(Presence::Required),
        patterns: Some(vec![PositionPattern::new(vec![one("p")]), initial]),
    };
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![one("a")]]);
    d.phonotactics.shapes = Some(vec![
        SyllableShape {
            onset: 1,
            nucleus: 1,
            coda: 0,
        },
        SyllableShape {
            onset: 2,
            nucleus: 1,
            coda: 0,
        },
    ]);
    let m = build(d, &c);
    let words = names(&m, 2, SyllableCount::Exact(2)).unwrap();
    assert_eq!(
        spellings(&words),
        ["papa", "ptapa"].map(str::to_owned).into()
    );
    assert!(words.iter().all(|w| w.syllables()[1].onset.len() == 1));
    checked(&m, &words);
}

#[test]
fn affricates_multiletter_ids_and_long_spellings_do_not_add_syllables() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("affricate", "t͡s"), ("core", "a")]);
    d.phonotactics.onset = position(Presence::Required, vec![vec![one("affricate")]]);
    d.phonotactics.nucleus = position(Presence::Required, vec![vec![one("core")]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    let mut long = output(&c, "a");
    long.segments[0].duration = Duration::Long;
    d.phonology
        .phonemes
        .get_mut(&p("core"))
        .unwrap()
        .additional_realizations = Some(vec![long]);
    d.timing.entries.insert(
        p("core"),
        TimingRule::Scalar {
            allowed: [Duration::Normal, Duration::Long].into(),
            carrier: None,
        },
    );
    d.spelling
        .mappings
        .entries
        .insert(p("affricate"), "tsch".into());
    d.spelling.mappings.entries.insert(p("core"), "a".into());
    let m = build(d, &c);
    let words = names(&m, 2, SyllableCount::Exact(1)).unwrap();
    assert_eq!(
        spellings(&words),
        ["tscha", "tschaa"].map(str::to_owned).into()
    );
    assert_eq!(
        words
            .iter()
            .map(PronouncedWord::ipa)
            .collect::<BTreeSet<_>>(),
        ["t͡sa", "t͡saː"].map(str::to_owned).into()
    );
    assert!(words.iter().all(|w| w.syllables().len() == 1
        && w.syllables()[0].onset.len() == 1
        && w.syllables()[0].nucleus.len() == 1));
    checked(&m, &words);
}

#[test]
fn repeated_calls_preserve_profile_and_keep_all_results_revalidatable() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let before = m.to_description();
    let witness = m.witness().ipa();
    let words = names(&m, 12, SyllableCount::Range { min: 1, max: 2 }).unwrap();
    assert_eq!(words.len(), 12);
    assert!(words.iter().all(|w| (1..=2).contains(&w.syllables().len())));
    checked(&m, &words);
    assert_eq!(m.to_description(), before);
    assert_eq!(m.witness().ipa(), witness);
}

fn weight(n: f64) -> name_generator::weights::Weight {
    n.try_into().unwrap()
}
fn finite_lengths(entries: &[(usize, f64)]) -> LengthProfileDraft {
    LengthProfileDraft {
        weights: entries.iter().map(|(n, w)| (*n, weight(*w))).collect(),
        rest: Some(LengthRestDraft::Excluded),
        ..Default::default()
    }
}
#[test]
fn length_completion_retains_partial_facts_and_freezes_only_in_snapshots() {
    let c = SoundCatalog::builtin();
    let mut d = g(&c);
    d.lengths.weights = [(2, weight(3.0)), (3, weight(7.0))].into();
    let facts = d.lengths.clone();
    let m = build(d, &c);
    assert_eq!(m.input_facts().lengths, facts);
    assert_eq!(m.lengths().weights(), &facts.weights);
    assert_eq!(
        m.lengths().rest(),
        &LengthRest::Geometric {
            continuation: ContinuationProbability::HALF,
            scale: weight(1.0)
        }
    );
    let snapshot = m.to_description();
    let rebuilt = build(
        serde_json::from_str(&serde_json::to_string(&snapshot).unwrap()).unwrap(),
        &c,
    );
    assert_eq!(rebuilt.to_description(), snapshot);
    let reconsidered = m
        .reconsider_with_rng([], &mut NoRandom, ProfileOptions::default())
        .unwrap();
    assert_eq!(reconsidered.input_facts().lengths, facts);
    assert_eq!(reconsidered.lengths(), m.lengths());
}
#[test]
fn nested_length_information_keeps_unknown_and_explicit_values_distinct() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    let quarter = ContinuationProbability::try_from(0.25).unwrap();
    d.lengths.allowed = Some(LengthDomainDraft::Range {
        min: None,
        max: Some(LengthMaximum::Inclusive(4)),
    });
    d.lengths.rest = Some(LengthRestDraft::Geometric {
        continuation: Some(quarter),
        scale: None,
    });
    let facts = d.lengths.clone();
    let m = build(d.clone(), &c);
    assert_eq!(m.input_facts().lengths, facts);
    assert_eq!(
        m.lengths().allowed(),
        &LengthDomain::Range {
            min: 1,
            max: Some(4)
        }
    );
    assert_eq!(
        m.lengths().rest(),
        &LengthRest::Geometric {
            continuation: quarter,
            scale: weight(1.0)
        }
    );
    d.lengths.allowed = Some(LengthDomainDraft::Range {
        min: Some(1),
        max: None,
    });
    let unknown = build(d.clone(), &c);
    d.lengths.allowed = Some(LengthDomainDraft::Range {
        min: Some(1),
        max: Some(LengthMaximum::Unbounded),
    });
    let explicit = build(d, &c);
    assert_eq!(unknown.lengths(), explicit.lengths());
    assert_ne!(
        unknown.input_facts().lengths.allowed,
        explicit.input_facts().lengths.allowed
    );
}
#[test]
fn preferred_lengths_do_not_become_a_hard_upper_bound() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.lengths.weights = [(2, weight(20.0)), (3, weight(10.0))].into();
    let m = build(d, &c);
    for n in [1, 17, 81] {
        let out = m
            .sample_names_with_rng(
                1,
                SyllableCount::Exact(n),
                &mut NoRandom,
                SamplingOptions::default(),
            )
            .unwrap();
        assert_eq!(out[0].spell().unwrap(), "a".repeat(n));
        checked(&m, &out);
    }
}
#[test]
fn basic_form_bounds_do_not_reject_an_ordinary_m4_word() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.lengths.allowed = Some(
        LengthDomain::Range {
            min: 1,
            max: Some(3),
        }
        .into(),
    );
    let m = build(d, &c);
    assert_eq!(
        names(&m, 1, SyllableCount::Exact(4)).unwrap_err().kind,
        SamplingErrorKind::NoCompletion
    );
    let s = PhonemicSyllable {
        onset: vec![],
        nucleus: vec![PhonemeRef {
            phonology: m.inventory().id().clone(),
            phoneme: p("a"),
        }
        .into()],
        coda: vec![],
    };
    let ordinary = m
        .complete_word_with_rng(
            WordDescription {
                syllables: vec![s; 4],
                ..Default::default()
            },
            &mut NoRandom,
        )
        .unwrap();
    assert_eq!(ordinary.spell().unwrap(), "aaaa");
    let all = names(&m, 4, SyllableCount::Automatic).unwrap_err();
    assert_eq!(all.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(
        spellings(&all.partial),
        ["a", "aa", "aaa"].map(str::to_owned).into()
    );
}
#[test]
fn impossible_high_weight_lengths_cannot_change_phonotactics() {
    let c = SoundCatalog::builtin();
    let mut d = k(&c);
    d.lengths = finite_lengths(&[(1, 1.0), (2, 9.0)]);
    let m = build(d, &c);
    let out = m
        .sample_names_with_rng(
            1,
            SyllableCount::Automatic,
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(out[0].spell().unwrap(), "tat");
    let e = m
        .sample_names_with_rng(
            2,
            SyllableCount::Automatic,
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(e.partial.len(), 1);
    assert_eq!(m.lengths().weights()[&2], weight(9.0));
    checked(&m, &out);
}
#[test]
fn length_weights_do_not_count_the_number_of_words_or_duplicate_analyses() {
    let c = SoundCatalog::builtin();
    let mut d = g(&c);
    d.lengths = finite_lengths(&[(1, 1.0), (3, 1.0)]);
    let m = build(d.clone(), &c);
    // Equal length masses: a controlled quarter draw must still reach the four-form length,
    // rather than being swallowed by the 64-form length's larger word capacity.
    let a = m
        .sample_names_with_rng(
            1,
            SyllableCount::Automatic,
            &mut Constant(0xc000_0000_8000_0000),
            SamplingOptions::default(),
        )
        .unwrap();
    let b = m
        .sample_names_with_rng(
            1,
            SyllableCount::Automatic,
            &mut Constant(0),
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(a[0].syllables().len(), 1);
    assert_eq!(b[0].syllables().len(), 3);
    let original = names(&m, 68, SyllableCount::Automatic).unwrap();
    d.phonotactics
        .onset
        .patterns
        .as_mut()
        .unwrap()
        .push(PositionPattern::new(vec![one("p")]));
    let alias = names(&build(d, &c), 68, SyllableCount::Automatic).unwrap();
    assert_eq!(
        original
            .iter()
            .map(|w| w.spell().unwrap())
            .collect::<Vec<_>>(),
        alias.iter().map(|w| w.spell().unwrap()).collect::<Vec<_>>()
    );
    assert_eq!(
        original.iter().filter(|w| w.syllables().len() == 1).count(),
        4
    );
    assert_eq!(
        original.iter().filter(|w| w.syllables().len() == 3).count(),
        64
    );
    let error = names(&m, 69, SyllableCount::Automatic).unwrap_err();
    assert_eq!(error.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(error.partial.len(), 68);
}
#[test]
fn zero_mass_is_an_explicit_policy_exclusion_not_an_invalid_word() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.lengths = finite_lengths(&[(1, 0.0)]);
    let m = build(d, &c);
    for query in [SyllableCount::Automatic, SyllableCount::Exact(1)] {
        let error = m
            .sample_names_with_rng(1, query, &mut NoRandom, SamplingOptions::default())
            .unwrap_err();
        assert_eq!(error.kind, SamplingErrorKind::NoCompletion);
        assert!(error.partial.is_empty());
    }
    assert_eq!(
        m.complete_word_with_rng(m.witness().to_description(), &mut NoRandom)
            .unwrap()
            .ipa(),
        "a"
    );
}
#[test]
fn invalid_or_explicitly_empty_length_information_is_not_replaced() {
    let c = SoundCatalog::builtin();
    for domain in [
        LengthDomain::Values(BTreeSet::new()),
        LengthDomain::Values([0].into()),
        LengthDomain::Range {
            min: 3,
            max: Some(2),
        },
    ] {
        let mut d = description(&c, &[("a", "a")]);
        d.lengths.allowed = Some(domain.clone().into());
        let error = d
            .complete_with_rng(
                &SpeakerAnatomy::human(),
                &c,
                &mut NoRandom,
                ProfileOptions::default(),
            )
            .unwrap_err();
        assert_eq!(error.path, "lengths.allowed");
        assert_eq!(
            error.kind,
            if domain == LengthDomain::Values(BTreeSet::new()) {
                ProfileErrorKind::NoCompletion
            } else {
                ProfileErrorKind::Conflict
            }
        );
    }
    for bad in [0.0, 1.0, -0.1, f64::INFINITY, f64::NAN] {
        assert!(ContinuationProbability::try_from(bad).is_err());
    }
    for json in [
        r#"{"lengths":{"unexpected":true}}"#,
        r#"{"lengths":{"weights":{"2":-1}}}"#,
        r#"{"lengths":{"rest":{"Geometric":{"continuation":1,"scale":1}}}}"#,
    ] {
        assert!(serde_json::from_str::<LanguageDescription>(json).is_err());
    }
}
#[test]
fn automatic_homographs_and_exclusions_use_actual_spelling() {
    let c = SoundCatalog::builtin();
    let mut d = g(&c);
    d.lengths = finite_lengths(&[(1, 1.0)]);
    d.spelling.mappings.entries.insert(p("i"), "a".into());
    let m = build(d, &c);
    let error = names(&m, 3, SyllableCount::Automatic).unwrap_err();
    assert_eq!(error.kind, SamplingErrorKind::NoCompletion);
    assert_eq!(
        spellings(&error.partial),
        ["pa", "ta"].map(str::to_owned).into()
    );
    assert_eq!(
        m.sample_words_with_rng(
            4,
            SyllableCount::Automatic,
            &mut ChaCha8Rng::seed_from_u64(7),
            SamplingOptions::default()
        )
        .unwrap()
        .len(),
        4
    );
    let error = m
        .sample_names_with_rng(
            2,
            SyllableCount::Automatic,
            &mut ChaCha8Rng::seed_from_u64(7),
            SamplingOptions {
                excluded_spellings: ["pa".into()].into(),
                ..Default::default()
            },
        )
        .unwrap_err();
    assert_eq!(spellings(&error.partial), ["ta".to_owned()].into());
}
#[test]
fn automatic_length_budget_and_zero_batches_keep_their_distinct_meanings() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let options = SamplingOptions {
        search_budget: Some(0),
        ..Default::default()
    };
    assert!(m
        .sample_names_with_rng(0, SyllableCount::Automatic, &mut NoRandom, options.clone())
        .unwrap()
        .is_empty());
    let e = m
        .sample_names_with_rng(1, SyllableCount::Automatic, &mut NoRandom, options)
        .unwrap_err();
    assert_eq!(e.kind, SamplingErrorKind::SearchExhausted);
    // Locate the resource boundary without pinning a private step count.
    let run = |budget| {
        m.sample_names_with_rng(
            8,
            SyllableCount::Automatic,
            &mut ChaCha8Rng::seed_from_u64(7),
            SamplingOptions {
                search_budget: Some(budget),
                ..Default::default()
            },
        )
    };
    let mut low = 0usize;
    let mut high = 1usize;
    loop {
        match run(high) {
            Ok(_) => break,
            Err(e) => {
                assert_eq!(e.kind, SamplingErrorKind::SearchExhausted);
                low = high;
                high = high.checked_mul(2).unwrap();
            }
        }
    }
    while high - low > 1 {
        let mid = low + (high - low) / 2;
        if run(mid).is_ok() {
            high = mid
        } else {
            low = mid
        }
    }
    assert_eq!(run(high).unwrap().len(), 8);
    let error = run(low).unwrap_err();
    assert_eq!(error.kind, SamplingErrorKind::SearchExhausted);
    assert!(!error.partial.is_empty() && error.partial.len() < 8);
    checked(&m, &error.partial);
}
#[test]
fn automatic_calls_preserve_language_facts_and_cover_more_than_one_length() {
    let c = SoundCatalog::builtin();
    let mut d = g(&c);
    d.lengths.weights = [(2, weight(3.0)), (3, weight(7.0))].into();
    let m = build(d, &c);
    let source = m.input_facts().clone();
    let snapshot = m.to_description();
    let profile = m.lengths().clone();
    let out = names(&m, 20, SyllableCount::Automatic).unwrap();
    checked(&m, &out);
    assert!(
        out.iter()
            .map(|w| w.syllables().len())
            .collect::<BTreeSet<_>>()
            .len()
            > 1
    );
    assert_eq!(m.input_facts(), &source);
    assert_eq!(m.to_description(), snapshot);
    assert_eq!(m.lengths(), &profile);
}
#[test]
fn hard_basic_form_requirements_participate_in_profile_completion() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.lengths.allowed = Some(LengthDomain::Values([3].into()).into());
    let m = build(d.clone(), &c);
    assert_eq!(m.witness().syllables().len(), 3);
    let out = m
        .sample_names_with_rng(
            1,
            SyllableCount::Automatic,
            &mut NoRandom,
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(out[0].spell().unwrap(), "aaa");
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 16,
        allow_secondary: false,
    });
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::NoCompletion
    );
}
#[test]
fn automatic_lengths_respect_large_fixed_stress_offsets_without_a_cap() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 16,
        allow_secondary: false,
    });
    let m = build(d, &c);
    let out = names(&m, 5, SyllableCount::Automatic).unwrap();
    assert!(out.iter().all(|w| w.syllables().len() >= 17));
    assert!(out.iter().any(|w| w.syllables().len() > 17));
    checked(&m, &out);
}
#[test]
fn zero_point_override_is_subtracted_from_the_geometric_rest() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.lengths.allowed = Some(
        LengthDomain::Range {
            min: 1,
            max: Some(4),
        }
        .into(),
    );
    d.lengths.weights.insert(2, weight(0.0));
    let m = build(d, &c);
    // Remaining masses are 1/2, 1/8, 1/16. A complement-uniform 0.4
    // must not enter the tail with total conditional mass 3/11.
    let out = m
        .sample_names_with_rng(
            1,
            SyllableCount::Automatic,
            &mut Constant(0x9999_9999_9999_9999),
            SamplingOptions::default(),
        )
        .unwrap();
    assert_eq!(out[0].spell().unwrap(), "a");
    let e = names(&m, 4, SyllableCount::Automatic).unwrap_err();
    assert_eq!(
        spellings(&e.partial),
        ["a", "aaa", "aaaa"].map(str::to_owned).into()
    );
}
#[test]
fn comparable_extreme_length_weights_do_not_overflow_or_underflow_their_sum() {
    let c = SoundCatalog::builtin();
    for magnitude in [1e308, 1e-300] {
        let mut d = description(&c, &[("a", "a")]);
        d.lengths = finite_lengths(&[(1, magnitude), (3, magnitude)]);
        let out = names(&build(d, &c), 2, SyllableCount::Automatic).unwrap();
        assert_eq!(spellings(&out), ["a", "aaa"].map(str::to_owned).into());
    }
}
#[test]
fn automatic_length_support_can_be_periodic_and_m4_dependent() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("i").unwrap().features().clone();
    if let SoundFeatures::Vowel(f) = &mut features {
        f.voicing = Voicing::Voiceless;
    }
    let unvoiced = SoundDefinition::new(
        SoundId::from_static("length_unvoiced_i"),
        "i̥".into(),
        features,
    )
    .unwrap();
    let mut sounds: Vec<_> = builtin.iter().cloned().collect();
    sounds.push(unvoiced.clone());
    let c = SoundCatalog::new(sounds).unwrap();
    let mut d = description(&c, &[("a", "a"), ("i", "i")]);
    d.phonology
        .phonemes
        .get_mut(&p("i"))
        .unwrap()
        .additional_realizations = Some(vec![Realization::sound(unvoiced.id().clone())]);
    d.phonotactics.boundaries = Some(
        ["a", "i"]
            .map(|s| BoundaryRule {
                left: one(s),
                right: one(s),
                scope: BoundaryScope::SyllableEdge,
            })
            .into(),
    );
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![Tone::level(PitchLevel::High)]),
    };
    d.realizations = Some(
        [Anchor::WordInitial, Anchor::WordFinal]
            .map(|anchor| RealizationRule {
                target: one("i"),
                role: None,
                previous: Neighbor::Any,
                next: Neighbor::Any,
                domain: ContextDomain::Word,
                anchor,
                outputs: vec![Realization::sound(unvoiced.id().clone())],
            })
            .into(),
    );
    let m = build(d, &c);
    let out = names(&m, 6, SyllableCount::Automatic).unwrap();
    checked(&m, &out);
    assert!(out.iter().all(|w| w.syllables().len() % 2 == 1));
    assert!(out.iter().any(|w| w.syllables().len() >= 7));
    for w in out {
        let expected: String = (0..w.syllables().len())
            .map(|n| if n % 2 == 0 { 'a' } else { 'i' })
            .collect();
        assert_eq!(w.spell().unwrap(), expected);
    }
}

fn first_syllable_key(w: &PronouncedWord) -> Vec<PhonemeId> {
    w.syllables()[0]
        .units()
        .map(|u| u.phoneme.phoneme.clone())
        .collect()
}
#[test]
fn batch_sampling_reselects_prefixes_instead_of_draining_a_subtree() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let before = m.to_description();
    // G has four first syllables and sixteen continuations per first syllable.
    // This regression seed must not drain eight leaves of one branch before
    // reconsidering the first syllable. No claim is made for every random seed.
    let out = names(&m, 8, SyllableCount::Exact(3)).unwrap();
    assert!(
        out.iter()
            .map(first_syllable_key)
            .collect::<BTreeSet<_>>()
            .len()
            > 1
    );
    assert_eq!(spellings(&out).len(), 8);
    checked(&m, &out);
    assert_eq!(m.to_description(), before);
}
#[test]
fn reselection_does_not_enforce_artificial_prefix_quotas() {
    let c = SoundCatalog::builtin();
    let m = build(g(&c), &c);
    let out = m
        .sample_names_with_rng(
            8,
            SyllableCount::Exact(3),
            &mut Constant(0),
            SamplingOptions::default(),
        )
        .unwrap();
    // Repeated selection of a still-open prefix is allowed. A round-robin or
    // forced-diversity "fix" would violate this controlled-choice case.
    assert_eq!(
        out.iter()
            .map(first_syllable_key)
            .collect::<BTreeSet<_>>()
            .len(),
        1
    );
    assert_eq!(spellings(&out).len(), 8);
    checked(&m, &out);
}
