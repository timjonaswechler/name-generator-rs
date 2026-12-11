//! A technical exploratory policy, not an empirically calibrated language prior.
//! Draw families, then partial series within them; do not flip a coin per symbol.
use super::*;
use rand::seq::SliceRandom;

pub(super) fn count<R: Rng + ?Sized>(min: usize, max: usize, rng: &mut R) -> usize {
    if min == max {
        min
    } else {
        rng.gen_range(min..=max)
    }
}
fn subset<T, R: Rng + ?Sized>(mut items: Vec<T>, min: usize, rng: &mut R) -> Vec<T> {
    let n = count(min, items.len(), rng);
    if n < items.len() && n > 0 {
        items.shuffle(rng);
    }
    items.truncate(n);
    items
}
fn family(sound: &SoundDefinition) -> String {
    let mut modifiers: Vec<_> = sound.modifiers().iter().map(|m| format!("{m:?}")).collect();
    modifiers.sort();
    match sound.features() {
        SoundFeatures::Consonant(f) => format!(
            "c:{:?}:{:?}:{:?}:{:?}:{:?}:{modifiers:?}",
            f.airflow, f.manner, f.phonation, f.aspiration, f.affricate_release
        ),
        SoundFeatures::Vowel(f) => format!("v:{:?}:{:?}:{modifiers:?}", f.voicing, f.phonation),
    }
}
pub(super) fn add_unknown(d: &mut PhonologyDraft) -> PhonemeId {
    let mut n = d.phonemes.len();
    loop {
        let id = PhonemeId::new(format!("generated_{n}")).unwrap();
        if !d.phonemes.contains_key(&id) {
            d.phonemes.insert(id.clone(), PhonemeDraft::default());
            return id;
        }
        n += 1;
    }
}
pub(super) fn extend_inventory<R: Rng + ?Sized>(
    d: &mut PhonologyDraft,
    catalog: &SoundCatalog,
    physical: &[Realization],
    rng: &mut R,
) {
    let mut groups: BTreeMap<String, Vec<Realization>> = BTreeMap::new();
    for r in physical {
        groups
            .entry(family(catalog.get(&r.segments[0].sound).unwrap()))
            .or_default()
            .push(r.clone());
    }
    let mut selected = vec![];
    for group in subset(groups.into_values().collect(), 1, rng) {
        selected.extend(subset(group, 1, rng));
    }
    // The bounded syllable model needs a core, not a universal minimum vowel count.
    if !d
        .phonemes
        .values()
        .filter_map(|p| p.canonical.as_ref())
        .chain(&selected)
        .any(|r| {
            r.segments
                .iter()
                .any(|s| catalog.get(&s.sound).unwrap().can_be_nucleus())
        })
    {
        let candidates: Vec<_> = physical
            .iter()
            .filter(|r| catalog.get(&r.segments[0].sound).unwrap().can_be_nucleus())
            .collect();
        if !candidates.is_empty() {
            let index = count(0, candidates.len() - 1, rng);
            selected.push(candidates[index].clone());
        }
    }
    for r in selected {
        if !d
            .phonemes
            .values()
            .any(|p| p.canonical.as_ref() == Some(&r))
        {
            let id = add_unknown(d);
            d.phonemes.get_mut(&id).unwrap().canonical = Some(r);
        }
    }
}

fn axis(sound: &SoundDefinition, dimension: usize) -> Option<String> {
    match (sound.features(), dimension) {
        (SoundFeatures::Consonant(f), 0) => Some(format!("{:?}", f.place)),
        (SoundFeatures::Consonant(f), 1) => Some(format!("{:?}", f.voicing)),
        (SoundFeatures::Vowel(f), 2) => Some(format!("{:?}", f.height)),
        (SoundFeatures::Vowel(f), 3) => Some(format!("{:?}", f.position)),
        (SoundFeatures::Vowel(f), 4) => Some(format!("{:?}", f.roundness)),
        _ => None,
    }
}

pub(super) fn describe_contrasts<R: Rng + ?Sized>(
    d: &mut PhonologyDraft,
    catalog: &SoundCatalog,
    rng: &mut R,
) {
    let mut groups: BTreeMap<String, Vec<(PhonemeId, SoundId)>> = BTreeMap::new();
    for (id, p) in &d.phonemes {
        let r = p.canonical.as_ref().unwrap();
        if r.segments.len() == 1 {
            let sound = catalog.get(&r.segments[0].sound).unwrap();
            groups
                .entry(family(sound))
                .or_default()
                .push((id.clone(), sound.id().clone()));
        }
    }
    let mut contrasts = BTreeMap::new();
    for group in groups.into_values() {
        let dimensions: Vec<_> = (0..5)
            .filter(|dim| {
                group
                    .iter()
                    .filter_map(|(_, s)| axis(catalog.get(s).unwrap(), *dim))
                    .collect::<BTreeSet<_>>()
                    .len()
                    >= 2
            })
            .collect();
        if dimensions.is_empty() {
            continue;
        }
        // Choose one reusable distinction, not every physical difference as active.
        let dim = dimensions[count(0, dimensions.len() - 1, rng)];
        let mut n = d.features.len();
        let id = loop {
            let id = FeatureId::new(format!("generated_feature_{n}")).unwrap();
            if !d.features.contains_key(&id) {
                break id;
            }
            n += 1;
        };
        let values = group
            .iter()
            .filter_map(|(_, s)| axis(catalog.get(s).unwrap(), dim))
            .collect();
        d.features.insert(id.clone(), FeatureDefinition { values });
        for p in d.phonemes.values_mut() {
            p.features.insert(id.clone(), FeatureValue::NotApplicable);
        }
        for (p, s) in &group {
            d.phonemes.get_mut(p).unwrap().features.insert(
                id.clone(),
                FeatureValue::Value(axis(catalog.get(s).unwrap(), dim).unwrap()),
            );
        }
        contrasts.insert(
            ContrastId::new(format!("generated_contrast_{}", contrasts.len())).unwrap(),
            ContrastDraft {
                feature: id,
                members: Some(group.into_iter().map(|(p, _)| p).collect()),
            },
        );
    }
    d.contrasts = Some(contrasts);
}

pub(super) fn describe_classes(d: &mut PhonologyDraft, catalog: &SoundCatalog) {
    let manners: BTreeMap<_, _> = d
        .phonemes
        .values()
        .filter_map(|p| {
            let r = p.canonical.as_ref()?;
            if r.segments.len() != 1 {
                return None;
            }
            match catalog.get(&r.segments[0].sound)?.features() {
                SoundFeatures::Consonant(f) => Some((
                    format!("canonical_manner_{:?}", f.manner).to_lowercase(),
                    f.manner,
                )),
                _ => None,
            }
        })
        .collect();
    let classes = d.classes.get_or_insert_with(BTreeMap::new);
    for (id, manner) in manners {
        classes
            .entry(ClassId::new(id).unwrap())
            .or_insert_with(|| ClassDraft {
                definition: Some(ClassDefinition::Canonical(vec![SoundPredicate::Manner(
                    manner,
                )])),
                memberships: BTreeMap::new(),
            });
    }
    for (id, predicate) in [
        ("canonical_consonants", SoundPredicate::Consonant),
        ("canonical_vowels", SoundPredicate::Vowel),
        ("canonical_cores", SoundPredicate::SyllabicCore),
    ] {
        classes
            .entry(ClassId::new(id).unwrap())
            .or_insert_with(|| ClassDraft {
                definition: Some(ClassDefinition::Canonical(vec![predicate])),
                memberships: BTreeMap::new(),
            });
    }
}
