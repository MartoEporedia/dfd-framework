---
name: dfd-review-design
description: Review a DFD specification with the light/full checklist and prepare the responsible human decision, including solo or delegated reviewers.
---

<!-- dfd-language --> [English](SKILL.md) | [Italiano](../../it/skills/dfd-review-design/SKILL.md)

<a id="review-di-design"></a>

# Design review

Read feature/domain artifacts: DoD, guardrails, conventions and local templates. Select review_design_light.md or review_design.md from `.dfd/domains/<domain>/templates/` according to state.json.route. Read `.dfd/kit/raci.md` and `.dfd/kit/templates/contratto_toolkit.md`.

1. Run `dfd review-design <id>`. design-review.md records structural checks/current gate; passing checks still require semantic review and a human decision.
2. Assess objectives, metrics, scope, risk, criteria and tests. Separate blockers, conditions and suggestions. For brownfield focus on in-scope changes and relevant legacy gaps, overlaying team reviews. Check specification quality: requester's words verbatim and assumptions separate, one-sentence objective, appetite and no-go, reaction to unforeseen states, applicable change-type constraints and observable checks. Compare every criterion added during development against the requester's words: one that conflicts does not enter; a consistent one that changes the design needs reconfirmation. For criteria declaring regression false, check that they are verified by measurements, not by behavior that could fail first. Check that criteria[].tests name tests that really verify each criterion: the CLI checks only that they appear in the green logs, not that they are pertinent; read the "Criteria without automated tests" section and judge each justification.
3. Save semantic findings in review-notes.md separately from regenerable reports. Do not record your report as a human decision or approve from a completed checklist.
4. Present the proposed outcome. Record approved, approved-with-conditions or changes-requested only after the responsible human expresses it. Reuse a relevant decision already expressed in the conversation without asking again.
5. Run `dfd decide <id> --decision approved --reviewer "..." --role tech-lead --note "..." --human-confirmed`. For conditions use approved-with-conditions and repeated `--condition "text|owner|stage"`. Declared reviewer/role are not authenticated identities; never self-approve. For features created by 0.6.0+ the gate also requires a current epic decision (`dfd decide <id> --stage epic`, reviewer equal to `epic.approved_by`); an epic changed after it must be recorded again.
6. Rerun status. Specification/risk/relevant criteria (catalog or dod.md text)/guardrail changes invalidate reviews. New features use selective fingerprints; legacy features stay conservative. With stale-review read changes (components changed, added or removed since the last decision) and review those items; changes null means a decision recorded by an earlier CLI. Preserve history and reconfirm relevant decisions only. Criteria acceptance files are part of the design: read them in review like the rest of the specification (missing cases, weak rows, questionable expected outcomes); a change to them appears in changes by path.

With current approved design continue dfd-plan/TDD. Design approval does not authorize deployment. Report outcome, conditions and next step. Solo rapid records use verify without a separate design/new approval; independent review applies only if configured. Verify problem/scope/tests in the record; reuse an actual applicable PR decision once, never invent one.

Check `autonomy.mode`, `awaiting` and `pending_ratification`. An agent decision is valid only with a confirmed policy and a delegated stage; it stays marked as the agent's and is never presented as human or as independent review.
