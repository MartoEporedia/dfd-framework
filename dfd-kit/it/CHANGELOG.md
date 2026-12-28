<!-- dfd-language --> [English](../CHANGELOG.md) | [Italiano](CHANGELOG.md)

# Changelog

Tutte le modifiche rilevanti di DFD Kit. Il formato segue [Keep a Changelog](https://keepachangelog.com/it/1.1.0/) e le versioni seguono il [versionamento semantico](https://semver.org/lang/it/). Ogni versione è pubblicata come [release GitHub](https://github.com/MartoEporedia/dfd-framework/releases) con i binari e i checksum.

## [0.8.0] - 2026-12-28

### Modificato

- Release di manutenzione da `main`: nessuna modifica funzionale rispetto alla 0.7.0. La versione del pacchetto è 0.8.0 per allineare il canale di distribuzione GitHub alla linea di release corrente; formati e comportamento del progetto sono identici alla 0.7.0.

## [0.7.0] - 2026-12-24

### Aggiunto

- Test dei criteri (feature 018): i criteri applicabili possono dichiarare `criteria[].tests`, gli identificatori dei test che li verificano. Il campo entra nel fingerprint del criterio. `status` e `verify` espongono `development.coverage`, una matrice criterio → test → log del green (ok, missing, no-green, manual), riportata anche in development-review.md e release-review.md.

### Modificato

- Le feature create da questa versione (`criterion_tests` in state.json) devono dichiarare i test di ogni criterio applicabile, o giustificare la verifica senza test automatici, prima della review di design; in sviluppo un test dichiarato assente dai log del green dei task che coprono il suo criterio blocca il gate. Le feature esistenti ricevono solo avvisi, con gate ed exit code invariati.
- Nota di upgrade: feature con `criterion_tests` e design con `criteria[].tests` sono rifiutati dalle CLI 0.6.x.

## [0.6.0] - 2026-12-07

### Aggiunto

- Approvazione dell'epic come decisione registrata (feature 017): `dfd decide <id> --stage epic` scrive `.dfd/features/<id>/epic-decisions.json` con attore, fingerprint dell'epic e ratifica. Le feature create da questa versione richiedono una decisione attuale sull'epic prima del gate di design; l'agente può registrarla solo in modalità autonoma con lo stage `epic` delegato, marcata e in attesa di ratifica in testa a design-review.md.
- Ruolo `product-owner` per `--role`.

### Modificato

- Le comunicazioni di rollout che citano la coda DFD (`inbox.json`) o hanno come owner l'agente di una policy di autonomia non interattiva sono rifiutate.
- dfd-auto: le decisioni delegate si registrano direttamente, senza aprire voci in coda solo per risponderle; dfd-specify, dfd-review-design, dfd-pre-release e dfd-auto non scrivono mai `epic.approved_by` o comunicazioni al posto di una persona.
- Nota di aggiornamento: le feature create da questa versione (`epic_decision` in state.json), le decisioni sull'epic e il ruolo `product-owner` sono rifiutati dalle CLI 0.5.x. Le feature esistenti mantengono il controllo precedente sull'epic.

## [0.5.0] - 2026-12-06

### Aggiunto

- Modalità agentica (feature 016): un dominio può dichiarare `.dfd/domains/<dominio>/autonomy.json` con modalità interactive, supervised o autonomous. `supervised` porta dubbi e decisioni umane nella coda `.dfd/features/<id>/inbox.json`; `autonomous` consente inoltre a un agente di registrare decisioni di setup, design e release marcate `actor: "agent"`, con motivazione, impronta della policy e voci collegate.
- Comandi della coda: `dfd ask` aggiunge un dubbio o una richiesta di decisione senza sovrascrivere le voci esistenti né duplicare quelle identiche ancora aperte; `dfd inbox [<id>]` elenca le voci aperte, bloccanti per prime, ed esce con 2 finché una voce bloccante è aperta; `dfd answer` registra una risposta umana (`--human-confirmed`) o dell'agente (`--actor agent --rationale`). Una voce bloccante rende status e review `awaiting-answer`.
- `dfd decide --actor agent` (alternativo a `--human-confirmed`) è ammesso solo con policy autonoma confermata, stage delegato, motivazione non vuota e nessuna escalation corrispondente; lo stage `autonomy` non è mai delegabile e si conferma con una decisione umana `dfd decide --stage autonomy --domain <dominio> --human-confirmed`.
- `status` e `inbox` espongono `autonomy`, `awaiting` e `pending_ratification`; i report di design, sviluppo e release indicano l'attore di ogni decisione; una release la cui ultima decisione è dell'agente (approvata, con o senza condizioni) è dichiarata in testa alla review di release e nelle release notes generate, in inglese e in italiano, in attesa di ratifica. Una ratifica umana identica alla decisione di design dell'agente (stessa impronta, verdetto e condizioni) non invalida la preparazione al rilascio. Le decisioni dell'agente non soddisfano mai `independent_review`.

### Modificato

- Nota di aggiornamento: le decisioni con `actor` sono rifiutate dalle CLI precedenti (`deny_unknown_fields`); i progetti con decisioni dell'agente richiedono la 0.5.0. Un cambio della policy invalida le decisioni dell'agente, comprese le conferme della Fase 0, tramite `autonomy_fingerprint`; le decisioni umane restano valide e il dominio torna `supervised`. I domini senza `autonomy.json` mantengono il comportamento interattivo.
- Un file JSON del progetto con un errore di sintassi ora è nominato nell'errore (`JSON non valido in <percorso>`), come i file con struttura errata; il file non viene mai riscritto.

## [0.4.0] - 2026-12-05

### Aggiunto

- `dfd exec --kind ci` registra un check ci con log e snapshot come gli altri tipi. Il comando deve attendere e scaricare un run CI reale della revisione corrente (per esempio `gh run watch RUN --exit-status && gh run view RUN --log`): l'esito è il suo exit code e la CLI continua a non contattare la rete. Un check ci registrato prima di un green continua a non soddisfare il gate.
- `epic.approved_at` accetta anche `YYYY-MM-DD`, inteso come inizio di quel giorno in UTC: la data di oggi è valida, un giorno futuro no. Le date complete restano valide.
- `setup` (e la sezione setup di `status`) aggiunge l'elenco `warnings`; senza `lifecycle.json` nomina la policy di default applicata (release-preparation, CI richiesta prima della pre-release) e il file da creare.
- Task senza red: un criterio del design può dichiarare `"regression": false` e un task del piano che copre solo criteri di questo tipo può dichiarare `"regression": false` con `regression_justification`; si verifica con green e suite finale senza red, e la motivazione compare nelle review di sviluppo e di release. Un task senza la dichiarazione nel design o senza motivazione è un errore strutturale.

### Modificato

- Nota di aggiornamento: la Fase 0 di un dominio creato con questa versione richiede una conferma umana, `dfd decide --stage setup --domain <dominio> ... --human-confirmed`, prima della review di design: fino ad allora `setup` risponde `awaiting-human-review` (exit 0) e `stale-review` quando DoD, catalogo, guardrail, processo o lifecycle cambiano dopo. I domini creati da versioni precedenti continuano a funzionare con un avviso. I progetti nuovi scrivono `setup_review` in `.dfd/config.json`, che le CLI 0.3.x rifiutano.
- Nota di aggiornamento: i lockfile accanto ai manifest dichiarati tra i suite_entrypoints (package.json, Cargo.toml, pyproject.toml, composer.json, Gemfile, go.mod) entrano ora nel fingerprint di design. Le feature di questi domini approvate con una versione precedente diventano `stale-review` una volta dopo l'aggiornamento: rivedere i lockfile elencati e riconfermare con `dfd decide`. I progetti senza lockfile accanto ai manifest non cambiano.
- Quando un criterio cambia dopo il green di un task che ha un red valido, `verify` e `status` chiedono di rieseguire il green invece di "nuovi red/green"; un nuovo red serve solo se il criterio chiede un comportamento nuovo. Senza red valido il messaggio non cambia. Il gate non cambia: ha sempre richiesto solo un green dopo il cambiamento.
- I file sotto source_roots assenti da evidence.files producono un solo avviso riassuntivo (numero e primi dieci percorsi) invece di un avviso per file; l'elenco completo è nel nuovo campo `development.undeclared_files`.

## [0.3.1] - 2026-11-19

### Corretto

- `review-design` non tratta più `TODO`, `YYYY-MM-DD` o `[Nome Feature]` come segnaposto da completare quando compaiono tra virgolette doppie, in codice inline o in blocchi di codice della specifica, così le parole del richiedente si possono citare alla lettera. I segnaposto nel testo libero continuano a bloccare la review.

## [0.3.0] - 2026-11-18

### Aggiunto

- Stati non previsti e qualità della specifica nel kit: le copie del kit di fondamenta, processo e cinque template adottano la revisione del framework (stati non previsti, vincoli per tipo di cambiamento, criteri aggiunti durante lo sviluppo, verifiche osservabili); il template di specifica del kit aggiunge parole del richiedente, assunzioni, appetite, no-go, comportamento esteso e stati non previsti; `dfd-specify`, `dfd-implement`, `dfd-review-design` e `dfd-verify` li applicano. I template dei domini esistenti non vengono riscritti.

### Modificato

- **Incompatibile:** l'inglese è la lingua principale. I documenti inglesi stanno nei percorsi originali e quelli italiani in `it/` e `dfd-kit/it/`; la CLI usa l'inglese quando manca `.dfd/language.json`, e `init`/`install` salvano questo default se non esiste una preferenza. Per restare in italiano in un progetto esistente eseguire `dfd language it`. Le note di release mostrano prima l'inglese.

## [0.2.0] - 2026-11-12

### Aggiunto

- `criteria[].acceptance` in `design.json`: ogni criterio applicabile dichiara i suoi file di casi di accettazione (test come dati). I file entrano nel fingerprint di design, così un caso cambiato manda in `stale-review` la sola feature che lo dichiara e `changes` lo nomina, e nel fingerprint del criterio, così con `source_roots` servono nuovi red/green (#15).
- `acceptance_roots` in `lifecycle.json`: avviso per i file di casi che nessun criterio del dominio dichiara (#15).

### Modificato

- Contratto e skill `dfd-setup`, `dfd-specify`, `dfd-review-design`, `dfd-implement` descrivono i casi di accettazione (#15).

## [0.1.0] - 2026-11-12

Prima release pubblicata.

### Aggiunto

- Framework DFD in italiano e inglese e CLI `dfd` con dodici skill per gli adapter Claude Code, OpenCode, Copilot e Codex: Fase 0 di dominio, rischio e percorso rapido/light/full, specifica iterativa, review di design, piano TDD, evidenze, pre-release, rollout e review di release (#1).
- Collaborazione di team facoltativa con policy esplicita (#1).
- Prompt di installazione con un agente in qualunque harness (#2).
- `status` espone `effective_phase` e `blocking` (#8).
- Con `stale-review`, `changes` elenca ciò che è cambiato dopo l'ultima decisione: ogni decisione salva lo snapshot degli input del fingerprint (#11).
- `log_markers` in `lifecycle.json`: avvisi per marcatori come `FAILED` o `skipped` nei log di check verdi (#12).
- `suite_entrypoints` in `lifecycle.json`: gli script della suite entrano nel fingerprint di design (#12).
- `source_roots` e `source_excludes` in `lifecycle.json`: la suite finale resta legata ai file su cui è stata eseguita (#13).
- Fingerprint di design per criterio: un criterio cambiato dopo il green richiede nuovi red/green (#13).
- Comando `dfd exec`, che esegue un comando del progetto senza shell e registra il check con log e snapshot (#13).
- CI GitHub Actions attiva e workflow di release al push di un tag `v*`: binari per Linux x86_64 (musl), macOS arm64 e x86_64, Windows x86_64, `SHA256SUMS` e note prese da questo changelog.
- Mutation test curati per i gate.

### Modificato

- `status` esce con codice 2 quando un gate mostrato è bloccato (#8).
- Le review selettive includono il testo di `dod.md` dei criteri selezionati (#9), letto con un parser CommonMark (#10).
- Il dominio `dfd-kit` passa da `development-only` a `release-preparation` con CI richiesta.
- Il prompt di installazione scarica il binario dalla release invece di cercarlo in `dfd-kit/dist/`, che non è nel repository.
- README e CONTRIBUTING descrivono segnali di `status`, `dfd exec` e mutanti (#14).

### Corretto

- `verify` non riporta più indietro le fasi `pre-release` e `release-reviewed` quando riesce (#8).
- Modifiche al testo DoD dei criteri selezionati non passavano inosservate nelle review selettive (#9, #10).
