---
name: dfd-specify
description: Write or update an iterative DFD feature specification after risk assessment, linking goals, DoD criteria, tests and guardrails.
---

<!-- dfd-language --> [English](SKILL.md) | [Italiano](../../it/skills/dfd-specify/SKILL.md)

<a id="specifica-guidata-dalla-dod"></a>

# DoD-driven specification

Read feature state/risk and domain dod.md, criteria.json, guardrails.md, process.md and templates. Use `.dfd/kit/templates/contratto_toolkit.md` for structured formats and `.dfd/kit/processo-e2e.md` only to clarify prerequisites.

1. Verify Phase 0 with `dfd setup --domain <domain>` and risk with `dfd status <id>`. Complete setup using dfd-setup; update risk.json/assess when risk changes.
2. Run `dfd specify <id>` to create/resume without overwriting; existing questions are returned. Use the domain template.
3. Iterate: record questions/assumptions/alternatives in design.json.open_questions; ask focused questions and update both artifacts. Continue independent sections, reuse existing answers, and never turn assumptions into facts. Remove questions only when clarified, preserving their resolution. Questions permit drafting but block approval. Record the requester's words verbatim with source and date, and keep your own choices as assumptions; ask at most three questions at a time, each with concrete options and the default first.
4. Complete spec.md with context, objective, scope, scenarios, contracts, risk and tests. Light needs proportionate detail; full covers dependencies, failures, security, SLOs, cost and future release validation within guardrails. Define the reaction to unforeseen states: an explicit, observable failure and recovery, never silent continuation or invented defaults. Apply the domain DoD change-type constraints that fit, as constraints rather than cases to list. Every planned check names an observable result; avoid "correctly", "works" or "as expected" outside a quote.
5. Keep design.json coherent: owner, objective, metrics, epic reference, criteria applicability/exclusions, tests/guardrails. Use actual domain IDs, evaluate every changes criterion and justify exclusions. Unrelated baseline gaps stay in adoption planning.
6. Describe implementation and planned verification per applicable criterion. Plans are not executed tests. When the project verifies the criterion with acceptance cases (tests as data), write them now, before the code, and declare them in criteria[].acceptance: they are part of the design and the owner reads them at review. Do not invent epic approval, production metrics or CI results. Never write `epic.approved_by` for a person: features created by 0.6.0+ need the epic recorded with `dfd decide <id> --stage epic --reviewer "<approved_by>" --role product-owner --note "..." --human-confirmed` after the approver expresses it. Declare in criteria[].tests the identifiers of the automated tests that verify each applicable criterion, as they will appear in the green log (for example the test function name): features created by 0.7.0+ (`criterion_tests` in state.json) cannot pass design review otherwise. A criterion verified without automated tests (for example a document review) keeps tests empty and states why in justification.
7. Run `dfd review-design <id>` for structural gaps; update both artifacts when design changes. Complete the suite scripts and CI workflows declared among suite_entrypoints before the design review: adding a CI step later changes the design fingerprint and requires reconfirmation. For a criterion verified only by measurements before and after, with no behavior that can fail first, propose `"regression": false` in design.json and say why in spec.md.

Present specification/questions for review. Completed documents do not approve the design.

In `supervised`/`autonomous` mode write doubts to the queue with `dfd ask` instead of asking in chat; keep blocking items for choices that stop the phase. A blocking design item makes the design gate `awaiting-answer` until `dfd answer`.
