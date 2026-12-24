# Specifica di Feature – Copertura verificabile criterio→test→evidenza

> **Stato**: in review di design  
> **Data creazione**: 2026-12-24  
> **Proprietari**: manutentore del repository  
> **Servizio / Dominio**: dfd-kit  
> **Epic / Ticket**: richiesta del manutentore in chat il 2026-12-24, dopo il confronto con AI-DLC (awslabs/aidlc-workflows): "apri la feature per il sensore di copertura criterio→test→evidenza"

## 1. Contesto, obiettivo e ambito

- Problema e valore atteso: oggi il kit verifica criterio → task (`Criterio applicabile senza task`) e task → evidenza (red/green con fingerprint dei criteri), ma non task → test. Il campo `verification` del design e del piano è testo libero e il green di un task può essere un comando qualsiasi: niente dimostra che il log del green abbia eseguito i test che verificano il criterio. Un green su `cargo test parse_only` registrato per un task che copre SEC-01 passa anche se nessun test di SEC-01 è stato eseguito. AI-DLC chiude un buco analogo con un sensore di tracciabilità deterministico e fail-closed (GAP/ORPHAN); questa feature porta l'idea in DFD, legata alla DoD.
- Scelte del manutentore (2026-12-24, in chat): "blocco, test per criterio nel design, avviso per le feature vecchie".
  - Un test dichiarato che non compare nel log del green blocca il gate di sviluppo (fail-closed).
  - I test si dichiarano per criterio nel design (`criteria[].tests`), quindi entrano nel fingerprint del criterio e si leggono alla review di design.
  - Le feature create prima di questa versione ricevono solo avvisi.
- Metriche di successo:
  - una feature nuova con un criterio applicabile senza test dichiarati non passa `review-design`;
  - una feature nuova con un test dichiarato assente dal log del green ha gate di sviluppo `blocked-evidence` ed exit code di blocco, con il nome del criterio, del test e del task;
  - una feature creata da 0.6.0 con le stesse lacune mostra avvisi e mantiene gate ed exit code attuali;
  - `status`/`verify` espongono una matrice di copertura per criterio, riportata in `development-review.md` e `release-review.md`.
- Componenti modificati: `src/model.rs` (`CriterionReference.tests`, flag di stato), `src/lib.rs` (validazione del design e fingerprint), `src/development.rs` (controllo dei log e matrice), `src/release.rs` (matrice nel report), test, mutanti, contratto del toolkit, skill `dfd-specify`/`dfd-plan`/`dfd-implement`/`dfd-review-design`, guide IT/EN, CHANGELOG.
- Fuori scope:
  - eseguire i test o la suite (la CLI non esegue comandi del progetto, salvo `dfd exec` già esistente);
  - qualità o pertinenza semantica dei test (un test dichiarato che non verifica davvero il criterio resta un tema della review di design);
  - log costruiti apposta per contenere i nomi dei test (offuscamento deliberato, come per i marcatori della 008);
  - parser specifici per runner;
  - record rapidi (`dfd quick`);
  - integrazione con AI-DLC.
- Nel brownfield: riusa `criteria_fingerprints`, la lettura dei log della 008 e il flag di creazione introdotto dalla 017 (`epic_decision`) come precedente per distinguere feature nuove e vecchie.

## 2. Classificazione del rischio

- Riferimento all'assessment: [risk.md](risk.md).
- Rischio e percorso: architecture, business e reliability medium → full proporzionato.
- Motivazioni: nuovo campo nel contratto `design.json` incluso nel fingerprint, nuovo blocco per chi adotta le release, euristica sui log con possibili falsi negativi.

## 3. Comportamenti e contratti

- Scenari principali e criteri di accettazione:
  1. `design.json`: ogni elemento di `criteria` accetta il campo facoltativo `tests`, lista di identificatori di test (stringhe non vuote, senza duplicati nello stesso criterio). Non serializzato quando vuoto, così i fingerprint dei design esistenti non cambiano. `schema_version` resta 1 e i campi sconosciuti restano rifiutati.
  2. `tests` è ammesso solo per criteri `applicable`; su un criterio escluso è un errore di design.
  3. Le feature create da questa versione portano in `state.json` il flag `criterion_tests: true` (assente sulle feature esistenti; nessuna modifica manuale dello stato).
  4. Review di design, feature con flag: ogni criterio applicabile deve dichiarare almeno un test. Decisione Q1: un criterio verificato senza test automatici (per esempio revisione dei documenti) dichiara `tests: []` con `justification` non vuota; la review di design lo elenca nella sezione "Criteri senza test automatici".
  5. Gate di sviluppo, feature con flag: per ogni criterio applicabile e ogni test dichiarato, il test deve comparire nel log dell'ultimo green riuscito di almeno un task del piano che copre il criterio. Decisione Q2: la corrispondenza è una sottostringa esatta, sensibile alle maiuscole, dell'identificatore nel contenuto del log, la stessa regola dei marcatori della 008. Un test assente è un errore: `Criterio <id>: test <test> assente dal log green dei task <task, ...>`. Un task che copre il criterio ma non ha ancora un green resta l'errore esistente; il test risulta `no-green` nella matrice.
  6. Feature senza flag: le stesse lacune di 4 e 5 producono avvisi in `warnings`; gate ed exit code invariati.
  7. Matrice: `status` e `verify` espongono `development.coverage`, una voce per criterio applicabile con `tests` e, per ogni test, `status` (`ok`, `missing`, `no-green`), il task e il log in cui è stato trovato. I criteri giustificati senza test hanno `status: manual`. `development-review.md` e `release-review.md` includono la matrice in una sezione "Copertura dei criteri". Decisione Q3: nessun file persistito nuovo, la matrice è derivata.
  8. Cambiare `tests` dopo l'approvazione cambia il fingerprint del criterio e rende il design `stale-review` (meccanismo esistente).
