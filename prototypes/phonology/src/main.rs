use name_generator::anatomy::speaker::{LipControl, SpeakerAnatomy};
use phonology_prototype::{DesignRequest, PrototypeLanguage, Shape};
use serde_json::json;

fn main() {
    if let Err(error) = run() {
        eprintln!("{error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let mut request = DesignRequest::default();
    let mut count = 8usize;
    let mut syllables = 3usize;
    let mut no_lips = false;
    let mut json_output = false;
    let mut args = std::env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--seed" => request.seed = args.next().ok_or("--seed needs an integer")?.parse()?,
            "--count" => count = args.next().ok_or("--count needs an integer")?.parse()?,
            "--syllables" => {
                syllables = args.next().ok_or("--syllables needs an integer")?.parse()?
            }
            "--no-lips" => no_lips = true,
            "--no-harmony" => request.harmony = false,
            "--no-length" => request.prefer_length = false,
            "--shape" => {
                request.shape = Some(match args.next().as_deref() {
                    Some("open") => Shape::Open,
                    Some("moderate") => Shape::Moderate,
                    _ => return Err("--shape must be open or moderate".into()),
                })
            }
            "--json" => json_output = true,
            "--help" | "-h" => {
                println!(
                    "Research prototype: --seed N --count 1..1000 --syllables 1..8
  --shape open|moderate --no-lips --no-harmony --no-length --json"
                );
                return Ok(());
            }
            _ => return Err(format!("unknown option: {arg}").into()),
        }
    }
    if !(1..=1000).contains(&count) {
        return Err("--count must be 1..1000".into());
    }
    let mut anatomy = SpeakerAnatomy::human();
    if no_lips {
        anatomy.lips = LipControl::None;
    }
    let language = PrototypeLanguage::design(anatomy, &request)?;
    let mut rng = PrototypeLanguage::word_rng(request.seed);
    let words = (0..count)
        .map(|_| language.generate(syllables, &mut rng))
        .collect::<phonology_prototype::Result<Vec<_>>>()?;
    let anatomy_name = if no_lips {
        "human model without lip control"
    } else {
        "human model"
    };
    if json_output {
        println!(
            "{}",
            serde_json::to_string_pretty(&json!({
                "seed": request.seed, "anatomy": anatomy_name,
                "language": language.summary(), "words": words,
            }))?
        );
    } else {
        println!("EXPERIMENTAL — uncalibrated heuristics, not proven naturalness");
        println!("Seed: {} | Anatomy: {}", request.seed, anatomy_name);
        for (label, vowel) in [("Consonants", false), ("Vowels", true)] {
            println!(
                "{label}: /{}/",
                language
                    .phonemes()
                    .iter()
                    .filter(|p| (p.class == phonology_prototype::Class::Vowel) == vowel)
                    .map(|p| p.ipa.as_str())
                    .collect::<Vec<_>>()
                    .join(" ")
            );
        }
        let summary = language.summary();
        println!(
            "Patterns: {} | Harmony: {} | Stress: {:?}",
            summary.patterns.join(", "),
            summary.harmony,
            summary.stress
        );
        println!(
            "Romanization key: {}",
            language
                .phonemes()
                .iter()
                .map(|p| format!(
                    "/{}/→{}{}{}",
                    p.ipa,
                    p.grapheme,
                    p.harmony.map(|h| format!(" ({h:?})")).unwrap_or_default(),
                    if p.long_allowed { " [+long]" } else { "" }
                ))
                .collect::<Vec<_>>()
                .join(", ")
        );
        println!(
            "Allophones: {}",
            summary
                .allophones
                .iter()
                .map(|a| format!("/n/→[{}] before {:?} stops", a.ipa, a.before_stop_at))
                .collect::<Vec<_>>()
                .join("; ")
        );
        println!("{}", summary.romanization_policy);
        for word in words {
            println!(
                "{}  {}  {}",
                word.romanization, word.phonemic_ipa, word.surface_ipa
            );
        }
    }
    Ok(())
}
