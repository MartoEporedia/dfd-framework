# Development plan – Epic e comunicazioni attribuibili nelle sessioni agentiche

## Scope and tests

CLI e skill di dfd-kit: l'approvazione dell'epic diventa una decisione registrata con attore (umana o dell'agente, delegabile solo come stage epic), le comunicazioni non possono citare la coda DFD né avere come owner l'agente della policy, la skill dfd-auto non apre voci di coda per poi chiuderle da sé

Red/green per l'epic non registrato, stale, con revisore diverso e changes-requested; per la decisione dell'agente sull'epic (consentita, stage non delegato, escalation, policy cambiata); per ratifica e revoca; per la marcatura in design-review.md e pending_ratification; per le feature senza flag; per le due regole sulle comunicazioni; per il ruolo product-owner in decide e nei report. Mutanti sui nuovi gate; suite completa e CI; pilota headless Codex ripetuto.

## TDD tasks

### task-1 – Ruolo product-owner nelle decisioni

Owner: manutentore del repository
Criteria: SLO-01, UX-01

Implementation: In src/model.rs aggiungere Role::ProductOwner (serializzato product-owner, ValueEnum); i report e le release notes mostrano il ruolo come gli altri; nessun vincolo tra ruolo e stage.

Verification: Red/green in tests/workflow.rs: decide --role product-owner accettato e registrato come product-owner nella decisione e nel report di design.

### task-2 – Decisione umana sull'epic con decide --stage epic

Owner: manutentore del repository
Criteria: OBS-02, SEC-01, SEC-02, SLO-03

Implementation: ReviewStage::Epic; dispatch di decide con ID di feature verso una nuova funzione che salva in .dfd/features/<id>/epic-decisions.json (forma SetupDecisions) con fingerprint = sha256 dell'oggetto epic di design.json e snapshot dell'epic; rifiuto di --domain, --file, record rapidi e di una voce bloccante di stage design aperta (awaiting-answer); design.json non viene riscritto.

Verification: Red/green: decisione umana registrata con fingerprint e attore assente; design.json invariato; --stage epic su record rapido e con --domain rifiutati; voce bloccante aperta blocca l'approvazione; JSON malformato nomina il percorso.

### task-3 – Gate dell'epic per le feature create dalla 0.6.0

Owner: manutentore del repository
Criteria: OBS-01, SEC-03, SLO-01

Implementation: Flag epic_decision in State (skip se false) impostato da feature senza --legacy-review; validate_design per le feature con il flag richiede un'ultima decisione sull'epic non changes-requested, con fingerprint uguale all'epic corrente, revisore uguale a epic.approved_by e, se dell'agente, impronta della policy corrente; ogni errore indica dfd decide <id> --stage epic. Feature senza flag invariate.

Verification: Red/green: feature nuova senza decisione bloccata; changes-requested, epic modificata dopo la decisione e approved_by diverso bloccano; decisione coerente sblocca review-design; feature senza flag e --legacy-review invariate.

### task-4 – Epic approvata dall'agente: delega, invalidazione, ratifica e marcatura

Owner: manutentore del repository
Criteria: SEC-03, OBS-01, OBS-02

Implementation: decide --stage epic --actor agent passa da decision_grant con lo stage epic (policy confermata e autonoma, stage delegato, escalation sul rischio) e registra autonomy_fingerprint; lo stage epic è ammesso in autonomy.json; pending_ratification include lo stage epic; design-review.md dichiara in testa l'epic approvata dall'agente e ha una sezione Decisioni sull'epic; una decisione umana successiva ratifica o revoca.

Verification: Red/green: agente consentito con stage epic delegato; rifiutato con stage non delegato, policy supervisionata ed escalation; policy cambiata rende stale l'epic dell'agente; pending_ratification e banner del report; ratifica umana rimuove il banner, revoca blocca.

### task-5 – Comunicazioni reali nel rollout

Owner: manutentore del repository
Criteria: SEC-03, OBS-01

Implementation: In validate_rollout rifiutare una comunicazione il cui reference cita inbox.json o il cui owner coincide (maiuscole e spazi ignorati) con l'agente di una policy non interattiva del dominio, con messaggi dedicati IT/EN.

Verification: Red/green: review-release rifiuta reference alla coda e owner uguale all'agente; comunicazione di una persona con riferimento esterno accettata; dominio senza policy invariato.

### task-6 – Skill, contratto, README e CHANGELOG

Owner: manutentore del repository
Criteria: UX-01, UX-02, SLO-01

Implementation: dfd-auto (EN/IT): niente voci aperte e chiuse da sé in modalità autonoma; comunicazioni solo dichiarate da persone. dfd-specify e dfd-review-design: epic approvata con dfd decide --stage epic, mai approved_by scritto al posto di un umano. dfd-pre-release: regole delle comunicazioni. Contratto del toolkit, README (EN/IT), traduzioni i18n e CHANGELOG 0.6.0 con incompatibilità verso la 0.5.x.

Verification: Red/green: test sulle skill installate che cercano --stage epic e la regola sulla coda; check_translations; doctor.

### task-7 – Mutanti curati sui nuovi gate

Owner: manutentore del repository
Criteria: COST-02, SLO-02

Implementation: Aggiungere a mutations/gates.json mutanti sul flag epic_decision, sul fingerprint e sul revisore dell'epic, su changes-requested, sullo stage epic delegato, sull'impronta della policy, sulla marcatura e sulle due regole delle comunicazioni.

Verification: Red: un nuovo mutante sopravvive prima del test che lo uccide (o --only su base); green: scripts/mutation_test.py completo, tutti uccisi (mai due esecuzioni insieme).

### task-8 – Evidenze reali, CI e pilota Codex ripetuto

Owner: manutentore del repository
Criteria: SLO-02, SLO-04, UX-03

Implementation: Suite locale completa (fmt, Clippy, test, doctor, check_translations, test Python), CI GitHub Actions sulla PR registrata come check ci, pilota headless Codex supervisionato e autonomo con la CLI candidata tramite reset-codex.sh e check.py esteso a G1-G3.

Verification: Red: check.py sul pilota 0.5.0 segnala G1-G3; green: check.py senza problemi sulle nuove tornate; suite e CI verdi.
