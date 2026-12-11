use super::*;
use crate::phonology::{SoundFeatures, Voicing};

pub(super) trait Choose {
    fn index(&mut self, n: usize) -> usize;
}
pub(super) struct First;
impl Choose for First {
    fn index(&mut self, _: usize) -> usize {
        0
    }
}
pub(super) struct Random<'a, R: Rng + ?Sized>(pub &'a mut R);
impl<R: Rng + ?Sized> Choose for Random<'_, R> {
    fn index(&mut self, n: usize) -> usize {
        if n == 1 {
            0
        } else {
            self.0.gen_range(0..n)
        }
    }
}

pub(super) fn select(
    s: &Selector,
    i: &PhonemeInventory,
) -> Result<BTreeSet<PhonemeId>, ProfileError> {
    match s {
        Selector::Any => Ok(i.phonemes().keys().cloned().collect()),
        Selector::Phoneme(p) if i.phonemes().contains_key(p) => Ok([p.clone()].into()),
        Selector::Phoneme(p) => Err(conflict("realizations", format!("unknown phoneme {p}"))),
        Selector::Class(c) => i
            .classes()
            .get(c)
            .map(|c| c.members().clone())
            .ok_or_else(|| unsupported("realizations", format!("unknown class {c}"))),
    }
}
fn neighbor(
    n: &Neighbor,
    p: Option<&PhonemeId>,
    i: &PhonemeInventory,
) -> Result<bool, ProfileError> {
    Ok(match n {
        Neighbor::Any => true,
        Neighbor::Edge => p.is_none(),
        Neighbor::Matches(s) => p.is_some_and(|p| select(s, i).is_ok_and(|set| set.contains(p))),
    })
}
fn core(p: &Plan, r: &Realization) -> bool {
    r.segments.iter().any(|s| {
        p.inventory
            .catalog()
            .get(&s.sound)
            .is_some_and(|s| s.can_be_nucleus())
    })
}
fn voiced(p: &Plan, r: &Realization) -> bool {
    r.segments.iter().any(|s| {
        p.inventory.catalog().get(&s.sound).is_some_and(|s| {
            s.can_be_nucleus()
                && match s.features() {
                    SoundFeatures::Consonant(f) => f.voicing == Voicing::Voiced,
                    SoundFeatures::Vowel(f) => f.voicing == Voicing::Voiced,
                }
        })
    })
}
fn role_ok(p: &Plan, r: &Realization, role: Role) -> bool {
    r.segments.iter().all(|s| {
        p.inventory.catalog().get(&s.sound).is_some_and(|s| {
            if role == Role::Nucleus {
                !s.is_consonant() || s.can_be_nucleus()
            } else {
                s.can_be_margin()
            }
        })
    })
}
fn same_quality(a: &Realization, b: &Realization) -> bool {
    a.segments
        .iter()
        .map(|s| &s.sound)
        .eq(b.segments.iter().map(|s| &s.sound))
}
#[derive(Clone, Copy)]
pub(super) struct Frame<'a> {
    pub left: Option<&'a PhonemeId>,
    pub right: Option<&'a PhonemeId>,
    pub first: bool,
    pub last: bool,
}
struct Location<'a> {
    frame: Frame<'a>,
    role: Role,
    pos: usize,
    size: usize,
}
fn candidates(
    p: &Plan,
    u: &PhonemicSegment,
    location: Location<'_>,
) -> Result<Vec<RealizedUnit>, ProfileError> {
    let Location {
        frame:
            Frame {
                left: previous,
                right: next,
                first,
                last,
            },
        role,
        pos,
        size,
    } = location;
    let id = &u.phoneme.phoneme;
    let unit = p
        .inventory
        .resolve(&u.phoneme)
        .ok_or_else(|| conflict("word.phonemes", "unknown or foreign phoneme"))?;
    let mut matched: Option<Vec<Realization>> = None;
    for r in &p.realizations {
        if r.role.is_some_and(|v| v != role) || !select(&r.target, &p.inventory)?.contains(id) {
            continue;
        }
        let anchor = match r.anchor {
            Anchor::Anywhere => true,
            Anchor::WordInitial => first && pos == 0,
            Anchor::WordFinal => last && pos + 1 == size,
            Anchor::FirstSyllable => first,
            Anchor::LastSyllable => last,
        };
        let previous = if r.domain == ContextDomain::Syllable && pos == 0 {
            None
        } else {
            previous
        };
        let next = if r.domain == ContextDomain::Syllable && pos + 1 == size {
            None
        } else {
            next
        };
        if !anchor
            || !neighbor(&r.previous, previous, &p.inventory)?
            || !neighbor(&r.next, next, &p.inventory)?
        {
            continue;
        }
        matched = Some(match matched {
            None => r.outputs.clone(),
            Some(old) => old.into_iter().filter(|o| r.outputs.contains(o)).collect(),
        });
    }
    let explicit = matched.is_some();
    let mut outputs = matched.unwrap_or_else(|| {
        std::iter::once(unit.canonical())
            .chain(unit.additional_realizations().into_iter().flatten())
            .filter(|r| same_quality(r, unit.canonical()))
            .cloned()
            .collect()
    });
    if explicit && outputs.is_empty() {
        return Err(conflict(
            "realizations.overlap",
            "matching rules have incompatible physical outputs",
        ));
    }
    let timing = &p.timing[id];
    if !explicit && unit.additional_realizations().is_none() {
        if let TimingRule::Scalar { allowed, carrier } = timing {
            let base = unit.canonical();
            let index = carrier.or_else(|| (base.segments.len() == 1).then_some(0));
            if let Some(index) = index {
                for &duration in allowed {
                    let mut r = base.clone();
                    r.segments[index].duration = duration;
                    if !outputs.contains(&r) {
                        outputs.push(r);
                    }
                }
            }
        }
    }
    let mut result = vec![];
    for r in outputs {
        if !role_ok(p, &r, role) {
            continue;
        }
        let timing = match timing {
            TimingRule::Reference => {
                if u.duration.is_some() {
                    return Err(unsupported("word.duration","scalar duration has no declared carrier in this reference-timed realization"));
                }
                ResolvedTiming::Reference
            }
            TimingRule::Scalar { allowed, carrier } => {
                let index = carrier
                    .or_else(|| (r.segments.len() == 1).then_some(0))
                    .ok_or_else(|| {
                        unsupported(
                            "word.duration",
                            "multi-segment realization needs an explicit duration carrier",
                        )
                    })?;
                let duration = r
                    .segments
                    .get(index)
                    .ok_or_else(|| {
                        conflict("timing.carrier", "duration carrier outside realization")
                    })?
                    .duration;
                if !allowed.contains(&duration) || u.duration.is_some_and(|d| d != duration) {
                    continue;
                }
                ResolvedTiming::Scalar(duration)
            }
        };
        let value = RealizedUnit {
            phoneme: u.phoneme.clone(),
            timing,
            output: r.segments,
        };
        if !result.contains(&value) {
            result.push(value);
        }
    }
    if result.is_empty() {
        return Err(conflict(
            "word.realization",
            format!("no permitted realization for {id} in this context"),
        ));
    }
    Ok(result)
}

