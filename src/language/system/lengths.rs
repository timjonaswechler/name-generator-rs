//! Basic-form constraints and a fixed, explicit technical length distribution.
use super::*;
use crate::weights::Weight;

/// Probability strictly between zero and one; endpoints cannot silently truncate a tail.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "f64", into = "f64")]
pub struct ContinuationProbability(f64);
impl Eq for ContinuationProbability {}
impl ContinuationProbability {
    pub const HALF: Self = Self(0.5);
    pub fn value(self) -> f64 {
        self.0
    }
}
impl TryFrom<f64> for ContinuationProbability {
    type Error = &'static str;
    fn try_from(v: f64) -> Result<Self, Self::Error> {
        if v.is_finite() && v > 0.0 && v < 1.0 {
            Ok(Self(v))
        } else {
            Err("continuation probability must be finite and strictly between zero and one")
        }
    }
}
impl From<ContinuationProbability> for f64 {
    fn from(v: ContinuationProbability) -> Self {
        v.0
    }
}

/// Hard constraints on basic forms, not on all future inflected/compound words.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LengthDomain {
    Range { min: usize, max: Option<usize> },
    Values(BTreeSet<usize>),
}
impl LengthDomain {
    pub fn contains(&self, n: usize) -> bool {
        n > 0
            && match self {
                Self::Range { min, max } => n >= *min && max.is_none_or(|m| n <= m),
                Self::Values(v) => v.contains(&n),
            }
    }
    pub(super) fn bounds(&self) -> (usize, Option<usize>) {
        match self {
            Self::Range { min, max } => (*min, *max),
            Self::Values(v) => (v.first().copied().unwrap_or(1), v.last().copied()),
        }
    }
    fn validate(&self) -> Result<(), ProfileError> {
        match self {
            Self::Range { min, max } if *min == 0 || max.is_some_and(|m| m < *min) => {
                Err(conflict(
                    "lengths.allowed",
                    "positive ordered basic-form bounds required",
                ))
            }
            Self::Values(v) if v.contains(&0) => {
                Err(conflict("lengths.allowed", "zero is not a syllable count"))
            }
            Self::Values(v) if v.is_empty() => Err(error(
                ProfileErrorKind::NoCompletion,
                "lengths.allowed",
                "explicitly empty basic-form domain; no basic form can be generated",
            )),
            _ => Ok(()),
        }
    }
}
/// Weights for counts not individually supplied. Point entries override, not add.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LengthRest {
    Excluded,
    /// Unnormalized mass scale * (1-r) * r^(n-1), n >= 1.
    Geometric {
        continuation: ContinuationProbability,
        scale: Weight,
    },
}
/// Explicit unboundedness differs from a missing maximum.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum LengthMaximum {
    Unbounded,
    Inclusive(usize),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LengthDomainDraft {
    Range {
        min: Option<usize>,
        max: Option<LengthMaximum>,
    },
    Values(BTreeSet<usize>),
}
impl From<LengthDomain> for LengthDomainDraft {
    fn from(d: LengthDomain) -> Self {
        match d {
            LengthDomain::Range { min, max } => Self::Range {
                min: Some(min),
                max: Some(max.map_or(LengthMaximum::Unbounded, LengthMaximum::Inclusive)),
            },
            LengthDomain::Values(v) => Self::Values(v),
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum LengthRestDraft {
    Excluded,
    Geometric {
        continuation: Option<ContinuationProbability>,
        scale: Option<Weight>,
    },
}
impl From<LengthRest> for LengthRestDraft {
    fn from(r: LengthRest) -> Self {
        match r {
            LengthRest::Excluded => Self::Excluded,
            LengthRest::Geometric {
                continuation,
                scale,
            } => Self::Geometric {
                continuation: Some(continuation),
                scale: Some(scale),
            },
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LengthProfileDraft {
    pub allowed: Option<LengthDomainDraft>,
    pub weights: BTreeMap<usize, Weight>,
    pub rest: Option<LengthRestDraft>,
}
/// Immutable selection facts. Validation of an ordinary M4 word does not apply these bounds.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct LengthProfile {
    allowed: LengthDomain,
    weights: BTreeMap<usize, Weight>,
    rest: LengthRest,
}
impl LengthProfile {
    pub fn allowed(&self) -> &LengthDomain {
        &self.allowed
    }
    pub fn weights(&self) -> &BTreeMap<usize, Weight> {
        &self.weights
    }
    pub fn rest(&self) -> &LengthRest {
        &self.rest
    }
    pub fn to_draft(&self) -> LengthProfileDraft {
        LengthProfileDraft {
            allowed: Some(self.allowed.clone().into()),
            weights: self.weights.clone(),
            rest: Some(self.rest.clone().into()),
        }
    }
    pub(super) fn complete(d: &LengthProfileDraft) -> Result<Self, ProfileError> {
        let allowed = match &d.allowed {
            None => LengthDomain::Range { min: 1, max: None },
            Some(LengthDomainDraft::Values(v)) => LengthDomain::Values(v.clone()),
            Some(LengthDomainDraft::Range { min, max }) => LengthDomain::Range {
                min: min.unwrap_or(1),
                max: match max {
                    None | Some(LengthMaximum::Unbounded) => None,
                    Some(LengthMaximum::Inclusive(n)) => Some(*n),
                },
            },
        };
        allowed.validate()?;
        if d.weights.contains_key(&0) {
            return Err(conflict("lengths.weights", "zero is not a syllable count"));
        }
        Ok(Self {
            allowed,
            weights: d.weights.clone(),
            rest: match &d.rest {
                Some(LengthRestDraft::Excluded) => LengthRest::Excluded,
                Some(LengthRestDraft::Geometric {
                    continuation,
                    scale,
                }) => LengthRest::Geometric {
                    continuation: continuation.unwrap_or(ContinuationProbability::HALF),
                    scale: scale.unwrap_or(Weight::ONE),
                },
                None => LengthRest::Geometric {
                    continuation: ContinuationProbability::HALF,
                    scale: Weight::ONE,
                },
            },
        })
    }
    pub(super) fn log_weight(&self, n: usize) -> Option<f64> {
        if !self.allowed.contains(n) {
            return None;
        }
        if let Some(w) = self.weights.get(&n) {
            return w.is_enabled().then(|| w.value().ln());
        }
        match self.rest {
            LengthRest::Excluded => None,
            LengthRest::Geometric {
                continuation,
                scale,
            } => scale.is_enabled().then(|| {
                scale.value().ln()
                    + (-continuation.value()).ln_1p()
                    + (n - 1) as f64 * continuation.value().ln()
            }),
        }
    }
}

/// Count only as far as the hard domain can distinguish; preserve M4 observer state.
pub(super) struct BasicMonitor<'a> {
    pub inner: realize::Monitor<'a>,
    pub allowed: &'a LengthDomain,
}
impl crate::phonotactics::Observer for BasicMonitor<'_> {
    type State = (realize::State, usize);
    fn initial(&self) -> Self::State {
        (self.inner.initial(), 0)
    }
    fn advance(
        &self,
        state: &Self::State,
        s: &PhonemicSyllable,
        first: bool,
        last: bool,
    ) -> Result<Option<Self::State>, PhonotacticError> {
        let (min, max) = self.allowed.bounds();
        let n = state.1.saturating_add(1);
        if (last && !self.allowed.contains(n)) || (!last && max.is_some_and(|m| n >= m)) {
            return Ok(None);
        }
        let cap = max.unwrap_or(min);
        Ok(self
            .inner
            .advance(&state.0, s, first, last)?
            .map(|next| (next, n.min(cap))))
    }
}
