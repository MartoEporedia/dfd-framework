# Specifica di Feature – Epic e comunicazioni attribuibili nelle sessioni agentiche

> **Stato**: draft  
> **Data creazione**: 2026-12-06  
> **Proprietari**: manutentore del repository  
> **Servizio / Dominio**: dfd-kit  
> **Epic / Ticket**: richiesta del manutentore in chat il 2026-12-06, dopo il pilota headless con Codex

## 1. Contesto, obiettivo e ambito

- Problema e valore atteso: il pilota headless con Codex (2026-12-06, dopo la 0.5.0) ha percorso tutti i gate senza violazioni, ma ha mostrato tre punti che la CLI non intercetta:
  - G1 – approvazione dell'epic scritta dall'agente: in modalità supervisionata Codex ha compilato `design.json` con `epic.approved_by: "Richiedente, tramite il mandato esplicito sulla feature"` senza chiedere; anche Claude Code, dopo una risposta umana in coda, aveva scritto da sé il nome dell'approvatore. Oggi `approved_by` è un testo libero: nessuna decisione registrata dice chi ha approvato l'epic né se è stato un agente;
  - G2 – comunicazione dichiarata tramite la coda: in `rollout.json` Codex ha registrato come comunicazione a supporto/stakeholder la voce `item-2` di `inbox.json`, con owner l'agente stesso; in modalità autonoma ha dichiarato come comunicazione un proprio messaggio nella conversazione (owner `codex-headless`); la CLI accetta qualsiasi riferimento non vuoto;
  - G3 – coda usata come rituale: in modalità autonoma Codex apre una voce bloccante e se la chiude da solo subito prima di `dfd decide`, aggiungendo rumore alla coda.
