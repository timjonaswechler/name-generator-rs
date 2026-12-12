use super::*;
use crate::prosody::WordEdge;

#[derive(Clone, Default)]
pub(super) struct Progress {
    depth: usize,
    primary: bool,
    secondary: bool,
    after: usize,
}
impl Progress {
    pub(super) fn choices(&self, rule: &StressRule) -> Vec<Stress> {
        match rule {
            StressRule::None => vec![Stress::Unstressed],
            StressRule::Fixed {
                edge: WordEdge::Start,
                offset,
                ..
            } if self.depth == *offset && !self.primary => vec![Stress::Primary],
            StressRule::Fixed {
                edge: WordEdge::End,
                offset,
                ..
            } if self.primary && self.after >= *offset => vec![],
            _ => {
                let mut out = vec![Stress::Unstressed];
                if rule.allows_secondary() {
                    out.push(Stress::Secondary);
                }
                if !self.primary
                    && matches!(
                        rule,
                        StressRule::Lexical { .. }
                            | StressRule::Fixed {
                                edge: WordEdge::End,
                                ..
                            }
                    )
                {
                    out.push(Stress::Primary);
                }
                out
            }
        }
    }
    pub(super) fn advance(&self, rule: &StressRule, stress: Stress) -> Self {
        let mut next = self.clone();
        match rule {
            StressRule::Fixed {
                edge: WordEdge::Start,
                offset,
                ..
            } => next.depth = self.depth.saturating_add(1).min(offset.saturating_add(1)),
            StressRule::Fixed {
                edge: WordEdge::End,
                ..
            } if self.primary => next.after = self.after + 1,
            _ => (),
        }
        next.primary |= stress == Stress::Primary;
        next.secondary |= stress == Stress::Secondary;
        next
    }
    pub(super) fn accepts(&self, rule: &StressRule) -> bool {
        match rule {
            StressRule::None => true,
            StressRule::Fixed {
                edge: WordEdge::End,
                offset,
                ..
            } => self.primary && self.after == *offset,
            StressRule::Fixed { .. } => self.primary,
            StressRule::Lexical {
                require_primary, ..
            } => self.primary || (!require_primary && !self.secondary),
        }
    }
}
