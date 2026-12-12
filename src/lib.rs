//! IPA-based configuration and validation foundations for constructed languages.
//! M2/M3 completion, phonemic word validation and syllabification are available.
//! language::system integrates bounded M4 profile completion, pronunciation,
//! prosody and spelling alongside the legacy word API. Finite M5 word/name sampling
//! is available; automatic unbounded length and empirical usability remain future work.

pub mod anatomy;
pub mod language;
pub mod orthography;
pub mod phonology;
pub mod phonotactics;
pub mod prosody;
pub mod syllables;
pub mod validation;
pub mod weights;
