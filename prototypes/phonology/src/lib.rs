//! An isolated experiment, not the production language-generation API.
mod design;
mod generate;

use name_generator::language::LanguageProfile;
use name_generator::phonology::{ArticulationPlace, SoundCatalog, SoundId};
use name_generator::prosody::{Duration, StressRule};
use rand_chacha::ChaCha8Rng;
use serde::Serialize;

pub type Result<T> = std::result::Result<T, PrototypeError>;

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum PrototypeError {
    #[error("invalid prototype request: {0}")]
    Request(&'static str),
    #[error("insufficient candidates in the prototype's limited pool: {0}")]
    Candidates(&'static str),
    #[error("invalid underlying word: {0}")]
    Word(&'static str),
    #[error("production-model validation failed: {0}")]
    Core(String),
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub enum Shape {
    Open,
    Moderate,
}

/// These are experimental design controls, not typological laws or fitted statistics.
#[derive(Debug, Clone)]
pub struct DesignRequest {
    pub seed: u64,
    pub places: usize,
    pub vowel_pairs: usize,
    pub voicing_contrast: bool,
    pub harmony: bool,
    pub shape: Option<Shape>,
    pub prefer_length: bool,
    pub forbid_identical_boundaries: bool,
}
impl Default for DesignRequest {
    fn default() -> Self {
        Self {
            seed: 42,
            places: 3,
            vowel_pairs: 2,
            voicing_contrast: true,
            harmony: true,
            shape: None,
            prefer_length: true,
            forbid_identical_boundaries: true,
        }
    }
}

/// Language-local identity, deliberately distinct from a physical SoundId.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize)]
pub struct PhonemeId(pub usize);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum Class {
    Stop,
    Fricative,
    Nasal,
    Liquid,
    Vowel,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum HarmonyClass {
    Front,
    Back,
    Neutral,
}

#[derive(Debug, Clone, Serialize)]
pub struct Phoneme {
    pub id: PhonemeId,
    pub canonical: SoundId,
    pub ipa: String,
    pub grapheme: String,
    pub class: Class,
    pub harmony: Option<HarmonyClass>,
    pub long_allowed: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct Token {
    pub phoneme: PhonemeId,
    pub duration: Duration,
}
impl Token {
    pub fn normal(phoneme: PhonemeId) -> Self {
        Self {
            phoneme,
            duration: Duration::Normal,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftSyllable {
    pub onset: Vec<Token>,
    pub nucleus: Token,
    pub coda: Vec<Token>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct DraftWord {
    pub syllables: Vec<DraftSyllable>,
}

#[derive(Debug, Clone, Serialize)]
pub struct RenderedWord {
    pub romanization: String,
    pub phonemic_ipa: String,
    pub surface_ipa: String,
    pub underlying: DraftWord,
}

#[derive(Debug, Clone, Serialize)]
pub struct AllophoneRule {
    pub phoneme: PhonemeId,
    pub before_stop_at: ArticulationPlace,
    pub realization: SoundId,
    pub ipa: String,
}

#[derive(Debug, Clone)]
struct Pattern {
    text: &'static str,
    onset: usize,
    coda: usize,
    weight: u32,
}

#[derive(Debug)]
pub struct PrototypeLanguage {
    phonemes: Vec<Phoneme>,
    onsets: Vec<Vec<PhonemeId>>,
    codas: Vec<Vec<PhonemeId>>,
    patterns: Vec<Pattern>,
    allophones: Vec<AllophoneRule>,
    harmony: bool,
    forbid_identical_boundaries: bool,
    catalog: SoundCatalog,
    // This is a permissive surface-sound safety net, NOT the phonemic inventory.
    // Language-local constraints are checked before realization in generate.rs.
    surface_validator: LanguageProfile,
}

#[derive(Debug, Serialize)]
pub struct LanguageSummary<'a> {
    pub phonemes: &'a [Phoneme],
    pub patterns: Vec<&'static str>,
    pub allophones: &'a [AllophoneRule],
    pub harmony: bool,
    pub forbid_identical_boundaries: bool,
    pub stress: &'a StressRule,
    pub romanization_policy: &'static str,
}

impl PrototypeLanguage {
    pub fn phonemes(&self) -> &[Phoneme] {
        &self.phonemes
    }

    pub fn summary(&self) -> LanguageSummary<'_> {
        LanguageSummary {
            phonemes: &self.phonemes,
            patterns: self.patterns.iter().map(|p| p.text).collect(),
            allophones: &self.allophones,
            harmony: self.harmony,
            forbid_identical_boundaries: self.forbid_identical_boundaries,
            stress: &self.surface_validator.prosody().stress,
            romanization_policy: "Underlying phonemes; long vowels doubled; stress deliberately unwritten; no native script.",
        }
    }

    /// Independent sampling stream: changing the number of words cannot redesign the language.
    pub fn word_rng(seed: u64) -> ChaCha8Rng {
        use rand::SeedableRng;
        ChaCha8Rng::seed_from_u64(seed ^ 0xa94d_b731_527c_680f)
    }

    fn phoneme(&self, id: PhonemeId) -> Result<&Phoneme> {
        self.phonemes
            .get(id.0)
            .ok_or(PrototypeError::Word("unknown phoneme ID"))
    }
}

fn core_error(error: name_generator::validation::ValidationErrors) -> PrototypeError {
    PrototypeError::Core(format!("{error:?}"))
}

#[cfg(test)]
mod tests;
