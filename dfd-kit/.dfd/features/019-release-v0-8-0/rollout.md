# Configurazione Rollout – Release GitHub v0.8.0 di dfd-kit

> **Stato**: in review
> **Data creazione**: 2026-12-28
> **Proprietari**: Marco Martorana (manutentore)
> **Servizio / Dominio**: dfd-kit
> **Riferimenti**: [spec.md](spec.md), [rollout.json](rollout.json), PR #32, CI run 52256904453

## 1. Panoramica

Release di manutenzione da `main`, che coincide con il commit della 0.7.0:

- versione del pacchetto `0.8.0` in `Cargo.toml` e `Cargo.lock`;
- sezione `0.8.0` in `CHANGELOG.md` e `it/CHANGELOG.md` che dichiara l'assenza di modifiche funzionali rispetto alla 0.7.0;
- manifest delle traduzioni riallineato;
- nessuna modifica a CLI, skill, template, schemi o comportamento.

Contiene i quattro archivi (Linux x86_64 musl, macOS arm64, macOS x86_64, Windows x86_64), un `SHA256SUMS` complessivo e le note EN/IT della sezione `0.8.0`.

- **Ambiente**: GitHub Releases del repository pubblico.
- **Revisione**: commit di merge della PR #32 su `main`; il workflow di release riesegue tutta la CI sul commit del tag.
- **Dove la versione deve essere in uso**: sul Mac del manutentore (`~/.local/bin/dfd`), installata dal binario `dfd-macos-arm64` della release.

## 2. Controllo dell'esposizione

Nessun feature flag: senza tag `v0.8.0` non esiste release. Il push del tag controlla l'esposizione; il rollback elimina release e tag.

## 3. Strategia

La strategia è diretta, in una sola fase al 100%.

- **Promozione**:
  - workflow Release verde;
  - quattro archivi e `SHA256SUMS`;
  - `dfd-macos-arm64` scaricato, con checksum verificato, `dfd --version` uguale a 0.8.0 e `dfd doctor` riuscito;
  - note EN e IT della 0.8.0.
- **Stop**: workflow fallito, archivio mancante, checksum non corrispondente o `doctor` fallito.

## 4. Segnali e soglie per criterio

| Criterio | Segnale | Soglia |
|---|---|---|
| SLO-01 | versione, tag e note di release | Cargo.toml/Cargo.lock 0.8.0; sezioni EN/IT; `release_notes.py --check v0.8.0` e test Python verdi |
| SLO-02 | suite, mutanti e binari | suite locale e CI verdi; mutanti invariati; quattro archivi costruiti |
| UX-01 | changelog e traduzioni | sezione 0.8.0 in EN e IT; `check_translations` senza errori |
| SLO-04 | CI reale | run CI verde della PR e del tag, registrato come kind ci |

## 5. Risorse

- **Allarme** (ready): la notifica GitHub di workflow fallito, verificata il 2026-11-18 con la feature 013.
- **Dashboard** (ready): le pagine Actions e Releases; evidenza la suite finale (log 03).

## 6. Test non funzionali

- **load**: escluso, perché non c'è nessun servizio.
- **resilience**: suite completa con fmt, Clippy, test Rust, doctor, test Python, traduzioni e `release_notes.py --check v0.8.0` (log 03).
- **security**: escluso, perché nessun gate, percorso, decisione o permesso cambia.

## 7. Rollback

- **Trigger**: workflow fallito dopo la creazione della release, archivio mancante, checksum errato, `doctor` fallito o regressione bloccante rispetto alla 0.7.0.
- **Procedura**:
  1. `gh release delete v0.8.0 --cleanup-tag --yes`;
  2. correzione;
  3. release `v0.8.1`.

  La v0.7.0 resta disponibile e i formati di progetto sono invariati.
- **Verifica**: `gh release view v0.8.0` fallisce e la release successiva supera la promozione.
- **Reperibile**: Marco Martorana.

## 8. Comunicazioni

La PR #32 è pubblica e contiene piano, versione, changelog ed evidenze. Il manutentore ha richiesto la release v0.8.0 in chat il 2026-12-28.
