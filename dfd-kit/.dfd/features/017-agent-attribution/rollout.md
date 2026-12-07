# Configurazione Rollout – Release GitHub v0.6.0 di dfd-kit

> **Stato**: in review
> **Data creazione**: 2026-12-07
> **Proprietari**: Marco Martorana (manutentore)
> **Servizio / Dominio**: dfd-kit
> **Riferimenti**: [spec.md](spec.md), [rollout.json](rollout.json), PR #29

## 1. Panoramica

Minor release con la feature 017, nata dal pilota headless Codex sulla 0.5.0:

- approvazione dell'epic come decisione registrata (`dfd decide <id> --stage epic`), obbligatoria per le feature create dalla 0.6.0;
- epic approvata dall'agente solo con stage `epic` delegato, marcata e ratificabile;
- ruolo `product-owner`;
- comunicazioni di rollout che citano la coda o hanno come owner l'agente rifiutate;
- skill dfd-auto, dfd-specify, dfd-review-design e dfd-pre-release aggiornate in EN e IT.

Contiene i quattro archivi (Linux x86_64 musl, macOS arm64, macOS x86_64, Windows x86_64), un `SHA256SUMS` complessivo e le note EN/IT della sezione `0.6.0`, con la nota di incompatibilità per le CLI 0.5.x.

- **Ambiente**: GitHub Releases del repository pubblico.
- **Revisione**: commit di merge della PR #29 su `main`; il workflow di release riesegue tutta la CI sul commit del tag.
- **Dove la versione deve essere in uso**: sul Mac del manutentore (`~/.local/bin/dfd`), installata dal binario `dfd-macos-arm64` della release.

## 2. Controllo dell'esposizione

Nessun feature flag: senza tag `v0.6.0` non esiste release. Il push del tag controlla l'esposizione; il rollback elimina release e tag.

## 3. Strategia

La strategia è diretta, in una sola fase al 100%.

- **Promozione**:
  - workflow Release verde;
  - quattro archivi e `SHA256SUMS`;
  - `dfd-macos-arm64` scaricato, con checksum verificato, `dfd --version` uguale a 0.6.0 e `dfd doctor` riuscito con 13 skill;
  - note EN e IT della 0.6.0, compresa la nota di aggiornamento.
- **Stop**: workflow fallito, archivio mancante, checksum non corrispondente o `doctor` fallito.

## 4. Segnali e soglie per criterio

| Criterio | Segnale | Soglia |
|---|---|---|
| OBS-01 | errori di review-design, avviso, pending_ratification | errore con il comando `dfd decide --stage epic`; avviso dell'agente prima dei controlli strutturali; stage epic in pending_ratification |
| OBS-02 | decisioni sull'epic | attore, rationale, fingerprint dell'epic e impronta della policy; CI reale successiva all'ultimo green |
| SEC-01 | percorso di epic-decisions.json | solo nella cartella della feature; JSON malformato nominato senza riscrittura |
| SEC-02 | design.json e storia | decide --stage epic non riscrive design.json; la storia si accoda |
| SEC-03 | approvazioni dell'epic e comunicazioni | nessuna approvazione senza decisione registrata; epic dell'agente solo con stage delegato; comunicazioni dalla coda o dall'agente rifiutate |
| SLO-01 | compatibilità | feature esistenti invariate; incompatibilità con le 0.5.x dichiarata nel CHANGELOG |
| SLO-02 | suite, mutanti, binari | fmt, Clippy, 127 test, doctor 13 skill, test Python e traduzioni verdi; 121/121 mutanti; CI della PR e workflow Release verdi |
| SLO-03 | scritture | primitive atomiche e lock anche per epic-decisions.json |
| SLO-04 | CI | run della PR verde registrata prima della pre-release |
| COST-02 | costo delle verifiche | 13 mutanti nuovi solo sui gate toccati |
| UX-01 | documenti | `--stage epic`, product-owner e regole sulle comunicazioni in EN e IT |
| UX-02 | skill negli adapter | skill aggiornate in tutti gli adapter; doctor verde sul binario rilasciato |
| UX-03 | pilota reale Codex | supervisionato e autonomo senza G1, G2, G3 |

Pilota headless Codex con la CLI candidata (task-8, log 22), sullo stesso progetto Python della 016:

- **supervised** (4 tornate): l'agente ha chiesto in coda epic, design, comunicazione e release senza scrivere `approved_by` né comunicazioni; tutte le decisioni sono del banco;
- **autonomous** (2 tornate, stage `epic` delegato): epic, design e release approvati dall'agente e marcati; la comunicazione è stata chiesta a un umano; nessuna voce aperta e chiusa da sé; ratifica umana di epic, design e release, zero decisioni da ratificare.

## 5. Risorse

- **Allarme** (ready): la notifica GitHub di workflow fallito, verificata il 2026-11-18 con la feature 013.
- **Dashboard** (ready): le pagine Actions e Releases; evidenza il log CI della PR #29 (log 24).

## 6. Test non funzionali

- **load**: escluso, perché non c'è nessun servizio.
- **resilience**: suite completa con fmt, Clippy, 127 test, doctor, test Python e traduzioni.
- **security**: il test `communications_cannot_be_the_queue_or_the_agent` (log 11); i casi dell'epic sono coperti dai green dei task 2–4.

## 7. Rollback

- **Trigger**: workflow fallito dopo la creazione della release, archivio mancante, checksum errato, `doctor` fallito o regressione bloccante sui progetti esistenti.
- **Procedura**:
  1. `gh release delete v0.6.0 --cleanup-tag --yes`;
  2. correzione;
  3. release `v0.6.1`.

  La v0.5.0 resta disponibile; un progetto con feature create dalla 0.6.0, decisioni sull'epic o ruolo `product-owner` deve restare sulla 0.6.x.
- **Verifica**: `gh release view v0.6.0` fallisce e la release successiva supera la promozione.
- **Reperibile**: Marco Martorana.

## 8. Comunicazioni

La comunicazione a chi segue il repository la fa il manutentore: è chiesta nella coda (voce bloccante di stage release) e va registrata in rollout.json solo dopo la sua risposta. La PR #29, aperta dall'agente, non vale come comunicazione del manutentore.
