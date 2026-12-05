# Specifica di Feature – Ondata 3: lacune emerse dal pilota reale della 0.3.0

> **Stato**: draft  
> **Data creazione**: 2026-11-19  
> **Proprietari**: manutentore del repository  
> **Servizio / Dominio**: dfd-kit  
> **Epic / Ticket**: richiesta del manutentore in chat il 2026-11-19 ("si", in risposta a "Vuoi che trasformi le dieci lacune nella specifica della feature?"), dopo il pilota su martoranamarco-site

## 1. Contesto, obiettivo e ambito

- Problema e valore atteso: il pilota della 0.3.0 su un progetto reale (martoranamarco-site, feature `001-ottimizzazione-immagini`, 2026-11-18/19) ha mostrato che un agente partito da zero applica le regole nuove, ma la CLI e le skill creano attriti che spingono verso scorciatoie: evidenze scritte a mano, red artificiali, avvisi ignorati, decisioni prese dall'agente al posto del manutentore. Il bug più grave (segnaposto nelle citazioni) è già corretto nella 0.3.1.
- Parole del richiedente: "si" (2026-11-19), alla proposta di trasformare in specifica le dieci lacune emerse dal pilota; in precedenza: "Ondata 3, controlli nella CLI" era il passo proposto e accettato come direzione nel piano del 2026-11-16/17.
- Assunzioni:
  - le lacune sono quelle riportate dal subagente del pilota e verificate sugli artefatti del sito;
  - un solo pilota non dimostra che ogni lacuna valga lo stesso per tutti i progetti: le priorità vanno confermate dal manutentore (domande in §7).
- Obiettivo: eliminare gli attriti che spingono l'agente a scorciatoie, senza indebolire nessun gate.
- No-go:
  - nessun gate reso più permissivo senza un test che dimostri che resta bloccato il caso disonesto (falso verde);
  - nessuna rete nella CLI: la CI si registra da un comando o file locale;
  - nessuna rottura dei progetti esistenti: i campi nuovi sono opzionali o hanno un default compatibile, e ogni nuovo blocco è annunciato nel CHANGELOG con la migrazione.
- Appetite: 3 giorni; se non bastano, si rilasciano prima i pacchetti A e B (§3) e il resto passa a un'altra feature.
- Metriche di successo:
  - ripetendo il percorso del pilota con la nuova CLI non serve scrivere a mano nessun campo di `evidence.json`;
  - nessun red artificiale richiesto per criteri di sola misura;
  - con `source_roots` ampi, gli avvisi sui file non dichiarati occupano una riga riassuntiva;
  - suite, mutanti (nuovi mutanti per ogni gate toccato) e CI verdi.
- Componenti modificati: `src/development.rs` (evidenze, CI, avvisi, messaggi), `src/lib.rs` (setup, epic, fingerprint), `src/model.rs` (campi opzionali), `templates/contratto_toolkit.md`, skill `dfd-setup`, `dfd-specify`, `dfd-plan`, `dfd-implement`, `dfd-verify` (EN e IT), `tests/workflow.rs`, `mutations/gates.json`, CHANGELOG.
- Fuori scope: comportamento dell'agente non osservabile dalla CLI; integrazione con API di GitHub; nuove lingue.
- Nel brownfield: le feature esistenti mantengono i loro gate; il pilota sul sito resta il progetto di prova per la verifica finale.

## 2. Classificazione del rischio

- Riferimento all'assessment: [risk.md](risk.md).
- Rischio e percorso light/full: reliability high (gate e invalidazioni), architecture, business e security medium → full.
- Motivazioni e dati ancora mancanti: nessuno; ambito fissato dalle risposte in §7.

## 3. Comportamenti e contratti

Le dieci lacune, raggruppate in pacchetti. Per ognuna: cosa è successo nel pilota e la proposta.

### Pacchetto A – Evidenze e CI (CLI)

