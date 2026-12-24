# Piano di sviluppo – Copertura verificabile criterio→test→evidenza

## Ambito e test

Test dichiarati per criterio nel design, cercati nei log green dei task; blocco per le feature nuove, avvisi per le esistenti; matrice di copertura nelle review. Ordine: contratto (task-1), gate di design (task-2), gate di sviluppo e matrice (task-3), documentazione e skill (task-4); poi suite finale, fmt, Clippy, doctor, check_translations, mutanti e CI.

## Task TDD

### task-1 – Contratto del design: campo tests per criterio e flag di creazione.

Owner: manutentore del repository
Criteri: SEC-03, SLO-01

Implementazione: CriterionReference.tests (Vec<String>, non serializzato se vuoto, quindi nel fingerprint del criterio solo quando dichiarato); errori di design per tests su criterio escluso, identificatore vuoto o duplicato; State.criterion_tests impostato alla creazione delle feature non legacy (come epic_decision).

Verifica: Test workflow design_tests_are_validated_and_bound_to_the_criterion_fingerprint: errori su escluso/vuoto/duplicato, flag presente sulle feature nuove e assente su --legacy-review, cambiare tests dopo l'approvazione dà stale-review, design senza tests con fingerprint invariato. Red prima del codice, green dopo, con dfd exec.

### task-2 – Gate di design: ogni criterio applicabile delle feature nuove dichiara test o una giustificazione.

Owner: manutentore del repository
Criteri: OBS-01

Implementazione: In design_errors, con state.criterion_tests: criterio applicabile con tests vuoto e justification vuota è un errore che nomina il criterio; con justification il criterio è elencato in design-review.md come 'Criteri senza test automatici'. Nessun errore per le feature senza flag.

Verifica: Test workflow new_features_need_declared_tests_per_criterion: errore senza test né giustificazione, review pulita con test o con giustificazione, feature legacy invariata. Red/green con dfd exec.

### task-3 – Gate di sviluppo e matrice di copertura.

Owner: manutentore del repository
Criteri: OBS-02, SLO-02

Implementazione: In development::status: per ogni criterio applicabile e ogni test dichiarato, ricerca a sottostringa esatta nel log dell'ultimo green riuscito dei task che coprono il criterio; matrice coverage con ok/missing/no-green/manual; con flag, missing è un errore (criterio, test, task); senza flag è un avviso, più un avviso riassuntivo per i criteri senza test dichiarati. Matrice in development-review.md e release-review.md. Mutanti curati: blocco rimosso, flag ignorato, ricerca nel log red.

Verifica: Test workflow missing_declared_test_blocks_new_features_and_warns_legacy_ones e coverage_matrix_is_reported: blocked-evidence ed exit 2 con il messaggio, gate pronto quando i test compaiono, solo avvisi per la feature legacy, matrice nell'output e nei report. Red/green con dfd exec, suite finale cargo test, fmt, Clippy, mutanti mirati.

### task-4 – Documentazione e skill.

Owner: manutentore del repository
Criteri: UX-01, UX-02

Implementazione: Contratto del toolkit, skill dfd-specify, dfd-review-design, dfd-plan, dfd-implement e CHANGELOG, in inglese e italiano, descrivono criteria[].tests, la giustificazione per i criteri senza test automatici, la ricerca nel log del green, la matrice e la compatibilità.

Verifica: Test workflow skills_describe_criterion_tests (le skill e il contratto citano criteria[].tests in IT/EN), check_translations.py, dfd doctor. Red/green con dfd exec.
