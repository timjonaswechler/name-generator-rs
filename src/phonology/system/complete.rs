use super::*;
use crate::anatomy::production::ProductionAssessment;
use rand::seq::SliceRandom;

fn conflict(path: impl Into<String>, message: impl Into<String>) -> PhonologyError {
    PhonologyError::new(PhonologyErrorKind::Conflict, path, message)
}

fn validate_realization(
    r: &Realization,
    path: &str,
    a: &SpeakerAnatomy,
    pool: &PossibleSoundSet,
) -> Result<(), PhonologyError> {
    if r.segments.is_empty() {
        return Err(conflict(path, "empty realization"));
    }
    for segment in &r.segments {
        match pool.assessment(&segment.sound) {
            Some(ProductionAssessment::Possible) => (),
            Some(ProductionAssessment::Impossible(reasons)) => {
                return Err(conflict(
                    path,
                    format!("{} is anatomically impossible: {reasons:?}", segment.sound),
                ))
            }
            Some(ProductionAssessment::Unsupported(reasons)) => {
                return Err(PhonologyError::new(
                    PhonologyErrorKind::Unsupported,
                    path,
                    format!("{}: {reasons:?}", segment.sound),
                ))
            }
            None => {
                return Err(PhonologyError::new(
                    PhonologyErrorKind::Unsupported,
                    path,
                    format!("unknown catalogue sound {}", segment.sound),
                ))
            }
        }
        if !a.prosody.durations.contains(&segment.duration) {
            return Err(conflict(path, "unsupported anatomical duration"));
        }
    }
    Ok(())
}

fn referenced(d: &PhonologyDraft) -> BTreeSet<PhonemeId> {
    let mut ids: BTreeSet<_> = d.phonemes.keys().cloned().collect();
    if let Some(closed) = &d.phoneme_ids {
        ids.extend(closed.iter().cloned());
    }
    for c in d.contrasts.iter().flat_map(|m| m.values()) {
        if let Some(m) = &c.members {
            ids.extend(m.iter().cloned());
        }
    }
    for c in d.classes.iter().flat_map(|m| m.values()) {
        ids.extend(c.memberships.keys().cloned());
        if let Some(ClassDefinition::Members(m)) = &c.definition {
            ids.extend(m.iter().cloned());
        }
    }
    for req in &d.requirements {
        match req {
            InventoryRequirement::Realizes { phoneme, .. }
            | InventoryRequirement::Timing { phoneme, .. }
            | InventoryRequirement::Phoneme(phoneme) => {
                ids.insert(phoneme.clone());
            }
            _ => (),
        }
    }
    ids
}

fn feature(d: &PhonologyDraft, id: &FeatureId) -> Result<(), PhonologyError> {
    if d.features.contains_key(id) {
        Ok(())
    } else {
        Err(PhonologyError::new(
            PhonologyErrorKind::Unsupported,
            format!("features.{id}"),
            "custom feature value domain is not defined",
        ))
    }
}

fn validate_facts(
    d: &PhonologyDraft,
    a: &SpeakerAnatomy,
    pool: &PossibleSoundSet,
) -> Result<(), PhonologyError> {
    if let Some(ids) = &d.phoneme_ids {
        if ids.is_empty() {
            return Err(conflict("phoneme_ids", "explicitly empty inventory"));
        }
        if referenced(d).iter().any(|id| !ids.contains(id)) {
            return Err(conflict(
                "phoneme_ids",
                "reference lies outside the known complete inventory",
            ));
        }
    }
    for (id, def) in &d.features {
        if def.values.is_empty() || def.values.iter().any(|v| v.trim().is_empty()) {
            return Err(conflict(
                format!("features.{id}"),
                "feature domain must contain nonempty values",
            ));
        }
    }
    for (id, p) in &d.phonemes {
        let path = format!("phonemes.{id}");
        if let Some(r) = &p.canonical {
            validate_realization(r, &path, a, pool)?;
        }
        for r in p.additional_realizations.iter().flatten() {
            validate_realization(r, &path, a, pool)?;
        }
        for (f, value) in &p.features {
            feature(d, f)?;
            if let FeatureValue::Value(v) = value {
                if !d.features[f].values.contains(v) {
                    return Err(conflict(&path, "value outside feature domain"));
                }
            }
        }
    }
    for (id, c) in d.contrasts.iter().flat_map(|m| m.iter()) {
        feature(d, &c.feature)?;
        if d.features[&c.feature].values.len() < 2
            || c.members.as_ref().is_some_and(|m| m.len() < 2)
        {
            return Err(conflict(
                format!("contrasts.{id}"),
                "contrast needs at least two values and units",
            ));
        }
    }
    for c in d.classes.iter().flat_map(|m| m.values()) {
        if let Some(ClassDefinition::Feature { feature: f, value }) = &c.definition {
            feature(d, f)?;
            if !d.features[f].values.contains(value) {
                return Err(conflict("classes", "unknown feature value"));
            }
        }
    }
    Ok(())
}