1. **G1 – Registrare la CI.** Nel pilota il check `ci` è stato scritto a mano in `evidence.json`, snapshot compreso. Proposta: `dfd exec --kind ci` accetta il comando che attende e scarica il run (per esempio `sh -c "gh run watch RUN --exit-status && gh run view RUN --log"`), con lo stesso log e snapshot degli altri check; l'exit code del comando è l'esito. La CLI non contatta la rete: esegue il comando del progetto come per suite e red/green. Il check `ci` continua a richiedere un run successivo al green e alla suite.
2. **G2 – Messaggio dopo un criterio cambiato.** `status` chiedeva "servono nuovi red/green" quando bastava un nuovo green. Proposta: il messaggio distingue i task che richiedono solo un nuovo green (codice già coperto da un red valido, criterio cambiato) da quelli che richiedono red e green.
3. **G3 – Avvisi sui file non dichiarati.** Con `source_roots` su `src` e `public` gli avvisi erano 129–170 e coprivano quelli utili. Proposta: un solo avviso riassuntivo con il numero e i primi dieci percorsi; l'elenco completo resta nel campo JSON dedicato.
4. **G6 – Lockfile.** `package-lock.json` non entrava nel fingerprint del design, mentre `package.json` sì. Proposta: quando un `suite_entrypoint` è un manifest noto, entrano nel fingerprint tutti i lockfile corrispondenti presenti nella stessa directory (se ce n'è più di uno entrano tutti, in ordine di nome; nessuno presente non è un errore):
   - `package.json` → `package-lock.json`, `npm-shrinkwrap.json`, `yarn.lock`, `pnpm-lock.yaml`, `bun.lock`, `bun.lockb`;
   - `Cargo.toml` → `Cargo.lock`;
   - `pyproject.toml` → `poetry.lock`, `uv.lock`, `pdm.lock`;
   - `composer.json` → `composer.lock`;
   - `Gemfile` → `Gemfile.lock`;
   - `go.mod` → `go.sum`.

### Pacchetto B – Setup e design (CLI)

5. **G7 – Data dell'epic.** Alla risposta "data di oggi" l'agente ha dovuto inventare un orario. Proposta: `epic.approved_at` accetta anche `YYYY-MM-DD`, interpretato come l'inizio di quel giorno in UTC (`YYYY-MM-DDT00:00:00Z`) per ogni controllo, compreso "non futura": la data di oggi è quindi sempre valida, quella di domani no.
6. **G9 – Lifecycle di default silenzioso.** Senza `lifecycle.json` la CLI applicava "CI richiesta" e `setup` rispondeva `ready` senza dirlo. Proposta: `setup` aggiunge un avviso che nomina il default applicato e il file da creare.
7. **G8 – Fase 0 senza conferma umana.** DoD, guardrail e processo scritti dall'agente diventavano `ready` senza conferma. Scelta (Q2a): nuovo stage `setup` di `dfd decide --stage setup --domain <dominio>`. `dfd setup` risponde `awaiting-human-review` quando i controlli strutturali passano ma manca una conferma attuale; la conferma salva un'impronta di DoD, catalogo, guardrail, processo e `lifecycle.json`, e un cambiamento successivo la rende `stale-review`. `review-design` richiede la Fase 0 confermata. I domini che oggi risultano `ready` senza conferma restano utilizzabili: la conferma diventa obbligatoria solo per i domini inizializzati con la nuova versione, segnati da un campo in `config.json`; per gli altri `setup` aggiunge un avviso che invita a confermare. Poiché `config.json` rifiuta i campi sconosciuti, le CLI 0.3.x non leggono i progetti inizializzati con la nuova versione: va scritto nel CHANGELOG.

### Pacchetto C – Skill e processo

8. **G5 – Workflow CI tra i `suite_entrypoints`.** Aggiungere un passo CI previsto dal design approvato rende la review `stale-review`. È il comportamento voluto (lo script della suite fa parte del design). Proposta: `dfd-specify` e `dfd-plan` dicono di completare il workflow prima della review o di mettere in conto la riconferma; nessun cambiamento alla CLI.
9. **G10 – No-go controllati dopo il codice.** Nel pilota una dipendenza non dichiarata è emersa solo dopo averla usata. Proposta: `dfd-implement` chiede di confrontare ogni task con i no-go e le dipendenze dichiarate prima di scrivere codice e di fermarsi se serve una deroga.
10. **G4 – Piano per criteri di sola misura.** Il piano generato chiede red e green per ogni criterio, anche per quelli verificati da misure prima e dopo; l'agente ha raggruppato i task a mano. Scelta (Q3a): un criterio applicabile di `design.json` può dichiarare `"regression": false` (default `true`), così la scelta passa dalla review di design umana. Un task di `plan.json` può dichiarare `"regression": false` con `"regression_justification"` non vuota solo se tutti i suoi criteri hanno `regression: false` nel design approvato. Per quel task `verify` richiede green e suite ma non red; la motivazione entra nell'hash del piano e compare in `development-review.md` e nella review di release. Un task senza motivazione, o con `regression: false` su un criterio che nel design non lo dichiara, resta un errore strutturale; il campo del criterio entra nel fingerprint selettivo, quindi cambiarlo rende la review `stale-review`.

### Errori, stati non previsti e recupero

- Un `--kind ci` con exit diverso da zero registra il check come fallito e il gate resta bloccato, come per la suite.
- Un `approved_at` non interpretabile o futuro resta un errore strutturale, con il formato atteso nel messaggio.
- Un manifest senza lockfile non è un errore; un lockfile presente ma illeggibile è un errore esplicito nel fingerprint.
- Ogni stato non previsto in questi controlli produce un errore con il percorso o il campo coinvolto, mai un'approvazione.

### Comportamento esistente esteso, non sostituito

- I check `ci` scritti a mano restano validi; `--kind ci` è un modo in più per produrli.
- Le date complete di `approved_at` restano valide; i criteri senza `regression` valgono come `true`.
- I fingerprint dei progetti senza lockfile accanto ai manifest non cambiano; quelli con lockfile cambiano una volta (feature approvate diventano `stale-review`), annunciato nel CHANGELOG.

### Compatibilità e migrazioni

Nessuna migrazione obbligatoria: G8 è obbligatorio solo per i domini inizializzati con la nuova versione. Il cambio di fingerprint di G6 rende `stale-review` le feature con lockfile: va scritto nel CHANGELOG con l'istruzione di riconferma.

## 4. Allineamento alla DoD del dominio

| Criterio DoD | Applicabilità | Implementazione o motivo di esclusione | Verifica prevista |
|---|---|---|---|
| OBS-01 | applicabile | Messaggi distinti per green/red (G2), avviso riassuntivo (G3), avviso sul lifecycle (G9). | Test red/green sui messaggi e sugli avvisi. |
| OBS-02 | applicabile | Check `ci` con log e snapshot reali tramite `dfd exec`. | Test red/green su `--kind ci`; mutanti. |
| SEC-01 | applicabile | Il lockfile si legge solo accanto al manifest dichiarato, dentro il progetto. | Test sui percorsi; symlink e percorsi esterni rifiutati. |
| SEC-02 | applicabile | Nessuna riscrittura di file del progetto. | Test di preservazione esistenti. |
| SEC-03 | applicabile | `--kind ci` non attesta run senza eseguirli; la conferma della Fase 0 (se scelta) è una decisione umana dichiarata. | Test red/green; mutanti sul gate CI. |
| SLO-01 | applicabile | Campi nuovi opzionali; cambiamento di fingerprint annunciato. | Suite; test di compatibilità con feature esistenti. |
| SLO-02 | applicabile | Suite, doctor, traduzioni, mutanti, CI. | Suite locale e CI. |
| SLO-03 | esclusa | Scritture atomiche e lock invariati. | — |
| COST-01 | esclusa | Binario offline invariato; nessuna rete nella CLI. | — |
| COST-02 | applicabile | Mutanti solo sui gate toccati. | Report dei mutanti. |
| UX-01 | applicabile | Contratto e skill descrivono i nuovi comportamenti in EN e IT. | check_translations; lettura. |
| UX-02 | applicabile | Skill aggiornate in tutti gli adapter. | doctor; test sulle skill installate. |

## 5. Guardrail e decisioni

- Guardrail: nessun gate più permissivo senza test sul caso disonesto; nessuna rete nella CLI; compatibilità dei progetti esistenti.
- Eccezioni motivate, responsabili e decisioni: nessuna finora.
- Collegamenti: feature 013 (skill), 014 (citazioni), pilota su martoranamarco-site.

## 6. Test e validazione prevista

- Test funzionali: un red/green per ogni lacuna implementata nella CLI (G1, G2, G3, G4, G6, G7, G8, G9).
- Test non funzionali: mutanti mirati su `--kind ci`, sul calcolo del fingerprint con lockfile e sul gate della Fase 0.
- Verifiche manuali: lettura delle skill aggiornate nelle due lingue.
- Validazione: ripetere sul pilota (martoranamarco-site) la registrazione della CI e lo `status` con la nuova CLI; release `v0.4.0` (G6 ed eventualmente G8 cambiano gate esistenti).

## 7. Domande aperte e review

- Punti bloccanti da chiarire: nessuno. Scelte del manutentore (2026-11-19, in risposta a domande con opzioni):
  - Q1: "A, B e C insieme";
  - Q2: "Conferma con dfd decide" (G8, stage `setup`);
  - Q3: "Task senza red, motivato" (G4, `regression: false`);
  - richiesta approvata: "Sì, approvata da me oggi".
- Condizioni e responsabili: nessuna finora.
- Riferimento alla review e alla decisione umana: `design-review.md`, decisione del manutentore.

## 8. Revisioni

- 2026-11-19: prima bozza dalle lacune del pilota.
- 2026-11-19: scelte del manutentore Q1a, Q2a, Q3a; richiesta approvata.
- 2026-12-05: precisazioni dalla review (review-notes.md, C1–C4): segnale strutturale per G4 nel design, data di G7 come inizio giornata UTC, elenco dei lockfile di G6, incompatibilità di `config.json` di G8 nel CHANGELOG. Il manutentore: "Sistema e approvo la 015".
- Criteri aggiunti durante lo sviluppo: nessuno finora.
