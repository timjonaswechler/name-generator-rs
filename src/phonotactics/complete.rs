use super::*;
use crate::phonology::{Manner, SoundFeatures};
use rand::seq::SliceRandom;

#[derive(Clone)]
enum Choice {
    Onset(PositionRule),
    Nucleus(PositionRule),
    Coda(PositionRule),
    Sonority(Vec<SonorityRule>),
    Boundaries(Vec<BoundaryRule>),
    Harmony(Vec<HarmonyDraft>),
}
fn ordered<T, R: Rng + ?Sized>(mut xs: Vec<T>, rng: &mut R) -> Vec<T> {
    if xs.len() > 1 {
        xs.shuffle(rng);
    }
    xs
}
fn positions(
    d: &PositionDraft,
    core: bool,
    shapes: Option<&[SyllableShape]>,
    part: usize,
    i: &PhonemeInventory,
    budget: &mut Budget,
) -> Result<Vec<PositionRule>, PhonotacticError> {
    let role = if core {
        RealizationRole::Core
    } else {
        RealizationRole::Margin
    };
    let available =
        |id: &PhonemeId| i.realization_support(id, role) == Some(RealizationSupport::Available);
    let mut selectors: Vec<_> = i
        .classes()
        .iter()
        .filter(|(_, c)| c.members().iter().any(available))
        .map(|(id, _)| Selector::Class(id.clone()))
        .collect();
    if selectors.is_empty() {
        selectors.push(Selector::Any);
    }
    let presences = if core {
        vec![Presence::Required]
    } else {
        vec![Presence::Forbidden, Presence::Optional, Presence::Required]
    };
    let mut result = vec![];
    for presence in presences
        .into_iter()
        .filter(|p| d.presence.is_none_or(|known| known == *p))
    {
        if let Some(patterns) = &d.patterns {
            result.push(PositionRule {
                presence,
                patterns: patterns.clone(),
            });
            continue;
        }
        if presence == Presence::Forbidden {
            result.push(PositionRule {
                presence,
                patterns: vec![],
            });
            continue;
        }
        let lengths: BTreeSet<_> = shapes
            .map(|shapes| {
                shapes
                    .iter()
                    .map(|s| [s.onset, s.nucleus, s.coda][part])
                    .filter(|n| *n > 0)
                    .collect()
            })
            .unwrap_or_else(|| BTreeSet::from([1]));
        for selector in &selectors {
            let mut patterns = vec![];
            for &n in &lengths {
                let mut slots = vec![];
                for _ in 0..n {
                    budget.step("completion.pattern_slots")?;
                    slots.push(selector.clone());
                }
                patterns.push(PositionPattern::new(slots));
            }
            result.push(PositionRule { presence, patterns });
        }
    }
    Ok(result)
}
fn canonical_rank(i: &PhonemeInventory, id: &PhonemeId) -> Option<u32> {
    Some(match i.canonical_sound(id)?.features() {
        SoundFeatures::Vowel(_) => 5,
        SoundFeatures::Consonant(f) => match f.manner {
            Manner::Plosive | Manner::LateralPlosive | Manner::Affricate => 0,
            Manner::Nasal => 2,
            Manner::Trill
            | Manner::TapFlap
            | Manner::LateralTapFlap
            | Manner::LateralApproximant => 3,
            Manner::Approximant => 4,
            _ => 1,
        },
    })
}
fn ranks(
    groups: Option<&[RankGroup]>,
    i: &PhonemeInventory,
) -> Result<BTreeMap<PhonemeId, u32>, PhonotacticError> {
    let mut ranks = BTreeMap::new();
    if let Some(groups) = groups {
        for group in groups {
            for id in validate::union(&group.members, i)? {
                if ranks
                    .insert(id.clone(), group.rank)
                    .is_some_and(|old| old != group.rank)
                {
                    return Err(conflict(
                        format!("sonority.ranks.{id}"),
                        "overlapping groups assign different ranks",
                    ));
                }
            }
        }
    } else {
        for id in i.phonemes().keys() {
            ranks.insert(
                id.clone(),
                canonical_rank(i, id).ok_or_else(|| {
                    error(
                        PhonotacticErrorKind::Unsupported,
                        format!("sonority.ranks.{id}"),
                        "multi-segment canonical realization needs an explicit rank",
                    )
                })?,
            );
        }
    }
    Ok(ranks)
}
fn exception_options(
    source: &PhonotacticDraft,
    table: &BTreeMap<PhonemeId, u32>,
    onset: SonorityOrder,
    coda: SonorityOrder,
    i: &PhonemeInventory,
    budget: &mut Budget,
) -> Result<Vec<Vec<SonorityException>>, PhonotacticError> {
    let mut candidates = vec![];
    for (margin, p, order) in [
        (Margin::Onset, &source.onset, onset),
        (Margin::Coda, &source.coda, coda),
    ] {
        if order == SonorityOrder::Unconstrained {
            continue;
        }
        for pattern in p.patterns.iter().flatten() {
            for (n, pair) in pattern.slots.windows(2).enumerate() {
                budget.step("completion.exceptions")?;
                let left: Vec<_> = validate::select(&pair[0], i)?
                    .iter()
                    .filter_map(|id| table.get(id).copied())
                    .collect();
                let right: Vec<_> = validate::select(&pair[1], i)?
                    .iter()
                    .filter_map(|id| table.get(id).copied())
                    .collect();
                let fails = left.iter().any(|a| {
                    right.iter().any(|b| match (margin, order) {
                        (Margin::Onset, SonorityOrder::Strict) => a >= b,
                        (Margin::Onset, _) => a > b,
                        (Margin::Coda, SonorityOrder::Strict) => a <= b,
                        (Margin::Coda, _) => a < b,
                    })
                });
                if fails {
                    let anchor = match (margin, pattern.anchor) {
                        (Margin::Onset, Anchor::WordInitial) if n > 0 => Anchor::FirstSyllable,
                        (Margin::Coda, Anchor::WordFinal) if n + 2 < pattern.slots.len() => {
                            Anchor::LastSyllable
                        }
                        _ => pattern.anchor,
                    };
                    let e = SonorityException {
                        margin,
                        left: pair[0].clone(),
                        right: pair[1].clone(),
                        anchor,
                    };
                    if !candidates.contains(&e) {
                        candidates.push(e);
                    }
                }
            }
        }
    }
    let mut options = vec![vec![]];
    options.extend(candidates.iter().cloned().map(|e| vec![e]));
    if candidates.len() > 1 {
        options.push(candidates);
    }
    Ok(options)
}

