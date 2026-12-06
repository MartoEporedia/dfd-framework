# Piano di sviluppo – Modalità agentica: coda di domande e decisioni autonome dell'agente

## Ambito e test

CLI e skill di dfd-kit: modalità supervisionata (all'utente arrivano solo dubbi e decisioni, tramite coda versionata nel repo) e modalità autonoma (l'agente registra decisioni di design e release marcate come proprie, ratificabili o revocabili), con gli stessi gate strutturali.

Red/green per ask/inbox/answer (idempotenza, exit code, awaiting-answer), conferma e invalidazione di autonomy.json, ogni rifiuto di --actor agent (senza policy, policy stale, stage non delegato, stage autonomy, escalation, insieme a --human-confirmed), ratifica e revoca, esclusione dalla review indipendente, marcatura dell'attore nei report; mutanti su controllo della policy, stage autonomy, escalation, review indipendente e autonomy_fingerprint; suite completa e CI; pilota headless con Claude Code -p in modalità supervisionata e autonoma.

Ordine: i task 1–10 e 12–13 si sviluppano in sequenza; il task 11 va eseguito prima di registrare evidenze di sviluppo perché cambia una dipendenza del design e richiede la riconferma già espressa; il task 14 chiude con evidenze reali, CI e pilota.

## Task TDD

### task-1 – Modello della policy e caricamento di autonomy.json

Owner: manutentore del repository
Criteri: SEC-01, SLO-01, SLO-03

File: `src/model.rs`, `src/lib.rs`, `tests/workflow.rs`.

Implementazione: aggiungere `AutonomyMode` (`interactive`, `supervised`, `autonomous`), `Autonomy {schema_version, mode, agent, stages, escalate}` e `Escalation {dimension, level}` con `deny_unknown_fields`; default documentati: file assente = interactive, `stages` omesso = tutti gli stage, `escalate` omesso = vuoto. Caricare la policy con `Store::path` su `.dfd/domains/<dominio>/autonomy.json`, riusando i controlli su symlink e confini; JSON malformato, `mode` sconosciuto o schema diverso da 1 danno errore con il percorso e lasciano il dominio interattivo. Helper `effective_autonomy(store, domain)` con modalità, policy e sha256 del file.

Verifica: red/green su file assente, supervised e autonomous validi, errori con percorso, symlink fuori dal progetto rifiutato, comandi esistenti invariati senza `autonomy.json`.

### task-2 – Conferma umana dello stage autonomy e downgrade su policy cambiata

Owner: manutentore del repository
Criteri: SEC-03

File: `src/model.rs`, `src/cli.rs`, `src/lib.rs`, `tests/workflow.rs`.

Implementazione: `ReviewStage::Autonomy`; `--stage autonomy` richiede `--domain` e rifiuta `--file`; la conferma va in `.dfd/domains/<dominio>/autonomy-decisions.json` con `autonomy_fingerprint` = sha256 del file e snapshot del dominio. Lo stage `autonomy` non è delegabile (`--actor agent` è errore). Decisione non aggiornata rispetto al file = `stale-review`, modalità effettiva `supervised` (mai più permissivo). La conferma richiede `--human-confirmed`.

Verifica: red/green su conferma valida, modifica del file che produce `stale-review` e downgrade, rifiuto dell'attore agente sullo stage, file assente o malformato non confermabile, storico preservato.

### task-3 – Coda versionata: modelli e comandi ask e inbox

Owner: manutentore del repository
Criteri: SEC-01, SEC-02, OBS-01, SLO-03

File: `src/model.rs`, `src/cli.rs`, `src/lib.rs`, `tests/workflow.rs`.

