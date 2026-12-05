# Piano di sviluppo – Ondata 3: lacune emerse dal pilota reale della 0.3.0

## Ambito e ordine

Ordine per pacchetti, così A e B si possono rilasciare senza C se l'appetite non basta: A (G1, G2, G3, G6), B (G7, G9, G8), C (G4, skill e documentazione). Ogni task della CLI parte da un test rosso sul comportamento e, per i gate resi meno esigenti, sul caso disonesto (review-notes.md).

## Task TDD

### g1-ci-exec – G1 – registrare la CI con dfd exec --kind ci

Pacchetto: A  
Owner: manutentore del repository  
Criteri: OBS-02, SEC-03

Implementazione: ExecKind::Ci in src/model.rs e src/development.rs: exec --kind ci senza --task, stesso log/snapshot di suite, exit del comando come esito; il gate ci continua a richiedere un run successivo ai green, come oggi; contratto aggiornato (oggi dice che la CI non si esegue con exec).

Verifica: Red/green di test in tests/workflow.rs: exec --kind ci registra check ci con log e snapshot; ci con exit 1 lascia il gate bloccato; ci registrato prima del green non soddisfa il gate (caso disonesto); mutante sul controllo d'ordine ci/suite.

### g2-green-only-message – G2 – messaggio 'serve solo un nuovo green' dopo un criterio cambiato

Pacchetto: A  
Owner: manutentore del repository  
Criteri: OBS-01

Implementazione: In src/development.rs distinguere i task con red valido e solo criteria_fingerprints cambiati (serve un nuovo green) da quelli senza red valido (servono red e green).

Verifica: Red/green di un test che cambia il testo di un criterio dopo red/green e verifica il messaggio per il task interessato; il caso senza red resta 'servono red e green'.

### g3-summary-warning – G3 – avviso riassuntivo sui file non dichiarati

Pacchetto: A  
Owner: manutentore del repository  
Criteri: OBS-01

Implementazione: Un solo avviso con il numero e i primi dieci percorsi; elenco completo nel campo JSON dedicato, invariato.

Verifica: Red/green con source_roots contenenti più di dieci file non dichiarati: un avviso, dieci percorsi, campo JSON completo.

### g6-lockfile – G6 – lockfile accanto ai manifest nel fingerprint

Pacchetto: A  
Owner: manutentore del repository  
Criteri: SEC-01, SLO-01

Implementazione: Mappa manifest→lockfile della spec §3.4; tutti i lockfile presenti nella stessa directory in ordine di nome; lettura con le regole di store.rs su percorsi e symlink; lockfile illeggibile = errore esplicito; nota CHANGELOG sulla stale-review una tantum.

Verifica: Red/green: cambiare package-lock.json accanto a package.json dichiarato rende stale-review; nessun lockfile non è errore; lockfile symlink fuori dal progetto rifiutato; mutante sull'inclusione del lockfile.

### g7-epic-date – G7 – data dell'epic solo giorno

Pacchetto: B  
Owner: manutentore del repository  
Criteri: SEC-03

Implementazione: In src/lib.rs (validazione epic) accettare YYYY-MM-DD come YYYY-MM-DDT00:00:00Z; stesso controllo non futura.

Verifica: Red/green: data di oggi accettata; data di domani rifiutata (caso disonesto); formato non interpretabile rifiutato con messaggio sul formato atteso.

### g9-lifecycle-warning – G9 – avviso sul lifecycle di default

Pacchetto: B  
Owner: manutentore del repository  
Criteri: OBS-01

Implementazione: setup aggiunge un avviso che nomina il default applicato (CI richiesta) e il file lifecycle.json da creare.

Verifica: Red/green: setup senza lifecycle.json produce l'avviso; con lifecycle.json no.

### g8-setup-confirmation – G8 – conferma umana della Fase 0 (decide --stage setup)

Pacchetto: B  
Owner: manutentore del repository  
Criteri: SEC-02, SEC-03, SLO-01

Implementazione: ReviewStage::Setup; decide --stage setup --domain salva impronta di DoD, catalogo, guardrail, processo e lifecycle.json; setup risponde awaiting-human-review o stale-review; review-design richiede la Fase 0 confermata solo per i domini con il nuovo campo in config.json; per i domini esistenti solo un avviso; nota CHANGELOG sull'incompatibilità con le CLI 0.3.x.

Verifica: Red/green: dominio nuovo senza conferma → awaiting-human-review e review-design bloccata; conferma → ready; modifica della DoD dopo la conferma → stale-review; dominio esistente senza campo → ready con avviso (nessun blocco); decide --stage setup senza --human-confirmed rifiutato; mutanti sul gate della Fase 0 e sull'esenzione dei domini esistenti.

### g4-regression-false – G4 – task senza red motivato e dichiarato nel design

Pacchetto: C  
Owner: manutentore del repository  
Criteri: OBS-02, SEC-03

Implementazione: Campo opzionale regression nei criteri di design.json (default true) incluso nel fingerprint selettivo; campi regression e regression_justification nei task di plan.json; verify chiede green e suite ma non red solo se tutti i criteri del task lo dichiarano; motivazione in development-review.md e nella review di release.

Verifica: Red/green: task con regression false e criteri dichiarati → verificato senza red; criterio non dichiarato → errore strutturale (caso disonesto); motivazione vuota → errore; cambiare regression nel criterio → stale-review; mutante sul controllo dei criteri del task.

### skills-contract-docs – G5, G10 e documentazione – skill, contratto, CHANGELOG

Pacchetto: C  
Owner: manutentore del repository  
Criteri: UX-01, UX-02, SLO-02, COST-02

Implementazione: dfd-specify e dfd-plan: workflow CI tra i suite_entrypoints prima della review o riconferma messa in conto (G5); dfd-implement: confronto di ogni task con no-go e dipendenze prima del codice (G10); dfd-setup, dfd-verify e contratto per G1-G9 e G4; tutto in EN e IT; CHANGELOG EN/IT con stale-review da G6 e incompatibilità di G8; mutanti nuovi in mutations/gates.json.

Verifica: Red/green di un test in tests/workflow.rs che controlla le istruzioni G5 e G10 nelle skill installate per tutti gli adapter; check_translations; doctor; suite completa (fmt, Clippy, test, test Python) e mutanti; CI reale sulla PR come check ci; ripetizione sul pilota martoranamarco-site.

## Ciclo di sviluppo

Per ogni task: `dfd exec --kind red`, implementazione minima, `dfd exec --kind green`, refactor e riesecuzione. Suite finale locale con `dfd exec --kind suite` e, poiché lifecycle.json è in release-preparation con CI richiesta, log reale della CI della PR come check ci (con G1 implementato, tramite `dfd exec --kind ci`).
