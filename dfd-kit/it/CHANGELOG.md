<!-- dfd-language --> [English](../CHANGELOG.md) | [Italiano](CHANGELOG.md)

# Changelog

Tutte le modifiche rilevanti di DFD Kit. Il formato segue [Keep a Changelog](https://keepachangelog.com/it/1.1.0/) e le versioni seguono il [versionamento semantico](https://semver.org/lang/it/). Ogni versione è pubblicata come [release GitHub](https://github.com/MartoEporedia/dfd-framework/releases) con i binari e i checksum.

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
