use name_generator::anatomy::speaker::{ContactCapability, LipControl, SpeakerAnatomy};
use name_generator::language::system::*;
use name_generator::phonology::{system::*, *};
use name_generator::phonotactics::*;
use name_generator::prosody::{
    spelling::{DurationSpelling, WrittenMark},
    *,
};
use rand::{Error, RngCore, SeedableRng};
use rand_chacha::ChaCha8Rng;
use std::collections::{BTreeMap, BTreeSet};

fn p(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn one(s: &str) -> Selector {
    Selector::Phoneme(p(s))
}
fn sid(c: &SoundCatalog, s: &str) -> SoundId {
    c.find_ipa(s).unwrap().id().clone()
}
fn output(c: &SoundCatalog, s: &str) -> Realization {
    Realization::sound(sid(c, s))
}
fn scalar(ds: &[Duration]) -> TimingRule {
    TimingRule::Scalar {
        allowed: ds.iter().copied().collect(),
        carrier: None,
    }
}
fn position(presence: Presence, slots: Vec<Vec<Selector>>) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(slots.into_iter().map(PositionPattern::new).collect()),
    }
}
fn bare() -> PhonotacticDraft {
    PhonotacticDraft {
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
    }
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
struct Constant(u64);
impl RngCore for Constant {
    fn next_u32(&mut self) -> u32 {
        self.0 as u32
    }
    fn next_u64(&mut self) -> u64 {
        self.0
    }
    fn fill_bytes(&mut self, out: &mut [u8]) {
        out.fill(self.0 as u8);
    }
    fn try_fill_bytes(&mut self, out: &mut [u8]) -> Result<(), Error> {
        self.fill_bytes(out);
        Ok(())
    }
}
fn description(c: &SoundCatalog, phones: &[(&str, &str)]) -> LanguageDescription {
    let records = phones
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
        .collect();
    LanguageDescription {
        phonology: PhonologyDraft {
            id: Some(PhonologyId::new("fixture").unwrap()),
            phonemes: records,
            phoneme_ids: Some(phones.iter().map(|(id, _)| p(id)).collect()),
            contrasts: Some(BTreeMap::new()),
            classes: Some(BTreeMap::new()),
            ..Default::default()
        },
        phonotactics: bare(),
        realizations: Some(vec![]),
        timing: PhonemeTable {
            entries: phones
                .iter()
                .map(|(id, _)| (p(id), scalar(&[Duration::Normal])))
                .collect(),
            ids: None,
        },
        stress: Some(StressRule::None),
        tone: ToneDraft {
            presence: Some(Presence::Forbidden),
            inventory: Some(vec![]),
        },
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
fn unit(id: &str) -> PhonemicSegment {
    PhonemeRef {
        phonology: PhonologyId::new("fixture").unwrap(),
        phoneme: p(id),
    }
    .into()
}
fn syl(a: &[&str], n: &[&str], c: &[&str]) -> PhonemicSyllable {
    PhonemicSyllable {
        onset: a.iter().map(|s| unit(s)).collect(),
        nucleus: n.iter().map(|s| unit(s)).collect(),
        coda: c.iter().map(|s| unit(s)).collect(),
    }
}
fn word(syllables: Vec<PhonemicSyllable>) -> WordDescription {
    WordDescription {
        syllables,
        prosody: None,
        outputs: None,
    }
}
fn rule(target: &str, next: Neighbor, outputs: Vec<Realization>) -> RealizationRule {
    RealizationRule {
        target: one(target),
        role: None,
        previous: Neighbor::Any,
        next,
        domain: ContextDomain::Word,
        anchor: Anchor::Anywhere,
        outputs,
    }
}
fn allow_edges(d: &mut LanguageDescription) {
    d.phonotactics.onset = position(Presence::Optional, vec![vec![Selector::Any]]);
    d.phonotactics.coda = position(
        Presence::Optional,
        vec![vec![Selector::Any], vec![Selector::Any, Selector::Any]],
    );
    d.phonotactics.shapes = Some(vec![
        SyllableShape {
            onset: 1,
            nucleus: 1,
            coda: 1,
        },
        SyllableShape {
            onset: 1,
            nucleus: 1,
            coda: 0,
        },
        SyllableShape {
            onset: 0,
            nucleus: 1,
            coda: 2,
        },
        SyllableShape {
            onset: 0,
            nucleus: 1,
            coda: 0,
        },
    ]);
}
fn nasal(c: &SoundCatalog) -> LanguageDescription {
    let mut d = description(c, &[("p", "p"), ("a", "a"), ("n", "n"), ("k", "k")]);
    allow_edges(&mut d);
    let mut long = output(c, "a");
    long.segments[0].duration = Duration::Long;
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = Some(vec![long]);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations = Some(vec![output(c, "ŋ")]);
    d.timing
        .entries
        .insert(p("a"), scalar(&[Duration::Normal, Duration::Long]));
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 0,
        allow_secondary: false,
    });
    d.realizations = Some(vec![rule(
        "n",
        Neighbor::Matches(one("k")),
        vec![output(c, "ŋ")],
    )]);
    d
}
fn pan_ka() -> WordDescription {
    let mut w = word(vec![syl(&["p"], &["a"], &["n"]), syl(&["k"], &["a"], &[])]);
    w.syllables[0].nucleus[0].duration = Some(Duration::Long);
    w.syllables[1].nucleus[0].duration = Some(Duration::Normal);
    w
}

#[test]
fn reference_pronunciation_and_spelling_keep_underlying_identity() {
    let c = SoundCatalog::builtin();
    let m = build(nasal(&c), &c);
    let w = m.complete_word_with_rng(pan_ka(), &mut NoRandom).unwrap();
    assert_eq!(w.phonemic(), "ˈpaːn.ka");
    assert_eq!(w.ipa(), "ˈpaːŋ.ka");
    assert_eq!(w.spell().unwrap(), "paanka");
    assert_eq!(m.inventory().phonemes().len(), 4);
    assert_eq!(w.syllables()[0].coda[0].phoneme.phoneme, p("n"));
    assert_eq!(w.syllables()[0].coda[0].output[0].sound, sid(&c, "ŋ"));
}
#[test]
fn assimilation_obeys_neighbors_domains_and_actual_word_boundaries() {
    let c = SoundCatalog::builtin();
    let m = build(nasal(&c), &c);
    let short = |syllables| {
        let mut d = word(syllables);
        for s in &mut d.syllables {
            for u in s.onset.iter_mut().chain(&mut s.nucleus).chain(&mut s.coda) {
                u.duration = Some(Duration::Normal);
            }
        }
        d
    };
    assert_eq!(
        m.complete_word(short(vec![syl(&[], &["a"], &["n", "k"])]))
            .unwrap()
            .ipa(),
        "ˈaŋk"
    );
    assert_eq!(
        m.complete_word(short(vec![
            syl(&["p"], &["a"], &["n"]),
            syl(&["p"], &["a"], &[])
        ]))
        .unwrap()
        .ipa(),
        "ˈpan.pa"
    );
    assert_eq!(
        m.complete_word(short(vec![syl(&["p"], &["a"], &["n"])]))
            .unwrap()
            .ipa(),
        "ˈpan"
    );
    assert_eq!(
        m.complete_word(short(vec![syl(&["k"], &["a"], &[])]))
            .unwrap()
            .ipa(),
        "ˈka"
    );
    let mut d = nasal(&c);
    d.realizations.as_mut().unwrap()[0].domain = ContextDomain::Syllable;
    assert_eq!(
        build(d, &c).complete_word(pan_ka()).unwrap().ipa(),
        "ˈpaːn.ka"
    );
}
#[test]
fn contextual_rules_read_input_not_previously_replaced_outputs() {
    let c = SoundCatalog::builtin();
    let mut d = nasal(&c);
    d.phonology
        .phonemes
        .get_mut(&p("k"))
        .unwrap()
        .additional_realizations = Some(vec![output(&c, "ɡ")]);
    let mut r = rule("k", Neighbor::Any, vec![output(&c, "ɡ")]);
    r.previous = Neighbor::Matches(one("n"));
    d.realizations.as_mut().unwrap().push(r);
    assert_eq!(
        build(d, &c).complete_word(pan_ka()).unwrap().ipa(),
        "ˈpaːŋ.ɡa"
    );
}
#[test]
fn incompatible_matching_rules_do_not_get_list_order_priority() {
    let c = SoundCatalog::builtin();
    let mut d = nasal(&c);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations
        .as_mut()
        .unwrap()
        .push(output(&c, "m"));
    d.realizations.as_mut().unwrap().push(rule(
        "n",
        Neighbor::Matches(one("k")),
        vec![output(&c, "m")],
    ));
    for _ in 0..2 {
        let m = build(d.clone(), &c);
        let e = m.complete_word(pan_ka()).unwrap_err();
        assert_eq!(e.kind, ProfileErrorKind::Conflict);
        assert!(e.path.contains("overlap"));
        d.realizations.as_mut().unwrap().reverse();
    }
}
#[test]
fn allophone_outputs_obey_anatomy_and_closed_candidate_sets() {
    let c = SoundCatalog::builtin();
    let mut unassessed = SpeakerAnatomy::human();
    unassessed.oral_cavity.labiodental_contact = ContactCapability::Unspecified;
    assert_eq!(
        description(&c, &[("a", "a"), ("f", "f")])
            .complete_with_rng(&unassessed, &c, &mut NoRandom, ProfileOptions::default())
            .unwrap_err()
            .kind,
        ProfileErrorKind::Unsupported
    );
    let mut d = description(&c, &[("a", "a"), ("n", "n")]);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations = None;
    d.realizations = Some(vec![rule("n", Neighbor::Any, vec![output(&c, "p")])]);
    let mut a = SpeakerAnatomy::human();
    a.lips = LipControl::None;
    assert_eq!(
        d.clone().complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
    d.realizations.as_mut().unwrap()[0].outputs[0].segments[0].sound =
        SoundId::try_from("not_in_catalogue".to_string()).unwrap();
    assert_eq!(
        d.complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::Unsupported
    );
    let mut d = nasal(&c);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations = Some(vec![]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn quantity_is_licensed_per_phoneme_and_preserves_a_single_slot() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a"), ("e", "e")]);
    for s in ["a", "e"] {
        let mut r = output(&c, s);
        r.segments[0].duration = Duration::Long;
        d.phonology
            .phonemes
            .get_mut(&p(s))
            .unwrap()
            .additional_realizations = Some(vec![r]);
    }
    d.timing
        .entries
        .insert(p("e"), scalar(&[Duration::Normal, Duration::Long]));
    let m = build(d, &c);
    let mut a = word(vec![syl(&[], &["a"], &[])]);
    a.syllables[0].nucleus[0].duration = Some(Duration::Long);
    assert_eq!(
        m.complete_word(a).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
    let mut e = word(vec![syl(&[], &["e"], &[])]);
    e.syllables[0].nucleus[0].duration = Some(Duration::Long);
    let w = m.complete_word_with_rng(e, &mut NoRandom).unwrap();
    assert_eq!(w.ipa(), "eː");
    assert_eq!(w.spell().unwrap(), "ee");
    assert_eq!(w.syllables()[0].nucleus.len(), 1);
}
#[test]
fn closed_timing_is_not_filled_but_open_variants_can_be_completed() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.timing.entries.insert(p("a"), scalar(&[Duration::Long]));
    assert_eq!(
        d.clone()
            .complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = None;
    assert_eq!(build(d, &c).witness().ipa(), "aː");
}
#[test]
fn missing_canonical_duration_can_be_forced_without_redesigning_known_facts() {
    let builtin = SoundCatalog::builtin();
    let c = SoundCatalog::new([builtin.find_ipa("a").unwrap().clone()]).unwrap();
    let mut d = description(&c, &[("a", "a")]);
    d.phonology.phonemes.get_mut(&p("a")).unwrap().canonical = None;
    d.timing.entries.insert(p("a"), scalar(&[Duration::Long]));
    let m = build(d, &c);
    assert_eq!(
        m.inventory().phonemes()[&p("a")].canonical().segments[0].duration,
        Duration::Long
    );
    assert_eq!(m.witness().ipa(), "aː");
}
#[test]
fn multi_sound_realizations_need_declared_scalar_carriers_not_broadcasting() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("x", "a")]);
    let r = Realization {
        segments: vec![Segment::from(sid(&c, "a")), Segment::from(sid(&c, "i"))],
    };
    d.phonology.phonemes.get_mut(&p("x")).unwrap().canonical = Some(r.clone());
    assert_eq!(
        d.clone()
            .complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Unsupported
    );
    d.timing.entries.insert(p("x"), TimingRule::Reference);
    let m = build(d.clone(), &c);
    let w = m.complete_word(word(vec![syl(&[], &["x"], &[])])).unwrap();
    assert_eq!(w.ipa(), "ai");
    assert_eq!(w.syllables()[0].nucleus.len(), 1);
    assert_eq!(w.syllables()[0].nucleus[0].output.len(), 2);
    let mut request = word(vec![syl(&[], &["x"], &[])]);
    request.syllables[0].nucleus[0].duration = Some(Duration::Long);
    assert_eq!(
        m.complete_word(request.clone()).unwrap_err().kind,
        ProfileErrorKind::Unsupported
    );
    d.timing.entries.insert(
        p("x"),
        TimingRule::Scalar {
            allowed: [Duration::Normal, Duration::Long].into(),
            carrier: Some(0),
        },
    );
    let mut long = r;
    long.segments[0].duration = Duration::Long;
    d.phonology
        .phonemes
        .get_mut(&p("x"))
        .unwrap()
        .additional_realizations = Some(vec![long]);
    assert_eq!(build(d, &c).complete_word(request).unwrap().ipa(), "aːi");
}
#[test]
fn stress_completion_does_not_clamp_short_words_or_replace_given_stress() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 1,
        allow_secondary: false,
    });
    let m = build(d, &c);
    assert_eq!(m.witness().syllables().len(), 2);
    assert_eq!(
        m.complete_word(word(vec![syl(&[], &["a"], &[])]))
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    let mut w = word(vec![syl(&[], &["a"], &[]), syl(&[], &["a"], &[])]);
    assert_eq!(
        m.complete_word_with_rng(w.clone(), &mut NoRandom)
            .unwrap()
            .ipa(),
        "a.ˈa"
    );
    w.prosody = Some(vec![
        SyllableProsodyDraft {
            stress: Some(Stress::Primary),
            tone: None,
        },
        SyllableProsodyDraft::default(),
    ]);
    assert_eq!(
        m.complete_word(w).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
}
fn voiceless_catalogue() -> SoundCatalog {
    let builtin = SoundCatalog::builtin();
    let a = builtin.find_ipa("a").unwrap();
    let mut features = a.features().clone();
    if let SoundFeatures::Vowel(f) = &mut features {
        f.voicing = Voicing::Voiceless;
    }
    let v = SoundDefinition::new(
        SoundId::try_from("a_unvoiced".to_string()).unwrap(),
        "ḁ".into(),
        features,
    )
    .unwrap();
    let voiced = SoundDefinition::new(
        SoundId::try_from("z_voiced".to_string()).unwrap(),
        "a".into(),
        a.features().clone(),
    )
    .unwrap();
    SoundCatalog::new([
        v,
        voiced,
        builtin.find_ipa("p").unwrap().clone(),
        builtin.find_ipa("k").unwrap().clone(),
    ])
    .unwrap()
}
#[test]
fn joint_search_does_not_merge_m3_equivalent_but_m4_distinct_prefixes() {
    let c = voiceless_catalogue();
    let mut d = description(&c, &[("a", "a"), ("bad", "p"), ("good", "k")]);
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = Some(vec![output(&c, "ḁ")]);
    d.phonotactics.onset = position(Presence::Required, vec![vec![Selector::Any]]);
    d.phonotactics.nucleus.patterns = Some(vec![PositionPattern::new(vec![one("a")])]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 1,
        nucleus: 1,
        coda: 0,
    }]);
    let mut r = rule("a", Neighbor::Any, vec![output(&c, "ḁ")]);
    r.previous = Neighbor::Matches(one("bad"));
    d.realizations = Some(vec![r]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 1,
        allow_secondary: false,
    });
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![Tone::level(PitchLevel::ExtraHigh)]),
    };
    let m = build(d, &c);
    assert_eq!(m.witness().syllables().len(), 2);
    assert_eq!(
        m.witness().syllables()[0].onset[0].phoneme.phoneme,
        p("good")
    );
    assert_eq!(m.witness().ipa(), "ka˥.ˈka˥");
    // The automatic length graph must retain the same M4-distinct prefixes.
    let generated = m
        .sample_names_with_rng(
            3,
            name_generator::language::system::sampling::SyllableCount::Automatic,
            &mut ChaCha8Rng::seed_from_u64(7),
            name_generator::language::system::sampling::SamplingOptions {
                search_budget: Some(20_000),
                ..Default::default()
            },
        )
        .unwrap();
    assert!(generated.iter().all(|w| w.syllables().len() >= 2
        && w.syllables()
            .iter()
            .all(|s| s.onset[0].phoneme.phoneme == p("good"))));
    assert_eq!(
        m.complete_word(word(vec![
            syl(&["bad"], &["a"], &[]),
            syl(&["good"], &["a"], &[])
        ]))
        .unwrap_err()
        .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn tone_presence_and_given_absence_are_not_unknown() {
    let c = SoundCatalog::builtin();
    let t = Tone::level(PitchLevel::High);
    for presence in [Presence::Forbidden, Presence::Optional, Presence::Required] {
        let mut d = description(&c, &[("a", "a")]);
        d.tone = ToneDraft {
            presence: Some(presence),
            inventory: Some(if presence == Presence::Forbidden {
                vec![]
            } else {
                vec![t.clone()]
            }),
        };
        let m = build(d, &c);
        let mut w = word(vec![syl(&[], &["a"], &[])]);
        w.prosody = Some(vec![SyllableProsodyDraft {
            stress: None,
            tone: Some(ToneAnnotation::Absent),
        }]);
        assert_eq!(
            m.complete_word(w.clone()).is_ok(),
            presence != Presence::Required
        );
        w.prosody.as_mut().unwrap()[0].tone = Some(ToneAnnotation::Present(t.clone()));
        assert_eq!(m.complete_word(w).is_ok(), presence != Presence::Forbidden);
    }
}
#[test]
fn absent_and_empty_nested_information_preserve_different_input_facts() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.tone.presence = None;
    let m = build(d, &c);
    assert_eq!(m.tone().presence, Presence::Forbidden);
    assert_eq!(m.input_facts().tone.presence, None);
    let mut d = description(&c, &[("a", "a")]);
    d.tone = ToneDraft::default();
    d.timing = PhonemeTable::default();
    let m = d
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &c,
            &mut ChaCha8Rng::seed_from_u64(2),
            ProfileOptions::default(),
        )
        .unwrap();
    assert_eq!(m.input_facts().tone, ToneDraft::default());
    assert!(m.input_facts().timing.entries.is_empty());
    assert_eq!(m.stress(), &StressRule::None);
    let mut d = description(&c, &[("a", "a")]);
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![]),
    };
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn complete_profiles_and_words_round_trip_without_random_design_choices() {
    let c = SoundCatalog::builtin();
    let d = nasal(&c);
    let m = build(d.clone(), &c);
    assert_eq!(m.input_facts(), &d);
    let w = m.complete_word_with_rng(pan_ka(), &mut NoRandom).unwrap();
    let source = w.to_description();
    let w2 = m
        .complete_word_with_rng(
            serde_json::from_str(&serde_json::to_string(&source).unwrap()).unwrap(),
            &mut NoRandom,
        )
        .unwrap();
    assert_eq!(w.ipa(), w2.ipa());
    assert_eq!(w.phonemic(), w2.phonemic());
    assert_eq!(w.spell(), w2.spell());
    let frozen = m.to_description();
    let m2 = build(
        serde_json::from_str(&serde_json::to_string(&frozen).unwrap()).unwrap(),
        &c,
    );
    assert_eq!(m2.to_description(), frozen);
    assert_eq!(
        m2.complete_word_with_rng(source, &mut NoRandom)
            .unwrap()
            .ipa(),
        w.ipa()
    );
    assert_eq!(m.to_description(), frozen);
}
#[test]
fn known_empty_tables_inventories_and_required_roles_are_not_filled() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.spelling.mappings.ids = Some(BTreeSet::new());
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    let mut d = description(&c, &[("a", "a")]);
    d.phonology.phoneme_ids = Some(BTreeSet::new());
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    let mut d = description(&c, &[("a", "a")]);
    d.phonotactics.nucleus.patterns = Some(vec![]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    let mut d = description(&c, &[("a", "a")]);
    d.timing.entries.insert(p("a"), scalar(&[]));
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn anatomy_only_profiles_have_independent_positive_references_without_lips_too() {
    let c = SoundCatalog::builtin();
    for absent in [false, true] {
        let mut a = SpeakerAnatomy::human();
        if absent {
            a.lips = LipControl::None;
        }
        // Independent, fully specified /ta/ reference, not a generator snapshot.
        let mut reference = description(&c, &[("t", "t"), ("a", "a")]);
        reference.phonotactics.onset = position(Presence::Required, vec![vec![one("t")]]);
        reference.phonotactics.nucleus.patterns = Some(vec![PositionPattern::new(vec![one("a")])]);
        reference.phonotactics.shapes = Some(vec![SyllableShape {
            onset: 1,
            nucleus: 1,
            coda: 0,
        }]);
        assert_eq!(
            reference
                .complete_with_rng(&a, &c, &mut NoRandom, ProfileOptions::default())
                .unwrap()
                .witness()
                .ipa(),
            "ta"
        );
        let generated = LanguageDescription::default()
            .complete_with_rng(
                &a,
                &c,
                &mut ChaCha8Rng::seed_from_u64(11),
                ProfileOptions::default(),
            )
            .unwrap();
        assert!(!generated.witness().ipa().is_empty());
        assert!(!generated.witness().spell().unwrap().is_empty());
        let checked = generated
            .complete_word(generated.witness().to_description())
            .unwrap();
        assert_eq!(checked.ipa(), generated.witness().ipa());
        assert_eq!(generated.inventory().anatomy(), &a);
    }
}
#[test]
fn language_description_preserves_partial_linguistic_facts() {
    let c = SoundCatalog::builtin();
    let mut d = LanguageDescription::default();
    d.tone.presence = Some(Presence::Forbidden);
    d.spelling.mappings.entries.insert(p("fixed"), "qx".into());
    d.phonology.phonemes.insert(
        p("fixed"),
        PhonemeDraft {
            canonical: Some(output(&c, "a")),
            ..Default::default()
        },
    );
    let m = d
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &c,
            &mut ChaCha8Rng::seed_from_u64(5),
            ProfileOptions::default(),
        )
        .unwrap();
    assert_eq!(m.input_facts(), &d);
    assert_eq!(m.tone().presence, Presence::Forbidden);
    assert_eq!(m.spelling().mappings[&p("fixed")], "qx");
    assert_eq!(
        m.inventory().phonemes()[&p("fixed")].canonical(),
        d.phonology.phonemes[&p("fixed")]
            .canonical
            .as_ref()
            .unwrap()
    );
}
#[test]
fn controlled_choice_reaches_both_admissible_tone_presence_alternatives() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.tone.presence = None;
    d.tone.inventory = Some(vec![Tone::level(PitchLevel::High)]);
    let a = d
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &c,
            &mut Constant(0),
            ProfileOptions::default(),
        )
        .unwrap();
    let b = d
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &c,
            &mut Constant(0x8000_0000_8000_0000),
            ProfileOptions::default(),
        )
        .unwrap();
    assert_ne!(a.tone().presence, b.tone().presence);
    assert!([Presence::Optional, Presence::Required].contains(&a.tone().presence));
    assert!([Presence::Optional, Presence::Required].contains(&b.tone().presence));
    assert_eq!(a.inventory().to_draft(), b.inventory().to_draft());
    assert_eq!(a.input_facts(), &d);
    assert_eq!(b.input_facts(), &d);
}
#[test]
fn generated_choices_can_be_reconsidered_without_changing_original_facts_or_old_words() {
    let full = voiceless_catalogue();
    let c = SoundCatalog::new([
        full.find_ipa("ḁ").unwrap().clone(),
        full.find_ipa("a").unwrap().clone(),
    ])
    .unwrap();
    let mut d = description(&c, &[("q", "a")]);
    d.phonology.phonemes.get_mut(&p("q")).unwrap().canonical = None;
    let m = d
        .clone()
        .complete_with_rng(
            &SpeakerAnatomy::human(),
            &c,
            &mut Constant(0),
            ProfileOptions::default(),
        )
        .unwrap();
    assert_eq!(m.witness().ipa(), "ḁ");
    let old = m.witness().clone();
    let revised = m
        .reconsider_with_rng(
            [InventoryRequirement::VoicedNucleus],
            &mut NoRandom,
            ProfileOptions::default(),
        )
        .unwrap();
    assert_eq!(revised.witness().ipa(), "a");
    assert_eq!(old.ipa(), "ḁ");
    assert_eq!(revised.spelling().mappings[&p("q")], "q");
    assert_eq!(revised.stress(), &StressRule::None);
    assert_eq!(revised.inventory().id(), m.inventory().id());
    assert!(revised.input_facts().phonology.phonemes[&p("q")]
        .canonical
        .is_none());
}
#[test]
fn bounded_search_and_invalid_anatomy_have_distinct_diagnoses() {
    let c = SoundCatalog::builtin();
    let d = description(&c, &[("a", "a")]);
    assert_eq!(
        d.clone()
            .complete_with_rng(
                &SpeakerAnatomy::human(),
                &c,
                &mut NoRandom,
                ProfileOptions {
                    search_budget: Some(0),
                    ..Default::default()
                }
            )
            .unwrap_err()
            .kind,
        ProfileErrorKind::SearchExhausted
    );
    let mut a = SpeakerAnatomy::human();
    a.oral_cavity.has_soft_palate = false;
    assert_eq!(
        d.complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::InvalidAnatomy
    );
    let c = SoundCatalog::new([c.find_ipa("p").unwrap().clone()]).unwrap();
    assert_eq!(
        LanguageDescription::default()
            .complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::NoCompletion
    );
}
#[test]
fn shared_canonical_outputs_are_not_explained_by_different_spellings() {
    let c = SoundCatalog::builtin();
    let d = description(&c, &[("x", "a"), ("y", "a")]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Unsupported
    );
    let mut d = description(&c, &[("x", "a"), ("y", "a"), ("k", "k")]);
    d.phonotactics.coda = position(Presence::Required, vec![vec![one("k")]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 0,
        nucleus: 1,
        coda: 1,
    }]);
    for (id, s) in [("x", "e"), ("y", "u")] {
        d.phonology
            .phonemes
            .get_mut(&p(id))
            .unwrap()
            .additional_realizations = Some(vec![output(&c, s)]);
        d.realizations.as_mut().unwrap().push(rule(
            id,
            Neighbor::Matches(one("k")),
            vec![output(&c, s)],
        ));
    }
    let m = build(d, &c);
    assert_eq!(m.inventory().phonemes().len(), 3);
    assert_eq!(
        m.complete_word(word(vec![syl(&[], &["x"], &["k"])]))
            .unwrap()
            .ipa(),
        "ek"
    );
    assert_eq!(
        m.complete_word(word(vec![syl(&[], &["y"], &["k"])]))
            .unwrap()
            .ipa(),
        "uk"
    );
}
#[test]
fn empty_spellings_are_not_the_same_as_explicit_prosodic_omission() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.spelling.mappings.entries.insert(p("a"), "".into());
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    let mut d = nasal(&c);
    d.spelling.prosody.primary_stress = Some(WrittenMark::Text("".into()));
    assert_eq!(
        d.clone()
            .complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
    d.spelling.prosody.primary_stress = Some(WrittenMark::Omit);
    d.spelling
        .prosody
        .duration
        .insert(Duration::Long, DurationSpelling::Omit);
    let w = build(d, &c).complete_word(pan_ka()).unwrap();
    assert_eq!(w.spell().unwrap(), "panka");
    assert_eq!(w.ipa(), "ˈpaːŋ.ka");
}
#[test]
fn missing_allophony_can_use_a_declared_syllabic_candidate_but_known_absence_cannot() {
    let builtin = SoundCatalog::builtin();
    let mut features = builtin.find_ipa("n").unwrap().features().clone();
    if let SoundFeatures::Consonant(f) = &mut features {
        f.modifiers.to_mut().push(Modifier::Syllabic);
    }
    let mut sounds: Vec<_> = builtin.iter().cloned().collect();
    sounds.push(
        SoundDefinition::new(SoundId::from_static("syllabic_n"), "n̩".into(), features).unwrap(),
    );
    let c = SoundCatalog::new(sounds).unwrap();
    let mut d = description(&c, &[("n", "n")]);
    d.phonology
        .phonemes
        .get_mut(&p("n"))
        .unwrap()
        .additional_realizations = Some(vec![output(&c, "n̩")]);
    d.realizations = None;
    let m = build(d.clone(), &c);
    assert_eq!(m.witness().ipa(), "n̩");
    d.realizations = Some(vec![]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::NoCompletion
    );
}
#[test]
fn selected_allophone_is_preserved_in_a_fully_known_word_round_trip() {
    let c = SoundCatalog::builtin();
    let mut d = nasal(&c);
    d.realizations.as_mut().unwrap()[0]
        .outputs
        .push(output(&c, "n"));
    let m = build(d, &c);
    let w = m
        .complete_word_with_rng(pan_ka(), &mut Constant(0x8000_0000_8000_0000))
        .unwrap();
    let frozen = w.to_description();
    let rebuilt = m
        .complete_word_with_rng(frozen.clone(), &mut NoRandom)
        .unwrap();
    assert_eq!(rebuilt.ipa(), w.ipa());
    assert_eq!(rebuilt.to_description(), frozen);
    let mut bad = frozen;
    bad.outputs.as_mut().unwrap()[0][2] = Some(output(&c, "m"));
    assert_eq!(
        m.complete_word(bad).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn semantically_forced_timing_completion_does_not_draw_for_equivalent_policies() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.timing = PhonemeTable::default();
    let m = build(d, &c);
    assert_eq!(m.timing()[&p("a")], scalar(&[Duration::Normal]));
}
#[test]
fn known_global_and_specific_realization_requirements_have_actual_witnesses() {
    let c = voiceless_catalogue();
    let mut d = description(&c, &[("a", "ḁ"), ("k", "k")]);
    d.phonology
        .phonemes
        .get_mut(&p("a"))
        .unwrap()
        .additional_realizations = Some(vec![output(&c, "a")]);
    d.phonology.requirements = vec![
        InventoryRequirement::VoicedNucleus,
        InventoryRequirement::Realizes {
            phoneme: p("a"),
            role: RealizationRole::VoicedCore,
        },
    ];
    d.phonotactics.nucleus.patterns = Some(vec![PositionPattern::new(vec![one("a")])]);
    d.phonotactics.coda = position(Presence::Optional, vec![vec![one("k")]]);
    d.phonotactics.shapes.as_mut().unwrap().push(SyllableShape {
        onset: 0,
        nucleus: 1,
        coda: 1,
    });
    d.realizations = Some(vec![rule(
        "a",
        Neighbor::Matches(one("k")),
        vec![output(&c, "a")],
    )]);
    let m = build(d.clone(), &c);
    assert_eq!(m.witness().ipa(), "ḁ");
    assert_eq!(m.capability_witnesses().len(), 2);
    assert!(m.capability_witnesses().iter().all(|w| w.ipa() == "ak"));
    d.realizations = Some(vec![]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::NoCompletion
    );
}
#[test]
fn fixed_stress_search_has_no_hidden_maximum_word_length() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::End,
        offset: 16,
        allow_secondary: false,
    });
    let m = build(d, &c);
    assert_eq!(m.witness().syllables().len(), 17);
    assert_eq!(m.witness().syllables()[0].prosody.stress, Stress::Primary);
}
#[test]
fn complete_property_domains_constrain_an_open_inventory_without_random_growth() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a"), ("t", "t")]);
    d.phonology.phoneme_ids = None;
    d.spelling.mappings.ids = Some([p("a"), p("t")].into());
    let m = build(d, &c);
    assert_eq!(m.inventory().phonemes().len(), 2);
    assert!(m.input_facts().phonology.phoneme_ids.is_none());
}
#[test]
fn integrated_conflicts_preserve_anatomy_phonemes_and_known_cv_rules() {
    let c = SoundCatalog::builtin();
    let d = description(&c, &[("a", "a"), ("p", "p")]);
    let original = d.clone();
    let mut a = SpeakerAnatomy::human();
    a.lips = LipControl::None;
    assert_eq!(
        d.complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
    assert_eq!(a.lips, LipControl::None);
    assert!(original.phonology.phonemes.contains_key(&p("p")));
    let mut d = description(&c, &[("a", "a")]);
    d.phonotactics.coda.patterns = Some(vec![PositionPattern::new(vec![one("a")])]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn lexical_stress_respects_known_unstressed_positions_and_secondary_rules() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Lexical {
        require_primary: true,
        allow_secondary: true,
    });
    let m = build(d, &c);
    let mut w = word(vec![syl(&[], &["a"], &[]), syl(&[], &["a"], &[])]);
    w.prosody = Some(vec![
        SyllableProsodyDraft {
            stress: Some(Stress::Unstressed),
            tone: None,
        },
        SyllableProsodyDraft::default(),
    ]);
    assert_eq!(
        m.complete_word_with_rng(w.clone(), &mut NoRandom)
            .unwrap()
            .ipa(),
        "a.ˈa"
    );
    w.prosody.as_mut().unwrap()[1].stress = Some(Stress::Unstressed);
    assert_eq!(
        m.complete_word(w).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn unavailable_prosodic_capabilities_are_not_granted_by_language_rules() {
    let c = SoundCatalog::builtin();
    let mut a = SpeakerAnatomy::human();
    a.prosody.can_stress = false;
    let mut d = description(&c, &[("a", "a")]);
    d.stress = Some(StressRule::Fixed {
        edge: WordEdge::Start,
        offset: 0,
        allow_secondary: false,
    });
    assert_eq!(
        d.complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
    let mut d = description(&c, &[("a", "a")]);
    a.prosody.can_contour_tones = false;
    d.tone = ToneDraft {
        presence: Some(Presence::Required),
        inventory: Some(vec![Tone {
            contour: vec![PitchLevel::Low, PitchLevel::High].try_into().unwrap(),
            register: ToneRegister::Normal,
        }]),
    };
    assert_eq!(
        d.complete_with_catalog(&a, &c).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
}

#[test]
fn nested_unknown_prosody_and_explicit_coda_absence_stay_distinct() {
    let c = SoundCatalog::builtin();
    for forbid in [false, true] {
        let mut d = LanguageDescription::default();
        let stress = StressRule::Fixed {
            edge: WordEdge::Start,
            offset: 0,
            allow_secondary: false,
        };
        d.stress = Some(stress.clone());
        if forbid {
            d.phonotactics.coda.presence = Some(Presence::Forbidden);
        }
        let m = d
            .complete_with_rng(
                &SpeakerAnatomy::human(),
                &c,
                &mut ChaCha8Rng::seed_from_u64(7),
                ProfileOptions::default(),
            )
            .unwrap();
        assert_eq!(m.stress(), &stress);
        assert_eq!(m.input_facts().tone, ToneDraft::default());
        assert!(m.input_facts().timing.entries.is_empty());
        assert_eq!(
            m.input_facts().phonotactics.coda.presence,
            forbid.then_some(Presence::Forbidden)
        );
        if forbid {
            assert_eq!(m.phonotactics().rules().coda.presence, Presence::Forbidden);
        }
    }
}
#[test]
fn independently_supplied_contrast_frames_are_checked_not_assumed() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("a", "o"), ("x", "a"), ("y", "a"), ("k", "k")]);
    d.phonotactics.coda = position(Presence::Optional, vec![vec![one("k")]]);
    d.phonotactics.shapes.as_mut().unwrap().push(SyllableShape {
        onset: 0,
        nucleus: 1,
        coda: 1,
    });
    for (id, s) in [("x", "e"), ("y", "u")] {
        d.phonology
            .phonemes
            .get_mut(&p(id))
            .unwrap()
            .additional_realizations = Some(vec![output(&c, s)]);
        d.realizations.as_mut().unwrap().push(rule(
            id,
            Neighbor::Matches(one("k")),
            vec![output(&c, s)],
        ));
    }
    let failure = d
        .clone()
        .complete_with_catalog(&SpeakerAnatomy::human(), &c)
        .unwrap_err();
    assert_eq!(failure.kind, ProfileErrorKind::Unsupported, "{failure}");
    d.contrast_evidence.push(ContrastEvidence {
        left: p("x"),
        right: p("y"),
        frame: word(vec![syl(&[], &["x"], &["k"])]),
    });
    let m = build(d.clone(), &c);
    assert_eq!(m.inventory().phonemes().len(), 4);
    d.contrast_evidence[0].frame = word(vec![syl(&[], &["x"], &[])]);
    assert_eq!(
        d.complete_with_catalog(&SpeakerAnatomy::human(), &c)
            .unwrap_err()
            .kind,
        ProfileErrorKind::Conflict
    );
}
#[test]
fn ordering_the_same_variants_differently_does_not_manufacture_a_contrast() {
    let c = SoundCatalog::builtin();
    let mut d = description(&c, &[("x", "a"), ("y", "a"), ("k", "k")]);
    d.phonotactics.coda = position(Presence::Required, vec![vec![one("k")]]);
    d.phonotactics.shapes = Some(vec![SyllableShape {
        onset: 0,
        nucleus: 1,
        coda: 1,
    }]);
    for (id, symbols) in [("x", ["e", "u"]), ("y", ["u", "e"])] {
        let outputs: Vec<_> = symbols.iter().map(|s| output(&c, s)).collect();
        d.phonology
            .phonemes
            .get_mut(&p(id))
            .unwrap()
            .additional_realizations = Some(outputs.clone());
        d.realizations
            .as_mut()
            .unwrap()
            .push(rule(id, Neighbor::Matches(one("k")), outputs));
    }
    let failure = d
        .complete_with_catalog(&SpeakerAnatomy::human(), &c)
        .unwrap_err();
    assert_eq!(failure.kind, ProfileErrorKind::Unsupported, "{failure}");
}

#[test]
fn unknown_process_fields_and_foreign_word_contexts_are_rejected() {
    assert!(serde_json::from_str::<LanguageDescription>(r#"{"ordered_processes":[]}"#).is_err());
    let c = SoundCatalog::builtin();
    let d = nasal(&c);
    let mut json = serde_json::to_value(&d).unwrap();
    json["realizations"][0]["cascade"] = true.into();
    assert!(serde_json::from_value::<LanguageDescription>(json).is_err());
    let mut json = serde_json::to_value(&d).unwrap();
    json["realizations"][0]["outputs"][0]["segments"][0]["ignored_process"] = true.into();
    assert!(serde_json::from_value::<LanguageDescription>(json).is_err());
    let m = build(d, &c);
    let mut w = pan_ka();
    w.syllables[0].onset[0].phoneme.phonology = PhonologyId::new("elsewhere").unwrap();
    assert_eq!(
        m.complete_word(w).unwrap_err().kind,
        ProfileErrorKind::Conflict
    );
}
