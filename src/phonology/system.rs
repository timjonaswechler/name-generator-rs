//! Language-local phonemes and provisional inventory completion.
//!
//! This layer does not replace the SoundId-based word validator. Its output still
//! requires phonotactics, realization rules and prosody before it is a language profile.
mod complete;
mod sample;

use super::*;
use crate::anatomy::{production::PossibleSoundSet, speaker::SpeakerAnatomy};
use crate::prosody::{Duration, Segment};
use rand::Rng;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

macro_rules! local_id {
    ($($name:ident),+ $(,)?) => {$ (
        #[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
        pub struct $name(SoundId);
        impl $name {
            pub fn new(value: impl Into<String>) -> Result<Self, &'static str> {
                SoundId::try_from(value.into()).map(Self)
            }
            pub fn as_str(&self) -> &str { self.0.as_str() }
        }
        impl std::fmt::Display for $name {
            fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
                self.0.fmt(f)
            }
        }
    )+};
}
local_id!(PhonologyId, PhonemeId, FeatureId, ContrastId, ClassId);

/// A reference is qualified by its language context, never by a catalogue sound.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PhonemeRef {
    pub phonology: PhonologyId,
    pub phoneme: PhonemeId,
}

/// A physical description, not a phoneme or an executable contextual process.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Realization {
    pub segments: Vec<Segment>,
}
impl Realization {
    pub fn sound(sound: SoundId) -> Self {
        Self {
            segments: vec![sound.into()],
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum FeatureValue {
    Value(String),
    /// Explicit non-participation, distinct from an absent (unknown) assignment.
    NotApplicable,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FeatureDefinition {
    pub values: BTreeSet<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct PhonemeDraft {
    pub canonical: Option<Realization>,
    /// None leaves further realizations to M4; Some([]) means canonical only.
    pub additional_realizations: Option<Vec<Realization>>,
    pub features: BTreeMap<FeatureId, FeatureValue>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ContrastDraft {
    pub feature: FeatureId,
    /// Missing scope is completed from participating feature assignments.
    pub members: Option<BTreeSet<PhonemeId>>,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Contrast {
    pub feature: FeatureId,
    pub members: BTreeSet<PhonemeId>,
}

/// Descriptive selectors inspect canonical sounds, not allophones or spelling.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum SoundPredicate {
    Consonant,
    Vowel,
    Manner(Manner),
    Place(ArticulationPlace),
    Voicing(Voicing),
    VowelPosition(TonguePosition),
    VowelHeight(TongueHeight),
    Roundness(Roundness),
    SyllabicCore,
}
impl SoundPredicate {
    fn matches(&self, sound: &SoundDefinition) -> bool {
        match (self, sound.features()) {
            (Self::Consonant, _) => sound.is_consonant(),
            (Self::Vowel, _) => !sound.is_consonant(),
            (Self::Manner(m), SoundFeatures::Consonant(f)) => f.manner == *m,
            (Self::Place(p), SoundFeatures::Consonant(f)) => f.place == *p,
            (Self::Voicing(v), SoundFeatures::Consonant(f)) => f.voicing == *v,
            (Self::Voicing(v), SoundFeatures::Vowel(f)) => f.voicing == *v,
            (Self::VowelPosition(p), SoundFeatures::Vowel(f)) => f.position == *p,
            (Self::VowelHeight(h), SoundFeatures::Vowel(f)) => f.height == *h,
            (Self::Roundness(r), SoundFeatures::Vowel(f)) => f.roundness == *r,
            (Self::SyllabicCore, _) => sound.can_be_nucleus(),
            _ => false,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum ClassDefinition {
    Members(BTreeSet<PhonemeId>),
    /// All predicates must match a single-segment canonical realization.
    Canonical(Vec<SoundPredicate>),
    Feature {
        feature: FeatureId,
        value: String,
    },
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct ClassDraft {
    pub definition: Option<ClassDefinition>,
    /// Individual known memberships; absent keys remain unknown.
    pub memberships: BTreeMap<PhonemeId, bool>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum InventoryRequirement {
    /// A named phoneme referenced by a later layer must survive reconsideration.
    Phoneme(PhonemeId),
    Nucleus,
    VoicedNucleus,
    NonEmptyClass(ClassId),
    Realizes {
        phoneme: PhonemeId,
        role: RealizationRole,
    },
    /// Coarse M4 feedback; exact carrier/context licensing remains in M4.
    Timing {
        phoneme: PhonemeId,
        allowed: BTreeSet<Duration>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
pub enum RealizationRole {
    Margin,
    Nucleus,
    Core,
    VoicedCore,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RealizationSupport {
    Available,
    Unresolved,
    Unavailable,
}

pub(super) fn role_support(
    canonical: Option<&Realization>,
    additional: Option<&[Realization]>,
    role: RealizationRole,
    catalog: &SoundCatalog,
) -> RealizationSupport {
    let matches = |r: &Realization| {
        let sounds: Vec<_> = r
            .segments
            .iter()
            .filter_map(|s| catalog.get(&s.sound))
            .collect();
        if sounds.is_empty() || sounds.len() != r.segments.len() {
            return false;
        }
        let nucleus = sounds
            .iter()
            .all(|s| !s.is_consonant() || s.can_be_nucleus());
        match role {
            RealizationRole::Margin => sounds.iter().all(|s| s.can_be_margin()),
            RealizationRole::Nucleus => nucleus,
            RealizationRole::Core => nucleus && sounds.iter().any(|s| s.can_be_nucleus()),
            RealizationRole::VoicedCore => {
                nucleus
                    && sounds.iter().any(|s| {
                        s.can_be_nucleus()
                            && match s.features() {
                                SoundFeatures::Consonant(f) => f.voicing == Voicing::Voiced,
                                SoundFeatures::Vowel(f) => f.voicing == Voicing::Voiced,
                            }
                    })
            }
        }
    };
    if canonical.is_some_and(matches) || additional.is_some_and(|rs| rs.iter().any(matches)) {
        RealizationSupport::Available
    } else if canonical.is_none() || additional.is_none() {
        RealizationSupport::Unresolved
    } else {
        RealizationSupport::Unavailable
    }
}

/// Linguistic facts may be absent, nested-partial, or complete. No operation mode.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
#[serde(deny_unknown_fields)]
pub struct PhonologyDraft {
    pub id: Option<PhonologyId>,
    /// Known records, not an implicitly closed inventory.
    pub phonemes: BTreeMap<PhonemeId, PhonemeDraft>,
    /// A known complete membership set. Some(empty) is invalid, not missing.
    pub phoneme_ids: Option<BTreeSet<PhonemeId>>,
    /// Custom value vocabularies must be defined; unknown ones are unsupported.
    pub features: BTreeMap<FeatureId, FeatureDefinition>,
    pub contrasts: Option<BTreeMap<ContrastId, ContrastDraft>>,
    pub classes: Option<BTreeMap<ClassId, ClassDraft>>,
    pub requirements: Vec<InventoryRequirement>,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct CompletionOptions {
    /// None searches the finite assignment space without an arbitrary node cap.
    pub search_budget: Option<usize>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PhonologyErrorKind {
    InvalidAnatomy,
    Conflict,
    Unsupported,
    SearchExhausted,
    NoCompletion,
}
#[derive(Debug, Clone, PartialEq, Eq, thiserror::Error)]
#[error("{kind:?} at {path}: {message}")]
pub struct PhonologyError {
    pub kind: PhonologyErrorKind,
    pub path: String,
    pub message: String,
}
impl PhonologyError {
    fn new(kind: PhonologyErrorKind, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.into(),
            message: message.into(),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Phoneme {
    canonical: Realization,
    additional_realizations: Option<Vec<Realization>>,
    features: BTreeMap<FeatureId, FeatureValue>,
}
impl Phoneme {
    pub fn canonical(&self) -> &Realization {
        &self.canonical
    }
    pub fn additional_realizations(&self) -> Option<&[Realization]> {
        self.additional_realizations.as_deref()
    }
    pub fn features(&self) -> &BTreeMap<FeatureId, FeatureValue> {
        &self.features
    }
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct SoundClass {
    definition: ClassDefinition,
    members: BTreeSet<PhonemeId>,
}
impl SoundClass {
    pub fn definition(&self) -> &ClassDefinition {
        &self.definition
    }
    pub fn members(&self) -> &BTreeSet<PhonemeId> {
        &self.members
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub enum InventoryDependency {
    Phonotactics,
    RealizationRules,
    Prosody,
    Orthography,
    Nucleus,
    VoicedNucleus,
    Realization {
        phoneme: PhonemeId,
        role: RealizationRole,
    },
    /// Shared canonical outputs neither prove identity nor a realizable contrast.
    SharedCanonical {
        left: PhonemeId,
        right: PhonemeId,
    },
}

/// Immutable M2 result, deliberately not a complete LanguageProfile.
#[derive(Debug, Clone)]
pub struct PhonemeInventory {
    id: PhonologyId,
    phonemes: BTreeMap<PhonemeId, Phoneme>,
    features: BTreeMap<FeatureId, FeatureDefinition>,
    contrasts: BTreeMap<ContrastId, Contrast>,
    classes: BTreeMap<ClassId, SoundClass>,
    requirements: Vec<InventoryRequirement>,
    dependencies: Vec<InventoryDependency>,
    possible: PossibleSoundSet,
    catalog: SoundCatalog,
    anatomy: SpeakerAnatomy,
    source: PhonologyDraft,
}
impl PhonologyDraft {
    /// Complete against the built-in physical catalogue; anatomy is the only
    /// required domain input.
    pub fn complete(self, anatomy: &SpeakerAnatomy) -> Result<PhonemeInventory, PhonologyError> {
        self.complete_with_catalog(anatomy, &SoundCatalog::builtin())
    }
    pub fn complete_with_catalog(
        self,
        anatomy: &SpeakerAnatomy,
        catalog: &SoundCatalog,
    ) -> Result<PhonemeInventory, PhonologyError> {
        self.complete_with_rng(
            anatomy,
            catalog,
            &mut rand::thread_rng(),
            CompletionOptions::default(),
        )
    }
    pub fn complete_with_rng<R: Rng + ?Sized>(
        self,
        anatomy: &SpeakerAnatomy,
        catalog: &SoundCatalog,
        rng: &mut R,
        options: CompletionOptions,
    ) -> Result<PhonemeInventory, PhonologyError> {
        complete::complete(self, anatomy, catalog, rng, options)
    }
}
impl PhonemeInventory {
    pub fn id(&self) -> &PhonologyId {
        &self.id
    }
    pub fn phonemes(&self) -> &BTreeMap<PhonemeId, Phoneme> {
        &self.phonemes
    }
    pub fn features(&self) -> &BTreeMap<FeatureId, FeatureDefinition> {
        &self.features
    }
    pub fn contrasts(&self) -> &BTreeMap<ContrastId, Contrast> {
        &self.contrasts
    }
    pub fn classes(&self) -> &BTreeMap<ClassId, SoundClass> {
        &self.classes
    }
    pub fn dependencies(&self) -> &[InventoryDependency] {
        &self.dependencies
    }
    pub fn requirements(&self) -> &[InventoryRequirement] {
        &self.requirements
    }
    pub fn physical_pool(&self) -> &PossibleSoundSet {
        &self.possible
    }
    pub fn reference(&self, id: &PhonemeId) -> Option<PhonemeRef> {
        self.phonemes.contains_key(id).then(|| PhonemeRef {
            phonology: self.id.clone(),
            phoneme: id.clone(),
        })
    }
    pub fn resolve(&self, reference: &PhonemeRef) -> Option<&Phoneme> {
        (reference.phonology == self.id)
            .then(|| self.phonemes.get(&reference.phoneme))
            .flatten()
    }
    pub fn anatomy(&self) -> &SpeakerAnatomy {
        &self.anatomy
    }
    pub fn catalog(&self) -> &SoundCatalog {
        &self.catalog
    }
    pub fn input_facts(&self) -> &PhonologyDraft {
        &self.source
    }
    pub fn realization_support(
        &self,
        id: &PhonemeId,
        role: RealizationRole,
    ) -> Option<RealizationSupport> {
        let p = self.phonemes.get(id)?;
        Some(role_support(
            Some(&p.canonical),
            p.additional_realizations.as_deref(),
            role,
            &self.catalog,
        ))
    }
    /// Whether linguistic choices, rather than only M4 realization work, were open.
    pub fn has_open_choices(&self) -> bool {
        let d = &self.source;
        d.phoneme_ids.as_ref().is_none_or(|ids| {
            ids.iter().any(|id| {
                d.phonemes.get(id).is_none_or(|p| {
                    p.canonical.is_none() || d.features.keys().any(|f| !p.features.contains_key(f))
                })
            })
        }) || d
            .classes
            .as_ref()
            .is_none_or(|cs| cs.values().any(|c| c.definition.is_none()))
            || d.contrasts
                .as_ref()
                .is_none_or(|cs| cs.values().any(|c| c.members.is_none()))
    }
    pub fn canonical_sound(&self, id: &PhonemeId) -> Option<&SoundDefinition> {
        let canonical = &self.phonemes.get(id)?.canonical;
        (canonical.segments.len() == 1)
            .then(|| self.catalog.get(&canonical.segments[0].sound))
            .flatten()
    }
    /// Original facts plus stable reference/class schemas, not completed assignments.
    pub fn reconsideration_draft(&self) -> PhonologyDraft {
        let mut draft = self.source.clone();
        draft.id = Some(self.id.clone());
        if draft.classes.is_none() {
            draft.classes = Some(
                self.classes
                    .iter()
                    .map(|(id, class)| {
                        let definition = match &class.definition {
                            ClassDefinition::Canonical(_) => Some(class.definition.clone()),
                            _ => None,
                        };
                        (
                            id.clone(),
                            ClassDraft {
                                definition,
                                memberships: BTreeMap::new(),
                            },
                        )
                    })
                    .collect(),
            );
        }
        draft
    }
    /// Revisit generated choices using the retained original facts, not a frozen
    /// copy of the last result. Added constraints cannot relax supplied facts.
    pub fn reconsider_with_rng<R: Rng + ?Sized>(
        &self,
        requirements: impl IntoIterator<Item = InventoryRequirement>,
        rng: &mut R,
        options: CompletionOptions,
    ) -> Result<Self, PhonologyError> {
        let mut draft = self.reconsideration_draft();
        for requirement in requirements {
            if !draft.requirements.contains(&requirement) {
                draft.requirements.push(requirement);
            }
        }
        draft.complete_with_rng(&self.anatomy, &self.catalog, rng, options)
    }
    /// Freeze completed M2 choices into editable input; unlike reconsideration,
    /// subsequent completion treats those choices as supplied facts.
    pub fn to_draft(&self) -> PhonologyDraft {
        PhonologyDraft {
            id: Some(self.id.clone()),
            phonemes: self
                .phonemes
                .iter()
                .map(|(id, p)| {
                    (
                        id.clone(),
                        PhonemeDraft {
                            canonical: Some(p.canonical.clone()),
                            additional_realizations: p.additional_realizations.clone(),
                            features: p.features.clone(),
                        },
                    )
                })
                .collect(),
            phoneme_ids: Some(self.phonemes.keys().cloned().collect()),
            features: self.features.clone(),
            contrasts: Some(
                self.contrasts
                    .iter()
                    .map(|(id, c)| {
                        (
                            id.clone(),
                            ContrastDraft {
                                feature: c.feature.clone(),
                                members: Some(c.members.clone()),
                            },
                        )
                    })
                    .collect(),
            ),
            classes: Some(
                self.classes
                    .iter()
                    .map(|(id, c)| {
                        (
                            id.clone(),
                            ClassDraft {
                                definition: Some(c.definition.clone()),
                                memberships: BTreeMap::new(),
                            },
                        )
                    })
                    .collect(),
            ),
            requirements: self.requirements.clone(),
        }
    }
}