fn canonical_member(
    r: &Realization,
    predicates: &[SoundPredicate],
    catalog: &SoundCatalog,
) -> bool {
    r.segments.len() == 1
        && catalog
            .get(&r.segments[0].sound)
            .is_some_and(|s| predicates.iter().all(|p| p.matches(s)))
}

fn member(
    def: &ClassDefinition,
    id: &PhonemeId,
    p: &PhonemeDraft,
    catalog: &SoundCatalog,
) -> Option<bool> {
    match def {
        ClassDefinition::Members(m) => Some(m.contains(id)),
        ClassDefinition::Canonical(predicates) => p
            .canonical
            .as_ref()
            .map(|r| canonical_member(r, predicates, catalog)),
        ClassDefinition::Feature { feature, value } => p
            .features
            .get(feature)
            .map(|v| *v == FeatureValue::Value(value.clone())),
    }
}

fn has_core(r: &Realization, voiced: bool, catalog: &SoundCatalog) -> bool {
    r.segments.iter().any(|seg| {
        catalog.get(&seg.sound).is_some_and(|s| {
            let voice = match s.features() {
                SoundFeatures::Consonant(f) => f.voicing,
                SoundFeatures::Vowel(f) => f.voicing,
            };
            s.can_be_nucleus() && (!voiced || voice == Voicing::Voiced)
        })
    })
}

// None means unresolved realization work in M4, not a biologically impossible nucleus.
fn nucleus(d: &PhonologyDraft, voiced: bool, catalog: &SoundCatalog) -> Option<bool> {
    let mut unknown = false;
    for p in d.phonemes.values() {
        if p.canonical
            .as_ref()
            .is_some_and(|r| has_core(r, voiced, catalog))
            || p.additional_realizations
                .iter()
                .flatten()
                .any(|r| has_core(r, voiced, catalog))
        {
            return Some(true);
        }
        unknown |= p.canonical.is_none() || p.additional_realizations.is_none();
    }
    if unknown {
        None
    } else {
        Some(false)
    }
}

