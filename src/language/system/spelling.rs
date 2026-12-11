use super::*;
use crate::prosody::{
    spelling::{DurationSpelling, ToneSpelling, WrittenMark},
    DurationRules, ProsodyRules,
};

fn romanize(text: &str) -> String {
    let mut result = String::new();
    for c in text.chars() {
        result.push_str(match c {
            'a'..='z' | 'A'..='Z' => {
                result.push(c);
                continue;
            }
            'ɐ' | 'ɑ' | 'ä' => "a",
            'ɒ' | 'ɔ' => "o",
            'ɛ' | 'ə' | 'ɜ' | 'ɞ' | 'ɘ' | 'ɤ' => "e",
            'ɪ' | 'ɨ' => "i",
            'ʊ' | 'ʉ' => "u",
            'ʏ' => "y",
            'ø' | 'œ' | 'ɶ' => "oe",
            'æ' => "ae",
            'ɯ' => "u",
            'ŋ' => "ng",
            'ɲ' => "ny",
            'ɳ' => "nr",
            'ɴ' => "nq",
            'ɱ' => "m",
            'ʃ' | 'ʂ' | 'ɕ' => "sh",
            'ʒ' | 'ʐ' | 'ʑ' => "zh",
            'θ' => "th",
            'ð' => "dh",
            'ç' => "hy",
            'ɣ' => "gh",
            'ʝ' => "j",
            'χ' | 'ħ' => "h",
            'ʁ' | 'ʀ' => "rh",
            'ɾ' | 'ɽ' | 'ɹ' => "r",
            'ɻ' => "rh",
            'ʋ' => "v",
            'β' => "bh",
            'ɸ' => "ph",
            'ʔ' | 'ʡ' => "q",
            'ʕ' | 'ʢ' => "h",
            'ɡ' | 'ɢ' => "g",
            'ʈ' => "t",
            'ɖ' => "d",
            'ɟ' => "gy",
            'ʎ' => "ly",
            'ɭ' | 'ʟ' | 'ɫ' => "l",
            'ɚ' | 'ɝ' => "er",
            'ɰ' => "w",
            'ʜ' => "h",
            'ʙ' => "b",
            'ɬ' => "lh",
            'ɮ' => "lz",
            'ʍ' => "wh",
            'ɥ' => "wy",
            'ɺ' => "rl",
            'ɧ' => "h",
            'ʰ' => "h",
            'ʲ' => "y",
            'ʷ' => "w",
            'ʼ' => "'",
            'ǀ' => "c",
            'ǁ' => "cc",
            'ǃ' => "q",
            'ǂ' => "x",
            'ʘ' => "p",
            'ɠ' => "g",
            'ɓ' => "b",
            'ɗ' => "d",
            'ʄ' => "j",
            'ʛ' => "g",
            '\u{0300}'..='\u{036f}' => "",
            _ => "x",
        });
    }
    if result.is_empty() {
        result.push('x');
    }
    result
}
pub(super) fn notation(
    d: &LanguageDescription,
    i: &PhonemeInventory,
    timing: &BTreeMap<PhonemeId, TimingRule>,
) -> Result<BTreeMap<PhonemeId, String>, ProfileError> {
    let mut result = d.notation.entries.clone();
    if result.values().any(|s| s.trim().is_empty()) {
        return Err(conflict("notation", "empty phonemic label"));
    }
    for (id, p) in i.phonemes() {
        if result.contains_key(id) {
            continue;
        }
        let mut text = String::new();
        for s in &p.canonical().segments {
            text.push_str(i.catalog().get(&s.sound).unwrap().ipa());
            if timing[id] == TimingRule::Reference {
                text.push_str(s.duration.ipa());
            }
        }
        if p.canonical().segments.len() > 1 {
            text = format!("{{{text}}}");
        }
        if result.values().any(|s| s == &text) {
            text = format!("{text}{{{id}}}");
        }
        result.insert(id.clone(), text);
    }
    Ok(result)
}
pub(super) fn compile(
    d: &SpellingDraft,
    i: &PhonemeInventory,
    timing: &BTreeMap<PhonemeId, TimingRule>,
    stress: &StressRule,
    tone: &ToneRules,
) -> Result<PhonemicSpelling, ProfileError> {
    let mut mappings = d.mappings.entries.clone();
    if mappings.values().any(|s| s.trim().is_empty()) {
        return Err(conflict(
            "spelling.mappings",
            "empty mapping is not a deliberate prosodic omission",
        ));
    }
    for (id, p) in i.phonemes() {
        if mappings.contains_key(id) {
            continue;
        }
        let text: String = p
            .canonical()
            .segments
            .iter()
            .map(|s| i.catalog().get(&s.sound).unwrap().ipa())
            .collect();
        let mut base = romanize(&text);
        while mappings.values().any(|s| s == &base) {
            base.push('\'');
        }
        mappings.insert(id.clone(), base);
    }
    let mut prosody = d.prosody.clone();
    let durations: BTreeSet<_> = timing
        .values()
        .flat_map(|r| match r {
            TimingRule::Reference => vec![],
            TimingRule::Scalar { allowed, .. } => allowed.iter().copied().collect(),
        })
        .collect();
    for duration in &durations {
        prosody
            .duration
            .entry(*duration)
            .or_insert_with(|| match duration {
                Duration::Normal => DurationSpelling::Omit,
                Duration::Long => DurationSpelling::Repeat,
                other => DurationSpelling::Affix {
                    prefix: String::new(),
                    suffix: other.ipa().to_owned(),
                },
            });
    }
    if stress.enabled() && prosody.primary_stress.is_none() {
        prosody.primary_stress = Some(WrittenMark::Omit);
    }
    if stress.allows_secondary() && prosody.secondary_stress.is_none() {
        prosody.secondary_stress = Some(WrittenMark::Omit);
    }
    for t in &tone.inventory {
        if !prosody.tones.iter().any(|s| s.tone == *t) {
            prosody.tones.push(ToneSpelling {
                tone: t.clone(),
                mark: WrittenMark::Omit,
            });
        }
    }
    let durations: Vec<_> = durations.into_iter().collect();
    let rules = ProsodyRules {
        duration: DurationRules {
            vowels: durations.clone(),
            consonants: durations,
        },
        stress: stress.clone(),
        tone: tone.clone(),
    };
    prosody
        .validate(&rules)
        .map_err(|e| conflict("spelling.prosody", format!("{e:?}")))?;
    Ok(PhonemicSpelling { mappings, prosody })
}
pub(super) fn ipa(w: &PronouncedWord) -> String {
    w.syllables
        .iter()
        .map(|s| {
            let mut out = s.prosody.stress.ipa().to_owned();
            for u in s.units() {
                for segment in &u.output {
                    out.push_str(
                        w.plan
                            .inventory
                            .catalog()
                            .get(&segment.sound)
                            .unwrap()
                            .ipa(),
                    );
                    out.push_str(segment.duration.ipa());
                }
            }
            if let Some(t) = &s.prosody.tone {
                out.push_str(&t.ipa());
            }
            out
        })
        .collect::<Vec<_>>()
        .join(".")
}
pub(super) fn phonemic(w: &PronouncedWord) -> String {
    w.syllables
        .iter()
        .map(|s| {
            let mut out = s.prosody.stress.ipa().to_owned();
            for u in s.units() {
                out.push_str(&w.plan.notation[&u.phoneme.phoneme]);
                if let ResolvedTiming::Scalar(d) = u.timing {
                    out.push_str(d.ipa());
                }
            }
            if let Some(t) = &s.prosody.tone {
                out.push_str(&t.ipa());
            }
            out
        })
        .collect::<Vec<_>>()
        .join(".")
}
pub(super) fn spell(w: &PronouncedWord) -> Result<String, ProfileError> {
    let mut result = String::new();
    for s in &w.syllables {
        result.push_str(
            w.plan
                .spelling
                .prosody
                .stress(s.prosody.stress)
                .map_err(|e| conflict("spelling", e))?,
        );
        for u in s.units() {
            let base = w
                .plan
                .spelling
                .mappings
                .get(&u.phoneme.phoneme)
                .ok_or_else(|| conflict("spelling", "missing phoneme mapping"))?;
            if base.trim().is_empty() {
                return Err(conflict("spelling", "empty mapping"));
            }
            match u.timing {
                ResolvedTiming::Reference => result.push_str(base),
                ResolvedTiming::Scalar(d) => result.push_str(
                    &w.plan
                        .spelling
                        .prosody
                        .segment(base, d)
                        .map_err(|e| conflict("spelling", e))?,
                ),
            }
        }
        if let Some(t) = &s.prosody.tone {
            result.push_str(
                w.plan
                    .spelling
                    .prosody
                    .tone(t)
                    .map_err(|e| conflict("spelling", e))?,
            );
        }
    }
    Ok(result)
}
