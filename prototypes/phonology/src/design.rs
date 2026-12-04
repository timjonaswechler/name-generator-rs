use super::*;
use name_generator::anatomy::{production::PossibleSoundSet, speaker::SpeakerAnatomy};
use name_generator::language::LanguageDraft;
use name_generator::phonology::{
    AirflowMechanism, Aspiration, Manner, Phonation, SoundDefinition, SoundFeatures, TongueHeight,
    TonguePosition, Voicing,
};
use name_generator::prosody::{DurationRules, ProsodyRules, WordEdge};
use name_generator::syllables::{
    patterns::SyllablePattern, ForbiddenBoundaryPair, Phonotactics, PositionRules, SequenceRule,
    WeightedPattern,
};
use name_generator::weights::Weight;
use rand::{seq::SliceRandom, Rng, SeedableRng};
use std::collections::BTreeSet;

impl PrototypeLanguage {
    pub fn design(anatomy: SpeakerAnatomy, request: &DesignRequest) -> Result<Self> {
        if !(1..=6).contains(&request.places) || !(1..=4).contains(&request.vowel_pairs) {
            return Err(PrototypeError::Request(
                "places must be 1..=6 and vowel pairs 1..=4",
            ));
        }
        let catalog = SoundCatalog::builtin();
        let possible = PossibleSoundSet::derive(&catalog, &anatomy).map_err(core_error)?;
        let sounds: Vec<_> = possible
            .possible_ids()
            .filter_map(|id| catalog.get(id))
            .filter(|s| romanize(s.ipa()).is_some() && s.modifiers().is_empty())
            .collect();
        let mut rng = ChaCha8Rng::seed_from_u64(request.seed);

        // Select shared articulatory places, then add complete requested stop series.
        // No independent coin flip for every entry in the IPA chart.
        let mut places: Vec<_> = [
            ArticulationPlace::Bilabial,
            ArticulationPlace::Alveolar,
            ArticulationPlace::Retroflex,
            ArticulationPlace::Palatal,
            ArticulationPlace::Velar,
            ArticulationPlace::Uvular,
        ]
        .into_iter()
        .filter(|place| {
            [Voicing::Voiceless, Voicing::Voiced].iter().all(|voice| {
                (!request.voicing_contrast && *voice == Voicing::Voiced)
                    || sounds.iter().any(|s| stop_at(s, *place, *voice))
            })
        })
        .collect();
        if places.len() < request.places {
            return Err(PrototypeError::Candidates(
                "requested stop-place series cannot be built",
            ));
        }
        places.shuffle(&mut rng);
        places.truncate(request.places);
        let mut selected: Vec<(&SoundDefinition, Class, Option<HarmonyClass>, bool)> = vec![];
        for place in &places {
            for voice in [Voicing::Voiceless, Voicing::Voiced] {
                if request.voicing_contrast || voice == Voicing::Voiceless {
                    let sound = sounds
                        .iter()
                        .find(|s| stop_at(s, *place, voice))
                        .expect("filtered place");
                    selected.push((sound, Class::Stop, None, false));
                }
            }
        }
        // One nasal and liquid quality are enough to test classes and allophony.
        // These are not claimed to be obligatory phonemes of natural languages.
        if let Some(nasal) = sounds.iter().find(|s| s.ipa() == "n") {
            selected.push((nasal, Class::Nasal, None, false));
        }
        let liquids: Vec<_> = sounds
            .iter()
            .filter(|s| matches!(s.ipa(), "l" | "r"))
            .collect();
        if let Some(liquid) = liquids.choose(&mut rng) {
            selected.push((liquid, Class::Liquid, None, false));
        }
        let fricatives: Vec<_> = sounds
            .iter()
            .filter(|s| {
                matches!(s.features(), SoundFeatures::Consonant(f)
                if f.manner == Manner::SibilantFricative && f.voicing == Voicing::Voiceless
                && places.contains(&f.place))
            })
            .collect();
        if let Some(fricative) = fricatives.choose(&mut rng) {
            selected.push((fricative, Class::Fricative, None, false));
        }

        // Match vowels by height and rounding. /i/ is separately assigned a neutral
        // language-specific class, despite its physically front articulation.
        let neutral = sounds.iter().find(|s| s.ipa() == "i").copied();
        let mut pairs = vec![];
        for front in &sounds {
            if let SoundFeatures::Vowel(a) = front.features() {
                if a.position != TonguePosition::Front
                    || !matches!(
                        a.height,
                        TongueHeight::Close | TongueHeight::CloseMid | TongueHeight::Open
                    )
                    || front.ipa() == "i"
                {
                    continue;
                }
                if let Some(back) = sounds.iter().find(|s| {
                    matches!(s.features(), SoundFeatures::Vowel(b)
                        if b.position == TonguePosition::Back && a.height == b.height
                        && a.roundness == b.roundness && a.voicing == b.voicing
                        && a.phonation == b.phonation)
                }) {
                    pairs.push((*front, *back));
                }
            }
        }
        if pairs.len() < request.vowel_pairs {
            return Err(PrototypeError::Candidates(
                "not enough matched front/back vowel pairs",
            ));
        }
        pairs.shuffle(&mut rng);
        for (index, (front, back)) in pairs.into_iter().take(request.vowel_pairs).enumerate() {
            let long = request.prefer_length
                && anatomy.prosody.durations.contains(&Duration::Long)
                && (index == 0 || rng.gen_bool(0.5));
            selected.push((front, Class::Vowel, Some(HarmonyClass::Front), long));
            selected.push((back, Class::Vowel, Some(HarmonyClass::Back), long));
        }
        if let Some(neutral) = neutral {
            selected.push((neutral, Class::Vowel, Some(HarmonyClass::Neutral), false));
        }
        let phonemes = selected
            .into_iter()
            .enumerate()
            .map(|(i, (s, class, harmony, long_allowed))| Phoneme {
                id: PhonemeId(i),
                canonical: s.id().clone(),
                ipa: s.ipa().to_owned(),
                grapheme: romanize(s.ipa()).expect("filtered romanization").to_owned(),
                class,
                harmony,
                long_allowed,
            })
            .collect();
        let shape = request.shape.unwrap_or_else(|| {
            if rng.gen_bool(0.5) {
                Shape::Open
            } else {
                Shape::Moderate
            }
        });
        let stress = if anatomy.prosody.can_stress {
            StressRule::Fixed {
                edge: if rng.gen_bool(0.5) {
                    WordEdge::Start
                } else {
                    WordEdge::End
                },
                offset: 0,
                allow_secondary: false,
            }
        } else {
            StressRule::None
        };
        Self::assemble(
            anatomy,
            catalog,
            phonemes,
            shape,
            request.harmony,
            request.forbid_identical_boundaries,
            stress,
        )
    }