Implementazione: `Inbox {schema_version, items}` e `InboxItem {id, kind, blocking, stage, text, options, context, created_at, status, answer, answered_by, answered_at, rationale}` con `deny_unknown_fields`; comandi `ask` e `inbox`; lettura/scrittura di `.dfd/features/<id>/inbox.json` solo nei percorsi previsti con primitive atomiche e lock di `Store`. `ask` appende senza riscrivere e non duplica una domanda identica ancora aperta (stesso testo e stage). `inbox` elenca le voci aperte, bloccanti per prime, con il comando per rispondere, exit 2 se esiste una voce bloccante aperta, 0 altrimenti. File malformato o feature inesistente: errore con percorso o id, nessuna riscrittura.

Verifica: red/green su append che preserva le voci esistenti, duplicato non aggiunto, exit code e ordinamento, contesto con artefatto assente segnalato, file malformato e id inesistente, symlink e confini, scritture atomiche.

### task-4 – Gate awaiting-answer su status, review-design e review-release

Owner: manutentore del repository
Criteri: OBS-01

File: `src/lib.rs`, `src/release.rs`, `tests/workflow.rs`.

Implementazione: voci bloccanti aperte con stage uguale o precedente alla fase corrente (`setup`, `design`, `plan`, `implement`, `release`) impostano `awaiting-answer` in `status_feature`, review del design e status della release, con id, testo e comando di risposta. Come `awaiting-human-review`, per `status` non è un gate bloccato: exit 0 e nessuna voce in `blocking_gates`. `decide` non approva con una voce bloccante aperta; `next` punta al comando `answer`. Voci non bloccanti e `answered`/`withdrawn` non cambiano il gate; un artefatto rimosso resta valido ma segnalato.

Verifica: red/green per ciascuno stage, sblocco dopo `answer`, exit 0 con `awaiting-answer`, voci non bloccanti ignorate, `decide` rifiutato, segnalazione artefatto assente.

### task-5 – Risposta umana alla coda con il comando answer

Owner: manutentore del repository
Criteri: SEC-02, OBS-01

File: `src/cli.rs`, `src/lib.rs`, `tests/workflow.rs`.

Implementazione: `Answer {id, item, choice, text, rationale, human_confirmed}`; validare voce esistente e `open`, `--choice` nell'intervallo delle `options` oppure `--text` non vuoto; registrare `status: answered`, `answer`, `answered_by: human`, `answered_at`, `rationale` senza toccare le altre voci. La risposta non approva alcun gate: la skill esegue poi `dfd decide` con il riferimento alla voce. Scrittura atomica; voce inesistente o già chiusa = errore senza riscrittura.

Verifica: red/green su scelta e testo, indice fuori intervallo, voce inesistente o già risposta, file malformato, gate invariato dopo la risposta, preservazione delle altre voci.

### task-6 – Decisioni dell'agente con decide --actor agent

Owner: manutentore del repository
Criteri: SEC-03, OBS-02, SLO-01

File: `src/cli.rs`, `src/model.rs`, `src/lib.rs`, `src/release.rs`, `tests/workflow.rs`.

Implementazione: `--human-confirmed` e `--actor <human|agent>` mutuamente esclusivi e obbligatori; `--rationale` e `--inbox` ripetibile. `Decision` estesa con `actor`, `rationale`, `autonomy_fingerprint`, `inbox_refs` opzionali (le decisioni storiche valgono `human`). L'attore `agent` è ammesso solo con rationale non vuota, policy `autonomous` confermata e aggiornata, stage in `stages`, stage diverso da `autonomy`, nessuna corrispondenza di `escalate` con `risk.json`; `reviewer` è il nome dell'agente. Ogni rifiuto nomina il motivo e non scrive. Percorso umano invariato.

Verifica: red/green per ogni rifiuto (nessuna policy, supervised, stale, stage non delegato, stage autonomy, escalation, rationale vuota, doppio flag) e per i successi su setup, design e release con i campi serializzati; nessuna scrittura su errore; compatibilità delle decisioni senza `actor`.

### task-7 – Risposte dell'agente e collegamento delle voci alla decisione

