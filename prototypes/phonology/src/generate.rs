use super::*;
use name_generator::phonology::{Manner, SoundFeatures};
use name_generator::prosody::{Segment, Stress};
use name_generator::syllables::Syllable;
use rand::{
    distributions::{Distribution, WeightedIndex},
    seq::SliceRandom,
    Rng,
};

impl PrototypeLanguage {
    /// No rejection loop: filter legal choices while constructing one word.
    pub fn generate(&self, syllables: usize, rng: &mut impl Rng) -> Result<RenderedWord> {
        if !(1..=8).contains(&syllables) {
            return Err(PrototypeError::Request(
                "word length must be 1..=8 syllables in this experiment",
            ));
        }
        let group = if self.harmony {
            Some(if rng.gen_bool(0.5) {
                HarmonyClass::Front
            } else {
                HarmonyClass::Back
            })
        } else {
            None
        };
        let vowels: Vec<_> = self
            .phonemes
            .iter()
            .filter(|p| {
                p.class == Class::Vowel
                    && (group.is_none()
                        || p.harmony == group
                        || p.harmony == Some(HarmonyClass::Neutral))
            })
            .collect();
        let weights = WeightedIndex::new(self.patterns.iter().map(|p| p.weight))
            .map_err(|_| PrototypeError::Candidates("no enabled syllable patterns"))?;
        let mut word = DraftWord { syllables: vec![] };
        for _ in 0..syllables {
            let pattern = &self.patterns[weights.sample(rng)];
            let previous = word
                .syllables
                .last()
                .and_then(|s| s.coda.last())
                .map(|t| t.phoneme);
            let onsets: Vec<_> = self
                .onsets
                .iter()
                .filter(|onset| {
                    onset.len() == pattern.onset
                        && (!self.forbid_identical_boundaries
                            || previous.is_none()
                            || previous != onset.first().copied())
                })
                .collect();
            let onset = onsets
                .choose(rng)
                .ok_or(PrototypeError::Candidates("no legal onset after boundary"))?;
            let vowel = vowels
                .choose(rng)
                .ok_or(PrototypeError::Candidates("empty harmony class"))?;
            let duration = if vowel.long_allowed && rng.gen_bool(0.25) {
                Duration::Long
            } else {
                Duration::Normal
            };
            let coda = if pattern.coda == 0 {
                vec![]
            } else {
                self.codas
                    .choose(rng)
                    .ok_or(PrototypeError::Candidates("no coda"))?
                    .iter()
                    .copied()
                    .map(Token::normal)
                    .collect()
            };
            word.syllables.push(DraftSyllable {
                onset: onset.iter().copied().map(Token::normal).collect(),
                nucleus: Token {
                    phoneme: vowel.id,
                    duration,
                },
                coda,
            });
        }
        self.render(&word)
    }

