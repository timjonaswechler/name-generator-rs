mod lengths;
pub(crate) use lengths::{observed_lengths, LengthSet};

use super::validate::{self, Edge};
use super::*;
use std::collections::VecDeque;

struct Product {
    domains: Vec<Vec<PhonemeId>>,
    indices: Vec<usize>,
    done: bool,
}
impl Product {
    fn new(domains: Vec<Vec<PhonemeId>>) -> Self {
        let done = domains.iter().any(Vec::is_empty);
        Self {
            indices: vec![0; domains.len()],
            domains,
            done,
        }
    }
}
impl Iterator for Product {
    type Item = Vec<PhonemeId>;
    fn next(&mut self) -> Option<Self::Item> {
        if self.done {
            return None;
        }
        let value = self
            .domains
            .iter()
            .zip(&self.indices)
            .map(|(d, n)| d[*n].clone())
            .collect();
        self.done = true;
        for n in (0..self.indices.len()).rev() {
            self.indices[n] += 1;
            if self.indices[n] < self.domains[n].len() {
                self.done = false;
                break;
            }
            self.indices[n] = 0;
        }
        Some(value)
    }
}
struct Spec {
    shape: SyllableShape,
    product: Product,
}
struct Syllables {
    specs: VecDeque<Spec>,
    scope: PhonologyId,
}
impl Iterator for Syllables {
    type Item = PhonemicSyllable;
    fn next(&mut self) -> Option<Self::Item> {
        loop {
            let spec = self.specs.front_mut()?;
            if let Some(ids) = spec.product.next() {
                let mut units: Vec<_> = ids
                    .into_iter()
                    .map(|phoneme| {
                        PhonemicSegment::from(PhonemeRef {
                            phonology: self.scope.clone(),
                            phoneme,
                        })
                    })
                    .collect();
                let coda = units.split_off(spec.shape.onset + spec.shape.nucleus);
                let nucleus = units.split_off(spec.shape.onset);
                return Some(PhonemicSyllable {
                    onset: units,
                    nucleus,
                    coda,
                });
            }
            self.specs.pop_front();
        }
    }
}

fn patterns(
    p: &PositionRule,
    count: usize,
    first: bool,
    last: bool,
    start: usize,
    total: usize,
) -> Vec<Vec<Selector>> {
    if count == 0 {
        return if p.presence == Presence::Required {
            vec![]
        } else {
            vec![vec![]]
        };
    }
    if p.presence == Presence::Forbidden {
        return vec![];
    }
    p.patterns
        .iter()
        .filter(|p| {
            p.slots.len() == count
                && validate::anchor(p.anchor, first, last, start, start + count, total)
        })
        .map(|p| p.slots.clone())
        .collect()
}
fn candidates(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    first: bool,
    last: bool,
    budget: &mut Budget,
) -> Result<Syllables, PhonotacticError> {
    let mut specs = VecDeque::new();
    for &shape in &r.shapes {
        let size = shape.onset + shape.nucleus + shape.coda;
        let onset = patterns(&r.onset, shape.onset, first, last, 0, size);
        let nucleus = patterns(&r.nucleus, shape.nucleus, first, last, shape.onset, size);
        let coda = patterns(
            &r.coda,
            shape.coda,
            first,
            last,
            shape.onset + shape.nucleus,
            size,
        );
        for a in &onset {
            for n in &nucleus {
                for c in &coda {
                    budget.step("search.patterns")?;
                    let domains = a
                        .iter()
                        .chain(n)
                        .chain(c)
                        .enumerate()
                        .map(|(n, s)| {
                            validate::select(s, i).map(|ids| {
                                let role = if n >= shape.onset && n < shape.onset + shape.nucleus {
                                    RealizationRole::Nucleus
                                } else {
                                    RealizationRole::Margin
                                };
                                let mut ids: Vec<_> = ids
                                    .into_iter()
                                    .filter(|id| {
                                        i.realization_support(id, role)
                                            != Some(RealizationSupport::Unavailable)
                                    })
                                    .collect();
                                ids.sort_by_key(|id| {
                                    let priority = if role == RealizationRole::Nucleus {
                                        RealizationRole::Core
                                    } else {
                                        role
                                    };
                                    match i.realization_support(id, priority) {
                                        Some(RealizationSupport::Available) => 0,
                                        Some(RealizationSupport::Unresolved) => 1,
                                        _ => 2,
                                    }
                                });
                                ids
                            })
                        })
                        .collect::<Result<Vec<_>, _>>()?;
                    specs.push_back(Spec {
                        shape,
                        product: Product::new(domains),
                    });
                }
            }
        }
    }
    Ok(Syllables {
        specs,
        scope: i.id().clone(),
    })
}

