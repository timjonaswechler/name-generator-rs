//! M4: complete phoneme-based profiles and pronounce words without redesigning them.
//!
//! ```no_run
//! use name_generator::anatomy::speaker::SpeakerAnatomy;
//! use name_generator::language::system::LanguageDescription;
//! let language = LanguageDescription::default().complete(&SpeakerAnatomy::human())?;
//! let word = language.witness();
//! println!("/{}/ [{}] {}", word.phonemic(), word.ipa(), word.spell()?);
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
mod complete;
pub mod lengths;
mod realize;
pub mod sampling;
mod spelling;

pub use lengths::{
    ContinuationProbability, LengthDomain, LengthDomainDraft, LengthMaximum, LengthProfile,
    LengthProfileDraft, LengthRest, LengthRestDraft,
};

use crate::anatomy::speaker::SpeakerAnatomy;
use crate::phonology::{system::*, SoundCatalog};
use crate::phonotactics::*;
use crate::prosody::{
    spelling::ProsodySpelling, Duration, Segment, Stress, StressRule, SyllableProsody, Tone,
    ToneRules,
};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

/// Individual property facts, optionally with a known complete key set.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct PhonemeTable<T> {
    pub entries: BTreeMap<PhonemeId, T>,
    pub ids: Option<BTreeSet<PhonemeId>>,
}
impl<T> Default for PhonemeTable<T> {
    fn default() -> Self {
        Self {
            entries: BTreeMap::new(),
            ids: None,
        }
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum TimingRule {
    /// Keep a multi-segment reference timing; no scalar duration is asserted.
    Reference,
    Scalar {
        allowed: BTreeSet<Duration>,
        carrier: Option<usize>,
    },
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ContextDomain {
    Word,
    Syllable,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Role {
    Onset,
    Nucleus,
    Coda,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum Neighbor {
    Any,
    Edge,
    Matches(Selector),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealizationRule {
    pub target: Selector,
    pub role: Option<Role>,
    pub previous: Neighbor,
    pub next: Neighbor,
    pub domain: ContextDomain,
    pub anchor: Anchor,
    /// Exact alternatives; empty lists and empty outputs are invalid.
    pub outputs: Vec<Realization>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ToneDraft {
    pub presence: Option<Presence>,
    pub inventory: Option<Vec<Tone>>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SpellingDraft {
    pub mappings: PhonemeTable<String>,
    /// Entries are individual known marking facts; absent entries are completed.
    pub prosody: ProsodySpelling,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct LanguageDescription {
    pub phonology: PhonologyDraft,
    pub phonotactics: PhonotacticDraft,
    pub realizations: Option<Vec<RealizationRule>>,
    pub timing: PhonemeTable<TimingRule>,
    pub stress: Option<StressRule>,
    pub tone: ToneDraft,
    pub notation: PhonemeTable<String>,
    pub spelling: SpellingDraft,
    /// Basic-form constraints/preferences; missing facts use an explicit technical completion.
    pub lengths: LengthProfileDraft,
    /// Optional independently supplied frames for otherwise unresolved shared canonicals.
    pub contrast_evidence: Vec<ContrastEvidence>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContrastEvidence {
    pub left: PhonemeId,
    pub right: PhonemeId,
    /// A frame containing left; replacing one occurrence with right must be legal
    /// and change physical pronunciation, not merely spelling.
    pub frame: WordDescription,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ToneAnnotation {
    Absent,
    Present(Tone),
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SyllableProsodyDraft {
    pub stress: Option<Stress>,
    pub tone: Option<ToneAnnotation>,
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct WordDescription {
    pub syllables: Vec<PhonemicSyllable>,
    pub prosody: Option<Vec<SyllableProsodyDraft>>,
    /// Per syllable and flattened phoneme position; None entries remain unknown.
    pub outputs: Option<Vec<Vec<Option<Realization>>>>,
}
#[derive(Debug, Clone, Copy, Default)]
pub struct ProfileOptions {
    pub search_budget: Option<usize>,
    pub inventory_options: CompletionOptions,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ProfileErrorKind {
    InvalidAnatomy,
    Conflict,
    Unsupported,
    NoCompletion,
    SearchExhausted,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind:?} at {path}: {message}")]
pub struct ProfileError {
    pub kind: ProfileErrorKind,
    pub path: String,
    pub message: String,
}
fn error(
    kind: ProfileErrorKind,
    path: impl Into<String>,
    message: impl Into<String>,
) -> ProfileError {
    ProfileError {
        kind,
        path: path.into(),
        message: message.into(),
    }
}
fn conflict(path: impl Into<String>, message: impl Into<String>) -> ProfileError {
    error(ProfileErrorKind::Conflict, path, message)
}
fn unsupported(path: impl Into<String>, message: impl Into<String>) -> ProfileError {
    error(ProfileErrorKind::Unsupported, path, message)
}
impl From<PhonotacticError> for ProfileError {
    fn from(e: PhonotacticError) -> Self {
        let kind = match e.kind {
            PhonotacticErrorKind::InvalidAnatomy => ProfileErrorKind::InvalidAnatomy,
            PhonotacticErrorKind::Conflict => ProfileErrorKind::Conflict,
            PhonotacticErrorKind::Unsupported => ProfileErrorKind::Unsupported,
            PhonotacticErrorKind::NoCompletion => ProfileErrorKind::NoCompletion,
            PhonotacticErrorKind::SearchExhausted => ProfileErrorKind::SearchExhausted,
        };
        error(kind, e.path, e.message)
    }
}
impl From<PhonologyError> for ProfileError {
    fn from(e: PhonologyError) -> Self {
        PhonotacticError::from(e).into()
    }
}
impl From<ProfileError> for PhonotacticError {
    fn from(e: ProfileError) -> Self {
        let kind = match e.kind {
            ProfileErrorKind::InvalidAnatomy => PhonotacticErrorKind::InvalidAnatomy,
            ProfileErrorKind::Conflict => PhonotacticErrorKind::Conflict,
            ProfileErrorKind::Unsupported => PhonotacticErrorKind::Unsupported,
            ProfileErrorKind::NoCompletion => PhonotacticErrorKind::NoCompletion,
            ProfileErrorKind::SearchExhausted => PhonotacticErrorKind::SearchExhausted,
        };
        Self {
            kind,
            path: e.path,
            message: e.message,
        }
    }
}
#[derive(Debug, Clone)]
struct Plan {
    inventory: PhonemeInventory,
    realizations: Vec<RealizationRule>,
    timing: BTreeMap<PhonemeId, TimingRule>,
    stress: StressRule,
    tone: ToneRules,
    notation: BTreeMap<PhonemeId, String>,
    spelling: PhonemicSpelling,
    lengths: LengthProfile,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct PhonemicSpelling {
    pub mappings: BTreeMap<PhonemeId, String>,
    pub prosody: ProsodySpelling,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum ResolvedTiming {
    Reference,
    Scalar(Duration),
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RealizedUnit {
    pub phoneme: PhonemeRef,
    pub timing: ResolvedTiming,
    pub output: Vec<Segment>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct RealizedSyllable {
    pub onset: Vec<RealizedUnit>,
    pub nucleus: Vec<RealizedUnit>,
    pub coda: Vec<RealizedUnit>,
    pub prosody: SyllableProsody,
}
impl RealizedSyllable {
    pub fn units(&self) -> impl Iterator<Item = &RealizedUnit> {
        self.onset.iter().chain(&self.nucleus).chain(&self.coda)
    }
}
/// Immutable, complete word. Its renderers remain bound to its immutable profile.
#[derive(Debug, Clone, Serialize)]
pub struct PronouncedWord {
    syllables: Vec<RealizedSyllable>,
    #[serde(skip)]
    plan: Arc<Plan>,
}
impl PronouncedWord {
    pub fn syllables(&self) -> &[RealizedSyllable] {
        &self.syllables
    }
    pub fn ipa(&self) -> String {
        spelling::ipa(self)
    }
    pub fn phonemic(&self) -> String {
        spelling::phonemic(self)
    }
    pub fn spell(&self) -> Result<String, ProfileError> {
        spelling::spell(self)
    }
    pub fn to_description(&self) -> WordDescription {
        realize::word_description(self)
    }
}
#[derive(Debug, Clone)]
pub struct CompletedLanguage {
    model: PhonotacticModel,
    plan: Arc<Plan>,
    witness: PronouncedWord,
    capability_witnesses: Vec<PronouncedWord>,
    source: LanguageDescription,
}
impl LanguageDescription {
    pub fn complete(self, anatomy: &SpeakerAnatomy) -> Result<CompletedLanguage, ProfileError> {
        self.complete_with_catalog(anatomy, &SoundCatalog::builtin())
    }
    pub fn complete_with_catalog(
        self,
        anatomy: &SpeakerAnatomy,
        catalog: &SoundCatalog,
    ) -> Result<CompletedLanguage, ProfileError> {
        self.complete_with_rng(
            anatomy,
            catalog,
            &mut rand::thread_rng(),
            ProfileOptions::default(),
        )
    }
    pub fn complete_with_rng<R: Rng + ?Sized>(
        self,
        anatomy: &SpeakerAnatomy,
        catalog: &SoundCatalog,
        rng: &mut R,
        options: ProfileOptions,
    ) -> Result<CompletedLanguage, ProfileError> {
        complete::complete(self, anatomy, catalog, rng, options)
    }
    /// Preserve original M2/M3 facts, rather than silently freezing generated choices.
    pub fn from_phonotactics(model: &PhonotacticModel) -> Self {
        let phonology = model.inventory().reconsideration_draft();
        Self {
            phonology,
            phonotactics: model.input_facts().clone(),
            ..Default::default()
        }
    }
}
impl CompletedLanguage {
    pub fn inventory(&self) -> &PhonemeInventory {
        self.model.inventory()
    }
    pub fn phonotactics(&self) -> &PhonotacticModel {
        &self.model
    }
    pub fn realizations(&self) -> &[RealizationRule] {
        &self.plan.realizations
    }
    pub fn timing(&self) -> &BTreeMap<PhonemeId, TimingRule> {
        &self.plan.timing
    }
    pub fn stress(&self) -> &StressRule {
        &self.plan.stress
    }
    pub fn tone(&self) -> &ToneRules {
        &self.plan.tone
    }
    pub fn spelling(&self) -> &PhonemicSpelling {
        &self.plan.spelling
    }
    pub fn lengths(&self) -> &LengthProfile {
        &self.plan.lengths
    }
    pub fn notation(&self) -> &BTreeMap<PhonemeId, String> {
        &self.plan.notation
    }
    pub fn witness(&self) -> &PronouncedWord {
        &self.witness
    }
    pub fn capability_witnesses(&self) -> &[PronouncedWord] {
        &self.capability_witnesses
    }
    pub fn input_facts(&self) -> &LanguageDescription {
        &self.source
    }
    pub fn complete_word(&self, word: WordDescription) -> Result<PronouncedWord, ProfileError> {
        self.complete_word_with_rng(word, &mut rand::thread_rng())
    }
    pub fn complete_word_with_rng<R: Rng + ?Sized>(
        &self,
        word: WordDescription,
        rng: &mut R,
    ) -> Result<PronouncedWord, ProfileError> {
        self.model.validate_word(word.syllables.clone())?;
        realize::word(self.plan.clone(), word, &mut realize::Random(rng))
    }
    pub fn to_description(&self) -> LanguageDescription {
        complete::snapshot(self)
    }
    pub fn reconsider_with_rng<R: Rng + ?Sized>(
        &self,
        requirements: impl IntoIterator<Item = InventoryRequirement>,
        rng: &mut R,
        options: ProfileOptions,
    ) -> Result<Self, ProfileError> {
        let mut d = self.source.clone();
        d.phonology.id = Some(self.inventory().id().clone());
        let requirements: Vec<_> = requirements.into_iter().collect();
        let inventory = self.inventory().reconsider_with_rng(
            requirements.clone(),
            rng,
            options.inventory_options,
        )?;
        for r in requirements {
            if !d.phonology.requirements.contains(&r) {
                d.phonology.requirements.push(r);
            }
        }
        complete::complete_inventory(d, inventory, rng, options)
    }
}