fn sonorities(
    d: Option<&[SonorityDraft]>,
    i: &PhonemeInventory,
    budget: &mut Budget,
    source: &PhonotacticDraft,
) -> Result<Vec<Vec<SonorityRule>>, PhonotacticError> {
    if d.is_none() {
        let mut result = vec![vec![]];
        if let Ok(table) = ranks(None, i) {
            for onset in [
                SonorityOrder::Unconstrained,
                SonorityOrder::Strict,
                SonorityOrder::Plateaus,
            ] {
                for coda in [
                    SonorityOrder::Unconstrained,
                    SonorityOrder::Strict,
                    SonorityOrder::Plateaus,
                ] {
                    if onset == SonorityOrder::Unconstrained && coda == SonorityOrder::Unconstrained
                    {
                        continue;
                    }
                    result.push(vec![SonorityRule {
                        ranks: table.clone(),
                        onset,
                        coda,
                        exceptions: vec![],
                    }]);
                }
            }
        }
        return Ok(result);
    }
    let mut result = vec![vec![]];
    for d in d.unwrap() {
        let table = ranks(d.ranks.as_deref(), i)?;
        let mut next = vec![];
        for prefix in result {
            for onset in [
                SonorityOrder::Unconstrained,
                SonorityOrder::Strict,
                SonorityOrder::Plateaus,
            ]
            .into_iter()
            .filter(|x| d.onset.is_none_or(|v| v == *x))
            {
                for coda in [
                    SonorityOrder::Unconstrained,
                    SonorityOrder::Strict,
                    SonorityOrder::Plateaus,
                ]
                .into_iter()
                .filter(|x| d.coda.is_none_or(|v| v == *x))
                {
                    let options = if let Some(exceptions) = &d.exceptions {
                        vec![exceptions.clone()]
                    } else {
                        exception_options(source, &table, onset, coda, i, budget)?
                    };
                    for exceptions in options {
                        budget.step("completion.sonority")?;
                        let mut row = prefix.clone();
                        row.push(SonorityRule {
                            ranks: table.clone(),
                            onset,
                            coda,
                            exceptions,
                        });
                        next.push(row);
                    }
                }
            }
        }
        result = next;
    }
    Ok(result)
}
fn harmonies(
    d: Option<&[HarmonyDraft]>,
    i: &PhonemeInventory,
    budget: &mut Budget,
) -> Result<Vec<Vec<HarmonyDraft>>, PhonotacticError> {
    let Some(ds) = d else {
        let mut result = vec![vec![]];
        for feature in i.features().keys() {
            let mut groups: BTreeMap<String, Vec<Selector>> = BTreeMap::new();
            for (id, p) in i.phonemes() {
                if i.realization_support(id, RealizationRole::Core)
                    != Some(RealizationSupport::Available)
                {
                    continue;
                }
                if let Some(FeatureValue::Value(v)) = p.features().get(feature) {
                    groups
                        .entry(v.clone())
                        .or_default()
                        .push(Selector::Phoneme(id.clone()));
                }
            }
            if groups.len() >= 2 {
                for domain in [HarmonyDomain::Word, HarmonyDomain::Syllable] {
                    result.push(vec![HarmonyDraft {
                        groups: groups
                            .iter()
                            .map(|(name, members)| HarmonyGroup {
                                name: name.clone(),
                                members: members.clone(),
                            })
                            .collect(),
                        neutral: None,
                        domain: Some(domain),
                    }]);
                }
            }
        }
        return Ok(result);
    };
    let mut result = vec![vec![]];
    for d in ds {
        let mut next = vec![];
        for prefix in result {
            for domain in [HarmonyDomain::Word, HarmonyDomain::Syllable]
                .into_iter()
                .filter(|x| d.domain.is_none_or(|v| v == *x))
            {
                budget.step("completion.harmony")?;
                let mut row = prefix.clone();
                let mut h = d.clone();
                h.domain = Some(domain);
                row.push(h);
                next.push(row);
            }
        }
        result = next;
    }
    Ok(result)
}
fn shape_lengths(p: &PositionRule) -> BTreeSet<usize> {
    let mut lengths: BTreeSet<_> = p.patterns.iter().map(|p| p.slots.len()).collect();
    if p.presence != Presence::Required {
        lengths.insert(0);
    }
    lengths
}
fn finish(
    d: &PhonotacticDraft,
    choices: &[Choice],
    i: &PhonemeInventory,
    budget: &mut Budget,
) -> Result<PhonotacticRules, PhonotacticError> {
    let blank = PositionRule {
        presence: Presence::Forbidden,
        patterns: vec![],
    };
    let mut r = PhonotacticRules {
        onset: blank.clone(),
        nucleus: blank.clone(),
        coda: blank,
        shapes: vec![],
        sonority: vec![],
        boundaries: vec![],
        harmony: vec![],
    };
    let mut harmony = vec![];
    for choice in choices {
        match choice {
            Choice::Onset(p) => r.onset = p.clone(),
            Choice::Nucleus(p) => r.nucleus = p.clone(),
            Choice::Coda(p) => r.coda = p.clone(),
            Choice::Sonority(s) => r.sonority = s.clone(),
            Choice::Boundaries(b) => r.boundaries = b.clone(),
            Choice::Harmony(h) => harmony = h.clone(),
        }
    }
    r.shapes = if let Some(s) = &d.shapes {
        s.clone()
    } else {
        let mut shapes = vec![];
        for onset in shape_lengths(&r.onset) {
            for nucleus in shape_lengths(&r.nucleus) {
                for coda in shape_lengths(&r.coda) {
                    budget.step("completion.shapes")?;
                    shapes.push(SyllableShape {
                        onset,
                        nucleus,
                        coda,
                    });
                }
            }
        }
        shapes
    };
    for h in harmony {
        let neutral = if let Some(n) = h.neutral {
            n
        } else {
            let grouped: BTreeSet<_> = h
                .groups
                .iter()
                .map(|g| validate::union(&g.members, i))
                .collect::<Result<Vec<_>, _>>()?
                .into_iter()
                .flatten()
                .collect();
            validate::used(&r.nucleus, i)?
                .difference(&grouped)
                .cloned()
                .map(Selector::Phoneme)
                .collect()
        };
        r.harmony.push(HarmonyRule {
            groups: h.groups,
            neutral,
            domain: h.domain.unwrap(),
        });
    }
    validate::rules(&r, i)?;
    Ok(r)
}