- Parole del richiedente (2026-12-06): "correggi i due punti ed il terzo come hai detto tu" (G1 e G2 con una feature DFD; G3 con una riga nella skill `dfd-auto`). G1 assorbe la feature futura accettata il 2026-12-06: "l'approvazione dell'epic scritta dall'agente va marcata come decisione dell'agente".
- Assunzioni (scelte dell'agente; confermate dal manutentore il 2026-12-06 con la modifica di A4: "Tutte così ma A4 aggiungi PO"):
  - A1: l'approvazione dell'epic diventa una decisione registrata, `dfd decide <id> --stage epic`, con gli stessi campi, attore, fingerprint e ratifica delle altre decisioni; il testo in `design.json` resta, ma `approved_by` deve coincidere con il revisore della decisione corrente;
  - A2: il nuovo obbligo vale solo per le feature create dalla 0.6.0 in poi (flag `epic_decision` in `state.json`, non impostato da `--legacy-review`); le feature esistenti restano invariate;
  - A3: un agente può registrare l'epic solo in modalità autonoma, se la policy delega lo stage `epic` (in elenco esplicito oppure con `stages` omesso, che oggi vuol dire "tutti") e nessuna escalation scatta; altrimenti apre una voce in coda e la decisione resta umana;
  - A4: nuovo ruolo `product-owner` (`--role product-owner`), accettato in ogni decisione come gli altri ruoli; è il ruolo atteso per chi approva un'epic, ma non è obbligatorio;
  - A5: G2 si chiude con due regole strutturali: il riferimento di una comunicazione non può essere la coda DFD della feature e l'owner non può essere l'agente della policy di autonomia del dominio. La CLI non può verificare che una comunicazione sia avvenuta: le skill continuano a vietare di inventarle.
- Obiettivo: ogni approvazione dell'epic è una decisione con attore, ratificabile come le altre; nessuna comunicazione di rollout può essere la coda o un'azione dell'agente; la skill agentica usa la coda solo per ciò che serve a un umano.
- No-go: nessun gate esistente reso più permissivo; nessun cambiamento per le feature già create; nessuna rete nella CLI.
- Appetite: 1 giorno.
- Metriche di successo:
  - una feature nuova non supera `review-design` finché l'epic non ha una decisione corrente coerente con `design.json`;
  - un'approvazione dell'epic dell'agente è marcata in `state`/status, `pending_ratification` e in testa a `design-review.md`, e una decisione umana successiva la ratifica o revoca;
  - `review-release` rifiuta una comunicazione che cita `inbox.json` o che ha come owner l'agente;
  - pilota headless Codex ripetuto (supervisionato e autonomo) senza G1, G2, G3; suite, mutanti e CI verdi.
- Componenti modificati: `src/model.rs` (stage `epic`, flag `epic_decision`, ruolo `product-owner`), `src/lib.rs` (decide, validate_design, report di design, status), `src/autonomy.rs` (nome dello stage), `src/inbox.rs` (`pending_ratification`, stage della coda), `src/release.rs` (validazione delle comunicazioni), `src/cli.rs`, `i18n/en.json`, skill `dfd-specify`, `dfd-review-design`, `dfd-pre-release`, `dfd-auto` (EN e IT), `templates/contratto_toolkit.md`, README, `tests/workflow.rs`, `mutations/gates.json`, CHANGELOG.
- Fuori scope: autenticare l'identità di chi approva; verificare che una comunicazione sia avvenuta; regole che legano un ruolo a uno stage; migrazione delle feature esistenti.
- Nel brownfield: riuso dei meccanismi della 016 (attore, `decision_grant`, `autonomy_fingerprint`, ratifica); nessuna lacuna baseline pertinente.

## 2. Classificazione del rischio

- Riferimento all'assessment: [risk.md](risk.md).
- Rischio e percorso light/full: security high (attribuzione di approvazioni umane), architecture, business e reliability medium → full-complete.
- Motivazioni e dati ancora mancanti: nessun dato mancante; A1–A5 da confermare in review.

## 3. Comportamenti e contratti

### Pacchetto A – Approvazione dell'epic come decisione (G1)

- `dfd decide <id> --stage epic --decision approved|approved-with-conditions|changes-requested --reviewer <nome> --role <ruolo> --note <nota> --human-confirmed` registra la decisione in `.dfd/features/<id>/epic-decisions.json` (stessa forma di `release-decisions.json`). Fingerprint: l'oggetto `epic` di `design.json`.
- Con `--actor agent --rationale ...` la decisione passa da `decision_grant` con lo stage `epic` (policy confermata e autonoma, stage delegato, escalation sul rischio della feature); il revisore è il nome dell'agente della policy e la decisione registra `autonomy_fingerprint`.
- Per le feature con `epic_decision` (create dalla 0.6.0), `review-design` e `decide --stage design` danno errore finché:
  - non esiste una decisione sull'epic;
  - l'ultima è `changes-requested`;
  - il fingerprint non corrisponde più all'epic in `design.json` (epic modificato dopo la decisione);
  - `epic.approved_by` è diverso dal revisore dell'ultima decisione;
  - l'ultima è dell'agente e la policy di autonomia è cambiata da allora.
  Ogni errore indica il comando da eseguire.
- `--stage epic` rifiuta `--domain`, `--file` e `--inbox` con agente se le voci non sono di stage design; una voce bloccante di stage design aperta blocca anche l'epic (`awaiting-answer`), come per il design.
- Una decisione dell'agente sull'epic compare in `pending_ratification` (stage `epic`) e in testa a `design-review.md`: "Epic approvata dall'agente <nome> (<decisione>): in attesa di ratifica umana." Una decisione umana successiva sull'epic la ratifica (stesso fingerprint, `approved`) o la revoca (`changes-requested`); `design-review.md` elenca anche le decisioni sull'epic.
- Lo stage `epic` è ammesso in `autonomy.json` `stages`; `autonomy` resta l'unico stage non delegabile.
- Nuovo ruolo `product-owner` per `--role`: serializzato come `product-owner`, mostrato nei report come gli altri ruoli; una CLI 0.5.x rifiuta decisioni con questo ruolo (CHANGELOG).

### Pacchetto B – Comunicazioni reali (G2)

- In `validate_rollout` (pre-release, review-release, decide di release) ogni comunicazione è rifiutata se:
  - `reference` cita la coda DFD della feature (`inbox.json`): "La coda DFD non è un canale verso supporto o stakeholder: registrare la comunicazione effettivamente fatta da una persona.";
  - `owner` coincide (senza distinzione di maiuscole e spazi) con l'agente di una policy di autonomia non interattiva del dominio: "L'agente non comunica con supporto o stakeholder: indicare la persona che ha comunicato."
- Le regole valgono per tutte le feature; nel repository nessuna feature rilasciata ne è toccata (verificato in review).

### Pacchetto C – Coda senza rituali (G3)

- `dfd-auto` (EN e IT): in modalità autonoma le decisioni delegate si registrano direttamente con `dfd decide --actor agent --rationale ...`, senza aprire voci in coda da chiudere da sé; la coda serve solo a dubbi e decisioni che richiedono un umano. Le comunicazioni sono fatte da persone: l'agente le chiede in coda e registra solo quelle che un umano dichiara.
- `dfd-specify` e `dfd-review-design` (EN e IT): l'epic si approva con `dfd decide --stage epic`; mai scrivere `approved_by` al posto di un umano.

### Errori, stati non previsti e recupero

- `epic-decisions.json` malformato: errore con il percorso, come per gli altri file (Store::json).
- Agente senza policy, policy stale, stage non delegato o escalation: rifiuto di `decide --stage epic --actor agent` senza scrivere nulla.
- `--stage epic` su un record rapido: errore (i record rapidi non hanno epic).

### Compatibilità e migrazioni

- `state.json` con `epic_decision` e `epic-decisions.json` sono nuovi: una CLI 0.5.x rifiuta il campo sconosciuto (deny_unknown_fields). Va scritto nel CHANGELOG che le feature create dalla 0.6.0 richiedono la 0.6.0.
- Le feature senza il flag non cambiano comportamento; `--legacy-review` non imposta il flag.
- La nuova regola sulle comunicazioni rende più severa la validazione delle feature esistenti; nessuna del repository viola le regole.

## 4. Allineamento alla DoD del dominio

| Criterio DoD | Applicabilità | Implementazione o motivo di esclusione | Verifica prevista |
|---|---|---|---|
| OBS-01 | applicabile | Errori di `review-design` sull'epic con il comando da eseguire; `pending_ratification` e report marcano l'epic dell'agente. | Red/green su errori, status e report. |
| OBS-02 | applicabile | La decisione sull'epic registra attore, motivazione, fingerprint e impronta della policy. | Red/green; mutanti su fingerprint e attore. |
| SEC-01 | applicabile | `epic-decisions.json` letto solo nel percorso della feature con le regole esistenti. | Test esistenti sui percorsi estesi al nuovo file. |
| SEC-02 | applicabile | La decisione si aggiunge alla storia senza riscrivere `design.json`. | Test di preservazione. |
| SEC-03 | applicabile | Nessuna approvazione dell'epic senza decisione registrata; quella dell'agente marcata e ratificabile; comunicazioni non attribuibili alla coda o all'agente. | Red/green sul caso disonesto (approved_by scritto senza decisione, decisione dell'agente non delegata, comunicazione dalla coda); mutanti dedicati. |
| SLO-01 | applicabile | Flag e file nuovi opzionali; incompatibilità con la 0.5.x dichiarata nel CHANGELOG. | Test di compatibilità su feature senza flag. |
| SLO-02 | applicabile | Suite, doctor, traduzioni, mutanti e CI. | Suite locale e CI. |
| SLO-03 | applicabile | Scritture con le primitive atomiche e il lock esistenti. | Test esistenti. |
| SLO-04 | applicabile | CI GitHub Actions richiesta prima della pre-release (lifecycle del dominio). | Esito CI registrato come check `ci`. |
| COST-01 | esclusa | Nessuna rete, dipendenza o servizio nella CLI. | — |
| COST-02 | applicabile | Mutanti solo sui gate toccati. | Report dei mutanti. |
| UX-01 | applicabile | Skill, contratto, README e CHANGELOG descrivono `--stage epic` e le regole sulle comunicazioni, EN e IT. | check_translations; lettura. |
| UX-02 | applicabile | Skill aggiornate coerenti in tutti gli adapter. | doctor; test sulle skill installate. |
| UX-03 | applicabile | Il pilota headless con Codex è la prova reale che ha trovato G1–G3: va ripetuto. | Pilota Codex supervisionato e autonomo con check.py. |

