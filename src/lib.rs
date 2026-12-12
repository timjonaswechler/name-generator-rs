//! IPA-based configuration and validation foundations for constructed languages.
//! M2/M3 completion, phonemic word validation and syllabification are available.
//! language::system integrates bounded M4 profile completion, pronunciation,
//! prosody and spelling alongside the legacy word API. M5 word/name sampling uses
//! fixed basic-form constraints and length preferences, including automatic lengths.
//! Empirical usability and richer word-formation models remain future work.

pub mod anatomy;
pub mod language;
pub mod orthography;
pub mod phonology;
pub mod phonotactics;
pub mod prosody;
pub mod syllables;
pub mod validation;
pub mod weights;
