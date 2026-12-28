# Piano di sviluppo – Release di manutenzione v0.8.0

## Ambito e test

Versione 0.8.0 da main: aggiornamento Cargo.toml/Cargo.lock, sezione CHANGELOG EN/IT, configurazione di rollout e decisione di release; nessuna modifica funzionale a CLI o skill.

Task 1: aggiornare versione e changelog EN/IT; verifica con test Python -v di release_notes, release_notes.py --check v0.8.0 e check_translations. Task 2: suite completa, mutanti e CI reale restano verdi.

## Task TDD

### task-1 – Aggiornare versione e changelog 0.8.0

Owner: manutentore del repository
Criteri: SLO-01, UX-01

File: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `it/CHANGELOG.md`, `i18n/documents.json`.

Implementazione: portare `Cargo.toml` e `Cargo.lock` a 0.8.0; aggiungere la sezione `## [0.8.0] - 2026-12-28` in `CHANGELOG.md` e `it/CHANGELOG.md` dichiarando l'assenza di modifiche funzionali rispetto alla 0.7.0; riallineare `i18n/documents.json` con `check_translations --update-manifest`. Nessuna modifica a codice, skill, template o schemi.

Verifica: `python3 -m unittest discover -s tests -p 'test_release_notes.py' -v`; `python3 scripts/check_translations.py`; `python3 scripts/release_notes.py --check v0.8.0`. Green senza red: criteri `regression: false` approvati nel design (`Solo versione e changelog: nessun comportamento nuovo da far fallire prima; verifica con test Python -v, release_notes --check e check_translations.`).

### task-2 – Verificare suite, mutanti e CI della release

Owner: manutentore del repository
Criteri: SLO-02, SLO-04

File: evidenze e review della feature; workflow Release.

Implementazione: eseguire suite completa (fmt, Clippy, test Rust, doctor, test Python, traduzioni), mutanti curati e CI reale della PR; registrare le evidenze e preparare la release v0.8.0. Nessuna modifica funzionale.

Verifica: `dfd exec` green `task-2` con la suite, suite finale con `--kind suite`, CI reale della PR con `--kind ci`; `dfd verify` arriva a `ready-for-pre-release`. Green senza red: criteri `regression: false` approvati nel design (`Nessuna modifica funzionale: la suite e la CI esistenti devono restare verdi; nessun red significativo.`).

## Ciclo di sviluppo

Per ogni task: green sul comportamento atteso (nessun red per i criteri `regression: false`), verifica e rifinitura; conservare le evidenze e verificare la suite finale secondo `lifecycle.json`: suite locale e CI quando richiesta.