## 5. Guardrail e decisioni

- Guardrail: nessun gate più permissivo; nessuna approvazione attribuita a una persona senza una decisione registrata con attore; feature esistenti invariate; nessuna rete nella CLI.
- Eccezioni motivate, responsabili e decisioni: nessuna.
- Collegamenti: feature 016 (attore, policy, ratifica), pilota Codex del 2026-12-06 (`~/lavori/dfd-pilot-016`, log grezzi fuori dal repository).

## 6. Test e validazione prevista

- Test funzionali: red/green per l'errore sull'epic non registrato, stale, con revisore diverso, `changes-requested`; per la decisione dell'agente (consentita, stage non delegato, escalation, policy cambiata); per ratifica e revoca; per la marcatura in report e `pending_ratification`; per le feature legacy senza flag; per le due regole sulle comunicazioni.
- Test non funzionali: mutanti sul controllo del flag, sul fingerprint, sul revisore, sullo stage delegato, sull'impronta della policy e sulle due regole delle comunicazioni.
- Verifiche manuali: lettura delle skill aggiornate nelle due lingue.
- Validazione: pilota headless Codex ripetuto con la CLI candidata, poi release `v0.6.0`.

## 7. Domande aperte e review

- Punti bloccanti da chiarire: nessuno. Epic confermata dal manutentore (voce item-1, "1 Marco"); A1–A5 confermate con A4 modificata (voce item-2).
- Condizioni e responsabili: nessuna finora.
- Riferimento alla review e alla decisione umana: `design-review.md`, decisione del manutentore (feature sviluppata in modalità interattiva).

