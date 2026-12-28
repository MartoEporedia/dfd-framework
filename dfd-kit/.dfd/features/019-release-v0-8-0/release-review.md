# DFD release review

Gate: "approved"

- Warning: Log .dfd/features/019-release-v0-8-0/evidence/04-exec-ci.log (ci, exit 0) contains the marker “skipped”.

## Criterion coverage

- SLO-01, test_check_accepts_a_consistent_tag: ok (task-1, .dfd/features/019-release-v0-8-0/evidence/01-exec-green-task-1.log)
- SLO-01, test_command_line_exit_codes: ok (task-1, .dfd/features/019-release-v0-8-0/evidence/01-exec-green-task-1.log)
- SLO-02: manual (Nessuna modifica funzionale: la suite e la CI esistenti devono restare verdi; nessun red significativo.)
- UX-01, test_notes_take_the_section_in_both_languages: ok (task-1, .dfd/features/019-release-v0-8-0/evidence/01-exec-green-task-1.log)
- SLO-04: manual (Nessuna modifica a codice: la CI esistente deve restare verde; nessun red significativo.)

## Tasks without red

- task-1 (SLO-01, UX-01): Solo versione e changelog: nessun comportamento nuovo da far fallire prima; verifica con test Python -v, release_notes --check e check_translations.
- task-2 (SLO-02, SLO-04): Nessuna modifica funzionale: la suite e la CI esistenti devono restare verdi; nessun red significativo.

## Design decisions

- approved: human, Marco Martorana, 2026-12-28T08:24:03.206961+00:00

## Release decisions

- approved: human, Marco Martorana, 2026-12-28T08:40:28.223425+00:00

Structural checks require semantic review by the responsible person. The CLI does not contact stakeholders, configure resources or execute rollout.
