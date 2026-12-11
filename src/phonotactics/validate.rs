use super::*;

pub(super) fn select(
    s: &Selector,
    i: &PhonemeInventory,
) -> Result<BTreeSet<PhonemeId>, PhonotacticError> {
    match s {
        Selector::Any => Ok(i.phonemes().keys().cloned().collect()),
        Selector::Phoneme(id) if i.phonemes().contains_key(id) => Ok([id.clone()].into()),
        Selector::Phoneme(id) => Err(conflict(format!("phonemes.{id}"), "unknown phoneme")),
        Selector::Class(id) => i
            .classes()
            .get(id)
            .map(|c| c.members().clone())
            .ok_or_else(|| {
                error(
                    PhonotacticErrorKind::Unsupported,
                    format!("classes.{id}"),
                    "class has no M2 definition",
                )
            }),
    }
}
fn contains(s: &Selector, id: &PhonemeId, i: &PhonemeInventory) -> bool {
    match s {
        Selector::Any => true,
        Selector::Phoneme(p) => p == id,
        Selector::Class(c) => i.classes().get(c).is_some_and(|c| c.members().contains(id)),
    }
}
pub(super) fn union(
    ss: &[Selector],
    i: &PhonemeInventory,
) -> Result<BTreeSet<PhonemeId>, PhonotacticError> {
    let mut result = BTreeSet::new();
    for s in ss {
        result.extend(select(s, i)?);
    }
    Ok(result)
}
pub(super) fn used(
    p: &PositionRule,
    i: &PhonemeInventory,
) -> Result<BTreeSet<PhonemeId>, PhonotacticError> {
    let mut result = BTreeSet::new();
    for pattern in &p.patterns {
        result.extend(union(&pattern.slots, i)?);
    }
    Ok(result)
}

pub(super) fn rules(r: &PhonotacticRules, i: &PhonemeInventory) -> Result<(), PhonotacticError> {
    if r.nucleus.presence != Presence::Required {
        return Err(conflict("nucleus", "a nucleus is required"));
    }
    for (name, p) in [
        ("onset", &r.onset),
        ("nucleus", &r.nucleus),
        ("coda", &r.coda),
    ] {
        if p.presence == Presence::Forbidden && !p.patterns.is_empty() {
            return Err(conflict(name, "forbidden role has nonempty patterns"));
        }
        for pattern in &p.patterns {
            if pattern.slots.is_empty() {
                return Err(conflict(name, "empty pattern; absence belongs in presence"));
            }
            for s in &pattern.slots {
                select(s, i)?;
            }
        }
    }
    if r.shapes.is_empty() {
        return Err(conflict("shapes", "explicitly empty shape set"));
    }
    for shape in &r.shapes {
        if shape.nucleus == 0
            || shape
                .onset
                .checked_add(shape.nucleus)
                .and_then(|n| n.checked_add(shape.coda))
                .is_none()
        {
            return Err(conflict(
                "shapes",
                "invalid nucleus-free or overflowing shape",
            ));
        }
        for (size, p) in [
            (shape.onset, &r.onset),
            (shape.nucleus, &r.nucleus),
            (shape.coda, &r.coda),
        ] {
            let permitted = if size == 0 {
                p.presence != Presence::Required
            } else {
                p.presence != Presence::Forbidden
                    && p.patterns.iter().any(|p| p.slots.len() == size)
            };
            if !permitted {
                return Err(conflict(
                    "shapes",
                    "shape contradicts role presence or pattern lengths",
                ));
            }
        }
    }
    for (n, rule) in r.sonority.iter().enumerate() {
        for id in rule.ranks.keys() {
            select(&Selector::Phoneme(id.clone()), i)?;
        }
        let mut affected = used(&r.nucleus, i)?;
        if rule.onset != SonorityOrder::Unconstrained {
            affected.extend(used(&r.onset, i)?);
        }
        if rule.coda != SonorityOrder::Unconstrained {
            affected.extend(used(&r.coda, i)?);
        }
        if rule.onset != SonorityOrder::Unconstrained || rule.coda != SonorityOrder::Unconstrained {
            for id in affected {
                if !rule.ranks.contains_key(&id) {
                    return Err(error(
                        PhonotacticErrorKind::Unsupported,
                        format!("sonority.{n}.ranks.{id}"),
                        "used phoneme has no rank in the supplied table",
                    ));
                }
            }
        }
        for e in &rule.exceptions {
            select(&e.left, i)?;
            select(&e.right, i)?;
        }
    }
    for b in &r.boundaries {
        select(&b.left, i)?;
        select(&b.right, i)?;
    }
    let kernels = used(&r.nucleus, i)?;
    for (n, h) in r.harmony.iter().enumerate() {
        if h.groups.is_empty() {
            return Err(conflict(
                format!("harmony.{n}"),
                "harmony rule has no groups",
            ));
        }
        let names: BTreeSet<_> = h.groups.iter().map(|g| &g.name).collect();
        if names.len() != h.groups.len() || names.iter().any(|s| s.trim().is_empty()) {
            return Err(conflict(
                format!("harmony.{n}"),
                "group labels must be nonempty and unique",
            ));
        }
        let neutral = union(&h.neutral, i)?;
        let groups: Vec<_> = h
            .groups
            .iter()
            .map(|g| union(&g.members, i))
            .collect::<Result<_, _>>()?;
        for id in &kernels {
            if usize::from(neutral.contains(id)) + groups.iter().filter(|g| g.contains(id)).count()
                > 1
            {
                return Err(conflict(
                    format!("harmony.{n}.{id}"),
                    "ambiguous harmony classification",
                ));
            }
        }
    }
    Ok(())
}

