//! Phoneme-based M3 rules. Separate from the legacy SoundId-based syllable API.
//! Successful M3 validation is not M4 pronunciation/prosody validation.
mod complete;
mod search;
mod validate;
pub(crate) use search::{
    candidate_domains, find_observed, observed_lengths, Continuation, LengthSet, Observer,
};

use crate::anatomy::speaker::SpeakerAnatomy;
use crate::phonology::system::*;
use crate::prosody::Duration;
pub use crate::syllables::Presence;
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Selector {
    Phoneme(PhonemeId),
    Class(ClassId),
    Any,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Anchor {
    Anywhere,
    WordInitial,
    WordFinal,
    FirstSyllable,
    LastSyllable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Margin {
    Onset,
    Coda,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionPattern {
    pub slots: Vec<Selector>,
    pub anchor: Anchor,
}
impl PositionPattern {
    pub fn new(slots: Vec<Selector>) -> Self {
        Self {
            slots,
            anchor: Anchor::Anywhere,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PositionDraft {
    pub presence: Option<Presence>,
    pub patterns: Option<Vec<PositionPattern>>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PositionRule {
    pub presence: Presence,
    pub patterns: Vec<PositionPattern>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SyllableShape {
    pub onset: usize,
    pub nucleus: usize,
    pub coda: usize,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SonorityOrder {
    Unconstrained,
    Strict,
    Plateaus,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RankGroup {
    pub members: Vec<Selector>,
    pub rank: u32,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SonorityException {
    pub margin: Margin,
    pub left: Selector,
    pub right: Selector,
    pub anchor: Anchor,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SonorityDraft {
    /// A supplied table must cover used phonemes; None requests a generated table.
    pub ranks: Option<Vec<RankGroup>>,
    pub onset: Option<SonorityOrder>,
    pub coda: Option<SonorityOrder>,
    pub exceptions: Option<Vec<SonorityException>>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SonorityRule {
    pub ranks: BTreeMap<PhonemeId, u32>,
    pub onset: SonorityOrder,
    pub coda: SonorityOrder,
    pub exceptions: Vec<SonorityException>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum BoundaryScope {
    SyllableEdge,
    CodaOnset,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BoundaryRule {
    pub left: Selector,
    pub right: Selector,
    pub scope: BoundaryScope,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HarmonyDomain {
    Word,
    Syllable,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarmonyGroup {
    pub name: String,
    pub members: Vec<Selector>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarmonyDraft {
    pub groups: Vec<HarmonyGroup>,
    pub neutral: Option<Vec<Selector>>,
    pub domain: Option<HarmonyDomain>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HarmonyRule {
    pub groups: Vec<HarmonyGroup>,
    pub neutral: Vec<Selector>,
    pub domain: HarmonyDomain,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PhonotacticDraft {
    pub onset: PositionDraft,
    pub nucleus: PositionDraft,
    pub coda: PositionDraft,
    pub shapes: Option<Vec<SyllableShape>>,
    pub sonority: Option<Vec<SonorityDraft>>,
    pub boundaries: Option<Vec<BoundaryRule>>,
    pub harmony: Option<Vec<HarmonyDraft>>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhonotacticRules {
    pub onset: PositionRule,
    pub nucleus: PositionRule,
    pub coda: PositionRule,
    pub shapes: Vec<SyllableShape>,
    pub sonority: Vec<SonorityRule>,
    pub boundaries: Vec<BoundaryRule>,
    pub harmony: Vec<HarmonyRule>,
}
impl PhonotacticRules {
    pub fn to_draft(&self) -> PhonotacticDraft {
        let position = |r: &PositionRule| PositionDraft {
            presence: Some(r.presence),
            patterns: Some(r.patterns.clone()),
        };
        PhonotacticDraft {
            onset: position(&self.onset),
            nucleus: position(&self.nucleus),
            coda: position(&self.coda),
            shapes: Some(self.shapes.clone()),
            boundaries: Some(self.boundaries.clone()),
            sonority: Some(
                self.sonority
                    .iter()
                    .map(|r| SonorityDraft {
                        ranks: Some(
                            r.ranks
                                .iter()
                                .map(|(id, rank)| RankGroup {
                                    members: vec![Selector::Phoneme(id.clone())],
                                    rank: *rank,
                                })
                                .collect(),
                        ),
                        onset: Some(r.onset),
                        coda: Some(r.coda),
                        exceptions: Some(r.exceptions.clone()),
                    })
                    .collect(),
            ),
            harmony: Some(
                self.harmony
                    .iter()
                    .map(|r| HarmonyDraft {
                        groups: r.groups.clone(),
                        neutral: Some(r.neutral.clone()),
                        domain: Some(r.domain),
                    })
                    .collect(),
            ),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhonemicSegment {
    pub phoneme: PhonemeRef,
    /// None leaves timing undecided for M4, not implicitly normal.
    pub duration: Option<Duration>,
}
impl From<PhonemeRef> for PhonemicSegment {
    fn from(phoneme: PhonemeRef) -> Self {
        Self {
            phoneme,
            duration: None,
        }
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhonemicSyllable {
    pub onset: Vec<PhonemicSegment>,
    pub nucleus: Vec<PhonemicSegment>,
    pub coda: Vec<PhonemicSegment>,
}
impl PhonemicSyllable {
    pub fn segments(&self) -> impl DoubleEndedIterator<Item = &PhonemicSegment> {
        self.onset.iter().chain(&self.nucleus).chain(&self.coda)
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum WordDependency {
    RealizationRules,
    Prosody,
    Orthography,
    Realization {
        syllable: usize,
        phoneme: PhonemeId,
        role: RealizationRole,
    },
    Core {
        syllable: usize,
    },
}
/// Validated against M3 only. Not a fully pronounced or spelled word.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PhonemicWord {
    syllables: Vec<PhonemicSyllable>,
    dependencies: Vec<WordDependency>,
}
impl PhonemicWord {
    pub fn syllables(&self) -> &[PhonemicSyllable] {
        &self.syllables
    }
    pub fn dependencies(&self) -> &[WordDependency] {
        &self.dependencies
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct PhonotacticOptions {
    pub search_budget: Option<usize>,
    pub inventory_options: CompletionOptions,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WordQuery {
    Any,
    Syllables(usize),
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhonotacticErrorKind {
    InvalidAnatomy,
    Conflict,
    Unsupported,
    NoCompletion,
    SearchExhausted,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind:?} at {path}: {message}")]
pub struct PhonotacticError {
    pub kind: PhonotacticErrorKind,
    pub path: String,
    pub message: String,
}
fn error(
    kind: PhonotacticErrorKind,
    path: impl Into<String>,
    message: impl Into<String>,
) -> PhonotacticError {
    PhonotacticError {
        kind,
        path: path.into(),
        message: message.into(),
    }
}
fn conflict(path: impl Into<String>, message: impl Into<String>) -> PhonotacticError {
    error(PhonotacticErrorKind::Conflict, path, message)
}
impl From<PhonologyError> for PhonotacticError {
    fn from(e: PhonologyError) -> Self {
        let kind = match e.kind {
            PhonologyErrorKind::InvalidAnatomy => PhonotacticErrorKind::InvalidAnatomy,
            PhonologyErrorKind::Unsupported => PhonotacticErrorKind::Unsupported,
            PhonologyErrorKind::SearchExhausted => PhonotacticErrorKind::SearchExhausted,
            PhonologyErrorKind::NoCompletion => PhonotacticErrorKind::NoCompletion,
            _ => PhonotacticErrorKind::Conflict,
        };
        error(kind, format!("inventory.{}", e.path), e.message)
    }
}
#[derive(Debug, Clone)]
pub struct PhonotacticModel {
    inventory: PhonemeInventory,
    rules: PhonotacticRules,
    witness: PhonemicWord,
    source: PhonotacticDraft,
}
impl PhonotacticDraft {
    pub(crate) fn references(&self) -> Vec<InventoryRequirement> {
        complete::references(self)
    }
    pub(crate) fn complete_checked<
        R: Rng + ?Sized,
        F: FnMut(
            &PhonotacticRules,
            &PhonemeInventory,
            &mut Budget,
        ) -> Result<PhonemicWord, PhonotacticError>,
    >(
        self,
        i: PhonemeInventory,
        rng: &mut R,
        options: PhonotacticOptions,
        budget: &mut Budget,
        check: &mut F,
    ) -> Result<PhonotacticModel, PhonotacticError> {
        complete::complete_checked(self, i, rng, options, budget, check)
    }
    pub fn complete(self, anatomy: &SpeakerAnatomy) -> Result<PhonotacticModel, PhonotacticError> {
        let phonology = PhonologyDraft {
            requirements: complete::references(&self),
            ..Default::default()
        };
        self.complete_with_inventory(phonology.complete(anatomy)?)
    }
    pub fn complete_with_inventory(
        self,
        inventory: PhonemeInventory,
    ) -> Result<PhonotacticModel, PhonotacticError> {
        self.complete_with_rng(
            inventory,
            &mut rand::thread_rng(),
            PhonotacticOptions::default(),
        )
    }
    pub fn complete_with_rng<R: Rng + ?Sized>(
        self,
        inventory: PhonemeInventory,
        rng: &mut R,
        options: PhonotacticOptions,
    ) -> Result<PhonotacticModel, PhonotacticError> {
        complete::complete(self, inventory, rng, options)
    }
}
pub(crate) fn check_phonemic(
    rules: &PhonotacticRules,
    i: &PhonemeInventory,
    syllables: Vec<PhonemicSyllable>,
) -> Result<PhonemicWord, PhonotacticError> {
    validate::word(rules, i, syllables)
}
impl PhonotacticModel {
    pub fn inventory(&self) -> &PhonemeInventory {
        &self.inventory
    }
    pub fn rules(&self) -> &PhonotacticRules {
        &self.rules
    }
    pub fn witness(&self) -> &PhonemicWord {
        &self.witness
    }
    pub fn input_facts(&self) -> &PhonotacticDraft {
        &self.source
    }
    /// Reopen generated M2/M3 decisions without turning prior output into input facts.
    pub fn reconsider_with_rng<R: Rng + ?Sized>(
        &self,
        requirements: impl IntoIterator<Item = InventoryRequirement>,
        rng: &mut R,
        options: PhonotacticOptions,
    ) -> Result<Self, PhonotacticError> {
        let mut combined = complete::references(&self.source);
        combined.extend(requirements);
        let inventory =
            self.inventory
                .reconsider_with_rng(combined, rng, options.inventory_options)?;
        self.source
            .clone()
            .complete_with_rng(inventory, rng, options)
    }
    pub fn validate_word(
        &self,
        syllables: Vec<PhonemicSyllable>,
    ) -> Result<PhonemicWord, PhonotacticError> {
        validate::word(&self.rules, &self.inventory, syllables)
    }
    /// Infer syllable boundaries for a fixed phoneme sequence without changing it.
    pub fn syllabify(
        &self,
        segments: Vec<PhonemicSegment>,
        budget: Option<usize>,
    ) -> Result<PhonemicWord, PhonotacticError> {
        search::syllabify(
            &self.rules,
            &self.inventory,
            segments,
            &mut Budget {
                limit: budget,
                used: 0,
            },
        )
    }
    /// Deterministic feasibility search, not an M5 random name sampler.
    pub fn find_word(
        &self,
        query: WordQuery,
        budget: Option<usize>,
    ) -> Result<PhonemicWord, PhonotacticError> {
        search::find(
            &self.rules,
            &self.inventory,
            query,
            &mut Budget {
                limit: budget,
                used: 0,
            },
        )
    }
}
pub(crate) struct Budget {
    pub(crate) limit: Option<usize>,
    pub(crate) used: usize,
}
impl Budget {
    pub(crate) fn step(&mut self, path: &str) -> Result<(), PhonotacticError> {
        if self.limit.is_some_and(|n| self.used >= n) {
            return Err(error(
                PhonotacticErrorKind::SearchExhausted,
                path,
                "M3 search budget exhausted",
            ));
        }
        self.used += 1;
        Ok(())
    }
}