fn constraint_error(
    d: &PhonologyDraft,
    catalog: &SoundCatalog,
    sealed: bool,
) -> Option<PhonologyError> {
    for (contrast_id, c) in d.contrasts.iter().flat_map(|m| m.iter()) {
        let ids: Vec<_> = c
            .members
            .as_ref()
            .map(|m| m.iter().collect())
            .unwrap_or_else(|| d.phonemes.keys().collect());
        let mut values = BTreeSet::new();
        let mut unknown = false;
        for id in ids {
            match d.phonemes[id].features.get(&c.feature) {
                Some(FeatureValue::Value(v)) => {
                    values.insert(v);
                }
                Some(FeatureValue::NotApplicable) if c.members.is_some() => {
                    return Some(conflict(
                        format!("contrasts.{contrast_id}"),
                        format!("{} does not participate in feature {}", id, c.feature),
                    ))
                }
                Some(FeatureValue::NotApplicable) => (),
                None => unknown = true,
            }
        }
        if !unknown && values.len() < 2 && (sealed || c.members.is_some()) {
            return Some(conflict(
                format!("contrasts.{contrast_id}"),
                format!("scope does not distinguish two values of {}", c.feature),
            ));
        }
    }
    for (class_id, c) in d.classes.iter().flat_map(|m| m.iter()) {
        if let Some(def) = &c.definition {
            for (id, expected) in &c.memberships {
                if member(def, id, &d.phonemes[id], catalog)
                    .is_some_and(|actual| actual != *expected)
                {
                    return Some(conflict(
                        format!("classes.{class_id}.memberships.{id}"),
                        "membership fact contradicts the class definition and phoneme data",
                    ));
                }
            }
        }
    }
    for req in &d.requirements {
        match req {
            InventoryRequirement::Nucleus
                if sealed && nucleus(d, false, catalog) == Some(false) =>
            {
                return Some(conflict(
                    "requirements.nucleus",
                    "closed realizations contain no syllabic core",
                ))
            }
            InventoryRequirement::VoicedNucleus
                if sealed && nucleus(d, true, catalog) == Some(false) =>
            {
                return Some(conflict(
                    "requirements.voiced_nucleus",
                    "closed realizations contain no voiced syllabic core",
                ))
            }
            InventoryRequirement::Timing { phoneme, allowed } => {
                let p = &d.phonemes[phoneme];
                if allowed.is_empty()
                    || (p.canonical.is_some()
                        && p.additional_realizations.is_some()
                        && !p
                            .canonical
                            .iter()
                            .chain(p.additional_realizations.iter().flatten())
                            .any(|r| r.segments.iter().any(|s| allowed.contains(&s.duration))))
                {
                    return Some(conflict(
                        format!("requirements.timing.{phoneme}"),
                        "closed realizations contain no licensed duration",
                    ));
                }
            }
            InventoryRequirement::Realizes { phoneme, role } => {
                let p = &d.phonemes[phoneme];
                if role_support(
                    p.canonical.as_ref(),
                    p.additional_realizations.as_deref(),
                    *role,
                    catalog,
                ) == RealizationSupport::Unavailable
                {
                    return Some(conflict(
                        format!("requirements.realizes.{phoneme}"),
                        format!("closed realizations cannot serve {role:?}"),
                    ));
                }
            }
            InventoryRequirement::NonEmptyClass(id) => {
                if let Some(def) = d
                    .classes
                    .as_ref()
                    .and_then(|cs| cs.get(id))
                    .and_then(|c| c.definition.as_ref())
                {
                    if (sealed || matches!(def, ClassDefinition::Members(_)))
                        && d.phonemes
                            .iter()
                            .all(|(id, p)| member(def, id, p, catalog) == Some(false))
                    {
                        return Some(conflict(
                            format!("classes.{id}"),
                            "required class has no members",
                        ));
                    }
                }
            }
            _ => (),
        }
    }
    None
}

fn consistent(d: &PhonologyDraft, catalog: &SoundCatalog, sealed: bool) -> bool {
    constraint_error(d, catalog, sealed).is_none()
}

#[derive(Clone)]
enum Variable {
    Canonical(PhonemeId),
    Feature(PhonemeId, FeatureId),
}
#[derive(Clone)]
enum Value {
    Canonical(Realization),
    Feature(FeatureValue),
}
fn set(d: &mut PhonologyDraft, var: &Variable, value: Option<&Value>) {
    match (var, value) {
        (Variable::Canonical(id), Some(Value::Canonical(v))) => {
            d.phonemes.get_mut(id).unwrap().canonical = Some(v.clone())
        }
        (Variable::Canonical(id), None) => d.phonemes.get_mut(id).unwrap().canonical = None,
        (Variable::Feature(id, f), Some(Value::Feature(v))) => {
            d.phonemes
                .get_mut(id)
                .unwrap()
                .features
                .insert(f.clone(), v.clone());
        }
        (Variable::Feature(id, f), None) => {
            d.phonemes.get_mut(id).unwrap().features.remove(f);
        }
        _ => unreachable!(),
    }
}