pub(super) fn anchor(
    a: Anchor,
    first: bool,
    last: bool,
    start: usize,
    end: usize,
    size: usize,
) -> bool {
    match a {
        Anchor::Anywhere => true,
        Anchor::WordInitial => first && start == 0,
        Anchor::WordFinal => last && end == size,
        Anchor::FirstSyllable => first,
        Anchor::LastSyllable => last,
    }
}

pub(super) fn local(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    s: &PhonemicSyllable,
    first: bool,
    last: bool,
    index: usize,
) -> Result<Vec<WordDependency>, PhonotacticError> {
    if s.nucleus.is_empty() {
        return Err(conflict("nucleus", "empty nucleus"));
    }
    for segment in s.segments() {
        if i.resolve(&segment.phoneme).is_none() {
            return Err(conflict(
                "phonemes",
                "unknown phoneme or foreign language context",
            ));
        }
        if segment
            .duration
            .is_some_and(|d| !i.anatomy().prosody.durations.contains(&d))
        {
            return Err(conflict(
                "duration",
                "duration exceeds anatomical capabilities",
            ));
        }
    }
    let shape = SyllableShape {
        onset: s.onset.len(),
        nucleus: s.nucleus.len(),
        coda: s.coda.len(),
    };
    if !r.shapes.contains(&shape) {
        return Err(conflict(
            "shapes",
            "syllable does not match an allowed shape",
        ));
    }
    let size = s.onset.len() + s.nucleus.len() + s.coda.len();
    let mut dependencies = vec![];
    for (name, p, units, start, role) in [
        ("onset", &r.onset, &s.onset, 0, RealizationRole::Margin),
        (
            "nucleus",
            &r.nucleus,
            &s.nucleus,
            s.onset.len(),
            RealizationRole::Nucleus,
        ),
        (
            "coda",
            &r.coda,
            &s.coda,
            s.onset.len() + s.nucleus.len(),
            RealizationRole::Margin,
        ),
    ] {
        let matches = if units.is_empty() {
            p.presence != Presence::Required
        } else {
            p.presence != Presence::Forbidden
                && p.patterns.iter().any(|pattern| {
                    pattern.slots.len() == units.len()
                        && anchor(
                            pattern.anchor,
                            first,
                            last,
                            start,
                            start + units.len(),
                            size,
                        )
                        && pattern
                            .slots
                            .iter()
                            .zip(units)
                            .all(|(sel, seg)| contains(sel, &seg.phoneme.phoneme, i))
                })
        };
        if !matches {
            return Err(conflict(name, "sequence or position is not permitted"));
        }
        for unit in units {
            match i.realization_support(&unit.phoneme.phoneme, role).unwrap() {
                RealizationSupport::Unavailable => {
                    return Err(conflict(name, "closed realizations cannot fill the role"))
                }
                RealizationSupport::Unresolved => dependencies.push(WordDependency::Realization {
                    syllable: index,
                    phoneme: unit.phoneme.phoneme.clone(),
                    role,
                }),
                RealizationSupport::Available => (),
            }
        }
    }
    let core: Vec<_> = s
        .nucleus
        .iter()
        .map(|p| {
            i.realization_support(&p.phoneme.phoneme, RealizationRole::Core)
                .unwrap()
        })
        .collect();
    if !core.contains(&RealizationSupport::Available) {
        if core.contains(&RealizationSupport::Unresolved) {
            dependencies.push(WordDependency::Core { syllable: index });
        } else {
            return Err(conflict("nucleus", "nucleus contains no syllabic core"));
        }
    }
    for (n, rule) in r.sonority.iter().enumerate() {
        for (margin, order) in [(Margin::Onset, rule.onset), (Margin::Coda, rule.coda)] {
            if order == SonorityOrder::Unconstrained {
                continue;
            }
            let units: Vec<_> = match margin {
                Margin::Onset => s.onset.iter().chain(s.nucleus.first()).collect(),
                Margin::Coda => s.nucleus.last().into_iter().chain(&s.coda).collect(),
            };
            for (j, pair) in units.windows(2).enumerate() {
                let left = &pair[0].phoneme.phoneme;
                let right = &pair[1].phoneme.phoneme;
                let a = rule.ranks[left];
                let b = rule.ranks[right];
                let passes = match (margin, order) {
                    (Margin::Onset, SonorityOrder::Strict) => a < b,
                    (Margin::Coda, SonorityOrder::Strict) => a > b,
                    (Margin::Onset, _) => a <= b,
                    (Margin::Coda, _) => a >= b,
                };
                let internal = match margin {
                    Margin::Onset => j + 1 < s.onset.len(),
                    Margin::Coda => j > 0,
                };
                let offset = match margin {
                    Margin::Onset => j,
                    Margin::Coda => s.onset.len() + s.nucleus.len() - 1 + j,
                };
                let excepted = internal
                    && rule.exceptions.iter().any(|e| {
                        e.margin == margin
                            && contains(&e.left, left, i)
                            && contains(&e.right, right, i)
                            && anchor(e.anchor, first, last, offset, offset + 2, size)
                    });
                if !passes && !excepted {
                    return Err(conflict(format!("sonority.{n}"), "sonority order violated"));
                }
            }
        }
    }
    Ok(dependencies)
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct Edge {
    pub last: PhonemeId,
    pub coda: bool,
}
pub(super) fn edge(s: &PhonemicSyllable) -> Edge {
    Edge {
        last: s.segments().next_back().unwrap().phoneme.phoneme.clone(),
        coda: !s.coda.is_empty(),
    }
}
pub(super) fn advance(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    s: &PhonemicSyllable,
    previous: Option<&Edge>,
    memory: &[Option<usize>],
) -> Result<Vec<Option<usize>>, PhonotacticError> {
    if let Some(previous) = previous {
        let right = &s.segments().next().unwrap().phoneme.phoneme;
        for (n, b) in r.boundaries.iter().enumerate() {
            let scope =
                b.scope == BoundaryScope::SyllableEdge || (previous.coda && !s.onset.is_empty());
            if scope && contains(&b.left, &previous.last, i) && contains(&b.right, right, i) {
                return Err(conflict(
                    format!("boundaries.{n}"),
                    "forbidden syllable boundary",
                ));
            }
        }
    }
    let mut next = memory.to_vec();
    for (n, h) in r.harmony.iter().enumerate() {
        if h.domain == HarmonyDomain::Syllable {
            next[n] = None;
        }
        for segment in &s.nucleus {
            let id = &segment.phoneme.phoneme;
            if h.neutral.iter().any(|sel| contains(sel, id, i)) {
                continue;
            }
            let group = h
                .groups
                .iter()
                .position(|g| g.members.iter().any(|sel| contains(sel, id, i)))
                .ok_or_else(|| {
                    conflict(format!("harmony.{n}.{id}"), "unclassified nucleus phoneme")
                })?;
            if next[n].is_some_and(|old| old != group) {
                return Err(conflict(
                    format!("harmony.{n}"),
                    "word-domain harmony violated",
                ));
            }
            next[n] = Some(group);
        }
    }
    Ok(next)
}

pub(super) fn word(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    syllables: Vec<PhonemicSyllable>,
) -> Result<PhonemicWord, PhonotacticError> {
    if syllables.is_empty() {
        return Err(conflict("word", "empty word"));
    }
    let mut memory = vec![None; r.harmony.len()];
    let mut previous = None;
    let mut dependencies = vec![
        WordDependency::RealizationRules,
        WordDependency::Prosody,
        WordDependency::Orthography,
    ];
    for (n, s) in syllables.iter().enumerate() {
        dependencies.extend(local(r, i, s, n == 0, n + 1 == syllables.len(), n)?);
        memory = advance(r, i, s, previous.as_ref(), &memory)?;
        previous = Some(edge(s));
    }
    Ok(PhonemicWord {
        syllables,
        dependencies,
    })
}