pub(super) fn syllable<C: Choose>(
    p: &Plan,
    s: &PhonemicSyllable,
    frame: Frame<'_>,
    need_voiced: bool,
    fixed: Option<&[Option<Realization>]>,
    goal: Option<&Goal>,
    choice: &mut C,
) -> Result<RealizedSyllable, ProfileError> {
    let Frame {
        left,
        right,
        first,
        last,
    } = frame;
    let units: Vec<_> = s.segments().collect();
    let mut domains = vec![];
    for (pos, u) in units.iter().enumerate() {
        let role = if pos < s.onset.len() {
            Role::Onset
        } else if pos < s.onset.len() + s.nucleus.len() {
            Role::Nucleus
        } else {
            Role::Coda
        };
        let prev = if pos == 0 {
            left
        } else {
            Some(&units[pos - 1].phoneme.phoneme)
        };
        let next = if pos + 1 == units.len() {
            right
        } else {
            Some(&units[pos + 1].phoneme.phoneme)
        };
        domains.push(candidates(
            p,
            u,
            Location {
                frame: Frame {
                    left: prev,
                    right: next,
                    first,
                    last,
                },
                role,
                pos,
                size: units.len(),
            },
        )?);
    }
    if let Some(fixed) = fixed {
        if fixed.len() != domains.len() {
            return Err(conflict(
                "word.outputs",
                "output count differs from phoneme count",
            ));
        }
        for (domain, output) in domains.iter_mut().zip(fixed) {
            if let Some(output) = output {
                complete::validate_output(output, &p.inventory)?;
                domain.retain(|u| u.output == output.segments);
                if domain.is_empty() {
                    return Err(conflict(
                        "word.outputs",
                        "given physical output is incompatible with the language/context",
                    ));
                }
            }
        }
    }
    if let Some(goal) = goal {
        for (n, domain) in domains.iter_mut().enumerate() {
            let role = if n < s.onset.len() {
                Role::Onset
            } else if n < s.onset.len() + s.nucleus.len() {
                Role::Nucleus
            } else {
                Role::Coda
            };
            if domain.iter().any(|u| goal.unit(p, u, role)) {
                domain.retain(|u| goal.unit(p, u, role));
                break;
            }
        }
    }
    let nucleus = s.onset.len()..s.onset.len() + s.nucleus.len();
    let qualifies = |u: &RealizedUnit| {
        let r = Realization {
            segments: u.output.clone(),
        };
        if need_voiced {
            voiced(p, &r)
        } else {
            core(p, &r)
        }
    };
    let carrier = nucleus
        .clone()
        .find(|&n| domains[n].iter().any(qualifies))
        .ok_or_else(|| {
            conflict(
                "word.nucleus",
                if need_voiced {
                    "realized nucleus has no voiced core"
                } else {
                    "realized nucleus has no syllabic core"
                },
            )
        })?;
    domains[carrier].retain(qualifies);
    let mut selected: Vec<_> = domains
        .into_iter()
        .map(|d| d[choice.index(d.len())].clone())
        .collect();
    let coda = selected.split_off(s.onset.len() + s.nucleus.len());
    let nucleus = selected.split_off(s.onset.len());
    Ok(RealizedSyllable {
        onset: selected,
        nucleus,
        coda,
        prosody: SyllableProsody::default(),
    })
}
fn stresses<C: Choose>(
    rule: &StressRule,
    known: &[SyllableProsodyDraft],
    choice: &mut C,
) -> Result<Vec<Stress>, ProfileError> {
    let mut result: Vec<_> = known
        .iter()
        .map(|s| s.stress.unwrap_or(Stress::Unstressed))
        .collect();
    let primary: Vec<_> = result
        .iter()
        .enumerate()
        .filter_map(|(n, s)| (*s == Stress::Primary).then_some(n))
        .collect();
    if primary.len() > 1 {
        return Err(conflict("word.stress", "multiple primary stresses"));
    }
    let secondary = result.contains(&Stress::Secondary);
    if secondary && !rule.allows_secondary() {
        return Err(conflict("word.stress", "secondary stress is forbidden"));
    }
    match rule {
        StressRule::None => {
            if !primary.is_empty() || secondary {
                return Err(conflict("word.stress", "stress is forbidden"));
            }
        }
        StressRule::Fixed { .. } => {
            let index = rule
                .primary_index(known.len())
                .map_err(|e| conflict("word.stress", e))?
                .unwrap();
            if known[index].stress.is_some_and(|s| s != Stress::Primary)
                || primary.iter().any(|n| *n != index)
            {
                return Err(conflict(
                    "word.stress",
                    "given stress contradicts fixed position",
                ));
            }
            result[index] = Stress::Primary;
        }
        StressRule::Lexical {
            require_primary, ..
        } => {
            if primary.is_empty() && (*require_primary || secondary) {
                let positions: Vec<_> = known
                    .iter()
                    .enumerate()
                    .filter_map(|(n, s)| s.stress.is_none().then_some(n))
                    .collect();
                if positions.is_empty() {
                    return Err(conflict(
                        "word.stress",
                        "primary stress required but every position is fixed otherwise",
                    ));
                }
                result[positions[choice.index(positions.len())]] = Stress::Primary;
            }
        }
    }
    Ok(result)
}
pub(super) fn word<C: Choose>(
    plan: Arc<Plan>,
    d: WordDescription,
    choice: &mut C,
) -> Result<PronouncedWord, ProfileError> {
    word_with_goal(plan, d, choice, None)
}
pub(super) fn word_with_goal<C: Choose>(
    plan: Arc<Plan>,
    d: WordDescription,
    choice: &mut C,
    goal: Option<&Goal>,
) -> Result<PronouncedWord, ProfileError> {
    let known = d
        .prosody
        .unwrap_or_else(|| vec![SyllableProsodyDraft::default(); d.syllables.len()]);
    if known.len() != d.syllables.len() {
        return Err(conflict(
            "word.prosody",
            "annotation count differs from syllable count",
        ));
    }
    if d.outputs
        .as_ref()
        .is_some_and(|outputs| outputs.len() != d.syllables.len())
    {
        return Err(conflict(
            "word.outputs",
            "output syllable count differs from input",
        ));
    }
    let stress = stresses(&plan.stress, &known, choice)?;
    let mut syllables = vec![];
    let mut seen_goal = false;
    for (n, s) in d.syllables.iter().enumerate() {
        let left = n
            .checked_sub(1)
            .and_then(|n| d.syllables[n].segments().next_back())
            .map(|u| &u.phoneme.phoneme);
        let right = d
            .syllables
            .get(n + 1)
            .and_then(|s| s.segments().next())
            .map(|u| &u.phoneme.phoneme);
        let need = plan.tone.presence == Presence::Required
            || matches!(known[n].tone, Some(ToneAnnotation::Present(_)));
        let mut out = syllable(
            &plan,
            s,
            Frame {
                left,
                right,
                first: n == 0,
                last: n + 1 == d.syllables.len(),
            },
            need,
            d.outputs.as_ref().map(|outputs| outputs[n].as_slice()),
            goal.filter(|_| !seen_goal),
            choice,
        )?;
        seen_goal |= goal.is_some_and(|g| g.syllable(&plan, &out));
        let has_voice = out.nucleus.iter().any(|u| {
            voiced(
                &plan,
                &Realization {
                    segments: u.output.clone(),
                },
            )
        });
        let tone = match &known[n].tone {
            Some(ToneAnnotation::Absent) => {
                if plan.tone.presence == Presence::Required {
                    return Err(conflict("word.tone", "tone is required"));
                }
                None
            }
            Some(ToneAnnotation::Present(t)) => {
                if plan.tone.presence == Presence::Forbidden
                    || !plan.tone.inventory.contains(t)
                    || !has_voice
                {
                    return Err(conflict(
                        "word.tone",
                        "given tone is not permitted on this nucleus",
                    ));
                }
                Some(t.clone())
            }
            None if plan.tone.presence == Presence::Forbidden || !has_voice => None,
            None => {
                let optional = usize::from(plan.tone.presence == Presence::Optional);
                let index = choice.index(plan.tone.inventory.len() + optional);
                if optional == 1 && index == 0 {
                    None
                } else {
                    Some(plan.tone.inventory[index - optional].clone())
                }
            }
        };
        out.prosody = SyllableProsody {
            stress: stress[n],
            tone,
        };
        syllables.push(out);
    }
    if goal.is_some() && !seen_goal {
        return Err(conflict(
            "requirements",
            "no witness for requested realization",
        ));
    }
    Ok(PronouncedWord { syllables, plan })
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum Goal {
    Voice,
    Role {
        phoneme: PhonemeId,
        role: RealizationRole,
    },
}
impl Goal {
    fn unit(&self, p: &Plan, u: &RealizedUnit, role: Role) -> bool {
        let r = Realization {
            segments: u.output.clone(),
        };
        match self {
            Self::Voice => role == Role::Nucleus && voiced(p, &r),
            Self::Role {
                phoneme,
                role: needed,
            } => {
                &u.phoneme.phoneme == phoneme
                    && match needed {
                        RealizationRole::Margin => role != Role::Nucleus,
                        RealizationRole::Nucleus => role == Role::Nucleus,
                        RealizationRole::Core => role == Role::Nucleus && core(p, &r),
                        RealizationRole::VoicedCore => role == Role::Nucleus && voiced(p, &r),
                    }
            }
        }
    }
    fn syllable(&self, p: &Plan, s: &RealizedSyllable) -> bool {
        [
            (Role::Onset, &s.onset),
            (Role::Nucleus, &s.nucleus),
            (Role::Coda, &s.coda),
        ]
        .iter()
        .any(|(role, us)| us.iter().any(|u| self.unit(p, u, *role)))
    }
    pub(super) fn word(&self, p: &Plan, w: &PronouncedWord) -> bool {
        w.syllables.iter().any(|s| self.syllable(p, s))
    }
}

/// One pending syllable and a fulfilled-obligation bit keep the graph finite.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct State {
    pending: Option<PhonemicSyllable>,
    left: Option<PhonemeId>,
    first: bool,
    depth: usize,
    seen_goal: bool,
}
pub(super) struct Monitor<'a> {
    pub plan: &'a Plan,
    pub minimum: usize,
    pub goal: Option<Goal>,
}
impl Observer for Monitor<'_> {
    type State = State;
    fn initial(&self) -> State {
        State {
            pending: None,
            left: None,
            first: true,
            depth: 0,
            seen_goal: false,
        }
    }
    fn advance(
        &self,
        state: &State,
        s: &PhonemicSyllable,
        first: bool,
        last: bool,
    ) -> Result<Option<State>, PhonotacticError> {
        let attempt = || -> Result<State, ProfileError> {
            let mut seen = state.seen_goal;
            let next = s.segments().next().map(|u| &u.phoneme.phoneme);
            let left = if let Some(previous) = &state.pending {
                let out = syllable(
                    self.plan,
                    previous,
                    Frame {
                        left: state.left.as_ref(),
                        right: next,
                        first: state.first,
                        last: false,
                    },
                    self.plan.tone.presence == Presence::Required,
                    None,
                    self.goal.as_ref().filter(|_| !seen),
                    &mut First,
                )?;
                seen |= self
                    .goal
                    .as_ref()
                    .is_some_and(|g| g.syllable(self.plan, &out));
                previous
                    .segments()
                    .next_back()
                    .map(|u| u.phoneme.phoneme.clone())
            } else {
                None
            };
            let depth = state.depth.saturating_add(1).min(self.minimum);
            if last {
                if depth < self.minimum {
                    return Err(conflict(
                        "word.stress",
                        "word is too short for fixed stress",
                    ));
                }
                let out = syllable(
                    self.plan,
                    s,
                    Frame {
                        left: left.as_ref(),
                        right: None,
                        first,
                        last: true,
                    },
                    self.plan.tone.presence == Presence::Required,
                    None,
                    self.goal.as_ref().filter(|_| !seen),
                    &mut First,
                )?;
                seen |= self
                    .goal
                    .as_ref()
                    .is_some_and(|g| g.syllable(self.plan, &out));
                if self.goal.is_some() && !seen {
                    return Err(conflict(
                        "requirements",
                        "word does not witness the requested realization",
                    ));
                }
            }
            Ok(State {
                pending: Some(s.clone()),
                left,
                first,
                depth,
                seen_goal: seen,
            })
        };
        match attempt() {
            Ok(s) => Ok(Some(s)),
            Err(e) if e.kind == ProfileErrorKind::Unsupported => Err(e.into()),
            Err(_) => Ok(None),
        }
    }
}
pub(super) fn supports_core(i: &PhonemeInventory, r: &Realization, need_voiced: bool) -> bool {
    r.segments.iter().all(|s| {
        i.catalog()
            .get(&s.sound)
            .is_some_and(|s| !s.is_consonant() || s.can_be_nucleus())
    }) && r.segments.iter().any(|s| {
        i.catalog().get(&s.sound).is_some_and(|s| {
            s.can_be_nucleus()
                && (!need_voiced
                    || match s.features() {
                        SoundFeatures::Consonant(f) => f.voicing == Voicing::Voiced,
                        SoundFeatures::Vowel(f) => f.voicing == Voicing::Voiced,
                    })
        })
    })
}
pub(super) fn contrast(
    rules: &PhonotacticRules,
    plan: &Arc<Plan>,
    e: &ContrastEvidence,
) -> Result<bool, ProfileError> {
    if e.left == e.right
        || !plan.inventory.phonemes().contains_key(&e.left)
        || !plan.inventory.phonemes().contains_key(&e.right)
    {
        return Err(conflict(
            "contrast_evidence",
            "distinct known phonemes required",
        ));
    }
    crate::phonotactics::check_phonemic(rules, &plan.inventory, e.frame.syllables.clone())?;
    let original = word(plan.clone(), e.frame.clone(), &mut First)?;
    for (n, s) in e.frame.syllables.iter().enumerate() {
        let units: Vec<_> = s.segments().collect();
        for (pos, u) in units
            .iter()
            .enumerate()
            .filter(|(_, u)| u.phoneme.phoneme == e.left)
        {
            let mut other = e.frame.clone();
            other.outputs = None;
            let role = if pos < s.onset.len() {
                Role::Onset
            } else if pos < s.onset.len() + s.nucleus.len() {
                Role::Nucleus
            } else {
                Role::Coda
            };
            let slot = if role == Role::Onset {
                &mut other.syllables[n].onset[pos]
            } else if role == Role::Nucleus {
                &mut other.syllables[n].nucleus[pos - s.onset.len()]
            } else {
                &mut other.syllables[n].coda[pos - s.onset.len() - s.nucleus.len()]
            };
            slot.phoneme.phoneme = e.right.clone();
            if crate::phonotactics::check_phonemic(rules, &plan.inventory, other.syllables.clone())
                .is_err()
            {
                continue;
            }
            let Ok(alternative) = word(plan.clone(), other, &mut First) else {
                continue;
            };
            if original.ipa() == alternative.ipa() {
                continue;
            }
            let left = if pos > 0 {
                Some(&units[pos - 1].phoneme.phoneme)
            } else {
                n.checked_sub(1)
                    .and_then(|n| e.frame.syllables[n].segments().next_back())
                    .map(|u| &u.phoneme.phoneme)
            };
            let right = if pos + 1 < units.len() {
                Some(&units[pos + 1].phoneme.phoneme)
            } else {
                e.frame
                    .syllables
                    .get(n + 1)
                    .and_then(|s| s.segments().next())
                    .map(|u| &u.phoneme.phoneme)
            };
            let loc = || Location {
                frame: Frame {
                    left,
                    right,
                    first: n == 0,
                    last: n + 1 == e.frame.syllables.len(),
                },
                role,
                pos,
                size: units.len(),
            };
            let a = candidates(plan, u, loc())?;
            let mut swapped = (*u).clone();
            swapped.phoneme.phoneme = e.right.clone();
            let b = candidates(plan, &swapped, loc())?;
            if a.iter().all(|a| b.iter().all(|b| a.output != b.output)) {
                return Ok(true);
            }
        }
    }
    Ok(false)
}
pub(super) fn word_description(w: &PronouncedWord) -> WordDescription {
    let unit = |u: &RealizedUnit| PhonemicSegment {
        phoneme: u.phoneme.clone(),
        duration: match u.timing {
            ResolvedTiming::Reference => None,
            ResolvedTiming::Scalar(d) => Some(d),
        },
    };
    WordDescription {
        syllables: w
            .syllables
            .iter()
            .map(|s| PhonemicSyllable {
                onset: s.onset.iter().map(unit).collect(),
                nucleus: s.nucleus.iter().map(unit).collect(),
                coda: s.coda.iter().map(unit).collect(),
            })
            .collect(),
        outputs: Some(
            w.syllables
                .iter()
                .map(|s| {
                    s.units()
                        .map(|u| {
                            Some(Realization {
                                segments: u.output.clone(),
                            })
                        })
                        .collect()
                })
                .collect(),
        ),
        prosody: Some(
            w.syllables
                .iter()
                .map(|s| SyllableProsodyDraft {
                    stress: Some(s.prosody.stress),
                    tone: Some(
                        s.prosody
                            .tone
                            .clone()
                            .map(ToneAnnotation::Present)
                            .unwrap_or(ToneAnnotation::Absent),
                    ),
                })
                .collect(),
        ),
    }
}