fn solve<R: Rng + ?Sized>(
    d: &mut PhonologyDraft,
    catalog: &SoundCatalog,
    physical: &[Realization],
    durations: &[Duration],
    rng: &mut R,
    options: CompletionOptions,
) -> Result<(), PhonologyError> {
    let mut variables = vec![];
    for (id, p) in &d.phonemes {
        if p.canonical.is_none() {
            variables.push(Variable::Canonical(id.clone()));
        }
        for f in d.features.keys() {
            if !p.features.contains_key(f) {
                variables.push(Variable::Feature(id.clone(), f.clone()));
            }
        }
    }
    let mut stack: Vec<Vec<Value>> = vec![];
    let mut depth = 0;
    let mut visited = 0;
    loop {
        if depth == variables.len() {
            if consistent(d, catalog, true) {
                return Ok(());
            }
            if depth == 0 {
                break;
            }
            depth -= 1;
            set(d, &variables[depth], None);
            continue;
        }
        if stack.len() == depth {
            let domain: Vec<_> = match &variables[depth] {
                Variable::Canonical(id) => {
                    let requirements: Vec<_> = d
                        .requirements
                        .iter()
                        .filter_map(|r| match r {
                            InventoryRequirement::Timing { phoneme, allowed } if phoneme == id => {
                                Some(allowed)
                            }
                            _ => None,
                        })
                        .collect();
                    if requirements.is_empty() {
                        physical.iter().cloned().map(Value::Canonical).collect()
                    } else {
                        physical
                            .iter()
                            .flat_map(|r| {
                                durations
                                    .iter()
                                    .filter(|t| requirements.iter().all(|set| set.contains(t)))
                                    .map(|t| {
                                        let mut r = r.clone();
                                        r.segments[0].duration = *t;
                                        Value::Canonical(r)
                                    })
                            })
                            .collect()
                    }
                }
                Variable::Feature(_, f) => std::iter::once(FeatureValue::NotApplicable)
                    .chain(
                        d.features[f]
                            .values
                            .iter()
                            .cloned()
                            .map(FeatureValue::Value),
                    )
                    .map(Value::Feature)
                    .collect(),
            };
            let mut candidates = vec![];
            for value in domain {
                if options.search_budget.is_some_and(|n| visited >= n) {
                    return Err(PhonologyError::new(
                        PhonologyErrorKind::SearchExhausted,
                        "completion",
                        "assignment search budget exhausted",
                    ));
                }
                visited += 1;
                set(d, &variables[depth], Some(&value));
                if consistent(d, catalog, true) {
                    candidates.push(value);
                }
            }
            set(d, &variables[depth], None);
            if candidates.len() > 1 {
                candidates.shuffle(rng);
            }
            stack.push(candidates);
        }
        if let Some(value) = stack[depth].pop() {
            set(d, &variables[depth], Some(&value));
            depth += 1;
        } else {
            stack.pop();
            if depth == 0 {
                break;
            }
            depth -= 1;
            set(d, &variables[depth], None);
        }
    }
    let kind = if d.phoneme_ids.is_some() {
        PhonologyErrorKind::NoCompletion
    } else {
        PhonologyErrorKind::SearchExhausted
    };
    Err(PhonologyError::new(
        kind,
        "completion",
        "no assignment for this inventory; open inventory alternatives are not proven impossible",
    ))
}

