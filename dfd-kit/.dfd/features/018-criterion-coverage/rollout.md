# Configurazione Rollout – Release GitHub v0.7.0 di dfd-kit

> **Stato**: in review
> **Data creazione**: 2026-12-24
> **Proprietari**: Marco Martorana (manutentore)
> **Servizio / Dominio**: dfd-kit
> **Riferimenti**: [spec.md](spec.md), [rollout.json](rollout.json), PR #31

## 1. Panoramica

Minor release con la feature 018, nata dal confronto con AI-DLC:

- `criteria[].tests` nel design: i test che verificano ogni criterio, inclusi nel fingerprint del criterio;
- per le feature create dalla 0.7.0 (`criterion_tests`): test o giustificazione obbligatori alla review di design, e blocco del gate di sviluppo se un test dichiarato non compare nel log del green;
- per le feature esistenti: solo avvisi, con gate ed exit code invariati;
- matrice `development.coverage` in `status`/`verify` e nelle review di sviluppo e di release;
- contratto, skill e CHANGELOG aggiornati in EN e IT.

Contiene i quattro archivi (Linux x86_64 musl, macOS arm64, macOS x86_64, Windows x86_64), un `SHA256SUMS` complessivo e le note EN/IT della sezione `0.7.0`, con la nota di incompatibilità per le CLI 0.6.x.

- **Ambiente**: GitHub Releases del repository pubblico.
- **Revisione**: commit di merge della PR #31 su `main`; il workflow di release riesegue tutta la CI sul commit del tag.
- **Dove la versione deve essere in uso**: sul Mac del manutentore (`~/.local/bin/dfd`), installata dal binario `dfd-macos-arm64` della release.

## 2. Controllo dell'esposizione

Nessun feature flag: senza tag `v0.7.0` non esiste release. Il push del tag controlla l'esposizione; il rollback elimina release e tag.

## 3. Strategia

La strategia è diretta, in una sola fase al 100%.

- **Promozione**:
  - workflow Release verde;
  - quattro archivi e `SHA256SUMS`;
  - `dfd-macos-arm64` scaricato, con checksum verificato, `dfd --version` uguale a 0.7.0 e `dfd doctor` riuscito con 13 skill;
  - note EN e IT della 0.7.0, compresa la nota di aggiornamento;
  - `dfd status` sulle feature 001–018 del dominio dfd-kit senza gate cambiati.
- **Stop**: workflow fallito, archivio mancante, checksum non corrispondente, `doctor` fallito o un gate di una feature esistente cambiato.

## 4. Segnali e soglie per criterio

| Criterio | Segnale | Soglia |
|---|---|---|
| OBS-01 | errori e avvisi di review-design e verify | messaggi con criterio, test e task; `blocked-evidence` ed exit 2 solo con `criterion_tests`; gate ed exit code invariati per le altre feature |
| OBS-02 | `development.coverage` e sezioni "Copertura dei criteri" | stato ok/missing/no-green con task e log per ogni test; `manual` per i criteri giustificati; matrice nei due report |
| SEC-03 | fingerprint dei criteri | cambiare `criteria[].tests` dopo l'approvazione dà `stale-review`; nessuna approvazione concessa dal controllo |
| SLO-01 | compatibilità | feature esistenti con soli avvisi; design senza `tests` con fingerprint invariato; incompatibilità con le 0.6.x dichiarata nel CHANGELOG |
| SLO-02 | suite, mutanti, binari | fmt, Clippy, 132 test, doctor 13 skill, test Python, traduzioni e release_notes verdi; 126/126 mutanti; CI della PR e workflow Release verdi |
| UX-01 | documenti | `criteria[].tests`, `criterion_tests` e `development.coverage` in EN e IT |
| UX-02 | skill negli adapter | skill aggiornate in tutti gli adapter; doctor verde sul binario rilasciato |

## 5. Risorse

- **Allarme** (ready): la notifica GitHub di workflow fallito, verificata il 2026-11-18 con la feature 013.
- **Dashboard** (ready): le pagine Actions e Releases; evidenza il log CI della PR #31 (log 16).

## 6. Test non funzionali

- **load**: escluso, perché non c'è nessun servizio.
- **resilience**: suite completa sulla revisione 0.7.0 con fmt, Clippy, 132 test, doctor, test Python, traduzioni e release_notes (log 17).
- **security**: i test `missing_declared_test_blocks_new_features_and_warns_legacy_ones` e `coverage_matrix_is_reported_in_development_and_release_reviews` (log 12): solo il log del green riuscito conta, mai il red.

## 7. Rollback

- **Trigger**: workflow fallito dopo la creazione della release, archivio mancante, checksum errato, `doctor` fallito o regressione bloccante sui progetti esistenti.
- **Procedura**:
  1. `gh release delete v0.7.0 --cleanup-tag --yes`;
  2. correzione;
  3. release `v0.7.1`.

  La v0.6.0 resta disponibile; un progetto con feature create dalla 0.7.0 o design con `criteria[].tests` deve restare sulla 0.7.x.
- **Verifica**: `gh release view v0.7.0` fallisce e la release successiva supera la promozione.
- **Reperibile**: Marco Martorana.

## 8. Comunicazioni

La PR #31, pubblica e con piano, implementazione ed evidenze, vale come comunicazione del manutentore: lo ha dichiarato in chat il 2026-12-24 ("si, registra la PR #31 come comunicazione").