type PatternDomains = Vec<(SyllableShape, Vec<Vec<PhonemeId>>)>;
/// Domain rows describe a union of Cartesian products, not separate weighted analyses.
pub(crate) fn candidate_domains(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    first: bool,
    last: bool,
    budget: &mut Budget,
) -> Result<PatternDomains, PhonotacticError> {
    Ok(candidates(r, i, first, last, budget)?
        .specs
        .into_iter()
        .map(|s| (s.shape, s.product.domains))
        .collect())
}
/// M3 continuation without a stored representative word path.
#[derive(Clone)]
pub(crate) struct Continuation {
    previous: Option<Edge>,
    harmony: Vec<Option<usize>>,
}
impl Continuation {
    pub(crate) fn new(r: &PhonotacticRules) -> Self {
        Self {
            previous: None,
            harmony: vec![None; r.harmony.len()],
        }
    }
    pub(crate) fn advance(
        &self,
        r: &PhonotacticRules,
        i: &PhonemeInventory,
        s: &PhonemicSyllable,
        last: bool,
    ) -> Result<Option<Self>, PhonotacticError> {
        let check = || -> Result<Self, PhonotacticError> {
            validate::local(r, i, s, self.previous.is_none(), last, 0)?;
            let harmony = validate::advance(r, i, s, self.previous.as_ref(), &self.harmony)?;
            Ok(Self {
                previous: Some(validate::edge(s)),
                harmony,
            })
        };
        match check() {
            Ok(next) => Ok(Some(next)),
            Err(e) if e.kind == PhonotacticErrorKind::Unsupported => Err(e),
            Err(_) => Ok(None),
        }
    }
}