Owner: manutentore del repository
Criteri: SEC-03, OBS-02

File: `src/cli.rs`, `src/lib.rs`, `src/release.rs`, `tests/workflow.rs`.

Implementazione: `answer --actor agent --rationale` consentito solo con policy `autonomous` confermata e aggiornata, su voci non soggette a escalation, registra `answered_by: agent` e lascia la voce visibile. `decide --inbox` valida voci esistenti, `answered`, chiuse dall'agente e dello stage della decisione, e salva i riferimenti in `Decision.inbox_refs`. Voce aperta, di altro stage o chiusa da un umano = errore con la voce e nessuna decisione scritta.

Verifica: red/green su risposta agente consentita e rifiutata, riferimenti persistiti, voce inesistente/aperta/di altro stage/umana rifiutata, voce ancora consultabile in inbox.

### task-8 – Invalidazione per policy cambiata ed esclusione dalla review indipendente

Owner: manutentore del repository
Criteri: SEC-03, SLO-01

File: `src/lib.rs`, `src/release.rs`, `src/collaboration.rs`, `tests/workflow.rs`.

Implementazione: una decisione con `actor: agent` è non aggiornata quando `autonomy_fingerprint` non coincide con l'impronta corrente della policy confermata, anche se il resto del fingerprint è invariato: `stale-review`, motivo esplicito, nessun conteggio come valida. Una decisione umana resta valida per il solo cambio di policy (il dominio torna `supervised`). In `collaboration.rs` una decisione dell'agente non soddisfa `independent_review`: il gate resta in attesa e il messaggio lo dichiara.

Verifica: red/green su invalidazione della sola decisione agente, motivo in design e release, review indipendente non soddisfatta con approvazione agente, mutanti sui nuovi confronti.

### task-9 – Ratifica, revoca e voci da ratificare in status e inbox

Owner: manutentore del repository
Criteri: OBS-01, OBS-02

File: `src/lib.rs`, `src/release.rs`, `tests/workflow.rs`.

Implementazione: calcolare le decisioni agente non seguite da una decisione umana sullo stesso stage e fingerprint e pubblicarle come `pending_ratification` in `status` e `inbox`, informative e fuori da `blocking`/exit code. Una decisione umana successiva `approved` ratifica, `changes-requested` revoca e blocca il gate come oggi; entrambe restano in cronologia. La ratifica richiede lo stage corrispondente e non riscrive la decisione agente.

Verifica: red/green su elenco presente e assente dopo ratifica o revoca, revoca che blocca il gate, exit code e blocking invariati, cronologia con entrambe le decisioni.

### task-10 – Attore visibile in status, report di review e release notes

Owner: manutentore del repository
Criteri: OBS-01, UX-01

File: `src/lib.rs`, `src/release.rs`, `scripts/release_notes.py`, `i18n/en.json`, `tests/workflow.rs`, `tests/test_release_notes.py`.

Implementazione: `status` espone `actor`, `reviewer` e `rationale`; `design-review.md`, `development-review.md` e il report di review di release marcano ogni decisione come umana o dell'agente e dichiarano in testa un rilascio approvato dall'agente; le release notes generate riportano la stessa marcatura in EN e IT. Messaggi localizzati nuovi senza cambiare i codici dei gate.

Verifica: red/green sulle stringhe dei report e delle note nelle due lingue, `actor` in status, testa del report per la release approvata dall'agente, `check_translations` senza errori.

### task-11 – Testo SEC-03 in DoD e criteri, con riconferma del design

Owner: manutentore del repository
Criteri: SEC-03, UX-01

File: `.dfd/domains/dfd-kit/dod.md`, `.dfd/domains/dfd-kit/criteria.json`, `.dfd/features/016-agentic-mode/state.json`, `design.json`.

