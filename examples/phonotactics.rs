use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::phonotactics::PhonotacticDraft;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let model = PhonotacticDraft::default().complete(&SpeakerAnatomy::human())?;
    println!(
        "M3: {} phonemes, {} syllable shapes",
        model.inventory().phonemes().len(),
        model.rules().shapes.len()
    );
    for (n, syllable) in model.witness().syllables().iter().enumerate() {
        let ids = |units: &[name_generator::phonotactics::PhonemicSegment]| {
            units
                .iter()
                .map(|s| s.phoneme.phoneme.as_str())
                .collect::<Vec<_>>()
                .join(" ")
        };
        println!(
            "Syllable {}: onset [{}], nucleus [{}], coda [{}]",
            n + 1,
            ids(&syllable.onset),
            ids(&syllable.nucleus),
            ids(&syllable.coda)
        );
    }
    println!("Pending M4 work: {:?}", model.witness().dependencies());
    Ok(())
}
