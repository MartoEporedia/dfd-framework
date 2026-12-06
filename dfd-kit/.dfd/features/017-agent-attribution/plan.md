# Development plan – Epic e comunicazioni attribuibili nelle sessioni agentiche

## Scope and tests

CLI e skill di dfd-kit: l'approvazione dell'epic diventa una decisione registrata con attore (umana o dell'agente, delegabile solo come stage epic), le comunicazioni non possono citare la coda DFD né avere come owner l'agente della policy, la skill dfd-auto non apre voci di coda per poi chiuderle da sé

Red/green per l'epic non registrato, stale, con revisore diverso e changes-requested; per la decisione dell'agente sull'epic (consentita, stage non delegato, escalation, policy cambiata); per ratifica e revoca; per la marcatura in design-review.md e pending_ratification; per le feature senza flag; per le due regole sulle comunicazioni; per il ruolo product-owner in decide e nei report. Mutanti sui nuovi gate; suite completa e CI; pilota headless Codex ripetuto.

## TDD tasks

### task-1 – Satisfy OBS-01

Owner: manutentore del repository
Criteria: OBS-01

Implementation: Errori di review-design sull'epic con il comando da eseguire; pending_ratification e design-review.md marcano l'epic approvata dall'agente.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-2 – Satisfy OBS-02

Owner: manutentore del repository
Criteria: OBS-02

Implementation: La decisione sull'epic registra attore, motivazione, fingerprint dell'epic e impronta della policy.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-3 – Satisfy SEC-01

Owner: manutentore del repository
Criteria: SEC-01

Implementation: epic-decisions.json letto solo nel percorso della feature con le regole esistenti su symlink e confini.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-4 – Satisfy SEC-02

Owner: manutentore del repository
Criteria: SEC-02

Implementation: La decisione si aggiunge alla storia in epic-decisions.json senza riscrivere design.json.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-5 – Satisfy SEC-03

Owner: manutentore del repository
Criteria: SEC-03

Implementation: Nessuna approvazione dell'epic senza decisione registrata con attore; quella dell'agente solo con stage epic delegato, marcata e ratificabile; comunicazioni che citano la coda o hanno come owner l'agente rifiutate.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-6 – Satisfy SLO-01

Owner: manutentore del repository
Criteria: SLO-01

Implementation: Flag epic_decision e epic-decisions.json nuovi; feature senza flag invariate; incompatibilità con la 0.5.x dichiarata nel CHANGELOG.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-7 – Satisfy SLO-02

Owner: manutentore del repository
Criteria: SLO-02

Implementation: Suite, doctor, traduzioni, mutanti e CI verdi.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-8 – Satisfy SLO-03

Owner: manutentore del repository
Criteria: SLO-03

Implementation: Decisioni scritte con le primitive atomiche e il lock esistenti.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-9 – Satisfy SLO-04

Owner: manutentore del repository
Criteria: SLO-04

Implementation: CI GitHub Actions sulla PR registrata come check ci prima della pre-release.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-10 – Satisfy COST-02

Owner: manutentore del repository
Criteria: COST-02

Implementation: Mutanti solo sui gate toccati.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-11 – Satisfy UX-01

Owner: manutentore del repository
Criteria: UX-01

Implementation: Skill, contratto, README e CHANGELOG descrivono --stage epic e le regole sulle comunicazioni, in EN e IT.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-12 – Satisfy UX-02

Owner: manutentore del repository
Criteria: UX-02

Implementation: Skill dfd-specify, dfd-review-design, dfd-pre-release e dfd-auto aggiornate e coerenti in tutti gli adapter.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

### task-13 – Satisfy UX-03

Owner: manutentore del repository
Criteria: UX-03

Implementation: Pilota headless Codex ripetuto con la CLI candidata, supervisionato e autonomo.

Verification: Red/green per ogni comportamento della CLI in §3 (epic non registrato, stale, revisore diverso, changes-requested, decisione dell'agente e suoi rifiuti, ratifica e revoca, marcatura, feature legacy, regole sulle comunicazioni); mutanti sui nuovi gate; suite locale (fmt, Clippy, test, doctor, check_translations, test Python); CI reale sulla PR; pilota headless Codex ripetuto.

## Development cycle

For each task: red test for the expected behavior, minimal implementation, green test, refactoring and test rerun. Keep evidence and verify the final suite according to lifecycle.json: local (suite) or CI when required.