fn attempt<
    R: Rng + ?Sized,
    F: FnMut(
        &PhonotacticRules,
        &PhonemeInventory,
        &mut Budget,
    ) -> Result<PhonemicWord, PhonotacticError>,
>(
    d: &PhonotacticDraft,
    i: &PhonemeInventory,
    rng: &mut R,
    budget: &mut Budget,
    check: &mut F,
) -> Result<PhonotacticModel, PhonotacticError> {
    let mut fields = vec![
        ordered(
            positions(&d.onset, false, d.shapes.as_deref(), 0, i, budget)?
                .into_iter()
                .map(Choice::Onset)
                .collect(),
            rng,
        ),
        ordered(
            positions(&d.nucleus, true, d.shapes.as_deref(), 1, i, budget)?
                .into_iter()
                .map(Choice::Nucleus)
                .collect(),
            rng,
        ),
        ordered(
            positions(&d.coda, false, d.shapes.as_deref(), 2, i, budget)?
                .into_iter()
                .map(Choice::Coda)
                .collect(),
            rng,
        ),
        ordered(
            sonorities(d.sonority.as_deref(), i, budget, d)?
                .into_iter()
                .map(Choice::Sonority)
                .collect(),
            rng,
        ),
    ];
    let boundaries = if let Some(b) = &d.boundaries {
        vec![b.clone()]
    } else {
        let mut rows = vec![vec![]];
        for id in i.phonemes().keys().filter(|id| {
            i.realization_support(id, RealizationRole::Margin)
                == Some(RealizationSupport::Available)
        }) {
            rows.push(vec![BoundaryRule {
                left: Selector::Phoneme(id.clone()),
                right: Selector::Phoneme(id.clone()),
                scope: BoundaryScope::SyllableEdge,
            }]);
        }
        rows
    };
    fields.push(ordered(
        boundaries.into_iter().map(Choice::Boundaries).collect(),
        rng,
    ));
    fields.push(ordered(
        harmonies(d.harmony.as_deref(), i, budget)?
            .into_iter()
            .map(Choice::Harmony)
            .collect(),
        rng,
    ));
    if fields.iter().any(Vec::is_empty) {
        return Err(conflict("presence", "no completion of role presence"));
    }
    let mut indices = vec![0; fields.len()];
    let mut last_error;
    loop {
        budget.step("completion.configurations")?;
        let choices: Vec<_> = fields
            .iter()
            .zip(&indices)
            .map(|(f, n)| f[*n].clone())
            .collect();
        match finish(d, &choices, i, budget) {
            Ok(rules) => match check(&rules, i, budget) {
                Ok(witness) => {
                    return Ok(PhonotacticModel {
                        inventory: i.clone(),
                        rules,
                        witness,
                        source: d.clone(),
                    })
                }
                Err(e) if e.kind == PhonotacticErrorKind::SearchExhausted => return Err(e),
                Err(e) => last_error = e,
            },
            Err(e) if e.kind == PhonotacticErrorKind::SearchExhausted => return Err(e),
            Err(e) => last_error = e,
        }
        let mut advanced = false;
        for n in (0..indices.len()).rev() {
            indices[n] += 1;
            if indices[n] < fields[n].len() {
                advanced = true;
                break;
            }
            indices[n] = 0;
        }
        if !advanced {
            break;
        }
    }
    Err(last_error)
}

