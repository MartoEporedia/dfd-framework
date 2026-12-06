# Specifica di Feature – Modalità agentica: coda di domande e decisioni autonome dell'agente

> **Stato**: draft  
> **Data creazione**: 2026-12-05  
> **Proprietari**: manutentore del repository  
> **Servizio / Dominio**: dfd-kit  
> **Epic / Ticket**: richiesta del manutentore in chat il 2026-12-05, con le scelte date alle tre domande che seguono

## 1. Contesto, obiettivo e ambito

- Problema e valore atteso: oggi un agente che segue DFD si ferma a ogni gate e a ogni dubbio nella conversazione, e nessuna decisione può essere registrata se non dichiarata da un umano (`dfd decide --human-confirmed`, skill che vietano l'auto-approvazione). Questo impedisce di usare DFD con agenti headless o di lunga durata (`claude -p`, `codex exec`, sessioni cloud) e costringe l'utente a restare in chat anche per passaggi che non richiedono il suo giudizio.
- Parole del richiedente (2026-12-05): "Vorrei fare in modo che dfd si possa usare anche in modalità full agentica mantenendo gli stessi gate. All'utente devono arrivare solo richieste legate a dubbi o decisioni da prendere, ma anche una modalità in cui il sistema prende decisioni da solo".
- Scelte del manutentore (2026-12-05, risposte a domande con opzioni):
  - Q1 autonomia: "Tutto, release inclusa" — l'agente approva design e release; l'utente riceve un riepilogo e può ratificare o revocare dopo; le decisioni restano marcate come dell'agente;
  - Q2 canale: "Coda nel repo" — domande e decisioni in un file versionato per feature, con un comando per leggerle e rispondere; l'agente si ferma solo su quelle bloccanti;
  - Q3 collocazione: "Feature 016 dopo la 015" — branch da `feat/015-pilot-gaps`, la modalità copre anche lo stage `setup` introdotto da G8.
- Assunzioni (scelte dell'agente, confermate dal manutentore il 2026-12-05):
  - A1: l'unica decisione non delegabile è attivare, cambiare o disattivare la modalità autonoma: deve essere una decisione umana dichiarata, altrimenti l'agente potrebbe concedersi l'autonomia da solo;
  - A2: "gli stessi gate" significa che controlli strutturali, fingerprint, evidenze reali (red/green, suite, CI), cronologia TDD, condizioni e invalidazioni restano identici; cambia solo chi può registrare la decisione richiesta dal gate e con quale traccia;
  - A3: le soglie di escalation (per esempio "chiedi comunque se security è high") sono opzionali e vuote per default, coerentemente con Q1;
  - A4: i record rapidi (`quick`) restano fuori dalla prima versione: il percorso individuale non richiede decisioni, e `independent_review` di team resta umana.
- Obiettivo: permettere a un agente di percorrere tutto il ciclo DFD senza fermarsi in chat, portando all'utente solo dubbi e decisioni tramite una coda nel repository, e, se l'utente lo abilita, di prendere da solo le decisioni dei gate, sempre distinguibili da quelle umane e ratificabili.
- No-go:
  - nessun gate strutturale o di evidenza reso più permissivo: un agente autonomo non può produrre evidenze che oggi la CLI rifiuterebbe;
  - nessuna decisione dell'agente presentata o conteggiata come umana (campo, report, status e release notes la marcano);
  - nessuna attivazione dell'autonomia senza decisione umana dichiarata;
  - nessuna rete o servizio AI nella CLI: l'orchestrazione vive nell'harness e nelle skill;
  - nessun cambiamento di comportamento per i domini senza `autonomy.json` (modalità interattiva di oggi).
- Appetite: 4 giorni; se non bastano, si rilascia prima la modalità supervisionata (pacchetto A) e l'autonomia (pacchetto B) passa a un'altra feature.
- Metriche di successo:
  - un pilota headless (feature reale su un progetto di prova, harness Claude Code in `-p`) arriva da `feature` a `review-release` in modalità supervisionata fermandosi solo sulle voci bloccanti della coda;
  - lo stesso pilota in modalità autonoma arriva a `release` approvata senza interventi, con ogni decisione marcata `agent` in `state.json`, `status`, report di review e release notes;
  - nessuna evidenza scritta a mano; i mutanti sui nuovi gate sono tutti uccisi;
  - suite, doctor, traduzioni e CI verdi.
- Componenti modificati: `src/model.rs` (attore della decisione, policy di autonomia, coda), `src/cli.rs` (comandi `ask`, `inbox`, `answer`, opzioni di `decide`), `src/lib.rs` e `src/release.rs` (gate che leggono l'attore e la policy), `src/development.rs` (messaggi e prossimo passo), `src/i18n.rs` e `i18n/en.json`, `templates/contratto_toolkit.md`, nuova skill `dfd-auto` e skill `dfd-specify`, `dfd-review-design`, `dfd-review-release`, `dfd-setup`, `dfd-status` (EN e IT), documenti del framework `fondamenta.md`, `raci.md`, `processo-e2e.md` (EN e IT), DoD del dominio (testo di SEC-03), `tests/workflow.rs`, `mutations/gates.json`, CHANGELOG.
- Fuori scope: notifiche esterne (Telegram, email); autenticazione dell'identità umana o dell'agente (resta dichiarata, come oggi); un orchestratore nella CLI; record rapidi (A4); avvio dell'agente da parte della CLI.
- Nel brownfield: i domini esistenti restano interattivi finché il manutentore non crea e conferma `autonomy.json`; le decisioni già registrate non cambiano significato (attore implicito `human`).

## 2. Classificazione del rischio

- Riferimento all'assessment: [risk.md](risk.md).
- Rischio e percorso light/full: security e reliability high (l'agente approva il proprio lavoro, release inclusa; tutti i gate di decisione toccati), architecture e business medium → full-complete.
- Motivazioni e dati ancora mancanti: cambia un principio del framework ("solo un umano approva"); A1–A4 e il nuovo testo di SEC-03 sono confermati (§7).

## 3. Comportamenti e contratti

### Tre modalità per dominio

La modalità si dichiara in `.dfd/domains/<dominio>/autonomy.json` (schema_version 1). Senza il file vale `interactive`.

| Modalità | Domande e dubbi | Decisioni dei gate (setup, design, release) |
|---|---|---|
| `interactive` (oggi) | in chat | solo umane |
| `supervised` | nella coda; l'agente prosegue sul lavoro indipendente e si ferma solo sulle voci bloccanti | solo umane, richieste tramite la coda |
| `autonomous` | nella coda solo se la policy lo prevede (escalation); altrimenti l'agente risponde da sé e lo registra | l'agente può registrarle, marcate `agent`; restano ratificabili o revocabili |

Esempio:

```json
{
  "schema_version": 1,
  "mode": "autonomous",
  "agent": "claude-code headless",
  "stages": ["setup", "design", "release"],
  "escalate": [{"dimension": "security", "level": "high"}]
}
```

`stages` limita gli stage delegati (default: tutti); `escalate` elenca le condizioni di rischio per cui la decisione torna umana (default: vuoto, A3).

### Pacchetto A – Coda di domande e decisioni (modalità supervisionata)

1. **Coda per feature.** `.dfd/features/<id>/inbox.json` contiene voci con `id`, `kind` (`question` o `decision`), `blocking`, `stage` (fase che blocca: `setup`, `design`, `plan`, `implement`, `release`), `text`, `options` (la prima è il default proposto), `context` (percorsi di artefatti), `created_at`, `status` (`open`, `answered`, `withdrawn`), `answer`, `answered_by` (`human` o `agent`), `answered_at`, `rationale`.
2. **`dfd ask <id> --text ... --option ... [--blocking] --stage <fase> [--context <percorso>]`** aggiunge una voce senza sovrascrivere quelle esistenti; una domanda identica ancora aperta non viene duplicata (si restituisce quella esistente).
3. **`dfd inbox [<id>]`** elenca le voci aperte di una feature o di tutte, bloccanti per prime, con il comando da eseguire per rispondere. Exit code 0 se nessuna voce bloccante è aperta, 2 altrimenti, così uno script headless può decidere se rilanciare l'agente o attendere l'utente.
4. **`dfd answer <id> <voce> (--choice <n> | --text ...) --human-confirmed`** registra la risposta umana. La risposta non approva nessun gate: se la voce era una richiesta di decisione, la skill esegue poi `dfd decide` con il riferimento alla voce.
5. **Gate.** Una voce bloccante aperta con `stage` uguale alla fase corrente o precedente rende il gate `awaiting-answer` in `status`, `review-design` e `review-release`, con il riferimento alla voce; come `awaiting-human-review`, per `status` non è un gate bloccato (exit 0). Le `open_questions` di `design.json` restano come oggi; la skill che crea una voce di stage `design` la collega alla domanda corrispondente (stesso testo), così chiuderla da un lato e non dall'altro è segnalato come incoerenza.
6. **Skill `dfd-auto`.** Nuova skill (tredicesima) che guida il ciclo senza fermarsi in chat: esegue `status`, sceglie la skill del prossimo passo, lavora su ciò che non dipende da voci bloccanti e, quando un gate richiede un umano o un dubbio è bloccante, scrive la voce nella coda e termina con un riepilogo (voci aperte e comando per rispondere). In modalità `interactive` la skill rifiuta di partire e rimanda alle skill esistenti.

### Pacchetto B – Decisioni dell'agente (modalità autonoma)

7. **Attivazione umana.** `autonomy.json` vale solo se confermato con `dfd decide --stage autonomy --domain <dominio> --decision approved --human-confirmed ...`; la decisione salva l'impronta del file. Un cambiamento successivo del file rende la conferma `stale-review` e, finché non è riconfermata, il dominio si comporta come `supervised` (mai più permissivo). Lo stage `autonomy` non è mai delegabile: `--actor agent` su questo stage è un errore.
8. **Decisioni dell'agente.** `dfd decide` accetta `--actor agent` in alternativa a `--human-confirmed` (mutuamente esclusivi; uno dei due è obbligatorio). Con `--actor agent` richiede `--rationale` non vuota e registra nella decisione `actor: "agent"`, `reviewer` (nome dell'agente da `autonomy.json`), `rationale`, `autonomy_fingerprint` (impronta della policy confermata) e il riferimento alle voci della coda chiuse dall'agente. È ammessa solo se: la policy è `autonomous` e confermata; lo stage è in `stages`; nessuna condizione di `escalate` corrisponde al `risk.json` corrente. Altrimenti è un errore che nomina il motivo, e la skill crea una voce bloccante.
9. **Risposte dell'agente.** In modalità autonoma `dfd answer ... --actor agent --rationale ...` chiude una voce non soggetta a escalation; la voce resta visibile come `answered_by: agent`.
10. **Gate invariati.** Tutti i controlli che oggi precedono o seguono una decisione restano: fingerprint selettivi, condizioni con scadenza, evidenze con hash e cronologia, CI quando il lifecycle la richiede, policy di team. Una decisione dell'agente è invalidata dagli stessi cambiamenti di una umana e, in più, da un cambiamento della policy di autonomia (`autonomy_fingerprint`). Con `independent_review` attiva nella policy di team, una decisione dell'agente non conta come review indipendente.
11. **Ratifica e revoca.** Una decisione umana successiva sullo stesso stage e fingerprint ratifica (`approved`) o revoca (`changes-requested`) quella dell'agente; la cronologia conserva entrambe. Le decisioni dell'agente non ancora ratificate compaiono in `status` e `inbox` come "da ratificare" (informativo, non bloccante, coerente con Q1). Una revoca blocca il gate come oggi.
12. **Tracciabilità.** `status`, `design-review.md`, `development-review.md`, il report di review di release e le release notes generate indicano per ogni decisione l'attore; un rilascio approvato dall'agente lo dichiara in testa al report.

### Errori, stati non previsti e recupero

- `autonomy.json` malformato, con `mode` sconosciuto o schema non supportato: errore esplicito con il percorso; il dominio non viene trattato come autonomo.
- `--actor agent` senza policy confermata, con policy `stale-review`, su stage non delegato, su stage `autonomy` o con escalation corrispondente: errore con il motivo; nessuna decisione scritta.
- `--actor agent` insieme a `--human-confirmed`: errore di uso.
- `inbox.json` malformato o voce inesistente in `answer`: errore con il percorso o l'id; la coda non viene riscritta.
- Una voce che riferisce un artefatto non più esistente resta valida ma viene segnalata in `inbox`.
- Ogni altro stato non previsto produce un errore con il campo coinvolto, mai un'approvazione.

### Comportamento esistente esteso, non sostituito

- Le decisioni registrate dalle CLI precedenti valgono come `actor: human` (campo assente).
- `--human-confirmed` resta il modo per registrare decisioni umane; i domini senza `autonomy.json` vedono solo i nuovi comandi `ask`, `inbox`, `answer`, utilizzabili anche in modalità interattiva.

### Compatibilità e migrazioni

Nessuna migrazione: tutti i campi nuovi sono opzionali, `inbox.json` e `autonomy.json` sono nuovi file. Una CLI precedente che legge una decisione con `actor` la rifiuta (deny_unknown_fields): va scritto nel CHANGELOG che progetti con decisioni dell'agente richiedono la 0.5.0.

## 4. Allineamento alla DoD del dominio

| Criterio DoD | Applicabilità | Implementazione o motivo di esclusione | Verifica prevista |
|---|---|---|---|
| OBS-01 | applicabile | `status`, `inbox` e i report distinguono `awaiting-answer`, decisioni dell'agente e "da ratificare"; exit code coerente. | Red/green sui messaggi, gli stati e gli exit code. |
| OBS-02 | applicabile | Ogni decisione e risposta registra attore, motivazione, impronta della policy e voci collegate. | Red/green; mutanti sull'attore e sull'impronta. |
| SEC-01 | applicabile | `autonomy.json` e `inbox.json` letti solo nei percorsi previsti, con le stesse regole su symlink e confini. | Test sui percorsi e sui symlink. |
| SEC-02 | applicabile | `ask` e `answer` aggiungono senza riscrivere voci esistenti; scritture atomiche. | Test di preservazione e idempotenza. |
| SEC-03 | applicabile (testo da aggiornare, §5) | Autonomia solo con conferma umana; decisioni dell'agente sempre marcate, mai conteggiate come umane o indipendenti; evidenze invariate. | Red/green sul caso disonesto (agente senza policy, policy cambiata, stage `autonomy`, escalation, review indipendente); mutanti dedicati. |
| SLO-01 | applicabile | Campi e file nuovi opzionali; incompatibilità all'indietro dichiarata nel CHANGELOG. | Test di compatibilità con decisioni senza `actor`. |
| SLO-02 | applicabile | Suite, doctor, traduzioni, mutanti e CI. | Suite locale e CI. |
| SLO-03 | applicabile | Coda e decisioni scritte con le primitive atomiche e il lock esistenti. | Test esistenti estesi ai nuovi file. |
| COST-01 | esclusa | Nessuna rete né servizio AI nella CLI; orchestrazione nell'harness. | — |
| COST-02 | applicabile | Mutanti solo sui gate toccati. | Report dei mutanti. |
| UX-01 | applicabile | Contratto, skill e documenti del framework descrivono le tre modalità e cosa resta umano, EN e IT. | check_translations; lettura. |
| UX-02 | applicabile | `dfd-auto` installata in tutti gli adapter. | doctor; test sulle skill installate. |

## 5. Guardrail e decisioni

- Guardrail: nessun gate di evidenza più permissivo; nessuna decisione dell'agente indistinguibile da una umana; autonomia solo da decisione umana; nessuna rete nella CLI; domini esistenti invariati.
- Cambiamento della DoD del dominio (richiede la conferma del manutentore insieme alla review): SEC-03 diventa "Decisioni umane registrate solo se espresse e pertinenti; decisioni dell'agente solo con una policy di autonomia confermata da un umano, sempre marcate come tali e mai conteggiate come umane o indipendenti; modifiche invalidano i fingerprint previsti. Skill e CLI non inventano test, evidenze o comunicazioni."
- Cambiamento del framework: `fondamenta.md` e `raci.md` (EN e IT) aggiungono la modalità autonoma come delega esplicita del responsabile, che resta accountable delle decisioni dell'agente.
- Eccezioni motivate, responsabili e decisioni: nessuna finora.
- Collegamenti: feature 015 (stage `setup`, G8), pilota martoranamarco-site, esperimento agent-variance (comportamento degli agenti headless).

## 6. Test e validazione prevista

- Test funzionali: red/green per `ask`/`inbox`/`answer` (idempotenza, exit code, `awaiting-answer`), per la conferma di `autonomy.json` e la sua invalidazione, per ogni rifiuto di `--actor agent` (§3, errori), per ratifica e revoca, per la marcatura nei report.
- Test non funzionali: mutanti su controllo della policy, stage `autonomy` non delegabile, escalation, esclusione dalla review indipendente, `autonomy_fingerprint` nell'invalidazione.
- Verifiche manuali: lettura di `dfd-auto` e delle skill aggiornate nelle due lingue.
- Validazione: pilota headless su un progetto di prova (modalità supervisionata, poi autonoma) con Claude Code `-p`; release `v0.5.0` dopo la `v0.4.0` della 015.

## 7. Domande aperte e review

- Punti bloccanti da chiarire: nessuno. A1–A4 e il nuovo testo di SEC-03 confermati dal manutentore il 2026-12-05 ("Confermo per la 16"). La modifica di `dod.md`/`criteria.json` per SEC-03 è un task del piano, da fare dopo il merge della 015, perché cambiare ora il testo renderebbe `stale-review` la 015 che seleziona SEC-03.
- Condizioni e responsabili: nessuna finora.
- Riferimento alla review e alla decisione umana: `design-review.md`, decisione del manutentore (questa feature si sviluppa in modalità interattiva).

## 8. Revisioni

- 2026-12-05: prima bozza dalla richiesta e dalle scelte Q1–Q3 del manutentore.
- 2026-12-05: A1–A4 e testo di SEC-03 confermati; domande chiuse.
- Criteri aggiunti durante lo sviluppo: nessuno finora.