/// Fixed-input search: the cursor only advances, and no phoneme/duration is rewritten.
pub(super) fn syllabify(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    segments: Vec<PhonemicSegment>,
    budget: &mut Budget,
) -> Result<PhonemicWord, PhonotacticError> {
    if segments.is_empty() {
        return Err(conflict("word", "empty word"));
    }
    for unit in &segments {
        if i.resolve(&unit.phoneme).is_none() {
            return Err(conflict(
                "phonemes",
                "unknown phoneme or foreign language context",
            ));
        }
        if unit
            .duration
            .is_some_and(|d| !i.anatomy().prosody.durations.contains(&d))
        {
            return Err(conflict(
                "duration",
                "duration exceeds anatomical capabilities",
            ));
        }
    }
    let mut queue = VecDeque::from([(
        0usize,
        None,
        vec![None; r.harmony.len()],
        Vec::<PhonemicSyllable>::new(),
    )]);
    let mut seen = BTreeSet::new();
    while let Some((cursor, previous, memory, path)) = queue.pop_front() {
        for shape in &r.shapes {
            budget.step("syllabification")?;
            let size = shape.onset + shape.nucleus + shape.coda;
            let Some(end) = cursor
                .checked_add(size)
                .filter(|end| *end <= segments.len())
            else {
                continue;
            };
            let s = PhonemicSyllable {
                onset: segments[cursor..cursor + shape.onset].to_vec(),
                nucleus: segments[cursor + shape.onset..cursor + shape.onset + shape.nucleus]
                    .to_vec(),
                coda: segments[cursor + shape.onset + shape.nucleus..end].to_vec(),
            };
            if validate::local(r, i, &s, cursor == 0, end == segments.len(), path.len()).is_err() {
                continue;
            }
            let Ok(next) = validate::advance(r, i, &s, previous.as_ref(), &memory) else {
                continue;
            };
            let edge = validate::edge(&s);
            let mut extended = path.clone();
            extended.push(s);
            if end == segments.len() {
                return validate::word(r, i, extended);
            }
            if seen.insert((end, edge.clone(), next.clone())) {
                queue.push_back((end, Some(edge), next, extended));
            }
        }
    }
    Err(error(
        PhonotacticErrorKind::NoCompletion,
        "syllabification",
        "no permitted syllabification of the unchanged input",
    ))
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct State {
    previous: Option<Edge>,
    harmony: Vec<Option<usize>>,
    depth: Option<usize>,
}

/// Additional finite state must distinguish prefixes whose future validity differs.
pub(crate) trait Observer {
    type State: Clone + Ord;
    fn initial(&self) -> Self::State;
    fn advance(
        &self,
        state: &Self::State,
        syllable: &PhonemicSyllable,
        first: bool,
        last: bool,
    ) -> Result<Option<Self::State>, PhonotacticError>;
}
struct Unconstrained;
impl Observer for Unconstrained {
    type State = ();
    fn initial(&self) {}
    fn advance(
        &self,
        _: &(),
        _: &PhonemicSyllable,
        _: bool,
        _: bool,
    ) -> Result<Option<()>, PhonotacticError> {
        Ok(Some(()))
    }
}

/// The continuation state is finite: previous edge, harmony memories, first/not
/// first. Exact-length queries additionally track depth; Any has no depth cap.
pub(super) fn find(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    query: WordQuery,
    budget: &mut Budget,
) -> Result<PhonemicWord, PhonotacticError> {
    find_observed(r, i, query, budget, &Unconstrained)
}
pub(crate) fn find_observed<O: Observer>(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    query: WordQuery,
    budget: &mut Budget,
    observer: &O,
) -> Result<PhonemicWord, PhonotacticError> {
    if query == WordQuery::Syllables(0) {
        return Err(conflict("query", "a word requires at least one syllable"));
    }
    let initial = State {
        previous: None,
        harmony: vec![None; r.harmony.len()],
        depth: if matches!(query, WordQuery::Syllables(_)) {
            Some(0)
        } else {
            None
        },
    };
    let extra = observer.initial();
    let mut seen = BTreeSet::from([(initial.clone(), extra.clone())]);
    let mut queue = VecDeque::from([(initial, extra, Vec::<PhonemicSyllable>::new())]);
    while let Some((state, extra, path)) = queue.pop_front() {
        budget.step("search.states")?;
        let first = path.is_empty();
        let may_finish = match query {
            WordQuery::Any => true,
            WordQuery::Syllables(n) => path.len() + 1 == n,
        };
        if may_finish {
            for s in candidates(r, i, first, true, budget)? {
                budget.step("search.words")?;
                if validate::local(r, i, &s, first, true, path.len()).is_ok()
                    && validate::advance(r, i, &s, state.previous.as_ref(), &state.harmony).is_ok()
                    && observer.advance(&extra, &s, first, true)?.is_some()
                {
                    let mut word = path.clone();
                    word.push(s);
                    return validate::word(r, i, word);
                }
            }
        }
        let may_continue = match query {
            WordQuery::Any => true,
            WordQuery::Syllables(n) => path.len() + 1 < n,
        };
        if may_continue {
            for s in candidates(r, i, first, false, budget)? {
                budget.step("search.transitions")?;
                if validate::local(r, i, &s, first, false, path.len()).is_err() {
                    continue;
                }
                let Ok(harmony) =
                    validate::advance(r, i, &s, state.previous.as_ref(), &state.harmony)
                else {
                    continue;
                };
                let next = State {
                    previous: Some(validate::edge(&s)),
                    harmony,
                    depth: if matches!(query, WordQuery::Syllables(_)) {
                        Some(path.len() + 1)
                    } else {
                        None
                    },
                };
                let Some(extra_next) = observer.advance(&extra, &s, first, false)? else {
                    continue;
                };
                if seen.insert((next.clone(), extra_next.clone())) {
                    let mut extended = path.clone();
                    extended.push(s);
                    queue.push_back((next, extra_next, extended));
                }
            }
        }
    }
    Err(error(
        PhonotacticErrorKind::NoCompletion,
        "search",
        "finite M3 continuation graph has no word satisfying this query",
    ))
}