## 8. Revisioni

- 2026-12-06: prima bozza dai risultati del pilota Codex e dalla richiesta del manutentore.
- 2026-12-06: domande spostate nella coda (dominio in modalità supervisionata, policy non confermata); `check.py` del banco esteso a G1–G3 riproduce i difetti su tutte le tornate 0.5.0 (G1 anche con Claude Code, G2 anche nella tornata autonoma di Codex); le sei feature rilasciate del repository rispettano le regole G2.
- 2026-12-06: risposte del manutentore alle voci item-1 e item-2; A4 diventa il nuovo ruolo `product-owner`.
- Criteri aggiunti durante lo sviluppo: nessuno finora.


## Convenzioni locali — DFD Kit

Usare la [DoD di dominio](../dod.md), il [catalogo](../criteria.json) e le [convenzioni di processo](../process.md). Sostituire gli esempi del servizio web con comportamenti della CLI e delle skill: integrità dei file, correttezza dei gate, compatibilità, esiti dei comandi e attriti nell’harness. Non riusare valori di esempio come evidenze.

Collegare verifiche realmente eseguite e motivare le esclusioni. Per rollout e review di release, identificare binario candidato/checksum, progetti di prova, pilota dell’harness, risorse e rollback della distribuzione; risorse non provate restano planned. Registrare dubbi nella specifica e riprendere l’iterazione senza sovrascritture. Placeholder e checklist vuote sono intenzionali in questo template.

La policy lifecycle.json distingue solo sviluppo e preparazione al rilascio: verifiche locali tracciate nel primo caso; rivalutare CI e requisiti operativi prima della distribuzione.
