<!-- dfd-language --> [English](../../templates/contratto_toolkit.md) | [Italiano](contratto_toolkit.md)

# Contratto degli artefatti – DFD Kit 0.1

## Comandi locali

Usare il binario `dfd` per il proprio sistema, senza runtime o pacchetti aggiuntivi. Dalla radice del prodotto usare `dfd <comando>`; per un altro repository `dfd --project <repo> <comando>`. `--project` può essere specificato anche dopo il sottocomando. Se il binario non è nel PATH, usare il suo percorso. Nessun comando chiama un LLM. Per sviluppare il toolkit servono Rust e Cargo.

| Comando | Funzione |
|---|---|
| `init --harness codex --domain checkout --mode brownfield` | Installazione e scaffolding del dominio pilota |
| `setup --domain checkout` | Controllo strutturale della Fase 0 del dominio |
| `install --harness claude-code` | Cambio dell'adapter, preservando stato e contenuti del team |
| `feature 001-paypal --domain checkout --title "PayPal" --scope "Nuovo metodo di pagamento"` | Creazione di una feature |
| `assess 001-paypal` | Classificazione da `risk.json` |
| `specify 001-paypal` | Creazione o ripresa iterativa della specifica, senza sovrascrittura |
| `review-design 001-paypal` | Report dei controlli e gate corrente |
| `plan 001-paypal [--refresh]` | Piano TDD derivato dal design approvato e attuale |
| `verify 001-paypal` | Verifica delle evidenze di sviluppo e report pre-release |
| `exec 001-paypal --kind green --task task-1 -- cargo test` | Esecuzione esplicita di un comando del progetto e registrazione del check con snapshot |
| `pre-release 001-paypal [--refresh]` | Preparazione o ripresa del rollout dopo lo sviluppo verificato |
| `review-release 001-paypal` | Controlli strutturali, attivazioni e gate di release |
| `decide 001-paypal --stage release ... --human-confirmed` | Decisione umana di release, separata dal design |
| `doctor` | Verifica skill e risorse incorporate nel binario |
| `status [001-paypal]` | Ripresa del lavoro e lacune rilevate |
| `decide 001-paypal --decision approved --reviewer "TL" --role tech-lead --note "Review effettuata" --human-confirmed` | Registrazione dichiarata di una decisione umana |
| `ask 001-paypal --text "..." --option A --blocking --stage design` | Aggiunge un dubbio o una richiesta di decisione alla coda |
| `inbox [001-paypal]` | Elenca le voci aperte, bloccanti per prime; exit 2 se una è aperta |
| `answer 001-paypal item-1 --choice 1 --human-confirmed` | Risposta umana a una voce; non approva alcun gate |
| `decide 001-paypal --actor agent --rationale "..." ...` | Decisione dell'agente con policy di autonomia confermata |

Output JSON; exit code `0` per un comando riuscito, `1` per un errore di uso/lettura o un conflitto, `2` per assessment, setup incompleto o controlli di design o sviluppo falliti. `status` restituisce `2` quando un gate mostrato è bloccato (setup o design `blocked`, sviluppo `blocked-plan` o `blocked-evidence`, release `blocked`, record rapido `blocked`) e lo elenca in `blocking`; restituisce `0` quando nessun gate è bloccato, anche in attesa di una review umana (`awaiting-human-review`, `stale-review`, `changes-requested`). Con ID `blocking` contiene `setup`, `design`, `development`, `release` o `change`; senza ID contiene `setup:<dominio>`, `feature:<id>/<gate>` e `change:<id>`. Uno script tratta 2 come gate bloccato e 1 come errore del comando. `review-design` può riuscire mentre attende ancora la review umana: il campo `gate` è l'autorità sullo stato del percorso, non il solo exit code.

È attivo un adapter per installazione, per evitare skill duplicate nei percorsi di compatibilità. `install` cambia adapter senza perdere le feature. Le skill canoniche sono nel toolkit; `.dfd/kit/` è una copia gestita. Non modificare la copia: gli aggiornamenti segnalano conflitti invece di sovrascriverla. Le istruzioni `AGENTS.md`, `CLAUDE.md` e Copilot preesistenti sono preservate.

## Modalità agentica e coda

`autonomy.json` è opzionale (schema_version 1): `mode` è `interactive`, `supervised` o `autonomous`; `agent` nomina l'agente; `stages` limita gli stage delegati di setup/epic/design/release (omesso significa tutti, lo stage `autonomy` non è mai delegabile); `escalate` elenca `{dimension, level}` che riportano a un umano i livelli di rischio corrispondenti. File assente significa interactive. Una policy non interattiva vale solo dopo una conferma umana `decide --stage autonomy --domain <dominio> --human-confirmed`; un file modificato o non confermato degrada `autonomous` a `supervised` e mostra `stale`/`autonomy_stale`.

