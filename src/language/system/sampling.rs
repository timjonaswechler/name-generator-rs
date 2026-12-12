//! M5 sampling with explicit or profile-selected lengths. Requests never redesign the language.
//!
//! ```no_run
//! use name_generator::anatomy::speaker::SpeakerAnatomy;
//! use name_generator::language::system::{LanguageDescription, sampling::SyllableCount};
//! let language = LanguageDescription::default().complete(&SpeakerAnatomy::human())?;
//! // Automatic uses the completed profile; success still depends on capacity/resources.
//! let names = language.sample_names(8, SyllableCount::Automatic)?;
//! for name in names { println!("{} [{}]", name.spell()?, name.ipa()); }
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```
mod selection;
mod stress;
mod syllables;
mod walk;

use super::*;
use crate::phonotactics::Budget;
use selection::{Pool, Support};
use unicode_normalization::UnicodeNormalization;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub enum SyllableCount {
    /// Choose from this language's fixed basic-form length profile.
    Automatic,
    Exact(usize),
    Range {
        min: usize,
        max: usize,
    },
}
impl SyllableCount {
    fn bounds(self) -> Result<Option<(usize, usize)>, Failure> {
        let (min, max) = match self {
            Self::Automatic => return Ok(None),
            Self::Exact(n) => (n, n),
            Self::Range { min, max } => (min, max),
        };
        if min == 0 || min > max {
            return Err(Failure::new(
                SamplingErrorKind::InvalidRequest,
                "syllables",
                "positive ordered syllable bounds required",
            ));
        }
        Ok(Some((min, max)))
    }
}
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct SamplingOptions {
    /// Work budget, not a linguistic maximum or a fixed number of retries.
    pub search_budget: Option<usize>,
    /// Compared after NFC normalization; original spellings are not rewritten.
    pub excluded_spellings: BTreeSet<String>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SamplingErrorKind {
    InvalidRequest,
    NoCompletion,
    SearchExhausted,
    Unsupported,
}
#[derive(Debug, thiserror::Error)]
#[error("{kind:?} at {path}: {message}")]
pub struct SamplingError {
    pub kind: SamplingErrorKind,
    pub path: String,
    pub message: String,
    pub requested: usize,
    /// Valid results so far; an error is not a successful shorter batch.
    pub partial: Vec<PronouncedWord>,
}
#[derive(Debug)]
struct Failure {
    kind: SamplingErrorKind,
    path: String,
    message: String,
}
impl Failure {
    fn new(kind: SamplingErrorKind, path: impl Into<String>, message: impl Into<String>) -> Self {
        Self {
            kind,
            path: path.into(),
            message: message.into(),
        }
    }
}
impl From<PhonotacticError> for Failure {
    fn from(e: PhonotacticError) -> Self {
        let kind = match e.kind {
            PhonotacticErrorKind::SearchExhausted => SamplingErrorKind::SearchExhausted,
            PhonotacticErrorKind::NoCompletion => SamplingErrorKind::NoCompletion,
            _ => SamplingErrorKind::Unsupported,
        };
        Self::new(kind, e.path, e.message)
    }
}
impl From<ProfileError> for Failure {
    fn from(e: ProfileError) -> Self {
        Self::new(SamplingErrorKind::Unsupported, e.path, e.message)
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Order {
    Ordered,
    Random,
}
impl Order {
    fn shuffle<T, R: Rng + ?Sized>(self, items: &mut [T], rng: &mut R) {
        use rand::seq::SliceRandom;
        if self == Self::Random && items.len() > 1 {
            items.shuffle(rng);
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
enum Target {
    Words,
    Names,
}
fn spelling_key(word: &PronouncedWord) -> Result<String, Failure> {
    Ok(word.spell()?.nfc().collect())
}
fn charge(b: &mut Budget, path: &str) -> Result<(), Failure> {
    b.step(path).map_err(Into::into)
}

fn lengths(
    language: &CompletedLanguage,
    bounds: (usize, usize),
    budget: &mut Budget,
) -> Result<Vec<usize>, Failure> {
    let minimum = complete::minimum(&language.plan.stress)?;
    let mut result = vec![];
    for n in bounds.0.max(minimum)..=bounds.1 {
        charge(budget, "sampling.feasible_lengths")?;
        if language.lengths().log_weight(n).is_none() {
            continue;
        }
        let monitor = realize::Monitor {
            plan: &language.plan,
            minimum,
            goal: None,
        };
        match crate::phonotactics::find_observed(
            language.model.rules(),
            language.inventory(),
            WordQuery::Syllables(n),
            budget,
            &monitor,
        ) {
            Ok(_) => result.push(n),
            Err(e) if e.kind == PhonotacticErrorKind::NoCompletion => (),
            Err(e) => return Err(e.into()),
        }
    }
    Ok(result)
}
fn run<R: Rng + ?Sized>(
    language: &CompletedLanguage,
    count: usize,
    length: SyllableCount,
    target: Target,
    rng: &mut R,
    options: SamplingOptions,
) -> Result<Vec<PronouncedWord>, SamplingError> {
    let mut out = vec![];
    let mut work = |out: &mut Vec<PronouncedWord>| -> Result<(), Failure> {
        let bounds = length.bounds()?;
        if count == 0 {
            return Ok(());
        }
        let mut budget = Budget {
            limit: options.search_budget,
            used: 0,
        };
        let support = if let Some(bounds) = bounds {
            Support::Finite(lengths(language, bounds, &mut budget)?)
        } else {
            let monitor = realize::Monitor {
                plan: &language.plan,
                minimum: complete::minimum(&language.plan.stress)?,
                goal: None,
            };
            Support::Periodic(crate::phonotactics::observed_lengths(
                language.model.rules(),
                language.inventory(),
                &mut budget,
                &monitor,
            )?)
        };
        let excluded: BTreeSet<String> = options
            .excluded_spellings
            .iter()
            .map(|s| s.nfc().collect())
            .collect();
        // Determine whether there is a real word-form choice before consuming RNG.
        let mut probe = Pool::new(support.clone(), Order::Ordered);
        let mut first = None;
        let mut multiple = false;
        while let Some(word) = probe.next(language, &mut budget, rng)? {
            if excluded.contains(&spelling_key(&word)?) {
                continue;
            }
            if first.is_some() {
                multiple = true;
                break;
            }
            first = Some(word);
        }
        if !multiple {
            if let Some(word) = first {
                let mut d = word.to_description();
                d.outputs = None;
                out.push(language.complete_word_with_rng(d, rng)?);
            }
        } else {
            let mut pool = Pool::new(support, Order::Random);
            let mut used = BTreeSet::new();
            while out.len() < count {
                let Some(word) = pool.next(language, &mut budget, rng)? else {
                    break;
                };
                let key = spelling_key(&word)?;
                if excluded.contains(&key) || (target == Target::Names && !used.insert(key)) {
                    continue;
                }
                out.push(word);
            }
        }
        if out.len() == count {
            Ok(())
        } else {
            Err(Failure::new(
                SamplingErrorKind::NoCompletion,
                "sampling.space",
                "exhausted eligible space contains too few distinct results under the request and length policy",
            ))
        }
    };
    match work(&mut out) {
        Ok(()) => Ok(out),
        Err(e) => Err(SamplingError {
            kind: e.kind,
            path: e.path,
            message: e.message,
            requested: count,
            partial: out,
        }),
    }
}
impl CompletedLanguage {
    /// Different logical word forms; homographic forms are retained.
    pub fn sample_words(
        &self,
        count: usize,
        length: SyllableCount,
    ) -> Result<Vec<PronouncedWord>, SamplingError> {
        self.sample_words_with_rng(
            count,
            length,
            &mut rand::thread_rng(),
            SamplingOptions::default(),
        )
    }
    pub fn sample_words_with_rng<R: Rng + ?Sized>(
        &self,
        count: usize,
        length: SyllableCount,
        rng: &mut R,
        options: SamplingOptions,
    ) -> Result<Vec<PronouncedWord>, SamplingError> {
        run(self, count, length, Target::Words, rng, options)
    }
    /// Distinct NFC spellings within this batch, after the profile's spelling rules.
    pub fn sample_names(
        &self,
        count: usize,
        length: SyllableCount,
    ) -> Result<Vec<PronouncedWord>, SamplingError> {
        self.sample_names_with_rng(
            count,
            length,
            &mut rand::thread_rng(),
            SamplingOptions::default(),
        )
    }
    pub fn sample_names_with_rng<R: Rng + ?Sized>(
        &self,
        count: usize,
        length: SyllableCount,
        rng: &mut R,
        options: SamplingOptions,
    ) -> Result<Vec<PronouncedWord>, SamplingError> {
        run(self, count, length, Target::Names, rng, options)
    }
}
