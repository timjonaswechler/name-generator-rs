//! Reproducible inspection: structured prefix metrics are not a naturalness score.
#[path = "audition/profiles.rs"]
mod profiles;
use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::language::system::{sampling::*, *};
use name_generator::phonology::{system::CompletionOptions, SoundCatalog};
use rand::SeedableRng;
use rand_chacha::ChaCha8Rng;
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet};

fn prefix(w: &PronouncedWord) -> String {
    w.syllables()[0]
        .units()
        .map(|u| u.phoneme.phoneme.to_string())
        .collect::<Vec<_>>()
        .join(":")
}
fn options() -> SamplingOptions {
    SamplingOptions {
        search_budget: Some(250_000),
        ..Default::default()
    }
}
fn build(
    d: LanguageDescription,
    c: &SoundCatalog,
    seed: u64,
) -> Result<CompletedLanguage, ProfileError> {
    d.complete_with_rng(
        &SpeakerAnatomy::human(),
        c,
        &mut ChaCha8Rng::seed_from_u64(seed),
        ProfileOptions {
            search_budget: Some(250_000),
            inventory_options: CompletionOptions {
                search_budget: Some(50_000),
            },
        },
    )
}
#[derive(Serialize)]
struct Control {
    seeds: usize,
    batch_size: usize,
    syllables: usize,
    distinct_first_syllables_mean: f64,
    largest_first_syllable_share_mean: f64,
    adjacent_same_first_syllable_mean: f64,
}
fn control(m: &CompletedLanguage) -> Result<Control, Box<dyn std::error::Error>> {
    let mut distinct = 0.0;
    let mut largest = 0.0;
    let mut adjacent = 0.0;
    for seed in 0..32 {
        let out = m.sample_names_with_rng(
            8,
            SyllableCount::Exact(3),
            &mut ChaCha8Rng::seed_from_u64(seed),
            options(),
        )?;
        let ps: Vec<_> = out.iter().map(prefix).collect();
        let mut counts = BTreeMap::new();
        for p in &ps {
            *counts.entry(p).or_insert(0usize) += 1;
        }
        distinct += counts.len() as f64;
        largest += *counts.values().max().unwrap() as f64 / 8.0;
        adjacent += ps.windows(2).filter(|p| p[0] == p[1]).count() as f64 / 7.0;
    }
    Ok(Control {
        seeds: 32,
        batch_size: 8,
        syllables: 3,
        distinct_first_syllables_mean: distinct / 32.0,
        largest_first_syllable_share_mean: largest / 32.0,
        adjacent_same_first_syllable_mean: adjacent / 32.0,
    })
}
#[derive(Serialize)]
struct Sample {
    spelling: String,
    phonemic: String,
    ipa: String,
    syllables: usize,
    first_syllable: String,
}
#[derive(Serialize)]
struct Inspection {
    name: String,
    source: &'static str,
    request: &'static str,
    status: String,
    inventory_size: usize,
    unique_first_syllables: usize,
    samples: Vec<Sample>,
    profile_unchanged: Option<bool>,
    validated_words: usize,
}
fn inspect(
    name: &str,
    source: &'static str,
    result: Result<CompletedLanguage, ProfileError>,
    seed: u64,
    query: SyllableCount,
) -> Result<Inspection, Box<dyn std::error::Error>> {
    let m = match result {
        Ok(m) => m,
        Err(e) => {
            return Ok(Inspection {
                name: name.into(),
                source,
                request: "profile completion",
                status: e.to_string(),
                inventory_size: 0,
                unique_first_syllables: 0,
                samples: vec![],
                profile_unchanged: None,
                validated_words: 0,
            })
        }
    };
    let before = m.to_description();
    let (out, status) =
        match m.sample_names_with_rng(16, query, &mut ChaCha8Rng::seed_from_u64(seed), options()) {
            Ok(words) => (words, "complete".to_owned()),
            Err(e) => {
                let message = e.to_string();
                (e.partial, message)
            }
        };
    let unique = out.iter().map(prefix).collect::<BTreeSet<_>>().len();
    for w in &out {
        let check = m.complete_word(w.to_description())?;
        assert_eq!(check.spell()?, w.spell()?);
        assert_eq!(check.ipa(), w.ipa());
    }
    let samples = out
        .iter()
        .map(|w| {
            Ok(Sample {
                spelling: w.spell()?,
                phonemic: w.phonemic(),
                ipa: w.ipa(),
                syllables: w.syllables().len(),
                first_syllable: prefix(w),
            })
        })
        .collect::<Result<Vec<_>, ProfileError>>()?;
    Ok(Inspection {
        name: name.into(),
        source,
        request: if query == SyllableCount::Automatic {
            "automatic"
        } else {
            "exact two syllables"
        },
        status,
        inventory_size: m.inventory().phonemes().len(),
        unique_first_syllables: unique,
        samples,
        profile_unchanged: Some(m.to_description() == before),
        validated_words: out.len(),
    })
}
#[derive(Serialize)]
struct Report {
    note: &'static str,
    control: Control,
    profiles: Vec<Inspection>,
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let c = SoundCatalog::builtin();
    let control = control(&build(profiles::control(&c), &c, 5)?)?;
    let profiles = vec![
        inspect(
            "open_cv",
            "explicit inspection fixture",
            build(profiles::open(&c), &c, 5),
            7,
            SyllableCount::Automatic,
        )?,
        inspect(
            "clusters_and_nasal_realization",
            "explicit inspection fixture",
            build(profiles::clusters(&c), &c, 5),
            7,
            SyllableCount::Automatic,
        )?,
        inspect(
            "transparent_harmony",
            "explicit inspection fixture",
            build(profiles::harmony(&c), &c, 5),
            7,
            SyllableCount::Automatic,
        )?,
        inspect(
            "anatomy_only",
            "generated from human anatomy only",
            build(LanguageDescription::default(), &c, 17),
            7,
            SyllableCount::Exact(2),
        )?,
    ];
    println!("{}",serde_json::to_string_pretty(&Report {note:"Bounded technical inspection; no human readability study or linguistic naturalness benchmark.",control,profiles})?);
    Ok(())
}
