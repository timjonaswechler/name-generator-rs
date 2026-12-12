use super::*;
use crate::anatomy::production::ProductionAssessment;
use crate::prosody::{PitchLevel, WordEdge};
use rand::seq::SliceRandom;

pub(super) fn table<T>(
    t: &PhonemeTable<T>,
    i: &PhonemeInventory,
    path: &str,
) -> Result<(), ProfileError> {
    let ids: BTreeSet<_> = i.phonemes().keys().cloned().collect();
    if t.entries.keys().any(|id| !ids.contains(id))
        || t.ids.as_ref().is_some_and(|known| known != &ids)
    {
        return Err(conflict(
            path,
            "property table conflicts with the known phoneme domain",
        ));
    }
    Ok(())
}
pub(super) fn validate_output(r: &Realization, i: &PhonemeInventory) -> Result<(), ProfileError> {
    if r.segments.is_empty() {
        return Err(conflict("realizations", "empty physical output"));
    }
    for s in &r.segments {
        match i.physical_pool().assessment(&s.sound) {
            Some(ProductionAssessment::Possible) => (),
            Some(ProductionAssessment::Impossible(_)) => {
                return Err(conflict(
                    "realizations",
                    format!("{} is anatomically impossible", s.sound),
                ))
            }
            _ => {
                return Err(unsupported(
                    "realizations",
                    format!("{} has no supported physical assessment", s.sound),
                ))
            }
        }
        if !i.anatomy().prosody.durations.contains(&s.duration) {
            return Err(conflict(
                "realizations.duration",
                "duration unavailable to supplied anatomy",
            ));
        }
    }
    Ok(())
}
fn supported_tones(ts: &[Tone], a: &SpeakerAnatomy) -> Result<(), ProfileError> {
    for (n, t) in ts.iter().enumerate() {
        if ts[..n].contains(t) {
            return Err(conflict("tone.inventory", "duplicate tone"));
        }
        if !a.larynx.voicing.voiced
            || t.contour
                .levels()
                .iter()
                .any(|p| !a.prosody.pitch_levels.contains(p))
            || (t.contour.levels().len() > 1 && !a.prosody.can_contour_tones)
            || (t.register != crate::prosody::ToneRegister::Normal && !a.prosody.can_shift_register)
        {
            return Err(conflict("tone", "tone unavailable to supplied anatomy"));
        }
    }
    Ok(())
}
fn subsets<T: Clone>(values: &[T]) -> Vec<Vec<T>> {
    let mut result = vec![vec![]];
    for value in values {
        let more: Vec<_> = result
            .iter()
            .map(|r| {
                let mut r = r.clone();
                r.push(value.clone());
                r
            })
            .collect();
        result.extend(more);
    }
    result
}
#[derive(Clone)]
struct Policy {
    durations: BTreeSet<Duration>,
    stress: StressRule,
    tone: ToneRules,
}
fn policies<R: Rng + ?Sized>(
    d: &LanguageDescription,
    i: &PhonemeInventory,
    rng: &mut R,
) -> Result<Vec<Policy>, ProfileError> {
    let a = i.anatomy();
    let durations = if i
        .phonemes()
        .keys()
        .all(|id| d.timing.entries.contains_key(id))
    {
        vec![BTreeSet::new()]
    } else {
        let values: Vec<_> = a
            .prosody
            .durations
            .iter()
            .copied()
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect();
        subsets(&values)
            .into_iter()
            .filter(|v| !v.is_empty())
            .map(|v| v.into_iter().collect())
            .collect()
    };
    let stresses = if let Some(s) = &d.stress {
        vec![s.clone()]
    } else if !a.prosody.can_stress {
        vec![StressRule::None]
    } else {
        vec![
            StressRule::None,
            StressRule::Fixed {
                edge: WordEdge::Start,
                offset: 0,
                allow_secondary: false,
            },
            StressRule::Fixed {
                edge: WordEdge::End,
                offset: 0,
                allow_secondary: false,
            },
            StressRule::Lexical {
                require_primary: true,
                allow_secondary: false,
            },
            StressRule::Lexical {
                require_primary: false,
                allow_secondary: true,
            },
        ]
    };
    if d.stress
        .as_ref()
        .is_some_and(|s| s.enabled() && !a.prosody.can_stress)
    {
        return Err(conflict("stress", "stress unavailable to supplied anatomy"));
    }
    if let Some(ts) = &d.tone.inventory {
        supported_tones(ts, a)?;
    }
    let inventories = if let Some(ts) = &d.tone.inventory {
        vec![ts.clone()]
    } else {
        let values: Vec<_> = a
            .prosody
            .pitch_levels
            .iter()
            .copied()
            .collect::<BTreeSet<PitchLevel>>()
            .into_iter()
            .filter(|_| a.larynx.voicing.voiced)
            .map(Tone::level)
            .collect();
        let required: Vec<_> = d
            .spelling
            .prosody
            .tones
            .iter()
            .map(|s| s.tone.clone())
            .collect();
        supported_tones(&required, a)?;
        subsets(&values)
            .into_iter()
            .map(|mut ts| {
                for t in &required {
                    if !ts.contains(t) {
                        ts.push(t.clone());
                    }
                }
                ts
            })
            .collect()
    };
    let mut tones = vec![];
    for ts in inventories {
        for presence in [Presence::Forbidden, Presence::Optional, Presence::Required] {
            if d.tone.presence.is_some_and(|p| p != presence)
                || (presence == Presence::Forbidden) != ts.is_empty()
            {
                continue;
            }
            if !d
                .spelling
                .prosody
                .tones
                .iter()
                .all(|s| ts.contains(&s.tone))
            {
                continue;
            }
            let t = ToneRules {
                presence,
                inventory: ts.clone(),
            };
            if !tones.contains(&t) {
                tones.push(t);
            }
        }
    }
    if tones.is_empty() {
        return Err(conflict(
            "tone",
            "tone presence and known inventory/markings are incompatible",
        ));
    }
    let mut result = vec![];
    for tone in &tones {
        let rules = d.realizations.clone().unwrap_or_else(|| bridges(i, tone));
        let mut seen = vec![];
        for ds in &durations {
            let effective = timing_rules(d, i, &rules, ds);
            if seen.contains(&effective) {
                continue;
            }
            seen.push(effective);
            for stress in &stresses {
                result.push(Policy {
                    durations: ds.clone(),
                    stress: stress.clone(),
                    tone: tone.clone(),
                });
            }
        }
    }
    if result.len() > 1 {
        result.shuffle(rng);
    }
    Ok(result)
}
fn known_references(d: &LanguageDescription) -> Vec<InventoryRequirement> {
    let mut ids: BTreeSet<_> = d
        .timing
        .entries
        .keys()
        .chain(d.notation.entries.keys())
        .chain(d.spelling.mappings.entries.keys())
        .cloned()
        .collect();
    for set in [&d.timing.ids, &d.notation.ids, &d.spelling.mappings.ids]
        .into_iter()
        .flatten()
    {
        ids.extend(set.iter().cloned());
    }
    let mut take = |s: &Selector| {
        if let Selector::Phoneme(id) = s {
            ids.insert(id.clone());
        }
    };
    for r in d.realizations.iter().flatten() {
        take(&r.target);
        for n in [&r.previous, &r.next] {
            if let Neighbor::Matches(s) = n {
                take(s);
            }
        }
    }
    for e in &d.contrast_evidence {
        ids.insert(e.left.clone());
        ids.insert(e.right.clone());
        for s in &e.frame.syllables {
            ids.extend(s.segments().map(|u| u.phoneme.phoneme.clone()));
        }
    }
    let mut result = d.phonotactics.references();
    result.extend(ids.into_iter().map(InventoryRequirement::Phoneme));
    result
}
fn bridges(i: &PhonemeInventory, tone: &ToneRules) -> Vec<RealizationRule> {
    let mut rules = vec![];
    for (id, p) in i.phonemes() {
        let works = |r: &Realization| {
            super::realize::supports_core(i, r, tone.presence == Presence::Required)
        };
        if !works(p.canonical()) {
            let outputs: Vec<_> = p
                .additional_realizations()
                .into_iter()
                .flatten()
                .filter(|r| works(r))
                .cloned()
                .collect();
            if !outputs.is_empty() {
                rules.push(RealizationRule {
                    target: Selector::Phoneme(id.clone()),
                    role: Some(Role::Nucleus),
                    previous: Neighbor::Any,
                    next: Neighbor::Any,
                    domain: ContextDomain::Word,
                    anchor: Anchor::Anywhere,
                    outputs,
                });
            }
        }
    }
    rules
}
fn timing_rules(
    d: &LanguageDescription,
    i: &PhonemeInventory,
    realizations: &[RealizationRule],
    durations: &BTreeSet<Duration>,
) -> BTreeMap<PhonemeId, TimingRule> {
    let mut timing = BTreeMap::new();
    for (id, p) in i.phonemes() {
        let rule = if let Some(rule) = d.timing.entries.get(id) {
            rule.clone()
        } else if std::iter::once(p.canonical())
            .chain(p.additional_realizations().into_iter().flatten())
            .chain(
                realizations
                    .iter()
                    .filter(|r| realize::select(&r.target, i).is_ok_and(|set| set.contains(id)))
                    .flat_map(|r| &r.outputs),
            )
            .any(|r| r.segments.len() != 1)
        {
            TimingRule::Reference
        } else {
            let mut allowed = durations.clone();
            if let Some(rs) = p.additional_realizations() {
                let known: BTreeSet<_> = std::iter::once(p.canonical())
                    .chain(rs)
                    .filter(|r| r.segments.len() == 1)
                    .map(|r| r.segments[0].duration)
                    .collect();
                allowed = allowed.intersection(&known).copied().collect();
                // The global generated hypothesis cannot invalidate a closed unit.
                if allowed.is_empty() {
                    allowed = known;
                }
            }
            TimingRule::Scalar {
                allowed,
                carrier: None,
            }
        };

        timing.insert(id.clone(), rule);
    }
    timing
}
fn compile(
    d: &LanguageDescription,
    i: &PhonemeInventory,
    policy: &Policy,
) -> Result<Arc<Plan>, ProfileError> {
    table(&d.timing, i, "timing")?;
    table(&d.notation, i, "notation")?;
    table(&d.spelling.mappings, i, "spelling")?;
    let realizations = d
        .realizations
        .clone()
        .unwrap_or_else(|| bridges(i, &policy.tone));
    for r in &realizations {
        if r.outputs.is_empty() {
            return Err(conflict(
                "realizations.outputs",
                "explicitly empty output set",
            ));
        }
        let targets = realize::select(&r.target, i)?;
        for n in [&r.previous, &r.next] {
            if let Neighbor::Matches(s) = n {
                realize::select(s, i)?;
            }
        }
        for output in &r.outputs {
            validate_output(output, i)?;
            for id in &targets {
                let p = &i.phonemes()[id];
                if p.additional_realizations()
                    .is_some_and(|rs| output != p.canonical() && !rs.contains(output))
                {
                    return Err(conflict(
                        "realizations.outputs",
                        format!("output is outside the known closed realizations of {id}"),
                    ));
                }
            }
        }
    }
    let timing = timing_rules(d, i, &realizations, &policy.durations);
    for (id, rule) in &timing {
        let p = &i.phonemes()[id];
        if let TimingRule::Scalar { allowed, carrier } = rule {
            if allowed.is_empty() {
                return Err(conflict(
                    "timing",
                    "explicitly empty scalar duration license",
                ));
            }
            if allowed
                .iter()
                .any(|t| !i.anatomy().prosody.durations.contains(t))
            {
                return Err(conflict(
                    "timing",
                    "licensed duration unavailable to anatomy",
                ));
            }
            for r in std::iter::once(p.canonical())
                .chain(p.additional_realizations().into_iter().flatten())
                .chain(
                    realizations
                        .iter()
                        .filter(|r| realize::select(&r.target, i).is_ok_and(|set| set.contains(id)))
                        .flat_map(|r| &r.outputs),
                )
            {
                if carrier.is_some_and(|n| n >= r.segments.len()) {
                    return Err(conflict(
                        "timing.carrier",
                        "carrier outside a declared output",
                    ));
                }
                if r.segments.len() > 1 && carrier.is_none() {
                    return Err(unsupported(
                        "timing.carrier",
                        "scalar duration on multi-segment output needs an explicit carrier",
                    ));
                }
            }
        }
    }
    let notation = spelling::notation(d, i, &timing)?;
    let spelling = spelling::compile(&d.spelling, i, &timing, &policy.stress, &policy.tone)?;
    Ok(Arc::new(Plan {
        inventory: i.clone(),
        realizations,
        timing,
        stress: policy.stress.clone(),
        tone: policy.tone.clone(),
        notation,
        spelling,
        lengths: LengthProfile::complete(&d.lengths)?,
    }))
}
pub(super) fn minimum(rule: &StressRule) -> Result<usize, ProfileError> {
    if let StressRule::Fixed { offset, .. } = rule {
        offset
            .checked_add(1)
            .ok_or_else(|| conflict("stress.offset", "fixed position cannot be represented"))
    } else {
        Ok(1)
    }
}
fn evidence(
    rules: &PhonotacticRules,
    plan: &Arc<Plan>,
    d: &LanguageDescription,
    witness: &PronouncedWord,
) -> Result<(), ProfileError> {
    for e in &d.contrast_evidence {
        if !realize::contrast(rules, plan, e)? {
            return Err(conflict(
                "contrast_evidence",
                "frame does not establish a supported physical distinction",
            ));
        }
    }
    for dependency in plan.inventory.dependencies() {
        if let InventoryDependency::SharedCanonical { left, right } = dependency {
            if d.contrast_evidence.iter().any(|e| {
                (&e.left == left && &e.right == right) || (&e.left == right && &e.right == left)
            }) {
                continue;
            }
            let e = ContrastEvidence {
                left: left.clone(),
                right: right.clone(),
                frame: witness.to_description(),
            };
            let reverse = ContrastEvidence {
                left: right.clone(),
                right: left.clone(),
                frame: witness.to_description(),
            };
            if !realize::contrast(rules, plan, &e)? && !realize::contrast(rules, plan, &reverse)? {
                return Err(unsupported("contrast_evidence","shared canonical phonemes need a supported distinguishing frame; spelling is not contrast evidence"));
            }
        }
    }
    Ok(())
}
pub(super) fn complete<R: Rng + ?Sized>(
    d: LanguageDescription,
    a: &SpeakerAnatomy,
    catalog: &SoundCatalog,
    rng: &mut R,
    options: ProfileOptions,
) -> Result<CompletedLanguage, ProfileError> {
    LengthProfile::complete(&d.lengths)?;
    let mut phonology = d.phonology.clone();
    for (id, rule) in &d.timing.entries {
        if let TimingRule::Scalar { allowed, .. } = rule {
            if allowed.is_empty() || allowed.iter().any(|t| !a.prosody.durations.contains(t)) {
                return Err(conflict(
                    "timing",
                    "empty or anatomically unsupported duration license",
                ));
            }
            let requirement = InventoryRequirement::Timing {
                phoneme: id.clone(),
                allowed: allowed.clone(),
            };
            if !phonology.requirements.contains(&requirement) {
                phonology.requirements.push(requirement);
            }
        }
    }
    for ids in [&d.timing.ids, &d.notation.ids, &d.spelling.mappings.ids]
        .into_iter()
        .flatten()
    {
        if phonology
            .phoneme_ids
            .as_ref()
            .is_some_and(|known| known != ids)
        {
            return Err(conflict(
                "phoneme_ids",
                "complete property domains disagree",
            ));
        }
        phonology.phoneme_ids = Some(ids.clone());
    }
    for r in known_references(&d) {
        if !phonology.requirements.contains(&r) {
            phonology.requirements.push(r);
        }
    }
    if d.tone.presence == Some(Presence::Required)
        && !phonology
            .requirements
            .contains(&InventoryRequirement::VoicedNucleus)
    {
        phonology
            .requirements
            .push(InventoryRequirement::VoicedNucleus);
    }
    let inventory = phonology.complete_with_rng(a, catalog, rng, options.inventory_options)?;
    complete_inventory(d, inventory, rng, options)
}
pub(super) fn complete_inventory<R: Rng + ?Sized>(
    d: LanguageDescription,
    inventory: PhonemeInventory,
    rng: &mut R,
    options: ProfileOptions,
) -> Result<CompletedLanguage, ProfileError> {
    let catalog = inventory.catalog();
    if !inventory
        .physical_pool()
        .possible_ids()
        .any(|id| catalog.get(id).is_some_and(|s| s.can_be_nucleus()))
    {
        let kind = if catalog.iter().any(|s| {
            s.can_be_nucleus()
                && matches!(
                    inventory.physical_pool().assessment(s.id()),
                    Some(ProductionAssessment::Unsupported(_))
                )
        }) {
            ProfileErrorKind::Unsupported
        } else {
            ProfileErrorKind::NoCompletion
        };
        return Err(error(
            kind,
            "profile.nucleus",
            "no supported physical syllabic core in this bounded catalogue/anatomy model",
        ));
    }
    let policies = policies(&d, &inventory, rng)?;
    let mut budget = crate::phonotactics::Budget {
        limit: options.search_budget,
        used: 0,
    };
    let mut last = None;
    for policy in policies {
        budget.step("profile.policies")?;
        // Static M4 facts must be diagnosed before M3 search can obscure them.
        let _ = compile(&d, &inventory, &policy)?;
        let mut winning = None;
        let mut check = |rules: &PhonotacticRules,
                         i: &PhonemeInventory,
                         budget: &mut crate::phonotactics::Budget|
         -> Result<PhonemicWord, PhonotacticError> {
            let plan = compile(&d, i, &policy)?;
            let monitor = realize::Monitor {
                plan: &plan,
                minimum: minimum(&plan.stress)?,
                goal: None,
            };
            let basic = lengths::BasicMonitor {
                inner: monitor,
                allowed: plan.lengths.allowed(),
            };
            let witness =
                crate::phonotactics::find_observed(rules, i, WordQuery::Any, budget, &basic)?;
            let word = realize::word(
                plan.clone(),
                WordDescription {
                    syllables: witness.syllables().to_vec(),
                    prosody: None,
                    outputs: None,
                },
                &mut realize::First,
            )?;
            evidence(rules, &plan, &d, &word)?;
            let mut capabilities = vec![];
            for requirement in i.requirements() {
                let goal = match requirement {
                    InventoryRequirement::VoicedNucleus => realize::Goal::Voice,
                    InventoryRequirement::Realizes { phoneme, role } => realize::Goal::Role {
                        phoneme: phoneme.clone(),
                        role: *role,
                    },
                    _ => continue,
                };
                if goal.word(&plan, &word) {
                    capabilities.push(word.clone());
                    continue;
                }
                let monitor = realize::Monitor {
                    plan: &plan,
                    minimum: minimum(&plan.stress)?,
                    goal: Some(goal.clone()),
                };
                let witness =
                    crate::phonotactics::find_observed(rules, i, WordQuery::Any, budget, &monitor)?;
                capabilities.push(realize::word_with_goal(
                    plan.clone(),
                    WordDescription {
                        syllables: witness.syllables().to_vec(),
                        ..Default::default()
                    },
                    &mut realize::First,
                    Some(&goal),
                )?);
            }
            winning = Some((plan, word, capabilities));
            Ok(witness)
        };
        let result = d.phonotactics.clone().complete_checked(
            inventory.clone(),
            rng,
            PhonotacticOptions {
                search_budget: options.search_budget,
                inventory_options: options.inventory_options,
            },
            &mut budget,
            &mut check,
        );
        match result {
            Ok(model) => {
                let (plan, witness, capability_witnesses) = winning.expect("accepted M4 witness");
                return Ok(CompletedLanguage {
                    model,
                    plan,
                    witness,
                    capability_witnesses,
                    source: d,
                });
            }
            Err(e) => {
                let exhausted = budget.limit.is_some_and(|n| budget.used >= n);
                last = Some(ProfileError::from(e));
                if exhausted {
                    return Err(last.unwrap());
                }
            }
        }
    }
    let mut last = last.unwrap_or_else(|| {
        error(
            ProfileErrorKind::NoCompletion,
            "profile",
            "no supported policy",
        )
    });
    if (d.stress.is_none()
        || d.tone.presence.is_none()
        || d.tone.inventory.is_none()
        || d.realizations.is_none())
        && last.kind == ProfileErrorKind::NoCompletion
    {
        last.kind = ProfileErrorKind::SearchExhausted;
        last.message
            .push_str("; supported M4 policies exhausted, other completions are not disproved");
    }
    Err(last)
}
pub(super) fn snapshot(p: &CompletedLanguage) -> LanguageDescription {
    let table = |entries: BTreeMap<PhonemeId, String>| PhonemeTable {
        ids: Some(entries.keys().cloned().collect()),
        entries,
    };
    LanguageDescription {
        phonology: p.inventory().to_draft(),
        phonotactics: p.model.rules().to_draft(),
        realizations: Some(p.plan.realizations.clone()),
        timing: PhonemeTable {
            ids: Some(p.plan.timing.keys().cloned().collect()),
            entries: p.plan.timing.clone(),
        },
        stress: Some(p.plan.stress.clone()),
        tone: ToneDraft {
            presence: Some(p.plan.tone.presence),
            inventory: Some(p.plan.tone.inventory.clone()),
        },
        notation: table(p.plan.notation.clone()),
        spelling: SpellingDraft {
            mappings: table(p.plan.spelling.mappings.clone()),
            prosody: p.plan.spelling.prosody.clone(),
        },
        lengths: p.plan.lengths.to_draft(),
        contrast_evidence: p.source.contrast_evidence.clone(),
    }
}