    /// Public input is underlying phonemes, never caller-supplied surface allophones.
    pub fn render(&self, word: &DraftWord) -> Result<RenderedWord> {
        self.validate_underlying(word)?;
        let primary = self
            .surface_validator
            .prosody()
            .stress
            .primary_index(word.syllables.len())
            .map_err(PrototypeError::Word)?;
        let segment =
            |t: &Token| Segment::new(self.phonemes[t.phoneme.0].canonical.clone(), t.duration);
        let canonical: Vec<_> = word
            .syllables
            .iter()
            .enumerate()
            .map(|(i, s)| {
                let mut result = Syllable::new(vec![], vec![], vec![]);
                result.onset = s.onset.iter().map(segment).collect();
                result.nucleus = vec![segment(&s.nucleus)];
                result.coda = s.coda.iter().map(segment).collect();
                if primary == Some(i) {
                    result.prosody.stress = Stress::Primary;
                }
                result
            })
            .collect();
        let underlying: Vec<_> = word
            .syllables
            .iter()
            .flat_map(tokens)
            .map(|t| t.phoneme)
            .collect();
        let mut surface = canonical.clone();
        let mut index = 0;
        for syllable in &mut surface {
            for segment in syllable
                .onset
                .iter_mut()
                .chain(&mut syllable.nucleus)
                .chain(&mut syllable.coda)
            {
                // Evaluate one simultaneous pass against underlying neighbors, across syllables.
                if let Some(next) = underlying.get(index + 1) {
                    if let SoundFeatures::Consonant(f) = self
                        .catalog
                        .get(&self.phonemes[next.0].canonical)
                        .expect("canonical")
                        .features()
                    {
                        if f.manner == Manner::Plosive {
                            if let Some(rule) = self.allophones.iter().find(|a| {
                                a.phoneme == underlying[index] && a.before_stop_at == f.place
                            }) {
                                segment.sound = rule.realization.clone();
                            }
                        }
                    }
                }
                index += 1;
            }
        }
        let canonical = self
            .surface_validator
            .validate_word(canonical)
            .map_err(core_error)?;
        let surface = self
            .surface_validator
            .validate_word(surface)
            .map_err(core_error)?;
        let mut romanization = String::new();
        for token in word.syllables.iter().flat_map(tokens) {
            let grapheme = &self.phonemes[token.phoneme.0].grapheme;
            romanization.push_str(grapheme);
            if token.duration == Duration::Long {
                romanization.push_str(grapheme);
            }
        }
        Ok(RenderedWord {
            romanization,
            phonemic_ipa: format!(
                "/{}/",
                self.surface_validator.ipa(&canonical).map_err(core_error)?
            ),
            surface_ipa: format!(
                "[{}]",
                self.surface_validator.ipa(&surface).map_err(core_error)?
            ),
            underlying: word.clone(),
        })
    }

    fn validate_underlying(&self, word: &DraftWord) -> Result<()> {
        if word.syllables.is_empty() || word.syllables.len() > 8 {
            return Err(PrototypeError::Word("word requires 1..=8 syllables"));
        }
        let mut group = None;
        for (index, syllable) in word.syllables.iter().enumerate() {
            for token in tokens(syllable) {
                let phoneme = self.phoneme(token.phoneme)?;
                if token.duration != Duration::Normal
                    && !(token.duration == Duration::Long && phoneme.long_allowed)
                {
                    return Err(PrototypeError::Word(
                        "duration not licensed for this phoneme",
                    ));
                }
            }
            if !self
                .patterns
                .iter()
                .any(|p| p.onset == syllable.onset.len() && p.coda == syllable.coda.len())
            {
                return Err(PrototypeError::Word("syllable shape is not licensed"));
            }
            let ids = |tokens: &[Token]| tokens.iter().map(|t| t.phoneme).collect::<Vec<_>>();
            if !self.onsets.contains(&ids(&syllable.onset))
                || (!syllable.coda.is_empty() && !self.codas.contains(&ids(&syllable.coda)))
            {
                return Err(PrototypeError::Word(
                    "onset or coda sequence is not licensed",
                ));
            }
            let nucleus = self.phoneme(syllable.nucleus.phoneme)?;
            if nucleus.class != Class::Vowel {
                return Err(PrototypeError::Word(
                    "nucleus must be a vowel in this experiment",
                ));
            }
            if self.harmony {
                match nucleus.harmony {
                    Some(HarmonyClass::Neutral) => {} // Transparent, NOT a reset.
                    Some(current) if group.is_none() || group == Some(current) => {
                        group = Some(current)
                    }
                    Some(_) => return Err(PrototypeError::Word("front/back harmony violation")),
                    None => {
                        return Err(PrototypeError::Word("vowel has no harmony classification"))
                    }
                }
            }
            if self.forbid_identical_boundaries && index > 0 {
                if let Some(previous) = word.syllables[index - 1].coda.last() {
                    if syllable
                        .onset
                        .first()
                        .is_some_and(|t| t.phoneme == previous.phoneme)
                    {
                        return Err(PrototypeError::Word(
                            "identical consonants across syllable boundary",
                        ));
                    }
                }
            }
        }
        Ok(())
    }
}

fn tokens(syllable: &DraftSyllable) -> impl Iterator<Item = &Token> {
    syllable
        .onset
        .iter()
        .chain(std::iter::once(&syllable.nucleus))
        .chain(&syllable.coda)
}
