use super::*;

type Row = Vec<BTreeSet<PhonemeId>>;
struct Shape {
    shape: SyllableShape,
    rows: Vec<Row>,
}
/// A prefix trie of the union, not one weighted branch per matching analysis.
pub(super) struct Raw {
    groups: Vec<Shape>,
    active: Option<Shape>,
    scope: PhonologyId,
    prefix: Vec<PhonemeId>,
    choices: Vec<Vec<PhonemeId>>,
}
impl Raw {
    pub(super) fn new<R: Rng + ?Sized>(
        language: &CompletedLanguage,
        first: bool,
        last: bool,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Self, Failure> {
        let rows = crate::phonotactics::candidate_domains(
            language.model.rules(),
            language.inventory(),
            first,
            last,
            budget,
        )?;
        let mut by_shape: BTreeMap<SyllableShape, BTreeSet<Row>> = BTreeMap::new();
        for (shape, domains) in rows {
            charge(budget, "sampling.pattern_union")?;
            if domains.iter().any(Vec::is_empty) {
                continue;
            }
            by_shape.entry(shape).or_default().insert(
                domains
                    .into_iter()
                    .map(|d| d.into_iter().collect())
                    .collect(),
            );
        }
        let mut groups: Vec<_> = by_shape
            .into_iter()
            .rev()
            .map(|(shape, rows)| Shape {
                shape,
                rows: rows.into_iter().collect(),
            })
            .collect();
        order.shuffle(&mut groups, rng);
        Ok(Self {
            groups,
            active: None,
            scope: language.inventory().id().clone(),
            prefix: vec![],
            choices: vec![],
        })
    }
    fn options<R: Rng + ?Sized>(&self, order: Order, rng: &mut R) -> Vec<PhonemeId> {
        let group = self.active.as_ref().unwrap();
        let pos = self.prefix.len();
        let ids: BTreeSet<_> = group
            .rows
            .iter()
            .filter(|row| {
                self.prefix
                    .iter()
                    .enumerate()
                    .all(|(n, p)| row[n].contains(p))
            })
            .flat_map(|row| row[pos].iter().cloned())
            .collect();
        let mut ids: Vec<_> = ids.into_iter().rev().collect();
        order.shuffle(&mut ids, rng);
        ids
    }
    pub(super) fn next<R: Rng + ?Sized>(
        &mut self,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Option<PhonemicSyllable>, Failure> {
        loop {
            charge(budget, "sampling.syllable_prefixes")?;
            if self.active.is_none() {
                self.active = self.groups.pop();
                if self.active.is_none() {
                    return Ok(None);
                }
                self.prefix.clear();
                self.choices.clear();
                self.choices.push(self.options(order, rng));
            }
            let Some(options) = self.choices.last_mut() else {
                self.active = None;
                continue;
            };
            let Some(id) = options.pop() else {
                self.choices.pop();
                self.prefix.truncate(self.choices.len().saturating_sub(1));
                continue;
            };
            self.prefix.truncate(self.choices.len() - 1);
            self.prefix.push(id);
            let shape = self.active.as_ref().unwrap().shape;
            if self.prefix.len() == shape.onset + shape.nucleus + shape.coda {
                let mut units: Vec<_> = self
                    .prefix
                    .iter()
                    .cloned()
                    .map(|phoneme| {
                        PhonemicSegment::from(PhonemeRef {
                            phonology: self.scope.clone(),
                            phoneme,
                        })
                    })
                    .collect();
                let coda = units.split_off(shape.onset + shape.nucleus);
                let nucleus = units.split_off(shape.onset);
                return Ok(Some(PhonemicSyllable {
                    onset: units,
                    nucleus,
                    coda,
                }));
            }
            self.choices.push(self.options(order, rng));
        }
    }
}
#[derive(Clone, PartialEq, Eq)]
pub(super) struct Label {
    pub syllable: PhonemicSyllable,
    pub prosody: SyllableProsodyDraft,
}
pub(super) struct Variants {
    base: PhonemicSyllable,
    durations: Vec<Vec<Option<Duration>>>,
    tones: Vec<Option<Tone>>,
    stresses: Vec<Stress>,
    indices: Vec<usize>,
    done: bool,
}
impl Variants {
    pub(super) fn new<R: Rng + ?Sized>(
        plan: &Plan,
        base: PhonemicSyllable,
        stress: &stress::Progress,
        order: Order,
        rng: &mut R,
    ) -> Self {
        let durations: Vec<_> = base
            .segments()
            .map(|u| {
                let mut ds: Vec<_> = match &plan.timing[&u.phoneme.phoneme] {
                    TimingRule::Reference => vec![None],
                    TimingRule::Scalar { allowed, .. } => {
                        allowed.iter().map(|d| Some(*d)).collect()
                    }
                };
                order.shuffle(&mut ds, rng);
                ds
            })
            .collect();
        let mut tones: Vec<_> = match plan.tone.presence {
            Presence::Forbidden => vec![None],
            Presence::Optional => std::iter::once(None)
                .chain(plan.tone.inventory.iter().cloned().map(Some))
                .collect(),
            Presence::Required => plan.tone.inventory.iter().cloned().map(Some).collect(),
        };
        let mut stresses = stress.choices(&plan.stress);
        order.shuffle(&mut tones, rng);
        order.shuffle(&mut stresses, rng);
        let done = durations.iter().any(Vec::is_empty) || tones.is_empty() || stresses.is_empty();
        Self {
            indices: vec![0; durations.len() + 2],
            base,
            durations,
            tones,
            stresses,
            done,
        }
    }
    pub(super) fn next(&mut self, budget: &mut Budget) -> Result<Option<Label>, Failure> {
        if self.done {
            return Ok(None);
        }
        charge(budget, "sampling.logical_variants")?;
        let mut syllable = self.base.clone();
        for (n, u) in syllable
            .onset
            .iter_mut()
            .chain(&mut syllable.nucleus)
            .chain(&mut syllable.coda)
            .enumerate()
        {
            u.duration = self.durations[n][self.indices[n]];
        }
        let tone = self.tones[self.indices[self.durations.len()]]
            .clone()
            .map(ToneAnnotation::Present)
            .unwrap_or(ToneAnnotation::Absent);
        let stress = self.stresses[self.indices[self.durations.len() + 1]];
        self.done = true;
        for n in (0..self.indices.len()).rev() {
            let len = if n < self.durations.len() {
                self.durations[n].len()
            } else if n == self.durations.len() {
                self.tones.len()
            } else {
                self.stresses.len()
            };
            self.indices[n] += 1;
            if self.indices[n] < len {
                self.done = false;
                break;
            }
            self.indices[n] = 0;
        }
        Ok(Some(Label {
            syllable,
            prosody: SyllableProsodyDraft {
                stress: Some(stress),
                tone: Some(tone),
            },
        }))
    }
}