Implementazione: dopo il merge della 015 (già avvenuto) aggiornare `dod.md` e `criteria.json` con il testo SEC-03 confermato nella specifica §5: decisioni umane solo se espresse e pertinenti; decisioni dell'agente solo con policy confermata da un umano, sempre marcate e mai conteggiate come umane o indipendenti; le modifiche invalidano i fingerprint previsti. Il testo è una dipendenza del design: registrare la riconferma già espressa dal manutentore in chat il 2026-12-05 (nota della specifica §7) con `dfd decide --stage design`, poi `dfd plan 016-agentic-mode --refresh` che preserva i task e riallinea il fingerprint. Eseguire prima di registrare evidenze di sviluppo.

Verifica: `stale-review` dopo la modifica e `approved` dopo la riconferma; `plan --refresh` conserva i task e aggiorna `design_fingerprint`; testi confermati presenti; `check_translations` e controllo placeholder senza errori.

### task-12 – Skill dfd-auto, skill aggiornate, contratto e documenti del framework

Owner: manutentore del repository
Criteri: UX-01, UX-02, SLO-01

File: `skills/dfd-auto/SKILL.md`, `it/skills/dfd-auto/SKILL.md`, `skills/dfd-specify/SKILL.md`, `skills/dfd-review-design/SKILL.md`, `skills/dfd-review-release/SKILL.md`, `skills/dfd-setup/SKILL.md`, `skills/dfd-status/SKILL.md` e rispettivi `it/`, `templates/contratto_toolkit.md`, `fondamenta.md`, `raci.md`, `processo-e2e.md`, `i18n/documents.json`, `CHANGELOG.md`, `it/CHANGELOG.md`, `build.rs`.

Implementazione: `dfd-auto` legge `status`, esegue la skill del prossimo passo, lavora su ciò che non dipende da voci bloccanti, scrive nella coda dubbi e richieste di decisione e termina con riepilogo e comando `answer`; in modalità `interactive` rifiuta di partire. Aggiornare le cinque skill esistenti per `ask`, `inbox`, `answer`, attore e modalità. Contratto: comandi, schemi, stage `autonomy`, semantica dell'attore. Framework EN/IT: delega esplicita e responsabilità residua del manutentore. CHANGELOG 0.5.0 con l'incompatibilità delle CLI precedenti con le decisioni dell'agente. Installare `dfd-auto` in tutti gli adapter.

Verifica: `dfd doctor` verde con 13 skill in ogni adapter; `check_translations` 0 errori; test red/green su conteggio skill e manifesto; `dfd-auto` rifiutata in `interactive`; lettura EN/IT di contratto, fondamenta, raci, processo e CHANGELOG; link relativi validi.

### task-13 – Mutanti curati sui nuovi gate

Owner: manutentore del repository
Criteri: COST-02, SLO-02

File: `mutations/gates.json`, `scripts/mutation_test.py`.

Implementazione: mutanti con frammenti reali per controllo della modalità `autonomous`, stage `autonomy` non delegabile, corrispondenza di `escalate` con `risk.json`, downgrade su policy stale, esclusione dalla review indipendente, invalidazione per `autonomy_fingerprint`, deduplica della coda, exit code di `inbox` e precedenza di `awaiting-answer`. Estendere `scripts/mutation_test.py` solo se i frammenti richiedono entrypoint o root.

Verifica: `python3 scripts/mutation_test.py` uccide tutti i mutanti nuovi ed esistenti senza sopravvissuti; `python3 -m unittest discover -s tests -p 'test_mutation_runner.py'` verde; report aggiornato.

### task-14 – Evidenze reali, CI e pilota headless supervisionato e autonomo

Owner: manutentore del repository
Criteri: SLO-02, OBS-02

File: `.dfd/features/016-agentic-mode/evidence.json`, `.dfd/features/016-agentic-mode/evidence/`.

