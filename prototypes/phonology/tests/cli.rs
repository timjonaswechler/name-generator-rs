use std::process::Command;

fn run(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_phonology_prototype"))
        .args(args)
        .output()
        .unwrap()
}

#[test]
fn cli_emits_one_profile_and_requested_words_as_reproducible_json() {
    let args = [
        "--seed",
        "42",
        "--count",
        "2",
        "--syllables",
        "3",
        "--no-length",
        "--json",
    ];
    let first = run(&args);
    assert!(
        first.status.success(),
        "{}",
        String::from_utf8_lossy(&first.stderr)
    );
    let data: serde_json::Value = serde_json::from_slice(&first.stdout).unwrap();
    assert_eq!(data["seed"], 42);
    assert!(!data["language"]["phonemes"].as_array().unwrap().is_empty());
    let words = data["words"].as_array().unwrap();
    assert_eq!(words.len(), 2);
    for word in words {
        assert_eq!(word["underlying"]["syllables"].as_array().unwrap().len(), 3);
        assert!(!word["surface_ipa"].as_str().unwrap().contains('ː'));
    }
    assert_eq!(first.stdout, run(&args).stdout);
}

#[test]
fn cli_reports_invalid_requests_with_nonzero_status() {
    for args in [
        vec!["--count", "0"],
        vec!["--syllables", "0"],
        vec!["--shape", "anything"],
        vec!["--unknown"],
    ] {
        let output = run(&args);
        assert!(!output.status.success(), "{args:?}");
        assert!(!output.stderr.is_empty(), "{args:?}");
    }
}
