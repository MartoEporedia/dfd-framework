<!-- dfd-language --> [English](README.md) | [Italiano](it/README.md)

<a id="sviluppare-questo-toolkit-con-dfd"></a>

<a id="provare-il-toolkit"></a>

<a id="completare-dod-guardrail-e-convenzioni-nella-cartella-del-dominio"></a>

<a id="apertura-e-sviluppo-delle-feature"></a>

<a id="raffinare-planmd-e-planjson-usare-dfd-implement-nellharness"></a>

<a id="eseguire-il-ciclo-tdd-salvare-log-e-compilare-evidencejson"></a>

<a id="pre-release-e-review-di-release"></a>

<a id="completare-rolloutmd-e-rolloutjson-con-la-skill-dfd-pre-release"></a>

<a id="dopo-la-decisione-del-responsabile-umano"></a>

<a id="organizzazione"></a>

<a id="sviluppo-prima-della-ci"></a>

<a id="fix-rapidi-singolo-sviluppatore-e-team"></a>

<a id="scegliere-la-lingua"></a>

<a id="modalità-agentica"></a>

# DFD Kit

DFD treats the Definition of Done as the continuous contract between specification, tests and production validation. DFD Kit brings that workflow to Claude Code, OpenCode, GitHub Copilot and Codex through shared skills and repository artifacts.

## Develop this toolkit with DFD

The dfd-kit domain is adopted in brownfield mode and, since 2026-11-12, in release preparation: GitHub Actions CI is required before pre-release and every version is a GitHub release. Resume [domain process](.dfd/domains/dfd-kit/process.md), [DoD](.dfd/domains/dfd-kit/dod.md) and [assessment](.dfd/domains/dfd-kit/assessment.md) following [CONTRIBUTING](CONTRIBUTING.md). Phase 0 is confirmed by the maintainer; the agentic mode was piloted headless with Claude Code before 0.5.0.

## Try the toolkit

The Rust executable embeds skills/templates; users need no Python, Node, jq or other runtime. The CLI covers adoption, domain setup, risk, specification, design review, TDD development, pre-release and release review, plus an optional agentic mode (0.5.0), epic decisions (0.6.0) and criterion tests with coverage (0.7.0). The current release is 0.8.0, a maintenance release from main with no functional changes since 0.7.0. Rollout execution/post-release learning are later phases.