pub(super) fn references(d: &PhonotacticDraft) -> Vec<InventoryRequirement> {
    let mut ids = BTreeSet::new();
    let mut take = |s: &Selector| {
        if let Selector::Phoneme(id) = s {
            ids.insert(id.clone());
        }
    };
    for p in [&d.onset, &d.nucleus, &d.coda] {
        for pattern in p.patterns.iter().flatten() {
            for s in &pattern.slots {
                take(s);
            }
        }
    }
    for r in d.sonority.iter().flatten() {
        for group in r.ranks.iter().flatten() {
            for s in &group.members {
                take(s);
            }
        }
        for e in r.exceptions.iter().flatten() {
            take(&e.left);
            take(&e.right);
        }
    }
    for b in d.boundaries.iter().flatten() {
        take(&b.left);
        take(&b.right);
    }
    for h in d.harmony.iter().flatten() {
        for g in &h.groups {
            for s in &g.members {
                take(s);
            }
        }
        for s in h.neutral.iter().flatten() {
            take(s);
        }
    }
    ids.into_iter().map(InventoryRequirement::Phoneme).collect()
}

fn feedback(
    d: &PhonotacticDraft,
    i: &PhonemeInventory,
) -> Result<Vec<InventoryRequirement>, PhonotacticError> {
    let mut result = vec![];
    for (p, role) in [
        (&d.onset, RealizationRole::Margin),
        (&d.nucleus, RealizationRole::Core),
        (&d.coda, RealizationRole::Margin),
    ] {
        for pattern in p.patterns.iter().flatten() {
            for selector in &pattern.slots {
                if let Selector::Class(id) = selector {
                    if validate::select(selector, i)?.is_empty() {
                        let req = InventoryRequirement::NonEmptyClass(id.clone());
                        if !result.contains(&req) {
                            result.push(req);
                        }
                    }
                }
                for id in validate::select(selector, i)? {
                    if i.realization_support(&id, role) == Some(RealizationSupport::Unavailable) {
                        let req = InventoryRequirement::Realizes { phoneme: id, role };
                        if !result.contains(&req) {
                            result.push(req);
                        }
                    }
                }
            }
        }
    }
    Ok(result)
}

