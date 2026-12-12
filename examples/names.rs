use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::language::system::{
    sampling::{SamplingOptions, SyllableCount},
    *,
};
use name_generator::phonology::{system::*, SoundCatalog};
use name_generator::phonotactics::*;
use name_generator::prosody::{Duration, StressRule};
use name_generator::weights::Weight;
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use std::collections::BTreeMap;

fn id(s: &str) -> PhonemeId {
    PhonemeId::new(s).unwrap()
}
fn position(presence: Presence, symbols: &[&str]) -> PositionDraft {
    PositionDraft {
        presence: Some(presence),
        patterns: Some(
            symbols
                .iter()
                .map(|s| PositionPattern::new(vec![Selector::Phoneme(id(s))]))
                .collect(),
        ),
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = SoundCatalog::builtin();
    // Explicit tiny CV language, not a required/default inventory or name lookup.
    let phones = ["p", "t", "a", "i"];
    let description = LanguageDescription {
        phonology: PhonologyDraft {
            id: Some(PhonologyId::new("names_example")?),
            phoneme_ids: Some(phones.iter().map(|s| id(s)).collect()),
            phonemes: phones
                .iter()
                .map(|s| {
                    (
                        id(s),
                        PhonemeDraft {
                            canonical: Some(Realization::sound(
                                catalog.find_ipa(s).unwrap().id().clone(),
                            )),
                            additional_realizations: Some(vec![]),
                            ..Default::default()
                        },
                    )
                })
                .collect(),
            contrasts: Some(BTreeMap::new()),
            classes: Some(BTreeMap::new()),
            ..Default::default()
        },
        phonotactics: PhonotacticDraft {
            onset: position(Presence::Required, &["p", "t"]),
            nucleus: position(Presence::Required, &["a", "i"]),
            coda: position(Presence::Forbidden, &[]),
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
        // Explicit preferences, not a hard two/three-syllable restriction.
        lengths: LengthProfileDraft {
            weights: [(2, Weight::try_from(3.0)?), (3, Weight::try_from(7.0)?)].into(),
            ..Default::default()
        },
        stress: Some(StressRule::None),
        tone: ToneDraft {
            presence: Some(Presence::Forbidden),
            inventory: Some(vec![]),
        },
        realizations: Some(vec![]),
        spelling: SpellingDraft {
            mappings: PhonemeTable {
                entries: phones.iter().map(|s| (id(s), s.to_string())).collect(),
                ids: None,
            },
            ..Default::default()
        },
        ..Default::default()
    };
    let language = description.complete_with_catalog(&SpeakerAnatomy::human(), &catalog)?;
    let words = language.sample_names_with_rng(
        8,
        SyllableCount::Automatic,
        &mut ChaCha8Rng::seed_from_u64(7),
        SamplingOptions {
            search_budget: Some(50_000),
            ..Default::default()
        },
    )?;
    for word in words {
        println!("{} /{}/ [{}]", word.spell()?, word.phonemic(), word.ipa());
    }
    Ok(())
}