- Errori, failure mode e comportamenti degradati:
  - log assente o modificato: resta l'errore attuale ("Evidenza assente"/"Evidenza modificata"); i test non si cercano in quel log e risultano `no-green`;
  - stato imprevisto (per esempio un test dichiarato su un criterio che nessun task copre): non si prosegue in silenzio, vale l'errore esistente `Criterio applicabile senza task` più la voce `no-green` nella matrice;
  - identificatore vuoto o duplicato: errore di design, mai ignorato.
- API, eventi, dati e dipendenze coinvolti: `design.json` (`criteria[].tests`), `state.json` (`criterion_tests`), output `development.coverage` e `warnings`, report di review.
- Compatibilità e migrazioni: design senza `tests` mantengono il fingerprint. Le feature esistenti ricevono avvisi. Nota di upgrade nel CHANGELOG: feature con `criterion_tests` e design con `tests` sono rifiutati dalle CLI 0.6.x (campi sconosciuti).

## 4. Allineamento alla DoD del dominio

| Criterio DoD | Applicabilità | Implementazione o motivo di esclusione | Verifica prevista |
|---|---|---|---|
| OBS-01 | applicabile | Errori e avvisi nominano criterio, test e task; gate ed exit code coerenti con flag e lacune | Test workflow red/green |
| OBS-02 | applicabile | Ogni criterio applicabile collegato a test dichiarati e trovati nei log hashati delle evidenze | Test workflow red/green, mutanti |
| SEC-03 | applicabile | Cambiare `tests` invalida il fingerprint del criterio e la review | Test workflow, mutante |
| SLO-01 | applicabile | Campi facoltativi, schema 1, fingerprint invariati senza `tests`, feature vecchie solo avvisi | Test di compatibilità |
| SLO-02 | applicabile | Red/green, suite, fmt, Clippy, doctor, mutanti mirati al nuovo blocco | Log in `evidence/` |
| UX-01 | applicabile | Contratto, skill e guide IT/EN descrivono `tests` e la matrice | Revisione documenti, `check_translations.py` |
| UX-02 | applicabile | Le skill specify/plan/implement chiedono di dichiarare e far comparire i test | Revisione skill, `dfd doctor` |
| SEC-01 | esclusa | Nessun percorso nuovo: si leggono solo log già validati da Store | — |
| SEC-02 | esclusa | Nessuna scrittura nuova oltre ai report rigenerati | — |
| SLO-03 | esclusa | Scritture e lock invariati | — |
| SLO-04 | esclusa | Baseline: CI già attiva e invariata | — |
| COST-01 | esclusa | Nessuna dipendenza nuova | — |
| COST-02 | esclusa | Lettura di log già letti dalla 008; nessuna soglia di prestazioni | — |
| UX-03 | esclusa | Baseline: nessun cambiamento di harness | — |

## 5. Guardrail e decisioni

- Guardrail: la CLI non esegue comandi del progetto; nessuna dipendenza; percorsi solo dentro la radice; schema_version 1; decisioni umane registrate solo se espresse.
- Decisioni del manutentore: blocco; test per criterio nel design; avviso per le feature vecchie (2026-12-24).
- Alternative scartate: solo avviso anche per le feature nuove; test dichiarati per task nel piano; blocco anche per le feature esistenti.

## 6. Test e validazione prevista

- Test funzionali (nomi pianificati in `criteria[].tests`):
  - feature nuova, criterio applicabile senza test né giustificazione: `review-design` con errore;
  - feature nuova, test dichiarato assente dal log green: `blocked-evidence`, messaggio con criterio, test e task;
  - feature nuova, tutti i test presenti: gate pronto e matrice con `ok`;
  - feature senza flag con le stesse lacune: solo avvisi, gate invariato;
  - `tests` su criterio escluso, identificatore vuoto o duplicato: errore di design;
  - `tests` cambiato dopo l'approvazione: `stale-review`;
  - design senza `tests`: fingerprint invariato.
- Mutanti: rimozione del blocco, inversione del flag, ricerca nel log red invece che nel green.
- Verifiche manuali: rilancio di `dfd status` sulle feature 001–017 del dominio dfd-kit, atteso solo avvisi e nessun gate cambiato.
- Validazione in produzione: release GitHub con nota di upgrade; dopo il rilascio, controllare sulla prima feature nuova che la matrice sia leggibile nella review.

## 7. Domande aperte e review

- Punti bloccanti da chiarire: nessuno.
- Risolte il 2026-12-24 con la risposta "si" del manutentore ai default proposti:
  - Q1: criteri senza test automatici ammessi con `tests: []` e `justification` non vuota, `manual` nella matrice (scartato: mai ammessi);
  - Q2: sottostringa esatta, sensibile alle maiuscole (scartato: riga con esito positivo del runner);
  - Q3: matrice solo nell'output JSON e nei report (scartato: file `coverage.json`).
- Epic: approvata dal manutentore il 2026-12-24 ("si"), registrata con `dfd decide --stage epic`.
- Riferimento alla review e alla decisione umana: da registrare con `dfd decide --stage design`.

## 8. Revisioni

- 2026-12-24: prima bozza con le scelte del manutentore e tre assunzioni aperte.
- 2026-12-24: Q1-Q3 risolte con i default; epic registrata.
