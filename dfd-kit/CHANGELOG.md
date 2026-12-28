<!-- dfd-language --> [English](CHANGELOG.md) | [Italiano](it/CHANGELOG.md)

# Changelog

All notable changes to DFD Kit. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [Semantic Versioning](https://semver.org/). Each version is published as a [GitHub release](https://github.com/MartoEporedia/dfd-framework/releases) with binaries and checksums.

## [0.8.0] - 2026-12-28

### Changed

- Maintenance release from `main`: no functional changes since 0.7.0. The package version is 0.8.0 to align the GitHub distribution channel with the current release line; project formats and behavior are identical to 0.7.0.

## [0.7.0] - 2026-12-24

### Added

- Criterion tests (feature 018): applicable criteria may declare `criteria[].tests`, the identifiers of the tests that verify them. The field enters the criterion fingerprint. `status` and `verify` expose `development.coverage`, a criterion → test → green log matrix (ok, missing, no-green, manual), also shown in development-review.md and release-review.md.

### Changed

- Features created by this version (`criterion_tests` in state.json) must declare tests for each applicable criterion, or justify verification without automated tests, before design review; during development a declared test missing from the green logs of the tasks covering its criterion blocks the gate. Existing features get warnings only, with gate and exit code unchanged.
- Upgrade note: features with `criterion_tests` and designs with `criteria[].tests` are rejected by 0.6.x CLIs.

## [0.6.0] - 2026-12-07

### Added

- Epic approval as a recorded decision (feature 017): `dfd decide <id> --stage epic` writes `.dfd/features/<id>/epic-decisions.json` with actor, fingerprint of the epic and ratification. Features created by this version need a current epic decision before the design gate; the agent may record it only in autonomous mode with the `epic` stage delegated, marked and pending ratification at the top of design-review.md.
- Role `product-owner` for `--role`.

### Changed

- Rollout communications citing the DFD queue (`inbox.json`) or owned by the agent of a non-interactive autonomy policy are rejected.
- dfd-auto: delegated decisions are recorded directly, without opening queue items only to answer them; dfd-specify, dfd-review-design, dfd-pre-release and dfd-auto never write `epic.approved_by` or communications for a person.
- Upgrade note: features created by this version (`epic_decision` in state.json), epic decisions and the `product-owner` role are rejected by 0.5.x CLIs. Existing features keep the previous epic check.

## [0.5.0] - 2026-12-06

### Added

- Agentic mode (feature 016): a domain can declare `.dfd/domains/<domain>/autonomy.json` with mode interactive, supervised or autonomous. `supervised` routes doubts and human decisions through `.dfd/features/<id>/inbox.json`; `autonomous` additionally lets an agent record setup/design/release decisions marked `actor: "agent"`, with rationale, autonomy fingerprint and linked queue items.
- Queue commands: `dfd ask` appends a question or decision request without overwriting existing items or duplicating open identical ones; `dfd inbox [<id>]` lists open items blocking-first and exits 2 while a blocking item is open; `dfd answer` records a human (`--human-confirmed`) or agent (`--actor agent --rationale`) answer. A blocking item makes status/reviews `awaiting-answer`.
- `dfd decide --actor agent` (alternative to `--human-confirmed`) is accepted only with a confirmed autonomous policy, a delegated stage, a non-empty rationale and no matching escalation; the stage `autonomy` is never delegable and is confirmed by a human with `dfd decide --stage autonomy --domain <domain> --human-confirmed`.
- `status` and `inbox` expose `autonomy`, `awaiting` and `pending_ratification`; design, development and release reports mark each decision's actor; a release whose latest decision is the agent's (approved, with or without conditions) is declared at the top of the release review and in the generated release notes, in English and Italian, pending ratification. A human ratification identical to the agent's design decision (same fingerprint, verdict and conditions) does not invalidate the release preparation. Agent decisions never satisfy `independent_review`.

### Changed

- Upgrade note: decisions recorded with `actor` are rejected by earlier CLIs (`deny_unknown_fields`); projects with agent decisions require 0.5.0. A policy change invalidates agent decisions, Phase 0 confirmations included, through `autonomy_fingerprint`; human decisions remain valid and the domain falls back to `supervised`. Domains without `autonomy.json` keep the interactive behavior.
- A JSON file of the project with a syntax error is now named in the error (`Invalid JSON in <path>`), like files with a wrong structure; the file is never rewritten.

## [0.4.0] - 2026-12-05

### Added

- `dfd exec --kind ci` records a ci check with log and snapshot like the other kinds. The command must wait for and fetch a real CI run of the current revision (for example `gh run watch RUN --exit-status && gh run view RUN --log`): its exit code is the outcome, and the CLI still does not contact the network. A ci check recorded before a green still does not satisfy the gate.
- `epic.approved_at` also accepts `YYYY-MM-DD`, read as the start of that day in UTC: today's date is valid, a future day is not. Full timestamps remain valid.
- `setup` (and the setup section of `status`) adds a `warnings` list; without `lifecycle.json` it names the default policy applied (release-preparation, CI required before pre-release) and the file to create.
- Tasks without red: a design criterion may declare `"regression": false` and a plan task covering only such criteria may declare `"regression": false` with a `regression_justification`; it is verified by green and final suite without red, and the justification is listed in the development and release reviews. A task without the design declaration or the justification is a structural error.

### Changed

- Upgrade note: Phase 0 of a domain created with this version needs a human confirmation, `dfd decide --stage setup --domain <domain> ... --human-confirmed`, before design review: `setup` answers `awaiting-human-review` (exit 0) until then and `stale-review` when DoD, catalog, guardrails, process or lifecycle change afterwards. Domains created by earlier versions keep working with a warning. New projects write `setup_review` in `.dfd/config.json`, which 0.3.x CLIs reject.
- Upgrade note: lockfiles next to manifests declared among the suite_entrypoints (package.json, Cargo.toml, pyproject.toml, composer.json, Gemfile, go.mod) now enter the design fingerprint. Features of such domains approved with an earlier version become `stale-review` once after the upgrade: review the listed lockfiles and reconfirm with `dfd decide`. Projects without lockfiles next to their manifests are unaffected.
- When a criterion changes after the green of a task that has a valid red, `verify` and `status` ask to rerun the green instead of "new red/green"; a new red is needed only when the criterion asks for new behavior. Without a valid red the message is unchanged. The gate itself is unchanged: it always required only a green after the change.
- Files under source_roots missing from evidence.files now yield one summary warning (number and first ten paths) instead of one warning per file; the full list is in the new `development.undeclared_files` field.

## [0.3.1] - 2026-11-19

### Fixed

- `review-design` no longer treats `TODO`, `YYYY-MM-DD` or `[Feature Name]` as unresolved placeholders when they appear inside double quotes, inline code or fenced code blocks of the specification, so the requester's words can be quoted verbatim. Placeholders in free text still block the review.

## [0.3.0] - 2026-11-18

### Added

- Unforeseen states and specification quality in the kit: the kit's copies of the foundations, process and five templates adopt the framework revision (unforeseen states, change-type constraints, criteria added during development, observable checks); the kit's specification template adds requester's words, assumptions, appetite, no-go, extended behavior and unforeseen states; `dfd-specify`, `dfd-implement`, `dfd-review-design` and `dfd-verify` apply them. Existing domain templates are not rewritten.

### Changed

- **Breaking:** English is the primary language. English documents live in the original paths and Italian ones under `it/` and `dfd-kit/it/`; the CLI uses English when `.dfd/language.json` is missing, and `init`/`install` save that default when no preference exists. To keep Italian in an existing project, run `dfd language it`. Release notes show English first.

## [0.2.0] - 2026-11-12

### Added

- `criteria[].acceptance` in `design.json`: each applicable criterion declares its acceptance case files (tests as data). The files enter the design fingerprint, so a changed case makes only the declaring feature `stale-review` and `changes` names it, and the criterion fingerprint, so with `source_roots` new red/green are required (#15).
- `acceptance_roots` in `lifecycle.json`: warning for case files that no criterion of the domain declares (#15).

### Changed

- The contract and the `dfd-setup`, `dfd-specify`, `dfd-review-design`, `dfd-implement` skills describe acceptance cases (#15).

## [0.1.0] - 2026-11-12

First published release.

### Added

- DFD framework in Italian and English and the `dfd` CLI with twelve skills for the Claude Code, OpenCode, Copilot and Codex adapters: domain Phase 0, risk and rapid/light/full route, iterative specification, design review, TDD plan, evidence, pre-release, rollout and release review (#1).
- Optional team collaboration with an explicit policy (#1).
- Installation prompt for an agent in any harness (#2).
- `status` exposes `effective_phase` and `blocking` (#8).
- With `stale-review`, `changes` lists what changed since the last decision: every decision stores the snapshot of the fingerprint inputs (#11).
- `log_markers` in `lifecycle.json`: warnings for markers such as `FAILED` or `skipped` in the logs of passing checks (#12).
- `suite_entrypoints` in `lifecycle.json`: suite scripts are part of the design fingerprint (#12).
- `source_roots` and `source_excludes` in `lifecycle.json`: the final suite stays bound to the files it ran on (#13).
- Per-criterion design fingerprints: a criterion changed after the green requires new red/green (#13).
- `dfd exec` command, which runs a project command without a shell and records the check with log and snapshot (#13).
- Active GitHub Actions CI and a release workflow on push of a `v*` tag: binaries for Linux x86_64 (musl), macOS arm64 and x86_64, Windows x86_64, `SHA256SUMS` and notes taken from this changelog.
- Curated mutation tests for the gates.

### Changed

- `status` exits with code 2 when a shown gate is blocked (#8).
- Selective reviews include the `dod.md` text of the selected criteria (#9), read with a CommonMark parser (#10).
- The `dfd-kit` domain moves from `development-only` to `release-preparation` with CI required.
- The installation prompt downloads the binary from the release instead of looking for it in `dfd-kit/dist/`, which is not in the repository.
- README and CONTRIBUTING describe `status` signals, `dfd exec` and mutants (#14).

### Fixed

- `verify` no longer moves the `pre-release` and `release-reviewed` phases back when it succeeds (#8).
- Changes to the DoD text of selected criteria no longer go unnoticed in selective reviews (#9, #10).
