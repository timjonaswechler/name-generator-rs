use super::syllables::{Label, Raw, Variants};
use super::*;
use crate::phonotactics::Continuation;

#[derive(Clone)]
struct Cursor {
    m3: Continuation,
    pending: Option<Label>,
    left: Option<PhonemeId>,
    pending_first: bool,
    stress: stress::Progress,
}
fn physical(plan: &Plan, label: &Label, frame: realize::Frame<'_>) -> Result<bool, Failure> {
    let need = plan.tone.presence == Presence::Required
        || matches!(label.prosody.tone, Some(ToneAnnotation::Present(_)));
    match realize::syllable(
        plan,
        &label.syllable,
        frame,
        need,
        None,
        None,
        &mut realize::First,
    ) {
        Ok(_) => Ok(true),
        Err(e) if e.kind == ProfileErrorKind::Unsupported => Err(e.into()),
        Err(_) => Ok(false),
    }
}
fn last_id(s: &PhonemicSyllable) -> Option<PhonemeId> {
    s.segments().next_back().map(|u| u.phoneme.phoneme.clone())
}
impl Cursor {
    fn initial(language: &CompletedLanguage) -> Self {
        Self {
            m3: Continuation::new(language.model.rules()),
            pending: None,
            left: None,
            pending_first: true,
            stress: stress::Progress::default(),
        }
    }
    fn previous_ok(
        &self,
        language: &CompletedLanguage,
        next: &PhonemicSyllable,
    ) -> Result<bool, Failure> {
        if let Some(previous) = &self.pending {
            physical(
                &language.plan,
                previous,
                realize::Frame {
                    left: self.left.as_ref(),
                    right: next.segments().next().map(|u| &u.phoneme.phoneme),
                    first: self.pending_first,
                    last: false,
                },
            )
        } else {
            Ok(true)
        }
    }
    fn advance(&self, label: Label, m3: Continuation, first: bool, rule: &StressRule) -> Self {
        Self {
            m3,
            left: self.pending.as_ref().and_then(|p| last_id(&p.syllable)),
            pending: Some(label.clone()),
            pending_first: first,
            stress: self.stress.advance(rule, label.prosody.stress.unwrap()),
        }
    }
}
/// Flat arena: paths, not continuation states, own exhaustion. No recursive drop.
#[derive(Default)]
struct ClosedNode {
    closed: bool,
    children: Vec<(Label, usize)>,
}
struct ClosedPaths {
    nodes: Vec<ClosedNode>,
}
impl ClosedPaths {
    fn new() -> Self {
        Self {
            nodes: vec![ClosedNode::default()],
        }
    }
    fn child(
        &mut self,
        parent: usize,
        label: &Label,
        budget: &mut Budget,
    ) -> Result<usize, Failure> {
        for (known, id) in &self.nodes[parent].children {
            charge(budget, "sampling.closed_prefixes")?;
            if known == label {
                return Ok(*id);
            }
        }
        charge(budget, "sampling.closed_prefixes")?;
        let id = self.nodes.len();
        self.nodes.push(ClosedNode::default());
        self.nodes[parent].children.push((label.clone(), id));
        Ok(id)
    }
}
struct Frame {
    node: usize,
    cursor: Cursor,
    raw: Raw,
    variants: Option<Variants>,
    next_m3: Option<Continuation>,
}
impl Frame {
    fn new<R: Rng + ?Sized>(
        language: &CompletedLanguage,
        cursor: Cursor,
        depth: usize,
        length: usize,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Self, Failure> {
        Ok(Self {
            node: 0,
            raw: Raw::new(
                language,
                depth == 0,
                depth + 1 == length,
                order,
                budget,
                rng,
            )?,
            cursor,
            variants: None,
            next_m3: None,
        })
    }
    fn next<R: Rng + ?Sized>(
        &mut self,
        language: &CompletedLanguage,
        last: bool,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Option<(Label, Continuation)>, Failure> {
        loop {
            if let Some(variants) = &mut self.variants {
                if let Some(label) = variants.next(budget)? {
                    return Ok(Some((label, self.next_m3.as_ref().unwrap().clone())));
                }
                self.variants = None;
            }
            let Some(raw) = self.raw.next(order, budget, rng)? else {
                return Ok(None);
            };
            let Some(next) =
                self.cursor
                    .m3
                    .advance(language.model.rules(), language.inventory(), &raw, last)?
            else {
                continue;
            };
            if !self.cursor.previous_ok(language, &raw)? {
                continue;
            }
            self.next_m3 = Some(next);
            self.variants = Some(Variants::new(
                &language.plan,
                raw,
                &self.cursor.stress,
                order,
                rng,
            ));
        }
    }
}
/// Fresh local choices per output, with persistent exhaustion of labelled paths.
pub(super) struct Walker {
    length: usize,
    stack: Vec<Frame>,
    path: Vec<Label>,
    closed: ClosedPaths,
    restart: bool,
}
impl Walker {
    pub(super) fn new<R: Rng + ?Sized>(
        language: &CompletedLanguage,
        length: usize,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Self, Failure> {
        let root = Frame::new(
            language,
            Cursor::initial(language),
            0,
            length,
            order,
            budget,
            rng,
        )?;
        Ok(Self {
            length,
            stack: vec![root],
            path: vec![],
            closed: ClosedPaths::new(),
            restart: false,
        })
    }
    pub(super) fn next<R: Rng + ?Sized>(
        &mut self,
        language: &CompletedLanguage,
        order: Order,
        budget: &mut Budget,
        rng: &mut R,
    ) -> Result<Option<PronouncedWord>, Failure> {
        if self.closed.nodes[0].closed {
            return Ok(None);
        }
        if self.restart {
            self.stack.clear();
            self.path.clear();
            self.stack.push(Frame::new(
                language,
                Cursor::initial(language),
                0,
                self.length,
                order,
                budget,
                rng,
            )?);
            self.restart = false;
        }
        loop {
            let depth = self.path.len();
            let Some(frame) = self.stack.last_mut() else {
                return Ok(None);
            };
            charge(budget, "sampling.word_prefixes")?;
            let last = depth + 1 == self.length;
            let Some((label, m3)) = frame.next(language, last, order, budget, rng)? else {
                self.closed.nodes[frame.node].closed = true;
                self.stack.pop();
                if !self.stack.is_empty() {
                    self.path.pop();
                }
                continue;
            };
            let child_node = self.closed.child(frame.node, &label, budget)?;
            if self.closed.nodes[child_node].closed {
                continue;
            }
            let next = frame
                .cursor
                .advance(label.clone(), m3, depth == 0, &language.plan.stress);
            if last {
                // A fixed complete label path is attempted at most once, including
                // rejected paths. Free allophones do not create new logical forms.
                self.closed.nodes[child_node].closed = true;
                if !next.stress.accepts(&language.plan.stress) {
                    continue;
                }
                let left = frame
                    .cursor
                    .pending
                    .as_ref()
                    .and_then(|p| last_id(&p.syllable));
                if !physical(
                    &language.plan,
                    &label,
                    realize::Frame {
                        left: left.as_ref(),
                        right: None,
                        first: depth == 0,
                        last: true,
                    },
                )? {
                    continue;
                }
                let input = WordDescription {
                    syllables: self
                        .path
                        .iter()
                        .chain(std::iter::once(&label))
                        .map(|l| l.syllable.clone())
                        .collect(),
                    prosody: Some(
                        self.path
                            .iter()
                            .chain(std::iter::once(&label))
                            .map(|l| l.prosody.clone())
                            .collect(),
                    ),
                    outputs: None,
                };
                charge(budget, "sampling.complete_words")?;
                if let Err(e) = language.model.validate_word(input.syllables.clone()) {
                    if e.kind == PhonotacticErrorKind::Unsupported {
                        return Err(e.into());
                    }
                    continue;
                }
                let result = if order == Order::Ordered {
                    realize::word(language.plan.clone(), input, &mut realize::First)
                } else {
                    realize::word(language.plan.clone(), input, &mut realize::Random(rng))
                };
                match result {
                    Ok(word) => {
                        self.restart = order == Order::Random;
                        return Ok(Some(word));
                    }
                    Err(e) if e.kind == ProfileErrorKind::Unsupported => return Err(e.into()),
                    Err(_) => continue,
                }
            } else {
                if next.stress.choices(&language.plan.stress).is_empty() {
                    self.closed.nodes[child_node].closed = true;
                    continue;
                }
                let mut child =
                    Frame::new(language, next, depth + 1, self.length, order, budget, rng)?;
                child.node = child_node;
                self.path.push(label);
                self.stack.push(child);
            }
        }
    }
}
