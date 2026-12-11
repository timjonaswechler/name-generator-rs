use name_generator::anatomy::speaker::SpeakerAnatomy;
use name_generator::phonology::{system::PhonologyDraft, SoundCatalog};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let catalog = SoundCatalog::builtin();
    let inventory = PhonologyDraft::default().complete(&SpeakerAnatomy::human())?;
    println!("Provisional M2 inventory: {}", inventory.id());
    for (id, phoneme) in inventory.phonemes() {
        let ipa: String = phoneme
            .canonical()
            .segments
            .iter()
            .map(|segment| {
                format!(
                    "{}{}",
                    catalog.get(&segment.sound).unwrap().ipa(),
                    segment.duration.ipa()
                )
            })
            .collect();
        println!("{id}: [{ipa}]");
    }
    println!(
        "{} scoped contrasts; {} classes",
        inventory.contrasts().len(),
        inventory.classes().len()
    );
    println!("Pending M3/M4 work: {:?}", inventory.dependencies());
    Ok(())
}