fn open(d: &PhonotacticDraft) -> bool {
    [&d.onset, &d.nucleus, &d.coda]
        .iter()
        .any(|p| p.presence.is_none() || p.patterns.is_none())
        || d.shapes.is_none()
        || d.boundaries.is_none()
        || d.sonority.as_ref().is_none_or(|ss| {
            ss.iter().any(|s| {
                s.ranks.is_none() || s.onset.is_none() || s.coda.is_none() || s.exceptions.is_none()
            })
        })
        || d.harmony
            .as_ref()
            .is_none_or(|hs| hs.iter().any(|h| h.neutral.is_none() || h.domain.is_none()))
}

struct RepairSets {
    count: usize,
    indices: Vec<usize>,
}
impl RepairSets {
    fn new(count: usize) -> Self {
        Self {
            count,
            indices: if count == 0 { vec![] } else { vec![0] },
        }
    }
}
impl Iterator for RepairSets {
    type Item = Vec<usize>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.indices.is_empty() {
            return None;
        }
        let result = self.indices.clone();
        let size = self.indices.len();
        for n in (0..size).rev() {
            if self.indices[n] < self.count - (size - n) {
                self.indices[n] += 1;
                for j in n + 1..size {
                    self.indices[j] = self.indices[j - 1] + 1;
                }
                return Some(result);
            }
        }
        self.indices = if size == self.count {
            vec![]
        } else {
            (0..size + 1).collect()
        };
        Some(result)
    }
}

pub(super) fn complete<R: Rng + ?Sized>(
    d: PhonotacticDraft,
    i: PhonemeInventory,
    rng: &mut R,
    options: PhonotacticOptions,
) -> Result<PhonotacticModel, PhonotacticError> {
    let mut budget = Budget {
        limit: options.search_budget,
        used: 0,
    };
    complete_checked(d, i, rng, options, &mut budget, &mut |r, i, b| {
        search::find(r, i, WordQuery::Any, b)
    })
}
pub(super) fn complete_checked<
    R: Rng + ?Sized,
    F: FnMut(
        &PhonotacticRules,
        &PhonemeInventory,
        &mut Budget,
    ) -> Result<PhonemicWord, PhonotacticError>,