pub(super) fn complete<R: Rng + ?Sized>(
    mut d: PhonologyDraft,
    anatomy: &SpeakerAnatomy,
    catalog: &SoundCatalog,
    rng: &mut R,
    options: CompletionOptions,
) -> Result<PhonemeInventory, PhonologyError> {
    let source = d.clone();
    let possible = PossibleSoundSet::derive(catalog, anatomy).map_err(|e| {
        PhonologyError::new(PhonologyErrorKind::InvalidAnatomy, "anatomy", e.to_string())
    })?;
    validate_facts(&d, anatomy, &possible)?;
    for id in referenced(&d) {
        d.phonemes.entry(id).or_default();
    }
    let default_classes = d.classes.is_none();
    for req in &d.requirements {
        if let InventoryRequirement::NonEmptyClass(id) = req {
            if !default_classes && !d.classes.as_ref().unwrap().contains_key(id) {
                return Err(conflict(
                    format!("classes.{id}"),
                    "requirement outside the known complete class set",
                ));
            }
            d.classes
                .get_or_insert_with(BTreeMap::new)
                .entry(id.clone())
                .or_default();
        }
    }
    // Open inventories can gain members, but cannot repair contradictory fixed facts.
    if let Some(error) = constraint_error(&d, catalog, d.phoneme_ids.is_some()) {
        return Err(error);
    }
    let duration = if anatomy.prosody.durations.contains(&Duration::Normal) {
        Duration::Normal
    } else {
        *anatomy
            .prosody
            .durations
            .first()
            .ok_or_else(|| conflict("anatomy", "no segment duration"))?
    };
    let physical: Vec<_> = possible
        .possible_ids()
        .map(|id| Realization {
            segments: vec![Segment::new(id.clone(), duration)],
        })
        .collect();
    if physical.is_empty()
        && (d.phonemes.is_empty() || d.phonemes.values().any(|p| p.canonical.is_none()))
    {
        let unassessed = catalog.iter().any(|s| {
            matches!(
                possible.assessment(s.id()),
                Some(ProductionAssessment::Unsupported(_))
            )
        });
        return Err(PhonologyError::new(
            if unassessed {
                PhonologyErrorKind::Unsupported
            } else {
                PhonologyErrorKind::NoCompletion
            },
            "catalog",
            "no supported physical candidates in this bounded catalogue/anatomy model",
        ));
    }
    if d.phoneme_ids.is_none() {
        sample::extend_inventory(&mut d, catalog, &physical, rng);
        let missing_scopes: Vec<_> = d
            .contrasts
            .iter()
            .flat_map(|cs| cs.values())
            .filter(|c| c.members.is_none())
            .map(|c| c.feature.clone())
            .collect();
        for feature in missing_scopes {
            let known: BTreeSet<_> = d
                .phonemes
                .values()
                .filter_map(|p| match p.features.get(&feature) {
                    Some(FeatureValue::Value(v)) => Some(v),
                    _ => None,
                })
                .collect();
            // Existing unknown assignments may be indirectly constrained by classes.
            let needed = 2usize.saturating_sub(known.len().min(2));
            for _ in 0..needed {
                sample::add_unknown(&mut d);
            }
        }
        // Fresh witnesses stay free of existing units' potentially conflicting facts.
        let needed = d
            .requirements
            .iter()
            .filter(|req| {
                let InventoryRequirement::NonEmptyClass(id) = req else {
                    return false;
                };
                d.classes
                    .as_ref()
                    .and_then(|cs| cs.get(id))
                    .is_some_and(|class| {
                        if let Some(def) = &class.definition {
                            d.phonemes
                                .iter()
                                .all(|(id, p)| member(def, id, p, catalog) != Some(true))
                        } else {
                            // Excluded known members do not close an open inventory.
                            d.phonemes
                                .keys()
                                .all(|id| class.memberships.get(id) == Some(&false))
                        }
                    })
            })
            .count();
        for _ in 0..needed {
            sample::add_unknown(&mut d);
        }
    }
    let all_ids: BTreeSet<_> = d.phonemes.keys().cloned().collect();
    for (id, class) in d.classes.get_or_insert_with(BTreeMap::new).iter_mut() {
        if class.definition.is_none() {
            let mut members: BTreeSet<_> = class
                .memberships
                .iter()
                .filter_map(|(id, yes)| yes.then_some(id.clone()))
                .collect();
            let mut unknown: Vec<_> = all_ids
                .iter()
                .filter(|id| !class.memberships.contains_key(*id))
                .cloned()
                .collect();
            if unknown.len() > 1 {
                unknown.shuffle(rng);
            }
            let required = d
                .requirements
                .iter()
                .any(|r| *r == InventoryRequirement::NonEmptyClass(id.clone()));
            let min = usize::from(required && members.is_empty());
            if min > unknown.len() {
                return Err(conflict(
                    format!("classes.{id}"),
                    "required class is explicitly empty",
                ));
            }
            let count = sample::count(min, unknown.len(), rng);
            members.extend(unknown.into_iter().take(count));
            class.definition = Some(ClassDefinition::Members(members));
        }
    }
    solve(
        &mut d,
        catalog,
        &physical,
        &anatomy.prosody.durations,
        rng,
        options,
    )?;
    if d.phonemes.is_empty() {
        return Err(conflict("phonemes", "empty inventory"));
    }
    if d.contrasts.is_none() {
        sample::describe_contrasts(&mut d, catalog, rng);
    }
    if default_classes {
        sample::describe_classes(&mut d, catalog);
    }
    validate_facts(&d, anatomy, &possible)?;
    if let Some(error) = constraint_error(&d, catalog, true) {
        return Err(error);
    }
    let mut classes = BTreeMap::new();
    for (id, c) in d.classes.as_ref().unwrap() {
        let def = c.definition.as_ref().unwrap();
        let members = d
            .phonemes
            .iter()
            .filter_map(|(id, p)| (member(def, id, p, catalog) == Some(true)).then_some(id.clone()))
            .collect();
        classes.insert(
            id.clone(),
            SoundClass {
                definition: def.clone(),
                members,
            },
        );
    }
    let mut contrasts = BTreeMap::new();
    for (id, c) in d.contrasts.as_ref().unwrap() {
        let members = c.members.clone().unwrap_or_else(|| {
            d.phonemes
                .iter()
                .filter_map(|(id, p)| {
                    matches!(p.features.get(&c.feature), Some(FeatureValue::Value(_)))
                        .then_some(id.clone())
                })
                .collect()
        });
        contrasts.insert(
            id.clone(),
            Contrast {
                feature: c.feature.clone(),
                members,
            },
        );
    }
    let mut dependencies = vec![
        InventoryDependency::Phonotactics,
        InventoryDependency::RealizationRules,
        InventoryDependency::Prosody,
        InventoryDependency::Orthography,
    ];
    for (voiced, dep) in [
        (false, InventoryDependency::Nucleus),
        (true, InventoryDependency::VoicedNucleus),
    ] {
        if nucleus(&d, voiced, catalog) != Some(true) {
            dependencies.push(dep);
        }
    }
    for req in &d.requirements {
        if let InventoryRequirement::Realizes { phoneme, role } = req {
            let p = &d.phonemes[phoneme];
            if role_support(
                p.canonical.as_ref(),
                p.additional_realizations.as_deref(),
                *role,
                catalog,
            ) == RealizationSupport::Unresolved
            {
                dependencies.push(InventoryDependency::Realization {
                    phoneme: phoneme.clone(),
                    role: *role,
                });
            }
        }
    }
    let records: Vec<_> = d.phonemes.iter().collect();
    for (i, (left, p)) in records.iter().enumerate() {
        for (right, q) in &records[i + 1..] {
            if p.canonical == q.canonical {
                dependencies.push(InventoryDependency::SharedCanonical {
                    left: (*left).clone(),
                    right: (*right).clone(),
                });
            }
        }
    }
    let id = d.id.unwrap_or_else(|| {
        PhonologyId::new(format!("language_{:032x}", rng.gen::<u128>())).unwrap()
    });
    Ok(PhonemeInventory {
        id,
        phonemes: d
            .phonemes
            .into_iter()
            .map(|(id, p)| {
                (
                    id,
                    Phoneme {
                        canonical: p.canonical.unwrap(),
                        additional_realizations: p.additional_realizations,
                        features: p.features,
                    },
                )
            })
            .collect(),
        features: d.features,
        contrasts,
        classes,
        requirements: d.requirements,
        dependencies,
        possible,
        catalog: catalog.clone(),
        anatomy: anatomy.clone(),
        source,
    })
}