`inbox.json` (per feature, schema_version 1) contiene voci `{id, kind: question|decision, blocking, stage: setup|design|plan|implement|release, text, options, context, created_at, status: open|answered|withdrawn, answer, answered_by: human|agent, answered_at, rationale}`. `ask` aggiunge e restituisce una voce identica ancora aperta (stesso testo e stage) invece di duplicarla; `inbox` esce con 2 finché una voce bloccante è aperta; `answer` chiude una sola voce e non approva alcun gate. Una voce bloccante aperta con stage corrente o precedente rende il gate corrispondente `awaiting-answer` (l'exit di `status` resta 0); `decide` rifiuta l'approvazione finché non è risposta.

`decide --actor agent` è l'alternativa a `--human-confirmed` e richiede `--rationale`, policy autonoma confermata, stage delegato, nessuna escalation corrispondente e riferimenti `--inbox` a voci risposte dall'agente per quello stage. La decisione registra `actor: "agent"`, l'agente come reviewer, `rationale`, `autonomy_fingerprint` e `inbox_refs`; le decisioni storiche senza `actor` restano umane. Le decisioni dell'agente sono invalidate da un cambio della policy, non soddisfano mai `independent_review`, compaiono in `pending_ratification` finché una decisione umana successiva sullo stesso stage e fingerprint le ratifica o revoca, e sono marcate in status e review. I record rapidi restano solo umani.

`decide <id> --stage epic` registra l'approvazione dell'epic in `.dfd/features/<id>/epic-decisions.json`: fingerprint dell'oggetto `epic` di design.json, revisore uguale a `epic.approved_by` (salvo un umano che ratifica un'approvazione dell'agente invariata), bloccata da una voce bloccante di stage design; `--domain`, `--file` e i record rapidi sono rifiutati. Le feature create dalla 0.6.0 (`epic_decision` in state.json, non impostato da `--legacy-review`) richiedono per il gate di design una decisione sull'epic attuale: la bloccano l'assenza, `changes-requested`, un'epic modificata dopo la decisione o una decisione dell'agente presa con un'altra policy di autonomia. Con `--actor agent` lo stage `epic` deve essere delegato; la decisione compare in `pending_ratification` e in testa a design-review.md finché un umano la ratifica o revoca. Il ruolo `product-owner` è accettato in ogni decisione. Una comunicazione di rollout il cui riferimento cita `inbox.json` o il cui owner è l'agente di una policy non interattiva è rifiutata: la coda è il canale con il revisore e l'agente non comunica con supporto o stakeholder.

## Dominio e adozione

`config.json` dichiara `mode` (`brownfield`/`greenfield`) e domini. `adoption.json` contiene `pilot`, `current_level`, `target_level` (0–3), sei aree (`process`, `observability`, `security`, `reliability`, `cost`, `culture`), lacune `baseline_gaps` e `next_steps`. Ogni area dichiara `status` (`unknown`, `gap`, `observed`), `evidence` (lista di riferimenti) e `notes`. `assessment.md` spiega priorità, motivazioni e interventi pilota. Lo schema versionato è `schema_version: 1` per ogni JSON.

`dod.md` è la DoD leggibile del dominio; `criteria.json` ne rappresenta gli identificatori verificabili. Mantenere entrambi coerenti. Esempio di catalogo:

```json
{
  "schema_version": 1,
  "criteria": [
    {"id": "OBS-01", "statement": "Metriche di errore sul flusso modificato", "scope": "changes"},
    {"id": "SLO-01", "statement": "Definire SLO per i flussi legacy", "scope": "baseline"}
  ]
}
```

Tutti i criteri `changes` devono essere valutati nella feature, come applicabili o esclusi con motivazione. Un criterio `baseline` si collega quando pertinente; una lacuna storica fuori ambito non blocca automaticamente il cambiamento. Per avanzare il design serve almeno un criterio applicabile.

## Fase 0 – Setup DFD di dominio

`init` prepara la Fase 0, ma non la dichiara completata. In `.dfd/domains/<dominio>/` mantenere:

- `dod.md` e `criteria.json`: DoD Estesa e catalogo coerenti, con identificatori stabili;
- `guardrails.md`: principi architetturali, contratti, sicurezza, SLO, osservabilità e costo;
- `process.md`: naming, rischio, checklist full/light, collocazione degli artefatti, responsabilità e differenze rispetto ai template centrali;
- `templates/`: copie locali degli otto template del framework, riusabili così come sono oppure adattate al dominio.

`dfd setup --domain <dominio>` restituisce `phase: domain-setup`, `gate`, `errors`, `warnings`, `decisions` e `next`. Verifica documenti presenti, contenuto non vuoto, placeholder di setup e criteri validi, univoci e coerenti tra DoD e catalogo. I placeholder dei template riusabili sono intenzionali. Il controllo non valuta la semantica delle policy, non conferisce approvazione umana e non certifica il livello di adozione. `status` senza ID mantiene `domains` come lista dei nomi e aggiunge `setups`; con ID include `setup` e propone `dfd-setup` prima delle altre azioni quando la Fase 0 è incompleta.

Conferma della Fase 0: `init` elenca ogni dominio nuovo in `setup_review` di `config.json`. Per questi domini, quando i controlli strutturali passano, `setup` risponde `awaiting-human-review` finché il responsabile umano non conferma la Fase 0 con `dfd decide --stage setup --domain <dominio> --decision approved --reviewer ... --role ... --note ... --human-confirmed` (senza ID di feature né `--file`). La decisione si salva in `.dfd/domains/<dominio>/setup-decisions.json` con fingerprint e snapshot di `dod.md`, `criteria.json`, `guardrails.md`, `process.md`, `lifecycle.json` e `.dfd/guardrails.md`; un cambiamento successivo rende `setup` `stale-review` con `changes`, `changes-requested` la lascia non confermata. `review-design` e la decisione di design richiedono la Fase 0 confermata; `status` continua a leggere il gate di design delle feature approvate come prima. `setup` esce con 2 solo se `blocked`. I domini creati da CLI precedenti (assenti da `setup_review`) restano `ready` con un avviso che invita alla conferma; una volta registrata una decisione di setup vale anche per loro. Le CLI precedenti rifiutano un `config.json` con `setup_review`.

Il setup è un prerequisito del design condiviso dalle feature, paragonabile alla constitution di SDD. `feature` e `assess` permettono di raccogliere idea e rischio; `specify` richiede la Fase 0 pronta e usa il template locale `templates/specifica_feature.md`. Il gate di design controlla nuovamente il setup. Aggiornarlo quando cambiano architettura, pattern ricorrenti o learning di produzione. I guardrail e i criteri normativi pertinenti fanno parte del fingerprint. Per le nuove feature, convenzioni e template descrittivi non invalidano la review; le feature legacy mantengono le dipendenze precedenti, conservando lo storico.

Per domini preesistenti rieseguire `init` con gli stessi parametri: aggiunge file di setup mancanti e preserva gli artefatti locali. `.dfd/guardrails.md` resta un riferimento comune del progetto; i guardrail di dominio possono richiamarlo.

## Feature e rischio

La feature vive in `.dfd/features/<id>/`. `state.json` registra dominio, tipo di intervento, ambito, fase, rischio, percorso e storico delle decisioni. La CLI lo gestisce: non editarlo per superare gate.

`risk.json` richiede tutte le dimensioni `security`, `reliability`, `cost`, `business`, `architecture`, ciascuna con `level` (`low`/`medium`/`high`/`null`) e `rationale`. Anche un rischio low richiede una motivazione. `assess` genera `risk.md` e registra un fingerprint dell'input. Se cambia l'input, rieseguire il comando.

Regole ordinate: almeno una high → high/full completo; almeno due medium senza high → medium/full proporzionato; altrimenti → low/light. I dati incompleti restano da chiarire. Per `kind: new-service`, la guida di adozione richiede full completo anche se il rischio è low. Non è ancora previsto un override automatico delle regole.

## Design e decisioni

La definizione della specifica è iterativa, soprattutto per dipanare dubbi. `specify` crea la bozza oppure, se entrambi gli artefatti esistono, restituisce `resumed: true` e le `open_questions` senza modificare contenuti, fase o decisioni. Se esiste un solo artefatto, segnala il conflitto e preserva il file. Aggiornare direttamente entrambi i documenti dopo domande e risposte; mantenere i dubbi in `open_questions` fino al loro chiarimento. Le domande aperte bloccano l'approvazione del design, non l'iterazione della specifica.

`spec.md` contiene la specifica leggibile. `design.json` ne rappresenta i prerequisiti e i collegamenti:

```json
{
  "schema_version": 1,
  "owner": "team-checkout",
  "objective": "Consentire il nuovo metodo di pagamento",
  "business_metrics": ["Tasso di completamento del checkout"],
  "epic": {"reference": "ticket-123", "approved_by": "PM", "approved_at": "2026-01-01T09:00:00Z"},
  "criteria": [
    {"id": "OBS-01", "applicability": "applicable", "implementation": "Contatore errori", "verification": "Test dell'emissione della metrica"}
  ],
  "test_plan": "Test unitari e integrazione del flusso",
  "guardrails": "Usare le policy esistenti di gestione pagamenti",
  "open_questions": []
}
```

Per esclusioni usare `applicability: excluded` e `justification`. Le date di approvazione dell'epic devono essere ISO 8601 con timezone, oppure `YYYY-MM-DD` inteso come inizio di quel giorno in UTC (oggi è valida, domani no), e non future: non inventare un orario che il richiedente non ha dato. Il controllo verifica presenza e riferimenti, non autenticità dell'approvazione, qualità semantica o esecuzione dei test.

Casi di accettazione (test come dati): un criterio applicabile può dichiarare `acceptance`, una lista facoltativa di file del progetto (per esempio `"acceptance": ["tests/casi/OBS-01.casi"]`). Sono tabelle o file in un formato del progetto con input ed esito atteso, eseguiti da un runner del progetto: la CLI non li esegue né li interpreta. Ogni file deve essere un file regolare dentro il progetto, non un symlink, senza duplicati nel criterio, altrimenti la review di design è bloccata. Il campo è vietato sui criteri esclusi. L'hash di ogni file dichiarato entra nel fingerprint di design con il percorso come chiave: modificare, rinominare o rimuovere un caso dopo l'approvazione richiede una nuova review e il percorso compare in `changes`. Entra anche nel fingerprint del criterio, quindi con `source_roots` servono nuovi red/green per i task del criterio. I casi si scrivono con la specifica e si approvano alla review di design, prima del codice. Il runner, che vale per tutto il dominio, si dichiara tra i `suite_entrypoints`. Una lista vuota equivale al campo assente.

Test dei criteri (feature 018): un criterio applicabile può dichiarare `criteria[].tests`, una lista facoltativa di identificatori di test come compaiono nel log del green (per esempio il nome di una funzione di test). Gli identificatori devono essere non vuoti e unici nel criterio; il campo è vietato sui criteri esclusi. Fa parte della voce del criterio in `design.json`, quindi entra nel fingerprint del criterio: modificarlo dopo l'approvazione richiede una nuova review e nuovi red/green per i task del criterio. Una lista vuota equivale al campo assente e lascia invariati i fingerprint esistenti. Le feature create da 0.7.0 portano `criterion_tests: true` in `state.json` (le feature con review legacy e quelle create prima no): per loro la review di design richiede che ogni criterio applicabile dichiari i test oppure, se verificato senza test automatici, una `justification` non vuota, elencata in `design-review.md` nella sezione "Criteri senza test automatici". In sviluppo ogni test dichiarato deve comparire (sottostringa esatta, sensibile alle maiuscole) nel log dell'ultimo green riuscito di almeno un task che copre il criterio, con il log presente e invariato; altrimenti l'errore “Criterio <ID>: test <test> assente dal log green dei task <task>” blocca il gate. I log red non contano mai. Senza `criterion_tests` lo stesso messaggio è un avviso, e i criteri applicabili senza test né giustificazione producono un avviso riassuntivo; gate ed exit code invariati. `status` e `verify` espongono `development.coverage`: una voce per criterio con test (stato per test: `ok` con task e log, `missing`, oppure `no-green` quando nessun task che copre il criterio ha un green utilizzabile) e una voce con stato `manual` per ogni criterio giustificato senza test. `development-review.md` e `release-review.md` includono la matrice nella sezione "Copertura dei criteri". La CLI non giudica se un test è pertinente: resta compito della review di design.

`design-review.md` è rigenerabile; salvare note semantiche in `review-notes.md`. `decide` registra una decisione umana solo dopo la sua espressione: il flag `--human-confirmed` è una dichiarazione, non autenticazione. In questa versione i ruoli ammessi sono `tech-lead`, `architect` e `reviewer` delegato secondo il RACI; nel lavoro individuale le responsabilità possono coincidere. Per approvazione condizionata ripetere `--condition "testo|responsabile|fase"`; le condizioni restano aperte e visibili. Le condizioni dovute entro lo sviluppo richiedono una nuova decisione umana dopo la risoluzione; quelle per `pre-release`, `release`, `rollout` e `post-release` restano visibili e non bloccano la chiusura dello sviluppo. Fasi di scadenza diverse sono trattate conservativamente come dovute entro lo sviluppo. Le condizioni di design dovute entro la release devono essere risolte e la decisione riconfermata prima di approvare la release.

### Cosa è cambiato dopo una decisione

Ogni decisione registrata con `decide` (design, release, record rapido) salva il campo facoltativo `snapshot`: componente → SHA-256 degli input del fingerprint in quel momento. La formula dei fingerprint non cambia e lo snapshot non decide alcun gate. Componenti del design: file della feature, file `acceptance` dichiarati dai criteri (con il loro percorso), guardrail, `lifecycle.json`, contesto e, per le review selettive, `criteria.json#<ID>` e `dod.md#<ID>` per ogni criterio selezionato (per le legacy i file di dominio fingerprintati). Componenti della release: `rollout.md`, `rollout.json`, `release-notes.md`, `plan.md`, `plan.json`, `evidence.json`, `design`, `design-decision`, l’eventuale contesto team e ogni file e log dichiarato in `evidence.json` con l’hash attuale, così un file di codice cambiato dopo la decisione compare per nome anche se `evidence.json` è stato aggiornato. Componenti del record rapido: `record#<campo>`, file e log dichiarati, criteri, policy e guardrail. Con `stale-review`, `status`, `review-design`, `review-release`, `decide` e i report aggiungono `changes: {"changed": [...], "added": [...], "removed": [...]}`; un file assente vale `absent` e compare tra i `changed`. Per una decisione registrata con una CLI precedente, senza snapshot, `changes` è `null` e il report dice che l’elenco non è disponibile. File non dichiarati nelle evidenze restano fuori dall’elenco.

Per le nuove feature il fingerprint include specifica, design strutturato, rischio, criteri selezionati, guardrail, lifecycle, modalità di adozione, note di review e contesto della feature. Il fingerprint legacy comprende anche DoD, intero catalogo, adozione dettagliata, configurazione e template/processo locali. Modifiche successive rendono la decisione `stale-review`; nuovi problemi strutturali danno `blocked`. Lo storico resta disponibile. I file locali sono modificabili: l'MVP non garantisce un audit resistente a manomissioni né blocca merge/deploy.

## Sviluppo (TDD DFD)

Le skill `dfd-feature`, `dfd-plan`, `dfd-implement` e `dfd-verify` coprono apertura della feature, pianificazione, lavoro nell'harness e verifica. La CLI non chiama LLM ed esegue un comando del progetto solo con `dfd exec`, richiesto esplicitamente. Le skill sono condivise dai quattro adapter.

`plan <id>` richiede `gate: approved` o `approved-with-conditions` attuale e crea `plan.md`, `plan.json` ed `evidence.json`, portando la fase a `development`. Il piano iniziale deriva un task per criterio applicabile e riusa owner, implementazione e verifica dal design. Raffinarlo iterativamente e mantenere Markdown e JSON coerenti:

```json
{
  "schema_version": 1,
  "design_fingerprint": "<fingerprint del design approvato>",
  "tasks": [
    {
      "id": "task-1",
      "owner": "team-checkout",
      "description": "Contare gli errori PayPal",
      "criteria": ["OBS-01"],
      "implementation": "Emettere il contatore errori",
      "verification": "Test di integrazione della metrica"
    }
  ],
  "open_questions": []
}
```

Tutti i criteri applicabili del design devono essere coperti. ID dei task univoci, owner, descrizione, implementazione e verifica sono richiesti; criteri esclusi o sconosciuti sono rifiutati. Task senza red: un criterio applicabile di `design.json` può dichiarare `"regression": false` (assente vale true), approvato alla review di design e parte del fingerprint del criterio. Un task può allora dichiarare `"regression": false` con `"regression_justification"` non vuota solo se tutti i suoi criteri dichiarano regression false; `verify` richiede il suo green e la suite finale (e la CI quando richiesta) dopo, ma nessun red. Altrimenti, o con una motivazione su un task normale, il piano è strutturalmente non valido. La motivazione entra nell'hash del piano ed è elencata sotto “Task senza red” in `development-review.md` e `release-review.md`. Usarlo per criteri verificati da misure prima e dopo, mai per saltare il red su codice con un comportamento da far fallire. I dubbi impediscono di dichiarare il piano pronto, ma si possono chiarire aggiornando gli artefatti. La CLI controlla presenza e riferimenti, non equivalenza semantica di JSON e Markdown.

Ripetere `plan` preserva i file. Artefatti parziali causano un errore senza sovrascrittura. Se cambia il design, prima riconfermare la review umana, poi `plan <id> --refresh`: aggiorna solo il riferimento al design e la fase, preservando task, Markdown ed evidenze. Rivalutare i task coinvolti; le vecchie evidenze restano archiviate ma non valide per il nuovo piano.

### Evidenze di esecuzione

L'harness esegue test e implementazione, salva i log reali e compila `evidence.json`. Esempio di **struttura**, con hash e riferimenti da calcolare sui file reali:

```json
{
  "schema_version": 1,
  "design_fingerprint": "<fingerprint corrente>",
  "plan_hash": "<hash corrente del piano>",
  "files": [
    {"path": "src/checkout.rs", "sha256": "<SHA-256 del file verificato>"},
    {"path": "tests/checkout.rs", "sha256": "<SHA-256 del test verificato>"}
  ],
  "checks": [
    {
      "task": "task-1", "kind": "red", "command": "cargo test checkout_metrics",
      "executed_at": "2026-01-01T10:00:00Z", "exit_code": 1,
      "log": {"path": ".dfd/features/001-paypal/evidence/red.log", "sha256": "<SHA-256 del log>"}
    },
    {
      "task": "task-1", "kind": "green", "command": "cargo test checkout_metrics",
      "executed_at": "2026-01-01T10:01:00Z", "exit_code": 0,
      "log": {"path": ".dfd/features/001-paypal/evidence/green.log", "sha256": "<SHA-256 del log>"}
    },
    {
      "task": null, "kind": "ci", "command": "cargo test --locked (CI)",
      "executed_at": "2026-01-01T10:02:00Z", "exit_code": 0,
      "log": {"path": ".dfd/features/001-paypal/evidence/ci.log", "sha256": "<SHA-256 del log CI>"}
    }
  ],
  "refactor_notes": "Refactor eseguito; contatore implementato e suite rieseguita"
}
```

I percorsi sono relativi alla radice del progetto. Registrare file di codice, test e strumentazione coinvolti; log non vuoti, hash SHA-256 esatti, comando e data ISO 8601 con timezone non futura. Per ogni task serve un red con exit code positivo e un green con exit code zero; la suite finale (`kind: suite` locale oppure `kind: ci`) deve essere verde e successiva ai green; quando CI richiesta, serve anche una CI verde successiva ai green. Il fallimento red deve dipendere dal requisito atteso: un errore di ambiente non è una prova TDD. Documentare refactor e osservabilità, oppure motivarne la non necessità. Per la CI scaricare il log reale: un test locale non va dichiarato come CI.

### Evidenze legate allo stato dei file

Ogni check può portare tre campi facoltativi, sempre con `schema_version: 1`:

- `snapshot`: mappa `percorso → sha256` dei file al momento dell’esecuzione;
- `criteria_fingerprints`: mappa `criterio → fingerprint` per red e green;
- `recorded_by`: vale `"dfd"` se il check è stato registrato da `dfd exec`; è una dichiarazione, non un’autenticazione.

Il fingerprint di un criterio è lo SHA-256 della sua voce in `design.json`, della voce del catalogo, del suo testo DoD (unità di `dod.md` per le review selettive, intero file per le legacy) e, solo se dichiarati, degli hash dei suoi file `acceptance`. `status` lo espone in `development.criteria_fingerprints`. Una modifica alla sola prosa di `spec.md` richiede la review di design ma non nuovi red/green.

Le regole si attivano solo se `lifecycle.json` dichiara `source_roots`:

- la suite finale più recente deve avere `snapshot`;
- lo snapshot deve coincidere con i file attuali sotto le radici; ogni file modificato, aggiunto o rimosso blocca con “Suite eseguita su una versione diversa dei file”;
- l’ultimo green di ogni task deve avere i fingerprint attuali di tutti i suoi criteri;
- i file sotto le radici assenti da `evidence.files` producono un solo avviso riassuntivo con il loro numero e i primi dieci percorsi; l’elenco completo è in `development.undeclared_files`.

`dfd exec <id> --kind red|green|suite [--task <task>] -- <programma> [argomenti…]` è l’unico comando che esegue codice del progetto, e solo su richiesta esplicita:

- esegue il programma senza shell, dalla radice, con l’ambiente ereditato e il lock del progetto;
- salva stdout, stderr, comando, data UTC ed exit code in un log numerato in `evidence/`;
- aggiunge il check con `snapshot` (albero sotto `source_roots`, oppure i file di `evidence.files`), `criteria_fingerprints` per red e green, e `recorded_by: "dfd"`.

`--task` è obbligatorio per red e green e vietato per suite e ci. Con `--kind ci` il comando registrato deve attendere e scaricare un run CI reale della revisione corrente, per esempio `sh -c "gh run watch RUN --exit-status && gh run view RUN --log"`: l’esito è l’exit code del comando, la CLI non contatta la rete e non distingue un run reale da un comando che esce semplicemente con 0. Come per la suite, un check ci fallito resta in `evidence.json` e blocca finché non viene rimosso. L’exit code è 0 quando il check è registrato, qualunque sia l’esito del programma, che resta nel check; è 1 se il programma non parte. Il comando registrato non deve invocare comandi `dfd` che prendono il lock sullo stesso progetto. I check scritti a mano restano ammessi, con lo snapshot calcolato allo stesso modo. Chi falsifica deliberatamente può scrivere anche lo snapshot: le regole rendono visibili gli errori onesti e le bugie pigre, non autenticano le evidenze.

`status <id>` espone `development.design_fingerprint` e `development.plan_hash` quando il piano è valido. `plan_hash` è SHA-256 della serializzazione JSON compatta dei due hash SHA-256 di `plan.json` e `plan.md` con chiavi `json` e `markdown`. Usare i valori restituiti dalla CLI; dopo cambiamenti al piano o al design aggiornare i riferimenti solo dopo le nuove verifiche. Cambiamenti ai file o ai log invalidano gli hash registrati. La CLI verifica i file elencati, non scopre automaticamente file omessi.

### Gate di sviluppo

`development.gate` distingue `not-started`, `blocked-plan`, `blocked-evidence`, `development-complete`, `ready-for-pre-release`. Il gate di design resta in `gate`. `status` calcola entrambi dagli artefatti correnti; la fase in `state.json` registra l'ultimo passaggio eseguito e non sostituisce il gate. `status <id>` aggiunge `effective_phase`, derivata dai gate correnti e non salvata: `idea` (rischio non classificato), `assessed` (specifica assente), `design` (design non approvato o da riconfermare), `design-reviewed` (sviluppo non iniziato), `development` (sviluppo bloccato), `development-verified` (sviluppo completo, pre-release non iniziata), `pre-release` (release in preparazione o da riconfermare), `release-reviewed` (release approvata, anche con condizioni). Le decisioni umane e le condizioni restano nello stato della feature.

`verify <id>` produce il report rigenerabile `development-review.md`. Solo con evidenze complete e attuali registra `phase: development-verified`, senza riportare indietro una fase `pre-release` o `release-reviewed`; se una verifica successiva fallisce, riporta la fase a `development` da `development-verified` o da una fase successiva. Restituisce `0` per sviluppo completato oppure prontezza alla pre-release secondo la policy e `2` per lacune, senza approvare il rilascio. Gli hash controllano integrità locale: non autenticano i log, non provano l'esecuzione dichiarata e non certificano qualità semantica, copertura o implementazione. Con `development-complete` il percorso si ferma allo sviluppo verificato. Solo con `ready-for-pre-release` proseguire con `pre-release` e `review-release`.

## Pre-release

`pre-release <id>` richiede sviluppo strutturalmente pronto e attuale, senza dipendere dalla sola fase registrata. Crea `rollout.md` dal template locale del dominio e `rollout.json`, portando la fase a `pre-release`. Ripetere il comando riprende il lavoro senza modificarlo; un solo artefatto presente causa un conflitto preservando il contenuto. `--refresh` aggiorna il riferimento allo sviluppo corrente e la fase, preservando il piano; rivalutare le sezioni coinvolte.

La preparazione è iterativa: registrare dubbi in `open_questions`, chiarirli e aggiornare insieme Markdown e JSON. Nessun comando invia comunicazioni, configura risorse esterne o esegue deploy. La CLI verifica presenza, riferimenti e coerenza strutturale; la review umana valuta soglie, rischio e adeguatezza del piano.

Esempio di struttura per una release light; i valori sono illustrativi, non evidenze di un rilascio reale:

```json
{
  "schema_version": 1,
  "development_fingerprint": "<valore creato da pre-release>",
  "owner": "team-checkout",
  "artifact": "registry/checkout:revision-123",
  "revision": "revision-123",
  "environment": "production",
  "strategy": "direct",
  "strategy_rationale": "Intervento limitato entro i guardrail del dominio",
  "steps": [
    {"id": "production", "audience": "Tenant previsti", "percentage": 100, "duration_minutes": 30,
     "promotion": "OBS-01 entro soglia per 30 minuti", "stop": "Stop se aumenta il numero di errori"}
  ],
  "criteria": [
    {"id": "OBS-01", "signal": "Error count del nuovo flusso", "threshold": "Entro baseline per 30 minuti",
     "verification": "Dashboard e test della metrica"}
  ],
  "alarms": [
    {"name": "Allarmi", "owner": "", "status": "excluded", "reference": "", "activation_plan": "",
     "justification": "Light: allarmi esistenti sufficienti per il cambiamento", "evidence": []}
  ],
  "dashboards": [
    {"name": "Dashboard", "owner": "", "status": "excluded", "reference": "", "activation_plan": "",
     "justification": "Light: nessuna modifica alle dashboard esistenti", "evidence": []}
  ],
  "feature_flag": {"name": "Controllo esposizione", "owner": "", "status": "excluded", "reference": "",
    "activation_plan": "", "justification": "Rollout diretto con rollback all'artefatto precedente", "evidence": []},
  "rollback_trigger": "Superamento della soglia OBS-01",
  "rollback_procedure": "Ripristinare l'artefatto precedente",
  "rollback_verification": "Walkthrough effettuato e procedura di ritorno alla baseline definita",
  "on_call": "checkout-oncall",
  "communications": [
    {"audience": "Support e Ops", "owner": "PM", "informed_at": "2026-01-01T12:00:00Z", "reference": "ticket-123"}
  ],
  "non_functional_tests": [
    {"area": "load", "applicability": "excluded", "justification": "Nessun impatto sulla capacità secondo policy del dominio", "execution": null},
    {"area": "resilience", "applicability": "excluded", "justification": "Nessuna nuova dipendenza o failure mode", "execution": null},
    {"area": "security", "applicability": "excluded", "justification": "Nessuna modifica a controlli o trattamento dati", "execution": null}
  ],
  "open_questions": []
}
```

### Rollout e preparazione operativa

- `owner`, `artifact`, `revision`, `environment`, motivazione della strategia, on-call e piano di rollback sono richiesti. La corrispondenza della revisione alle evidenze finali locali/CI previste dalla policy deve essere verificata semanticamente: la CLI non interroga registry o repository remoti.
- Strategie: `direct`, `canary`, `segmented`, `combined`. Le fasi descrivono esposizione nell'ambiente finale; staging resta una prova separata. ID univoci, audience, durata positiva, promozione e stop sono richiesti. La percentuale deve essere da 1 a 100, non decrescente, fino al 100% dell'audience prevista. Diretto usa una fase; canary/combinato almeno due, con esposizione iniziale parziale.
- Ogni criterio applicabile del design richiede `signal`, `threshold`, `verification`, e citazione nel Markdown. Esclusioni del design non vanno reintrodotte; soglie e baseline derivano dal dominio o dalla review. La CLI non inventa valori e non certifica la loro adeguatezza.
- Risorse (`alarms`, `dashboards`, `feature_flag`): `planned` richiede owner, riferimento e piano di attivazione; `ready` richiede owner, riferimento ed evidenze locali `{path, sha256}` attuali; `excluded` richiede motivazione e nessuna evidenza. Allarmi e dashboard devono essere dichiarati; nel full non possono essere esclusi. Il controllo dell'esposizione può essere escluso motivando il meccanismo alternativo, anche senza un flag dedicato.
- Valutare esattamente `load`, `resilience`, `security`. Ogni test è applicabile con `execution` oppure escluso con motivazione e `execution: null`. Un'esecuzione contiene `command`, `executed_at`, `exit_code: 0`, `log: {path, sha256}`: data con timezone non futura, log non vuoto e hash attuale. Le esclusioni devono essere compatibili con rischio e policy nella review semantica.
- `communications` registra almeno una comunicazione realmente avvenuta, con audience, owner, data valida e riferimento. Il toolkit non invia messaggi e non autentica i riferimenti. L'assenza di comunicazioni resta una lacuna da completare negli strumenti autorizzati del team.

## Review di release e decisioni

`review-release <id>` rigenera `release-review.md`; note semantiche e rilievi vivono in `release-notes.md`. `status` aggiunge `release` senza cambiare il significato del gate di design (`gate`) e di sviluppo (`development`). Il campo `release.checklist` indica `review_release_light.md` o `review_release.md` del dominio. `pending_activation` mostra le risorse ancora pianificate.

`release.gate` distingue `not-started`, `blocked`, `awaiting-human-review`, `stale-review`, `changes-requested`, `approved`, `approved-with-conditions`. `review-release` restituisce `2` se preparazione assente o lacune strutturali; altrimenti `0`, anche se attende una decisione umana. Il gate e le condizioni sono l'autorità sul percorso.

`decide` usa `--stage design` come default, preservando la compatibilità dei comandi precedenti. Con `--stage release` registra la decisione in `release-decisions.json` (`schema_version: 1`, `decisions`), con lo stesso contratto di reviewer, ruolo dichiarato, nota, condizioni e conferma umana. Il RACI mantiene Tech Lead/Architect o reviewer delegato dalla policy come responsabile della decisione; partecipanti e rilievi degli altri ruoli vanno nelle note. Nessuna approvazione automatica deriva da una checklist compilata.

Le approvazioni richiedono preparazione strutturalmente valida. Le risorse ancora pianificate impediscono `approved` e richiedono `approved-with-conditions` con attivazioni assegnate. Le condizioni di design dovute entro pre-release/release vanno risolte e riconfermate prima della decisione di release. `changes-requested` può essere registrato su una bozza incompleta, conservando il gate bloccato e lo storico.

La decisione di release registra `phase: release-reviewed` senza modificare lo storico di design. `status.next` propone `dfd-pre-release`, `dfd-review-release`, `resolve-release-conditions`, `rollout-with-conditions` o `rollout`. Attivazioni pendenti o condizioni dovute prima del rollout propongono la risoluzione; condizioni previste durante il rollout/post-release rimangono visibili. Dopo la risoluzione registrare la nuova decisione umana pertinente. La CLI non chiude condizioni automaticamente e non esegue il rollout.

Il riferimento allo sviluppo include fingerprint del design, ultima decisione di design, piano e `evidence.json`. La review di release include anche `rollout.md`, `rollout.json` e note semantiche; le evidenze locali vengono rilette e verificate tramite hash. Modifiche a sviluppo, risorse, test o rollout possono bloccare la review o renderla da riconfermare. `pre-release --refresh` preserva lo storico, che non vale automaticamente per la nuova preparazione. Report rigenerabili e fase registrata non fanno parte dei fingerprint, evitando invalidazioni dovute ai soli controlli. Gli hash non autenticano evidenze né approvazioni; l'esecuzione del rollout e il learning post-release restano fasi successive.

## Scritture concorrenti

I comandi che modificano il progetto acquisiscono `.dfd/lock` e scrivono ogni file tramite sostituzione atomica. In caso di interruzione forzata può restare il lock: rimuoverlo solo dopo aver verificato che non ci siano comandi DFD attivi. Una singola scrittura è atomica; l’installazione di più file non è una transazione unica. Gli errori di preflight preservano i file gestiti.

## Policy di maturità del dominio

File opzionale `.dfd/domains/<dominio>/lifecycle.json` (senza il file vale il default legacy release-preparation con `ci_required` true, e `setup` lo segnala in `warnings`):

```json
{
  "schema_version": 1,
  "mode": "development-only",
  "ci_required": false,
  "rationale": "Prototipo locale: CI prematura; suite finale locale tracciata obbligatoria"
}
```

I quattro campi dell’esempio sono obbligatori; nessun campo ignoto. `mode` ammette `development-only` e `release-preparation`. Motivazione non vuota; solo sviluppo richiede `ci_required: false`. In preparazione al rilascio valutare la scelta con rischio e destinazione: `true` richiede evidenze `ci`; `false` accetta la suite locale come alternativa motivata da valutare nella review umana. Una policy assente mantiene il comportamento precedente: preparazione al rilascio con CI richiesta. Policy malformate sono errori, senza fallback. La CLI non certifica l’adeguatezza della motivazione.

Quattro campi facoltativi legano le evidenze allo stato del progetto senza eseguire nulla:

- `log_markers`: lista di stringhe cercate, in modo esatto e sensibile alle maiuscole, nei log dei check `green`, `suite` e `ci` con `exit_code: 0`. Senza il campo vale la lista integrata `FAILED`, `skipped`, `Traceback`, `xfail`, `XFAIL`, `panicked`; una lista vuota disattiva il controllo. I log `red` sono esclusi. Ogni marcatore trovato produce un avviso in `development.warnings` (`status`, `verify`, sezione “Avvisi” di `development-review.md`) e in `release.warnings` di `review-release`. Gli avvisi non cambiano gate né exit code: le euristiche sbagliano e vanno valutate nella review.
- `source_roots`: file o directory del codice, relativi alla radice (per esempio `["src", "tests"]`), legati alla suite finale secondo la sezione sulle evidenze legate allo stato dei file. Ogni radice deve esistere dentro il progetto, senza duplicati, altrimenti la Fase 0 è bloccata. Sono esclusi i file e le directory nascosti, i symlink e i nomi elencati in `source_excludes` a qualunque livello. Senza `source_excludes` vale la lista integrata `__pycache__`, `node_modules`, `target`: i file generati, assenti in un clone, non devono far divergere lo snapshot. Una lista vuota non esclude nulla.
- `suite_entrypoints`: percorsi, relativi alla radice, degli script che eseguono la suite (per esempio `["ci.sh"]`). Ogni file deve esistere dentro il progetto, senza duplicati, altrimenti la Fase 0 è bloccata. L’hash di ciascun file entra nel fingerprint di design: modificare lo script dopo l’approvazione rende la review `stale-review` e il percorso compare in `changes`. Quando un entrypoint è un manifest noto, entrano nel fingerprint anche i lockfile presenti nella stessa directory, tutti, in ordine di nome: `package.json` → `bun.lock`, `bun.lockb`, `npm-shrinkwrap.json`, `package-lock.json`, `pnpm-lock.yaml`, `yarn.lock`; `Cargo.toml` → `Cargo.lock`; `pyproject.toml` → `pdm.lock`, `poetry.lock`, `uv.lock`; `composer.json` → `composer.lock`; `Gemfile` → `Gemfile.lock`; `go.mod` → `go.sum`. Un lockfile assente non è un errore; uno che è un symlink o non è leggibile sì.
- `acceptance_roots`: file o directory, relativi alla radice, in cui il progetto tiene i casi di accettazione (per esempio `["tests/casi"]`). Valgono le regole di `source_roots`: ogni radice deve esistere dentro il progetto, senza duplicati, altrimenti la Fase 0 è bloccata; la visita esclude file e directory nascosti, symlink e i nomi di `source_excludes`. Ogni file sotto le radici che nessun criterio di nessuna feature del dominio dichiara in `acceptance` produce in `development.warnings` l'avviso “File di casi non dichiarato da alcun criterio”, con o senza `source_roots`. È un avviso, non un blocco: un caso non dichiarato non è protetto da alcuna review.

Il fingerprint include il file quando presente; aggiunta, rimozione o modifica invalidano le review, il piano e le evidenze. Per i domini senza file i fingerprint restano compatibili. Aggiornare prima la policy, rivalutare la specifica e registrare la decisione umana pertinente; usare plan --refresh e rieseguire le verifiche coinvolte.

`kind: suite` identifica una suite finale locale; `kind: ci` resta una CI effettiva. Entrambe richiedono esito zero, timestamp valido non futuro e log non vuoto con hash attuale. Ogni check dichiarato non valido blocca anche se facoltativo. La suite finale deve seguire tutti i green; la CI richiesta deve anch’essa seguirli. In solo sviluppo verify restituisce development-complete, status propone development-complete e release.gate è not-applicable. pre-release rifiuta la modalità anche in presenza di CI verde; non crea artefatti. In preparazione al rilascio il gate positivo resta ready-for-pre-release.

Il formato con suite e lifecycle.json richiede la CLI aggiornata; non introdurre questi artefatti con una vecchia CLI. La modalità di adozione greenfield/brownfield, il livello di adozione e il percorso light/full restano indipendenti dalla maturità.

## Percorso rapido

```sh
dfd quick fix-id --domain checkout --title "Ripristinare il comportamento previsto" --owner "Dev" --kind behavior-fix
# Compilare il solo .dfd/changes/fix-id.json e collegare log/file reali
dfd assess fix-id
dfd verify fix-id
# Se la policy team richiede review, o si vuole registrarne una realmente espressa:
dfd decide fix-id --decision approved --reviewer "Reviewer" --role reviewer --note "Review PR effettuata" --human-confirmed
# Se emergono rischi o quando si prepara una distribuzione:
dfd promote fix-id --to feature-fix-id
```

`quick` riprende il record senza sovrascriverlo; ID condivisi con feature normali sono rifiutati. Tipi `behavior-fix` ed `editorial`. Campi: schema_version 1, id, domain, title, owner, kind, problem, scope, known_contract, scope_bounded, changes_contract, critical, open_questions, risk (schema 1 e cinque dimensioni come risk.json), criteria (ID pertinenti), files (path/sha256), checks (come evidence.json), verification_notes, collaboration (null oppure contesto), decisions. Il comando crea i campi senza inventare rischio, test o review.

Rapido richiede tutte le dimensioni low, scope_bounded true, changes_contract e critical false, nessun dubbio e contratto noto per i fix. Per unknown mostra route unknown e blocca; una sola medium passa almeno a light; critical implica full-complete. In caso di escalation non si possono registrare approvazioni rapide. `assess` e `review-design` leggono anche record rapidi senza creare report aggiuntivi. `verify` controlla i file/log reali e il green; per behavior-fix richiede un red fallito per il requisito e cronologicamente precedente. In editoriale non impone red o TDD artificiale. Se lifecycle richiede CI, questa deve essere reale e successiva al green; nessuna suite completa obbligatoria aggiuntiva per policy che non la richiedono.

Senza policy di review indipendente, il singolo dev ottiene change-verified su evidenze valide, senza una nuova approvazione di design. Non viene registrata alcuna decisione umana automatica. Con independent_review true occorrono contesto PR/revisione e review realmente espressa da persona diversa dall’owner; gate awaiting-human-review fino alla decisione. Review registrate sono vincolate al fingerprint del record, dei criteri, delle policy e agli hash dei file: cambi successivi le rendono stale-review oppure bloccano per evidenze non attuali. Approvazioni con condizioni richiedono promozione a light/full. `decide` richiede sempre human-confirmed quando si registra una decisione, anche se facoltativa.

`status` include changes oltre alle features; un record rapido `blocked` rende `status` bloccante (`blocking: ["change"]`, exit 2). Gate rapidi: blocked, awaiting-human-review, stale-review, changes-requested, change-verified. verify restituisce 0 solo con change-verified, altrimenti 2; input non validi restano errori 1. Il completamento rapido non approva una release. promote crea una feature distinta e origin.json con riferimento/hash al record, conservandolo; copia rischio e contesto. La dichiarazione critical forza una escalation conservativa high sull’affidabilità da rivalutare nel percorso full. Nessuna decisione rapida viene trasferita come approvazione di design o release.

## Contesto individuale e team

Nessun file team.json è richiesto per il singolo dev. La policy opzionale di dominio usa schema_version 1, independent_review e integrated_checks_required booleani. Assenza equivale a false/false; valori malformati non sono ignorati.

```sh
dfd context feature-id --owner "Alice" --branch "fix/alice-123" --revision "commit-integrato" --issue "issue-123" --pull-request "pr-123"
dfd decide feature-id --decision approved --reviewer "Bob" --role reviewer --note "Review PR corrente" --reference "pr-123" --file src/flusso.rs --file tests/flusso.rs --human-confirmed
```

context è facoltativo, scrive collaboration.json della feature o il campo collaboration del record rapido. Campi: schema_version, owner, branch, revision, issue, pull_request e integration (null o oggetto). Aggiornare la revisione non modifica la specifica approvata, ma le prove e le review sul cambiamento devono riferirsi alla revisione corrente. decide accetta reference opzionale e file ripetibili; registra reference/revision e snapshot dei file esaminati, riusando la PR come fonte della decisione senza richiedere un’approvazione equivalente aggiuntiva. Owner e reviewer sono dichiarazioni, non identità autenticate.

In light/full, la policy team è valutata prima di pre-release e della review di release. independent_review richiede reviewer diverso dall’owner, PR e revisione corrente e snapshot che copra tutti i file di evidence.json. integrated_checks_required richiede integration con revision uguale al contesto, files attuali che coprano i file verificati e checks di tipo suite/ci con esiti, date e log validi; kind ci se la policy lifecycle richiede CI. Esempio di struttura, con valori da sostituire con prove reali:

```json
{"revision":"commit-integrato","files":[{"path":"src/flusso.rs","sha256":"<hash>"}],"checks":[{"kind":"suite","task":null,"command":"test versione integrata","executed_at":"<data ISO 8601>","exit_code":0,"log":{"path":"proof/integration.log","sha256":"<hash>"}}]}
```

La CLI non interroga Git/GitHub, non autentica le revisioni dichiarate e non certifica che una suite copra tutte le interazioni: la review semantica controlla provenienza e adeguatezza. Un lock coordina solo la stessa cartella locale; Git coordina cloni e conflitti, senza un registro centrale modificato da ogni intervento.

## Fingerprint selettivi e compatibilità

Le nuove feature usano selective_review true. Specifica, design, rischio, criteri presenti nel design (statement del catalogo e testo di `dod.md` che li cita), guardrail del dominio/comuni, lifecycle e contesto di adozione greenfield/brownfield restano dipendenze del design. Per ogni criterio selezionato contano le unità di `dod.md` che ne citano l’ID, lette con un parser CommonMark (`pulldown-cmark`, tabelle comprese): voce di elenco con il suo contenuto e le sotto-voci, paragrafo fuori da un elenco (diviso a ogni riga che inizia con un ID), riga di tabella, titolo ATX o setext, anche in un blockquote, e sezione di un titolo che cita un criterio fino al titolo successivo di livello pari o superiore; gli spazi sono normalizzati. Ogni criterio selezionato deve avere un’unità di definizione propria con almeno quattro parole di almeno tre lettere (esclusi ID e caselle): voce o paragrafo che inizia con l’ID, riga di tabella con l’ID nella prima cella o sezione sotto un titolo che lo cita. Fail-closed: senza definizione propria, se `dod.md` contiene HTML se l’ID compare fuori da ogni unità (per esempio in un blocco di codice), se le sue occorrenze nel sorgente e nel testo reso differiscono (entità, escape, enfasi dentro l’ID) o se il file contiene caratteri invisibili o trattini Unicode attaccati a un prefisso di ID, diventa dipendenza l’intero `dod.md`. Gli omoglifi restano fuori portata. Gli ID si confrontano in modo esatto. Un blocco che cita più criteri, come un indice, li lega tutti. Modificare la DoD di un criterio selezionato rende la review da riconfermare; criteri non selezionati e cambi di soli spazi no. Le review selettive approvate con una CLI precedente diventano `stale-review` una volta e vanno riconfermate. Testi di processo, template, adozione dettagliata, criteri baseline non citati e registrazione di altri domini non invalidano automaticamente quel design. Ogni prescrizione normativa deve stare nel catalogo, nel testo di `dod.md` dei criteri o nei guardrail/policy fingerprintati, non solo nella documentazione descrittiva. L’aggiunta di un criterio changes non valutato blocca comunque il design.

Le feature preesistenti senza campo selective_review mantengono false e i vecchi fingerprint. Per creare una nuova feature con compatibilità conservativa usare --legacy-review; non migrare manualmente decisioni esistenti. I file di review, codice e integrazione rimangono vincolati ai rispettivi snapshot: selettività non significa accettare evidenze obsolete. I nuovi comandi e formati richiedono la CLI aggiornata.

## Lingua del progetto

`dfd --lang en init ...` seleziona e memorizza l’inglese; le lingue sono `it` e `en`. `dfd --lang en install --harness codex` memorizza la scelta durante l’aggiornamento delle risorse gestite. `dfd language it` o `dfd language en` cambia preferenza e risorse con l’adapter già installato. Il file `.dfd/language.json` contiene `{"schema_version":1,"language":"en"}`; l’assenza mantiene l’italiano. Preferenze non valide causano un errore esplicito.

Negli altri comandi `--lang` è un override per la sola invocazione. Help, messaggi della CLI e nuovi artefatti usano la lingua scelta; comandi, chiavi, enum, ID, exit code e testo utente restano invariati. Il cambio lingua preserva documenti di dominio/feature e template locali già presenti, anche nella lingua originale. Per cambiare i template di un dominio esistente rivederli esplicitamente; i nuovi domini usano la nuova lingua. I conflitti sono verificati prima di aggiornare risorse/preferenza. L’atomicità resta per singolo file.