    pub(crate) fn assemble(
        anatomy: SpeakerAnatomy,
        catalog: SoundCatalog,
        phonemes: Vec<Phoneme>,
        shape: Shape,
        harmony: bool,
        forbid_identical_boundaries: bool,
        stress: StressRule,
    ) -> Result<Self> {
        let possible = PossibleSoundSet::derive(&catalog, &anatomy).map_err(core_error)?;
        let mut onsets: Vec<Vec<_>> = phonemes
            .iter()
            .filter(|p| p.class != Class::Vowel)
            .map(|p| vec![p.id])
            .collect();
        let mut codas = vec![];
        let mut patterns = vec![Pattern {
            text: "CV",
            onset: 1,
            coda: 0,
            weight: 5,
        }];
        if shape == Shape::Moderate {
            codas = phonemes
                .iter()
                .filter(|p| matches!(p.class, Class::Nasal | Class::Liquid))
                .map(|p| vec![p.id])
                .collect();
            for stop in phonemes.iter().filter(|p| p.class == Class::Stop) {
                for liquid in phonemes.iter().filter(|p| p.class == Class::Liquid) {
                    onsets.push(vec![stop.id, liquid.id]);
                }
            }
            let clusters = onsets.iter().any(|s| s.len() == 2);
            if !codas.is_empty() {
                patterns.push(Pattern {
                    text: "CVC",
                    onset: 1,
                    coda: 1,
                    weight: 2,
                });
            }
            if clusters {
                patterns.push(Pattern {
                    text: "CCV",
                    onset: 2,
                    coda: 0,
                    weight: 2,
                });
                if !codas.is_empty() {
                    patterns.push(Pattern {
                        text: "CCVC",
                        onset: 2,
                        coda: 1,
                        weight: 1,
                    });
                }
            }
            if patterns.len() == 1 {
                return Err(PrototypeError::Candidates(
                    "moderate shape needs a coda or cluster",
                ));
            }
        }
        let mut allophones = vec![];
        if let Some(n) = phonemes.iter().find(|p| p.ipa == "n") {
            for stop in phonemes.iter().filter(|p| p.class == Class::Stop) {
                if let SoundFeatures::Consonant(f) =
                    catalog.get(&stop.canonical).expect("canonical").features()
                {
                    let nasal = possible
                        .possible_ids()
                        .filter_map(|id| catalog.get(id))
                        .find(|s| {
                            matches!(s.features(), SoundFeatures::Consonant(nasal)
                            if nasal.manner == Manner::Nasal && nasal.place == f.place
                            && nasal.voicing == Voicing::Voiced && s.modifiers().is_empty())
                        });
                    if let Some(nasal) = nasal {
                        if nasal.id() != &n.canonical
                            && !allophones
                                .iter()
                                .any(|r: &AllophoneRule| r.before_stop_at == f.place)
                        {
                            allophones.push(AllophoneRule {
                                phoneme: n.id,
                                before_stop_at: f.place,
                                realization: nasal.id().clone(),
                                ipa: nasal.ipa().to_owned(),
                            });
                        }
                    }
                }
            }
        }
        // Compile a permissive surface adapter, then construct the immutable profile.
        let inventory: BTreeSet<_> = phonemes
            .iter()
            .map(|p| p.canonical.clone())
            .chain(allophones.iter().map(|a| a.realization.clone()))
            .collect();
        let expand = |sequences: &[Vec<PhonemeId>]| -> Vec<SequenceRule> {
            sequences
                .iter()
                .flat_map(|sequence| {
                    sequence
                        .iter()
                        .fold(vec![vec![]], |prefixes, id| {
                            let sounds: BTreeSet<_> =
                                std::iter::once(phonemes[id.0].canonical.clone())
                                    .chain(
                                        allophones
                                            .iter()
                                            .filter(|a| a.phoneme == *id)
                                            .map(|a| a.realization.clone()),
                                    )
                                    .collect();
                            prefixes
                                .into_iter()
                                .flat_map(|prefix| {
                                    sounds.iter().map(move |sound| {
                                        let mut next = prefix.clone();
                                        next.push(sound.clone());
                                        next
                                    })
                                })
                                .collect()
                        })
                        .into_iter()
                        .map(SequenceRule::new)
                })
                .collect()
        };
        let vowels = phonemes
            .iter()
            .filter(|p| p.class == Class::Vowel)
            .map(|p| SequenceRule::new(vec![p.canonical.clone()]))
            .collect();
        let mut durations = vec![Duration::Normal];
        if phonemes.iter().any(|p| p.long_allowed) {
            durations.push(Duration::Long);
        }
        let surface_validator = LanguageDraft {
            name: "experimental surface validator".into(),
            anatomy,
            inventory: inventory.iter().cloned().collect(),
            phonotactics: Phonotactics {
                onset: PositionRules::required(expand(&onsets)),
                nucleus: PositionRules::required(vowels),
                coda: if codas.is_empty() {
                    PositionRules::forbidden()
                } else {
                    PositionRules::optional(expand(&codas))
                },
                patterns: patterns
                    .iter()
                    .map(|p| WeightedPattern {
                        pattern: SyllablePattern::parse(p.text).expect("literal pattern"),
                        weight: Weight::try_from(f64::from(p.weight)).expect("positive integer"),
                    })
                    .collect(),
                forbidden_boundaries: if forbid_identical_boundaries {
                    inventory
                        .iter()
                        .map(|id| ForbiddenBoundaryPair {
                            left: id.clone(),
                            right: id.clone(),
                        })
                        .collect()
                } else {
                    vec![]
                },
            },
            prosody: ProsodyRules {
                duration: DurationRules {
                    vowels: durations,
                    consonants: vec![Duration::Normal],
                },
                stress,
                ..ProsodyRules::default()
            },
            orthography: None,
        }
        .build(&catalog)
        .map_err(core_error)?;
        Ok(Self {
            phonemes,
            onsets,
            codas,
            patterns,
            allophones,
            harmony,
            forbid_identical_boundaries,
            catalog,
            surface_validator,
        })
    }
}

fn stop_at(sound: &SoundDefinition, place: ArticulationPlace, voice: Voicing) -> bool {
    matches!(sound.features(), SoundFeatures::Consonant(f)
        if f.place == place && f.manner == Manner::Plosive && f.voicing == voice
        && f.airflow == AirflowMechanism::Pulmonic && f.phonation == Phonation::Modal
        && f.aspiration == Aspiration::Unaspirated)
}

/// A bounded demonstration romanization, not a claim of universal readability.
fn romanize(ipa: &str) -> Option<&str> {
    Some(match ipa {
        "p" | "b" | "t" | "d" | "k" | "m" | "n" | "s" | "z" | "l" | "r" | "q" | "i" | "e" | "a"
        | "o" | "u" => ipa,
        "ɡ" => "g",
        "ʈ" => "ṭ",
        "ɖ" => "ḍ",
        "c" => "ty",
        "ɟ" => "dy",
        "ɢ" => "ġ",
        "ʂ" => "ṣ",
        "ʃ" => "sh",
        "y" => "ü",
        "ø" => "ö",
        "ɤ" => "ë",
        "ɯ" => "ï",
        "ɶ" => "æ",
        "ɑ" => "á",
        "ɒ" => "å",
        _ => return None,
    })
}
