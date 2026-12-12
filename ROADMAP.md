# Roadmap

## End goal, users, and present scope

Build an IPA-based constructed-language generator for worldbuilders and teams creating fictional worlds. Its first useful application is plausible names; the same linguistic foundation should later support vocabulary, word formation, and grammar. Names are the first application, not the final scope.

The [working language model](SPRACHMODELL.md) is the functional reference. It distinguishes agreed goals, design proposals, and unresolved decisions. This roadmap turns that reference into delivery checkpoints; it does not approve an API, rule catalogue, or implementation task.

Names should be generated from reusable linguistic rules, not lookup tables of premade names. A static catalogue of IPA sounds is compatible with this goal: it supplies sound data, not finished names.

Humans will read, pronounce, and discuss the results. Practical pronunciation and consistent, readable spelling matter. IPA describes sounds; it does not guarantee that arbitrary sequences are easy to pronounce or sound natural.

The present Rust library derives possible sounds within a bounded articulatory model, completes provisional M2 inventories and M3 phonotactics, and integrates bounded M4 profile completion with contextual pronunciation, duration, stress, tone and separate spelling. Anatomy-only, partial and complete linguistic input share one operation. M5 word/name sampling includes finite requests, completed language-specific basic-form length profiles and automatic length selection without a hidden maximum. Full-word templates, syllable-shape weights and empirical usability evaluation remain open.

## Host-system contract and linguistic boundaries

The eventual caller always supplies anatomy. Linguistic information is entirely optional: the same completion operation must accept no linguistic description, a partial description, or a complete description. There is no prescribed allocation of linguistic decisions between the caller and this project. Missing properties are not automatically disabled: constraints may determine them, or the generator selects among the remaining valid alternatives. A complete valid description is checked without random redesign. Given information must not be overwritten or used to bypass anatomical limits.

The first result is a validated language profile within the agreed sound-system scope, not a complete grammar. Later word generation reuses that profile rather than selecting a new language for every name. The completion/validation semantics are specified in the [M1 contract](M1_VERTRAG.md). Concrete bounded M2–M4 types, partial-information semantics and RNG control are documented in the [M4 API](M4_API.md). Broader models and empirical selection weights remain future work. The previously proposed generic inventory-configuration categories are not requirements.

These are design responsibilities, not claims that all corresponding layers already exist in Rust:

- **Physical sounds and anatomy:** the IPA catalogue describes realizations and production requirements. Anatomy limits the available physical sounds within a bounded model; unsupported cases remain distinct from impossible ones. Fictional sounds beyond IPA are deferred.
- **Phonemes and classes:** a language organizes contrasts, canonical realizations, and language-specific classes. A global `SoundId` is not a language-local phoneme identity. The same anatomy can support distinct inventories.
- **Allophony:** contextual realizations do not automatically add phonemes. Every physical output must still be supported by anatomy, even if it is not an independent phoneme.
- **Phonotactics and sonority:** permitted combinations, positions, and boundary conditions are language choices. Sonority concerns syllable organization, not pitch or selection of the entire inventory; exceptions and syllabic consonants must be expressible.
- **Harmony:** class membership and domain are language-specific. A physically front vowel can be harmonically neutral; transparent and blocking behavior must not be inferred solely from physical position.
- **Prosody:** duration, stress, and tone are separate from physical sound identity and from sonority. Language use cannot grant anatomy a missing capability.
- **Spelling:** phonemic representation, contextual pronunciation, and practical romanization remain distinct. Unwritten prosodic distinctions require an explicit convention; a fictional native script is not required for initial names.

Hard constraints, design preferences, pronunciation processes, and relative sampling frequencies have different meanings. Symmetric series can be preferred without becoming universal obligations. Their concrete implementation and empirical weighting are not settled.

## Decision order and narrowing candidates

The working hypothesis is progressive restriction, not independent random inclusion of every IPA symbol:

```text
declared IPA catalogue
    -> anatomically assessed candidate pool
    -> established decisions + dependent linguistic choices
    -> selected phonemes and language-specific classes
    <-> syllable, realization, and prosodic feasibility
    -> validated language profile
    -> later words and names, with separate pronunciation and spelling
```

This is not a proof that every intermediate set must only shrink. Physical realization sets and phonemic inventories are different objects. Later constraints may require revisiting a provisional choice; allophones may use physical sounds outside the contrastive inventory but inside the supported physical pool. No arbitrary percentage reduction or universal inventory size is prescribed.