Implementazione: registrare con `dfd exec` red e green per ogni task, la suite finale con `--kind suite` (`cargo fmt --all --check`, `cargo clippy --locked --all-targets -- -D warnings`, `cargo test --locked`, `cargo build --locked --release`, `dfd doctor`, test Python, `check_translations`) e la CI reale della PR con `--kind ci`, attendendo il run corrente con `gh run watch` e registrando il log con `gh run view --log`. Pilota con Claude Code `-p` su un progetto di prova: `supervised` da `feature` a `review-release` fermandosi solo sulle voci bloccanti; `autonomous` fino a release approvata, con ogni decisione marcata `agent` in `state.json`, `status`, report e release notes. Conservare i log come evidenze e preparare pre-release e review-release per la 0.5.0.

Verifica: `dfd verify` arriva a `ready-for-pre-release` con evidenze reali e cronologia TDD valida; log CI successivo al green e riferito alla revisione corrente; i due piloti producono i risultati attesi con log dichiarati; nessuna evidenza scritta a mano; pre-release e review-release pronte per la decisione umana.

### task-15 – Fase 0 dell'agente invalidata dal cambio di policy; percorso negli errori della coda

Owner: manutentore del repository
Criteri: SEC-03, OBS-01

File: `src/lib.rs`, `src/inbox.rs`, `tests/workflow.rs`, `mutations/gates.json`.

Implementazione: `setup_confirmation` tratta come `stale-review` una conferma della Fase 0 con `actor: agent` il cui `autonomy_fingerprint` non coincide con l'impronta corrente della policy, come per design e release (difetto trovato nella verifica del 2026-12-06). Un `inbox.json` malformato produce un errore che nomina il percorso, senza riscrivere la coda.

Verifica: red/green su conferma dell'agente invalidata dal passaggio a `supervised`, conferma umana che resta `ready`, errore con percorso su `inbox.json` malformato e file invariato; mutante sul nuovo confronto.

### task-16 – Rilascio approvato dall'agente dichiarato in testa al report e nelle note EN/IT

Owner: manutentore del repository
Criteri: SEC-03, UX-01

File: `src/release.rs`, `src/lib.rs`, `src/development.rs`, `scripts/release_notes.py`, `tests/workflow.rs`, `tests/test_release_notes.py`, `i18n/en.json`.

Implementazione: il report di review di release dichiara subito dopo il gate un rilascio la cui ultima decisione è dell'agente (`approved` o `approved-with-conditions`), con agente e verdetto, in attesa di ratifica; le liste di decisioni hanno titoli distinti per design e release. Le note generate dichiarano l'approvazione dell'agente anche con condizioni, in inglese e in italiano. Lacune del task-10 emerse dal pilota headless autonomo del 2026-12-06.

Verifica: red/green su dichiarazione in testa con condizioni e titoli distinti, dichiarazione assente dopo la ratifica umana, note EN e IT anche per `approved-with-conditions`; `check_translations` senza errori.

### task-17 – La ratifica umana del design dell'agente non invalida pre-release e release

Owner: manutentore del repository
Criteri: SEC-03, SLO-01

File: `src/release.rs`, `tests/workflow.rs`, `mutations/gates.json`.

Implementazione: l'impronta di sviluppo usa la decisione di design ratificata quando l'ultima decisione è umana e conferma quella dell'agente con stessa impronta, stesso verdetto e stesse condizioni; negli altri casi resta l'ultima decisione, così le impronte dei rollout esistenti non cambiano. Difetto emerso dal pilota headless autonomo del 2026-12-06: ratificare il design dopo la release bloccava la release.

Verifica: red/green su ratifica identica che lascia la release valida e su decisione umana diversa che invalida il rollout; mutante sul confronto.

## Ciclo di sviluppo

Per ogni task: test rosso sul comportamento atteso, implementazione minima, test verde, refactor e riesecuzione dei test. Conservare le evidenze e verificare la suite finale secondo `lifecycle.json`: locale (suite) e CI quando richiesta.