>(
    d: PhonotacticDraft,
    mut i: PhonemeInventory,
    rng: &mut R,
    options: PhonotacticOptions,
    budget: &mut Budget,
    check: &mut F,
) -> Result<PhonotacticModel, PhonotacticError> {
    let references = references(&d);
    if references
        .iter()
        .any(|r| matches!(r,InventoryRequirement::Phoneme(id) if !i.phonemes().contains_key(id)))
    {
        i = i.reconsider_with_rng(references.clone(), rng, options.inventory_options)?;
    }
    if d.nucleus.presence.is_some_and(|p| p != Presence::Required) {
        return Err(conflict("nucleus", "a nucleus is required"));
    }
    for (name, p) in [
        ("onset", &d.onset),
        ("nucleus", &d.nucleus),
        ("coda", &d.coda),
    ] {
        if p.patterns
            .as_ref()
            .is_some_and(|ps| ps.iter().any(|p| p.slots.is_empty()))
        {
            return Err(conflict(name, "empty explicit pattern"));
        }
        if (p.presence == Some(Presence::Required) || name == "nucleus")
            && p.patterns.as_ref().is_some_and(Vec::is_empty)
        {
            return Err(conflict(
                name,
                "required role has an explicitly empty pattern collection",
            ));
        }
        if p.presence == Some(Presence::Forbidden)
            && p.patterns.as_ref().is_some_and(|ps| !ps.is_empty())
        {
            return Err(conflict(name, "forbidden role has explicit patterns"));
        }
    }
    if d.shapes.as_ref().is_some_and(|s| {
        s.is_empty()
            || s.iter().any(|s| {
                s.nucleus == 0
                    || s.onset
                        .checked_add(s.nucleus)
                        .and_then(|n| n.checked_add(s.coda))
                        .is_none()
            })
    }) {
        return Err(conflict("shapes", "empty shape set or nucleus-free shape"));
    }
    let initial = attempt(&d, &i, rng, budget, check);
    match initial {
        Ok(m) => return Ok(m),
        Err(ref e) if e.kind == PhonotacticErrorKind::SearchExhausted => return initial,
        _ => (),
    }
    let mut last_error = initial.unwrap_err();
    if last_error.kind == PhonotacticErrorKind::Unsupported {
        return Err(last_error);
    }
    let mut repairs = vec![];
    // Adding constraints cannot repair a contradiction already proved by M2.
    // Prune rejected singletons instead of retrying all their supersets.
    for repair in feedback(&d, &i)? {
        budget.step("completion.inventory_feedback")?;
        let mut constraints = references.clone();
        constraints.push(repair.clone());
        match i.reconsider_with_rng(constraints, rng, options.inventory_options) {
            Ok(inventory) => {
                repairs.push(repair);
                match attempt(&d, &inventory, rng, budget, check) {
                    Ok(model) => return Ok(model),
                    Err(e) if e.kind == PhonotacticErrorKind::SearchExhausted => return Err(e),
                    Err(e) => last_error = e,
                }
            }
            Err(e) => {
                if e.kind == PhonologyErrorKind::SearchExhausted {
                    repairs.push(repair);
                    last_error = e.into();
                }
                // A rejected generated repair is not a contradiction in the input.
            }
        }
    }
    // Smaller repairs first; finite subsets, not random retries or a retry cap.
    for subset in RepairSets::new(repairs.len()).filter(|s| s.len() > 1) {
        budget.step("completion.inventory_feedback")?;
        let mut constraints = references.clone();
        constraints.extend(subset.into_iter().map(|n| repairs[n].clone()));
        match i.reconsider_with_rng(constraints, rng, options.inventory_options) {
            Ok(inventory) => match attempt(&d, &inventory, rng, budget, check) {
                Ok(model) => return Ok(model),
                Err(e) if e.kind == PhonotacticErrorKind::SearchExhausted => return Err(e),
                Err(e) => last_error = e,
            },
            Err(e) if e.kind == PhonologyErrorKind::SearchExhausted => last_error = e.into(),
            Err(_) => (),
        }
    }
    if (i.has_open_choices() || open(&d)) && last_error.kind != PhonotacticErrorKind::Unsupported {
        last_error.kind = PhonotacticErrorKind::SearchExhausted;
        last_error.message.push_str(
            "; supported choices and feedback exhausted, other M2/M3 completions are not disproved",
        );
    }
    Err(last_error)
}