| Decision | Required information | Consequences and feedback |
| --- | --- | --- |
| Apply host-system decisions | Supplied anatomy and established linguistic facts | Preserve fixed values; distinguish missing information from an explicit exclusion. Identify conflicts rather than silently relaxing inputs. |
| Select contrasts and series | Anatomical assessments and relevant existing decisions | Restrict inventory candidates coherently; choosing a contrast does not require every possible paired series to be complete. |
| Set coarse prosodic requirements | Anatomical timing/pitch/stress support and host decisions | Establish requirements before freezing incompatible nucleus choices. In the current model, required tone needs a voiced nucleus component. |
| Choose syllable and harmony rules | Provisional phonemes, classes, domains, and earlier requirements | Verify that patterns and class choices are realizable; revisit provisional selections if necessary without changing fixed inputs. |
| License realizations and complete the profile | Phonemes, contexts, permitted durations, and assessed physical outputs | Check contextual outputs and written conventions before accepting a complete profile. |

Bounded M2–M4 search, feedback, shared stopping budgets and failure diagnostics are implemented; broader completeness and calibrated selection remain open. A conflicting request, an unsupported model case, and an exhausted search are not equivalent evidence that no language is possible.

## Evidence and status conventions

**Supported** means implemented with relevant local test evidence; **partial** means only part of a checkpoint exists; **planned** means not implemented in the production library; **unverified** means evidence is insufficient. Existing behavior and future acceptance criteria must remain distinct. Test results establish software behavior, not physiological accuracy, universal IPA completeness, naturalness or easy pronunciation.

The production library derives bounded anatomical possibilities and completes phoneme-based M2–M4 profiles. [Profile contracts](tests/profile_contracts.rs) cover the integrated operation; the SoundId-based word API also remains available. Finite word/name sampling is available; the broader M5 scope remains partial. The separate [phonology experiment](prototypes/phonology/README.md), registered in its own [Cargo package](prototypes/phonology/Cargo.toml), already generates a limited set of experimental profiles and forms. It is archived as an experiment, not adopted as the production API, linguistic model, default rule set or proof of a completed milestone. Its parameter values and heuristic weights are not requirements.

At the recorded documentation handoff in commit 387a879, the locked library and standalone experiment test suites and both formatting/Clippy checks passed. The commands and their scope are recorded below; no generator implementation changed. Regression evidence remains in [anatomy regressions](tests/anatomy_regressions.rs), [model contracts](tests/model_contracts.rs), [prosody contracts](tests/prosody_contracts.rs), [chart-reference fixtures](tests/ipa_chart_contracts.rs), and [diacritic cases](tests/diacritic_requirements.rs).

- [Active module exports](src/lib.rs) separate anatomy, phonology, syllables, language, and validation. The [registered example](examples/lang.rs) supplies human anatomy, manually selected catalogue sounds, and syllable settings, then prints a configuration summary and IPA for a manually supplied prosodic word form; it contains no random name-generation call.
- [Cargo configuration](Cargo.toml) disables automatic example discovery and explicitly registers `lang`, the [M2 inventory example](examples/phonology.rs) the [M3 phonotactics example](examples/phonotactics.rs) the [M4 profile example](examples/profile.rs) the [M5 sampling example](examples/names.rs) and the [output-inspection example](examples/audition.rs). The other [example drafts](examples/) are proposals, not implemented library behavior, as also explained in the [README](README.md). Their placeholder generation methods are not evidence of a working generator.
- The [existing analysis](ANALYSE_UND_EMPFEHLUNGEN.md) is historical context. Its recommendations are not product requirements, and its old build/test results are not used as evidence for the current implementation. Its automatic-example-discovery failure report does not describe the current Cargo setting. Current compilation is covered by the checks above.
- [Lua helpers](languages/common.lua) and a [language profile](languages/german.lua) contain additional rules and spelling data. No loader or generation connection was found in the inspected active Rust modules. Their integration and runtime behavior remain unverified.

## Checked IPA coverage boundary

