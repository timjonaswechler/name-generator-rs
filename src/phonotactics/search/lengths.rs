//! Accepted syllable counts of a finite observed continuation graph.
use super::*;

/// Unary regular languages are eventually periodic. No word-length cutoff is used.
#[derive(Debug, Clone)]
pub(crate) struct LengthSet {
    prefix: Vec<bool>,
    cycle: Vec<bool>,
}
impl LengthSet {
    pub(crate) fn contains(&self, n: usize) -> bool {
        if n == 0 {
            return false;
        }
        let k = n - 1;
        if k < self.prefix.len() {
            self.prefix[k]
        } else {
            self.cycle[(k - self.prefix.len()) % self.cycle.len()]
        }
    }
    /// Disjoint arithmetic progressions: first, stride, optional finite count.
    pub(crate) fn progressions(&self) -> Vec<(usize, usize, Option<usize>)> {
        let mut out: Vec<_> = self
            .prefix
            .iter()
            .enumerate()
            .filter(|(_, yes)| **yes)
            .map(|(k, _)| (k + 1, 1, Some(1)))
            .collect();
        out.extend(
            self.cycle
                .iter()
                .enumerate()
                .filter(|(_, yes)| **yes)
                .map(|(k, _)| (self.prefix.len() + k + 1, self.cycle.len(), None)),
        );
        out
    }
}

pub(crate) fn observed_lengths<O: Observer>(
    r: &PhonotacticRules,
    i: &PhonemeInventory,
    budget: &mut Budget,
    observer: &O,
) -> Result<LengthSet, PhonotacticError> {
    type Key<S> = (State, S);
    let root = (
        State {
            previous: None,
            harmony: vec![None; r.harmony.len()],
            depth: None,
        },
        observer.initial(),
    );
    let mut ids: BTreeMap<Key<O::State>, usize> = BTreeMap::from([(root.clone(), 0)]);
    let mut nodes = vec![root];
    let mut edges = vec![];
    let mut ends = vec![];
    let mut cursor = 0;
    while cursor < nodes.len() {
        budget.step("length_graph.states")?;
        let (state, extra) = nodes[cursor].clone();
        let first = state.previous.is_none();
        let mut successors = BTreeSet::new();
        let mut accepting = false;
        for last in [true, false] {
            for s in candidates(r, i, first, last, budget)? {
                budget.step("length_graph.transitions")?;
                match validate::local(r, i, &s, first, last, 0) {
                    Ok(_) => (),
                    Err(e) if e.kind == PhonotacticErrorKind::Unsupported => return Err(e),
                    Err(_) => continue,
                }
                let harmony =
                    match validate::advance(r, i, &s, state.previous.as_ref(), &state.harmony) {
                        Ok(h) => h,
                        Err(e) if e.kind == PhonotacticErrorKind::Unsupported => return Err(e),
                        Err(_) => continue,
                    };
                let Some(next_extra) = observer.advance(&extra, &s, first, last)? else {
                    continue;
                };
                if last {
                    accepting = true;
                    continue;
                }
                let next = (
                    State {
                        previous: Some(validate::edge(&s)),
                        harmony,
                        depth: None,
                    },
                    next_extra,
                );
                let next_id = if let Some(id) = ids.get(&next) {
                    *id
                } else {
                    let id = nodes.len();
                    ids.insert(next.clone(), id);
                    nodes.push(next);
                    id
                };
                successors.insert(next_id);
            }
        }
        edges.push(successors);
        ends.push(accepting);
        cursor += 1;
    }
    // Determinize only the reachable unary subsets, charging every step.
    let mut active = BTreeSet::from([0usize]);
    let mut seen = BTreeMap::new();
    let mut bits = vec![];
    loop {
        budget.step("length_graph.subsets")?;
        if let Some(&start) = seen.get(&active) {
            let cycle = bits.split_off(start);
            return Ok(LengthSet {
                prefix: bits,
                cycle,
            });
        }
        seen.insert(active.clone(), bits.len());
        bits.push(active.iter().any(|id| ends[*id]));
        let mut next = BTreeSet::new();
        for id in active {
            budget.step("length_graph.subset_edges")?;
            next.extend(edges[id].iter().copied());
        }
        active = next;
    }
}