Binaries for Linux x86_64 (musl), macOS arm64 and x86_64 and Windows x86_64 are published as [GitHub releases](https://github.com/MartoEporedia/dfd-framework/releases), with SHA256SUMS and the [changelog](CHANGELOG.md) notes. On other systems build with cargo build --locked --release. Put the correct binary in PATH as dfd or invoke its path; macOS/Linux may need chmod +x, Windows uses dfd.exe.

```sh
dfd doctor
dfd --lang en --project /path/product init --harness codex --domain checkout --mode brownfield
# Complete domain DoD, guardrails and conventions
dfd --project /path/product setup --domain checkout
dfd --project /path/product feature 001-paypal --domain checkout --title "PayPal" --scope "New payment method"
```

init installs thirteen skills: dfd-init, dfd-setup, dfd-feature, dfd-assess, dfd-specify, dfd-auto, dfd-review-design, dfd-plan, dfd-implement, dfd-verify, dfd-pre-release, dfd-review-release, dfd-status. dfd-auto coordinates headless/supervised sessions through the optional queue and autonomy policy; interactive domains keep the normal skills. Phase 0 is the shared reference: DoD, guardrails, local templates and conventions. Complete adoption/setup under .dfd/domains/<domain>/ and run setup. Idea/risk may precede setup; specify requires readiness. Unrelated baseline debt stays in adoption planning. Skills guide the harness agent; CLI checks deterministically.

| Harness | Option | Installation directory |
|---|---|---|
| Claude Code | --harness claude-code | .claude/skills/ |
| OpenCode | --harness opencode | .opencode/skills/ |
| GitHub Copilot | --harness copilot | .github/skills/ |
| Codex | --harness codex | .agents/skills/ |

Use each harness's skill syntax, e.g. /dfd-init or $dfd-init. Installation tests are distinct from real discovery/invocation pilots. One adapter is active per repository; install switches without losing features and rejects modified managed files. Existing instructions remain preserved. Brownfield begins with 1–2 domains/3–5 changes; see [adoption](adozione.md). Approval is always separate from structural checks and becomes stale after relevant changes.

## Choose the language

English is the default: a project without .dfd/language.json uses English, and init/install save it when no preference exists. Use --lang it on init for a new Italian project, or `dfd language it` to switch an existing one. `dfd language it` / `dfd language en` persist a switch, reinstalling managed resources with the active adapter. On install, --lang also persists; on other commands it overrides one invocation. Preference is .dfd/language.json. Existing documents/local templates retain their content and language; new domains use the selected language. Explicitly adapt an existing domain's templates when changing its working language. Commands, keys, enum values, IDs, exit codes and user text remain unchanged.

## Open and develop features

Use dfd-feature to establish title/domain/scope/kind, resuming existing work. specify creates/resumes spec.md/design.json without overwriting and exposes open_questions. Clarify/update both iteratively; questions block approval, not drafting. Relevant normative setup changes require reconfirmation; descriptive template/process updates do not invalidate new selective reviews. Legacy reviews stay conservative. Rerun init with the same mode/domain to add missing setup files without replacement.

After current human design approval:

```sh
dfd plan 001-paypal
# Refine plan.md/json, use dfd-implement; record checks with dfd exec or save real logs and evidence.json
dfd exec 001-paypal --kind red --task task-1 -- cargo test checkout_metrics
dfd exec 001-paypal --kind green --task task-1 -- cargo test checkout_metrics
dfd exec 001-paypal --kind suite -- cargo test --locked
dfd verify 001-paypal
dfd status 001-paypal
```

The CLI checks criteria/task coverage, design/plan references, outcomes and file/log hashes; it runs a project command only through an explicitly requested dfd exec and never authenticates claimed results. With source_roots the final suite is bound to the file snapshot and each green to its criteria fingerprints. development-only closes with a traced final local suite; CI is required only by policy. Design/code/plan/log changes require relevant reverification; after renewed approval plan --refresh preserves tasks while updating references. ready-for-pre-release is structural readiness, not approval. status exits 2 when a displayed gate is blocked and lists it in blocking; effective_phase derives the phase from current gates. For a stale-review, changes lists components and files changed since the last decision; warnings reports suspicious markers in passing logs (skipped tests, FAILED with exit 0). Use the updated binary/install command for updated skills.

Since 0.7.0, features created by that version (`criterion_tests` in state.json) must declare at least one test in `criteria[].tests` for each applicable criterion, or `tests: []` with a justification for manual verification, before design review; design review blocks when that declaration is missing. During development, a declared test missing from the latest green log of the tasks covering its criterion blocks the gate. `status` and `verify` expose `development.coverage`, a criterion → test → green log matrix also reported in development and release reviews; features created earlier receive warnings only. See the [contract](templates/contratto_toolkit.md) for the exact schema and lookup rules.

## Pre-release and release review

With current verified development, dfd-pre-release prepares artifact/revision, exposure stages, promotion/stop, rollback, on-call, alarms and dashboards through the local template. Clarify questions iteratively. Record relevant nonfunctional tests and communications actually made.

```sh
dfd pre-release 001-paypal
# Complete rollout.md/json
dfd review-release 001-paypal
# Only after the responsible human expresses approval:
dfd decide 001-paypal --stage release --decision approved --reviewer "TL" --role tech-lead --note "Release reviewed" --human-confirmed
dfd status 001-paypal
```

Use domain light/full review checklist. Planned resources require explicit activation plans and approved-with-conditions. release.gate/history are separate from design/development. After changes reverify and pre-release --refresh, preserving plans; reconfirm invalidated reviews. The CLI prepares/checks artifacts; external resource configuration, communications and rollout require appropriate authorization.

## Agentic mode

By default every domain is `interactive`: doubts go to the chat and only a human records gate decisions. A domain can declare `.dfd/domains/<domain>/autonomy.json`:

```json
{
  "schema_version": 1,
  "mode": "supervised",
  "agent": "claude-code headless",
  "stages": ["setup", "design", "release"],
  "escalate": [{"dimension": "security", "level": "high"}]
}
```

- `supervised`: the agent keeps working on what does not depend on you and writes doubts and decisions in the versioned queue `.dfd/features/<id>/inbox.json`; it stops only on blocking items, and gate decisions stay human.
- `autonomous`: the agent may also record the decisions of the delegated `stages` with `dfd decide --actor agent --rationale ...`, marked `actor: agent`; `escalate` sends decisions back to a human when the risk reaches the given level.

The policy applies only after a human confirms it; the `autonomy` stage is never delegable, and until the confirmation (or after any change to the file) the domain behaves as `supervised`:

```sh
dfd decide --stage autonomy --domain checkout --decision approved --reviewer "TL" --role tech-lead --note "Autonomy policy reviewed" --human-confirmed
dfd ask 001-paypal --text "Which provider?" --option Stripe --option Adyen --blocking --stage design
dfd inbox            # exits 2 while a blocking item is open
dfd answer 001-paypal item-1 --choice 1 --human-confirmed
dfd status 001-paypal   # autonomy, awaiting, pending_ratification
```

The gates do not change: fingerprints, evidence, TDD chronology, CI and conditions apply to agent decisions too. A change of the policy invalidates the agent's decisions (Phase 0 included); agent decisions never count as independent review. A later human decision on the same stage ratifies (`approved`) or revokes (`changes-requested`) the agent's one; release reviews and generated notes declare an agent-approved release at the top. The [dfd-auto](skills/dfd-auto/SKILL.md) skill drives the cycle; ready-to-use prompts are in the [framework README](../README.md#using-dfd-day-to-day-prompts). Projects with agent decisions require 0.5.0. Since 0.6.0 the epic approval of a new feature is a decision too (`dfd decide <id> --stage epic`, role `product-owner` available), delegable to the agent only as the `epic` stage; rollout communications cannot cite the queue or the agent.

## Organization and maturity

Repository-root framework documents remain canonical. Toolkit copies adapt them for embedded workflow. Templates/examples/skills are embedded. Development-only concludes with development-complete and no pre-release. Explicit release-preparation transition reassesses risk/CI and invalidated review/plan/evidence. See the [contract](templates/contratto_toolkit.md).

## Quick fixes, solo developers and teams

For bounded fixes use quick with ID/domain/title/owner, one record, justified risk and relevant regressions. Editorial changes need useful checks without artificial red. Solo work requires no PR/independent reviewer; [team policy](templates/collaborazione.md) is optional. Critical changes/questions require light/full; promote preserves origin. See [contract](templates/contratto_toolkit.md#percorso-rapido).