The reference is the Association's [official IPA chart](https://www.internationalphoneticassociation.org/content/ipa-chart): the inspected sub-charts are the 2026 reissue, revised to 2015/2005. [Reference fixtures](tests/ipa_chart_contracts.rs) independently transcribe the printed pulmonic and vowel tables, non-pulmonic symbols/ejective examples, and other symbols, including the chart's tie-bar examples. Those entries have structured features and readable names. The 31 listed diacritic properties have typed representations as primary fields or modifiers.

This is a declared base-chart scope, not a claim to enumerate every possible modified sound. Anatomical requirements are a bounded engineering model, not biological facts established by the chart. A complete IPA string parser, empirical validation of fictional anatomy, and phrase-level grouping, linking, and global intonation remain outside the current word-level implementation.

## Milestones

These are delivery checkpoints, not implementation authorization or an approved API. Runtime choices may cross checkpoint boundaries: coarse requirements must be known before dependent choices are frozen, while final validation happens after the relevant rules exist. Detailed implementation work needs separate agreement.

For each checkpoint, **completion** describes future acceptance unless its current status explicitly says the capability already exists. In technical patterns, C is a margin-segment slot and V is a nucleus slot; an explicitly syllabic consonant can occupy V. Duration does not add another slot. A dot marks a syllable boundary.

### M0. Assessed physical sound pool

**Purpose and scope:** establish the bounded catalogue and anatomical possibilities from which a language can be designed.

**Inputs and dependencies:** the declared IPA coverage, catalogue features and production requirements, and consistent anatomy. This is the foundation for M1–M4.

**Decisions and timing:** assess anatomy before a generator accepts physical realizations. Keep impossible and unsupported entries separate; neither can silently enter the confirmed candidate pool. Do not select language phonemes here.

**Output:** assessed catalogue entries and a supported physical candidate pool, with exclusions and support gaps distinguishable.

**Current status and evidence:** supported within the declared base-chart/capability scope, not for arbitrary IPA combinations. See the [catalogue](src/phonology/catalog.rs), [descriptions](src/phonology/descriptions.rs), [anatomy evaluator](src/anatomy/production.rs), [anatomy regressions](tests/anatomy_regressions.rs), [chart fixtures](tests/ipa_chart_contracts.rs), and [diacritic cases](tests/diacritic_requirements.rs).

**Completion and acceptance cases:** existing supported sounds have consistent notation, features and assessed requirements. A compatible reference anatomy can admit /p/; absent lips exclude it without invalidating unrelated capabilities. Contradictory anatomy is rejected. Unspecified contacts or unimplemented requirements are not reported as confirmed possible. Changing anatomy or catalogue invalidates dependent assessments.

**Open decisions:** coverage and audits for further derived/composite sounds, missing capability models, and empirical physiological validation. Broader coverage is not required merely to demonstrate a first bounded generator.

### M1. Complete or validate a language description

**Purpose and scope:** define one operation that accepts required anatomy and any degree of linguistic information, from none to a complete description. Do not prescribe which system must decide each linguistic property.

**Inputs and dependencies:** supplied anatomy and M0's capabilities/assessments. All linguistic information is optional and may be absent, partial, or complete within the agreed sound-system model. Generating or assuming anatomy is outside this operation.

**Decisions and timing:** validate supplied information, derive its consequences, and fill remaining gaps with compatible choices. Use random selection only where genuine alternatives remain. A complete valid description requires validation and derivation, not additional random design decisions. Preserve given values when revisiting generated choices.

**Output:** the [completion/validation contract](M1_VERTRAG.md), including information semantics, invariants, a dependency model, diagnosis meanings, and runtime acceptance cases. No caller-selected empty/partial/complete mode or per-property ownership assignment is required. Concrete Rust types are not prescribed.

