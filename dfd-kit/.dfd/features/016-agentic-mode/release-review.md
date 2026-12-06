# DFD release review

Gate: "stale-review"


## Changed since the last decision

- changed: .dfd/features/016-agentic-mode/evidence.json
- changed: .dfd/features/016-agentic-mode/plan.json
- changed: .dfd/features/016-agentic-mode/plan.md
- changed: .dfd/features/016-agentic-mode/rollout.json
- changed: .dfd/features/016-agentic-mode/rollout.md
- changed: CHANGELOG.md
- changed: i18n/documents.json
- changed: i18n/en.json
- changed: it/CHANGELOG.md
- changed: mutations/gates.json
- changed: scripts/release_notes.py
- changed: src/development.rs
- changed: src/lib.rs
- changed: src/release.rs
- changed: tests/test_release_notes.py
- changed: tests/workflow.rs
- added: .dfd/features/016-agentic-mode/evidence/40-exec-red-task-16.log
- added: .dfd/features/016-agentic-mode/evidence/41-exec-green-task-16.log
- added: .dfd/features/016-agentic-mode/evidence/42-exec-red-task-17.log
- added: .dfd/features/016-agentic-mode/evidence/43-exec-green-task-17.log
- added: .dfd/features/016-agentic-mode/evidence/44-exec-green-task-14.log
- added: .dfd/features/016-agentic-mode/evidence/45-exec-suite.log
- added: .dfd/features/016-agentic-mode/evidence/47-exec-ci.log
- Warning: Log .dfd/features/016-agentic-mode/evidence/33-exec-ci.log (ci, exit 0) contains the marker “skipped”.
- Warning: Log .dfd/features/016-agentic-mode/evidence/35-exec-ci.log (ci, exit 0) contains the marker “skipped”.
- Warning: Log .dfd/features/016-agentic-mode/evidence/39-exec-ci.log (ci, exit 0) contains the marker “skipped”.
- Warning: Log .dfd/features/016-agentic-mode/evidence/44-exec-green-task-14.log (green, exit 0) contains the marker “FAILED”.
- Warning: Log .dfd/features/016-agentic-mode/evidence/47-exec-ci.log (ci, exit 0) contains the marker “skipped”.

## Design decisions

- approved: human, Marco Martorana, 2026-12-05T07:42:11.484533+00:00
- approved: human, Marco Martorana, 2026-12-05T22:32:26.157836+00:00

## Release decisions

- approved: human, Marco Martorana, 2026-12-06T15:52:06.247155+00:00

Structural checks require semantic review by the responsible person. The CLI does not contact stakeholders, configure resources or execute rollout.