**Current status and evidence:** specification complete; the bounded M2–M4 runtime operation is now implemented in [language::system](src/language/system.rs). [35 profile contracts](tests/profile_contracts.rs) exercise anatomy-only, partial and complete input, fixed facts, controlled alternatives and diagnostics. The [M4 API](M4_API.md#laufzeitnachweise-und-m1-zuordnung) maps C01–C13 to the executable cases. The older [LanguageDraft](src/language.rs) remains the separate supplied-SoundId configuration path.

**Completion and acceptance cases:** the design exit is a consistent written contract and handoff covering required anatomy, absent/partial/complete linguistic information, preservation, dependencies, randomness and diagnoses. The runtime obligations remain unchanged: anatomy alone can produce a complete profile where the bounded model admits one; partial input is preserved and completed; complete valid input is accepted without random redesign. An explicit tone prohibition survives completion; absent tone information is not an implicit prohibition. Conflicting or anatomically unsupported information is diagnosed rather than overwritten. These and the distinguishing counterexamples remain specified as C01–C13 in the M1 contract and now have integrated runtime cases within the declared M4 scope.

**Open decisions:** richer linguistic models, broader search coverage and empirical priors beyond the implemented bounded M2–M4 types, inference/selection and diagnostics. The contract no longer leaves preservation, missing-information semantics or diagnosis meanings undecided. The earlier include/exclude/exact-inventory configuration proposal remains unapproved.

### M2. Coherent phoneme inventory and language-specific classes

**Purpose and scope:** move from assessed physical possibilities to a selected, organized phonemic system rather than independently sampling IPA symbols.

**Inputs and dependencies:** M0's supported pool, M1's established/derived decisions, and feasibility requirements from M3–M4 that must be considered before freezing the inventory.

**Decisions and timing:** select contrasts and related series when their anatomical prerequisites are known. Check that the selected system can support required nuclei and prosodic uses. Assign language-local phoneme identities and classes; symmetry may be preferred but gaps are possible. Revisit provisional inventory choices if later feasibility checks fail, without relaxing fixed inputs.

**Output:** a provisional phoneme inventory, canonical realization links, relevant class memberships, and unresolved dependencies. Physical sound identities remain distinct from language-specific phonemes.

**Current status and evidence:** implemented in the bounded production [phoneme layer](src/phonology/system.rs), with [completion](src/phonology/system/complete.rs), a family-based exploratory [sampler](src/phonology/system/sample.rs), [26 contract tests](tests/phoneme_inventory_contracts.rs) and a runnable example. [API semantics and limits](M2_API.md) distinguish this provisional output from a complete LanguageProfile. Missing, partial and complete M2 input share one operation; original facts are retained for reconsidering generated choices. [LanguageInventory](src/phonology/builder.rs) remains the legacy SoundId-based validator. M3 and bounded M4 are integrated; empirical calibration remains pending. The old experiment is not the implementation.

**Completion and acceptance cases:** the same anatomy supports different valid generated inventories. No selected physical realization bypasses M0. A contrast choice does not force every possible articulatory series to be complete. A front vowel may be assigned a neutral harmony class without changing its physical features. Automatic choices respect M1's established decisions.

**Open decisions:** empirical selection preferences and size priors, broader linguistic feature/contrast analyses, and integration with M3/M4 constraints. The implemented family policy is an exploratory baseline, not a calibrated naturalness model. No fixed default inventory, mandatory vowel count or prototype parameter is adopted.

### M3. Syllables and domain-aware phonotactics

**Purpose and scope:** describe realizable syllables and their combinations using the selected phonemes and classes.

**Inputs and dependencies:** M2's provisional inventory/classes, M1's fixed requirements, and relevant M4 prosodic/realization constraints.

**Decisions and timing:** choose permitted/optional/required positions, nuclei, clusters, word-position restrictions, and boundary rules after the relevant classes are known. Define each constraint's representation level, domain, and exceptions. Harmony requires language-specific classes and a domain, not only adjacent-sound exclusions. Check realizability before accepting the rule set; feed incompatible choices back to M2.

**Output:** a realizable phonotactic description with allowed/prohibited examples and explicit treatment of relevant boundaries and domains.

**Current status and evidence:** implemented in the bounded production [M3 layer](src/phonotactics.rs), with class-based roles, scoped sonority/exceptions, boundary rules, transparent harmony, partial-rule completion, witness search, fixed-input syllabification and M2 feedback. [28 contract tests](tests/phonotactics_contracts.rs) cover M3-01–M3-11 and additional identity, parser and search cases. [API semantics and limits](M3_API.md) distinguish M3-checked words from M4-complete pronunciation. The old [SoundId-based syllable API](src/syllables.rs) remains separate. The illustrative rules are test data, not universal defaults.

**Completion and acceptance cases:**
- In an illustrative CV-only profile, accept /pa/ and reject /pta/ and /pat/. Reject a required pattern with no realizable choice.
- An explicitly syllabic consonant can occupy the nucleus; a nucleus-free CCC pattern remains invalid in this pattern model.
- A chosen strict sonority rule can distinguish /plan/ from one-syllable /lpan/. A profile explicitly permitting an /s/+stop pattern can admit a sequence such as German /skaːt/. This does not impose either policy universally.
- Multiple syllables may have multiple sonority peaks; an open syllable need not fall after its nucleus. These are not rules about tone height.
- For a deliberately specified front/back harmony system with transparent neutral vowels, front–neutral–front is valid and front–neutral–back is not. A neutral vowel does not reset that rule.
- Word-initial-only patterns must not leak into medial positions; individually valid syllables do not bypass cross-syllable constraints within a word.

**Open decisions:** richer phonological analyses, opaque/directional harmony, compound or marked domains, empirical design/sampling preferences, and richer M4 process interactions. The current selectors, rank/plateau policies, exceptions and transparent word/syllable domains are implemented; no universal scale or complexity limit is prescribed.

### M4. Realizations, prosody, spelling, and a complete profile

**Purpose and scope:** complete a sound-system profile whose phonemes, surface realizations, prosody, and written conventions are compatible.

**Inputs and dependencies:** M0's physical assessments, M1's established decisions, M2's phonemes/classes, and M3's syllable/domain rules.

**Decisions and timing:** set coarse requirements early enough to constrain M2–M3. In the current model, a required tone needs a voiced nucleus component: this cannot first be discovered after an irreversible inventory choice. Finalize duration licensing, stress/tone use, contextual realization rules and their order, and spelling conventions when their contexts are available. Validate all outputs before completing the profile.

**Output:** an immutable validated language description usable by M5, with phonemic representation, physical pronunciation and practical spelling kept distinct. This is not a complete grammar.

**Current status and evidence:** implemented within the declared non-cascading scope in [language::system](src/language/system.rs), with [completion](src/language/system/complete.rs), [realization and joint search state](src/language/system/realize.rs), [phonemic spelling](src/language/system/spelling.rs), [35 contract tests](tests/profile_contracts.rs) and a runnable example. [API semantics and limits](M4_API.md) explain profile/word completion, per-phoneme timing, preserved facts, contrast evidence and technical sampling policy. M4-01–M4-14 are covered, not a claim of arbitrary phonological-process support. The old SoundId-based profile remains separate.

**Completion and acceptance cases:**
- A declared /n/ → [ŋ] rule before /k/ can change surface pronunciation without introducing a contrastive /ŋ/ phoneme. The surface [ŋ] must independently pass anatomical assessment.
- An illustrative short-only vowel rejects long use even if another vowel permits it. A long segment still occupies one slot; this is not a claim that any particular vowel is universally short-only.
- Reject unavailable stress/pitch/timing capabilities and forms too short for a specified fixed-stress offset; do not silently clamp the rule.
- Distinguish required, optional and prohibited tones. Do not confuse their contours with sonority.
- Romanization can retain the underlying phoneme despite its allophone. Missing mappings fail; deliberate omission of a prosodic distinction is explicit.

**Open decisions:** cascading surface processes, stress-conditioned or richer contextual rules, deletion/epenthesis/resyllabification, broader contrast analysis, and empirically reviewed spelling preferences. Current one-neighbor contexts, carrier-based timing, stress/tone and joint search are implemented. Known closed M2 realizations remain binding. A native script is optional later scope, not a prerequisite for names.

### M5. Word forms and usable name candidates

**Purpose and scope:** generate new forms sharing one language's identity, without a premade-name lookup table.

**Inputs and dependencies:** M4's fixed validated profile and an operational count/length request. Exact syllable counts and finite inclusive ranges are implemented, alongside NFC-based actual-spelling uniqueness and distinct exhaustion outcomes. These requests are not additional required linguistic profile facts. Optional basic-form constraints and length preferences are now completed in the same profile operation. [API semantics](M5_API.md) distinguish supplied facts from the documented technical geometric completion; no empirical length distribution is claimed.

**Decisions and timing:** sample complete forms only after the profile's relevant choices are settled. Enforce word-position, boundary, harmony, realization and prosody rules before returning success. Reuse the same profile across outputs rather than redesigning the language for each word. The per-language [basic-form length profile](M5_ENTWURF.md#längenprofil-für-grundformen) is now implemented for syllable counts, keeping hard constraints separate from relative preferences. Complete missing information under M1, including individually unknown bounds/rest parameters, without requiring additional linguistic inputs. Do not apply basic-form restrictions indiscriminately to future compounds or inflected words.

**Output:** validated multi-syllable forms with separate phonemic/phonetic representation and practical spelling; names remain candidates rather than automatically meaningful cultural names.

**Current status and evidence:** partial: the first finite [production sampler](src/language/system/sampling.rs) is implemented, with lazy labelled-path traversal, overlap deduplication, duration/stress/tone enumeration, final M3/M4 validation, name exclusions and explicit partial-result errors. [41 sampler contracts](tests/sampling_contracts.rs) cover finite and automatic requests, partial length facts, independent four-/64-form oracles, length-first weights, written versus unwritten stress, periodic M4-dependent lengths and exhaustion/budget distinctions. Five numerical unit tests cover geometric conditioning and tiny positive masses. A shared M3/M4 continuation graph yields an eventually periodic set of feasible counts, with no arbitrary length cutoff. An isolated negative control removing M4 state was caught by the extended profile contract. [Example](examples/names.rs) and [API limits](M5_API.md) are runnable/documented. A bounded [output inspection](M5_AUSGABEPRUEFUNG.md) confirmed and corrected prefix clustering by restarting local choices while retaining exhausted labelled paths. It also exposed unresolved readability problems in technical Anatomy-only spelling. Full-word templates, syllable-shape weights and empirical usability remain open; the standalone experiment stays separate.

**Completion and acceptance cases:** for a profile banning /t.t/, accept /pa.ta/ but reject /pat.ta/ even if each syllable is locally legal. Reject medial use of initial-only clusters and forms violating harmony or prosody. An incompatible request must not return an invalid fallback. Search exhaustion must not be reported as proof that no valid language exists. Generating additional words must not mutate the settled language profile.

Before claiming usability, review representative output with an identified reading audience and record pronunciation difficulties separately from software correctness. Naturalness and ease are not established by passing structural tests.

**Open decisions:** full-word templates, syllable-shape preferences, scalable alternatives to complete continuation/subset analysis and empirical priors. Length-first selection, the geometric rest family, nested information semantics and explicit zero-weight exclusions are now implemented and documented. Exact requests do not override the known selection policy. NFC spelling identity and budget/error semantics remain implemented. Cultural naming conventions, pronunciation guidance and empirical reading preferences remain separately scoped work.

### M6. Scope later vocabulary, word formation, and grammar

**Purpose and scope:** agree a bounded extension beyond names that reuses the sound-system foundation. This checkpoint defines later scope; it does not promise a complete grammar implementation.

**Inputs and dependencies:** the reusable M4 profile and appropriate M5 form-generation capability, plus a separately agreed linguistic subsystem.

**Decisions and timing:** decide the subsystem's meaning, word-formation and domain requirements before implementing it. Do not assume existing name candidates already provide vocabulary or grammar. Feed relevant new boundary requirements back into the linguistic model explicitly.

**Output:** an extension brief identifying the selected subsystem, inputs/outputs, boundary requirements, and acceptance examples. Implementation milestones follow only after that scope and their execution are agreed.

**Current status and evidence:** planned. The [active exports](src/lib.rs) and [language model](src/language.rs) provide no vocabulary or grammar generation API.

**Completion and acceptance cases:** the extension brief identifies what is in/out of scope and traces its examples to M4–M5 or explicit new domain requirements. For an illustrative word-formation operation, accept a proposal that checks the new morpheme boundary against the language's rules; reject one that joins otherwise valid forms while bypassing boundary validation. These are scope-review examples, not an already selected morphology. Storing generated vocabulary is allowed.

**Open decisions:** meanings, lexical relationships, morphology, syntax, language history and borrowing, and phrase-level prosody. No full language-history engine is required by the current name-generation scope.

## Engineering choices and next decision

The working model remains the source of goals and open questions; this roadmap does not turn illustrative examples into defaults. The current API/schema intentionally has no external compatibility layer. M2's implemented types and technical selection policy are documented in its [API reference](M2_API.md); M3's rules and search semantics are in the [M3 API reference](M3_API.md). The bounded full-profile/word schemas and technical policies are documented in the [M4 API](M4_API.md). A universal rule language, empirical priors/weights and cross-version seed guarantees remain unsettled.

M1's contract now has bounded runtime evidence through **M2–M4**: retained input facts, provisional inventories, scoped phonotactics, contextual pronunciation, timing, prosody, spelling and joint validation. **M5 is now partially implemented** for finite count/length requests. Its [API](M5_API.md) uses actual spelling identity without changing profile facts; it is not globally uniform word sampling. The language-specific basic-form length profile and automatic selection are now implemented: hard constraints remain distinct from relative preferences; partial facts are preserved; individually unknown values receive documented technical completion. Finite and eventually periodic length support share length-first sampling. Full-word templates, syllable-shape weighting, scalability and practical output evaluation remain open. Broader phonological processes and empirical readability remain open; no property-ownership allocation or old prototype defaults are adopted.

Further derived IPA combinations require audited notation/features and bounded anatomical rules. Whether the existing [Lua data](languages/) becomes an integrated rule interface is still undecided. Human-language datasets can inform a justified sample and weighting method; no calibrated distribution or physiological validation is claimed.

## Documentation review

This is the historical record of the fixed-rubric review completed in commit 387a879, not a language-naturalness benchmark. That review used SPRACHMODELL.md at Git blob ef86b84a34f949546d51a15c2e548814acec4d6f. The original roadmap was blob ebd01bffaece2da9c94bfa99cd01917495be66ed at production-library commit 8ca535b.

After that completed review, the user clarified the contract: anatomy is required, all linguistic information is optional, and the same operation must complete an empty/partial description or validate a complete one. The host contract, M1 and the next design task were updated accordingly. The subsequent M1 design contract was completed separately, with runtime implementation still planned. The historical scores below describe the earlier reviewed version; these updates do not extend that hillclimb run or claim a newly scored review.

The approved limit is three revision rounds, with a stop after two consecutive non-improving rounds. Keep the criteria and reference fixed. Retain a revision only when it satisfies additional criteria without losing any already satisfied criterion. Stop successfully only when all criteria and document regression checks pass; a budget limit, plateau or missing prerequisite is a blocker, not success.

| Fixed criterion | Baseline | Round 1 | Round 2 | Evidence in the reviewed version |
| --- | --- | --- | --- | --- |
| R1: requirement fidelity and host contract | Not met | Met | Met | [Host contract](#host-system-contract-and-linguistic-boundaries), M1 |
| R2: complete per-milestone specification | Not met | Not met | Met | [M0–M6](#milestones), each with all seven specification fields |
| R3: decision prerequisites, effects and feedback | Not met | Met | Met | [Decision map](#decision-order-and-narrowing-candidates), M1–M4 |
| R4: linguistic layers and rule meanings separated | Not met | Met | Met | [Boundaries](#host-system-contract-and-linguistic-boundaries), M2–M4 |
| R5: required positive, negative and special cases | Not met | Not met | Met | Acceptance cases in M0–M5, including [M3](#m3-syllables-and-domain-aware-phonotactics) and [M4](#m4-realizations-prosody-spelling-and-a-complete-profile) |
| R6: library, isolated experiment and plans distinguished | Not met | Not met | Met | [Status conventions](#evidence-and-status-conventions) and per-checkpoint status |
| R7: English, readable structure and valid local references | Met | Met | Met | English review; local links/anchors, fences and whitespace checked |

Round 1 addressed the missing contract/order model: the host contract, candidate-narrowing hypothesis and prerequisite/consequence table closed R1, R3 and R4. Round 2 addressed the remaining checkpoint-contract gap: explicit stage outputs, decision timing, acceptance cases and implementation boundaries closed R2, R5 and R6. No previously satisfied criterion regressed. The review therefore stopped after two rounds with all criteria met; the third round was not needed. Verdicts are documentation review judgments; local-link, anchor, fence and whitespace checks are mechanical checks, not linguistic evidence.

The existing source was checked with the following commands. The library suite passed 58 tests; the standalone package passed 17 unit tests and 2 CLI tests. Both formatting and Clippy checks passed. These results concern unchanged code, not implementation of the proposed checkpoints.

```sh
cargo test --locked --all-targets
cargo test --manifest-path prototypes/phonology/Cargo.toml --locked --target-dir target
cargo fmt --all -- --check
cargo fmt --manifest-path prototypes/phonology/Cargo.toml -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo clippy --manifest-path prototypes/phonology/Cargo.toml --locked --target-dir target --all-targets -- -D warnings
```
