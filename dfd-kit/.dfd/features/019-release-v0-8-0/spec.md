# Specifica di Feature – Release di manutenzione v0.8.0

> **Stato**: in review di design
> **Data creazione**: 2026-12-28
> **Proprietari**: manutentore del repository
> **Servizio / Dominio**: dfd-kit
> **Epic / Ticket**: richiesta del manutentore in chat il 2026-12-28 ("Intendevo la 0.8.0, preparala tu da main"), dopo l'approvazione della release v0.8.0 espressa il 2026-12-25

## 1. Contesto, obiettivo e ambito

- Problema e valore atteso: il manutentore vuole pubblicare la versione 0.8.0 a partire da `main`. Al 2026-12-28 `main` coincide con il commit della release `v0.7.0` (`f3f4b6d`): non esistono modifiche funzionali non pubblicate. La feature prepara e porta una release di manutenzione, allineando versione e changelog al canale di distribuzione GitHub senza cambiare comportamento.
- Metriche di successo:
  - `Cargo.toml` e `Cargo.lock` dichiarano `0.8.0`;
  - `release_notes.py --check v0.8.0` e `check_translations.py` passano;
  - suite, mutanti e CI restano verdi;
  - la release `v0.8.0` pubblica i quattro archivi, `SHA256SUMS` e il binario dichiara `dfd 0.8.0`.
- Componenti modificati: `Cargo.toml`, `Cargo.lock`, `CHANGELOG.md`, `it/CHANGELOG.md`, `i18n/documents.json` (manifest delle traduzioni) e artefatti DFD/release sotto `dfd-kit/.dfd/features/019-release-v0-8-0/`.
- Fuori scope: modifiche a CLI, skill, template, schema JSON o comportamento; nuove dipendenze; tag e pubblicazione prima della decisione umana di release.
- Nel brownfield: si riusano il workflow Release, lo script `release_notes.py`, la suite e il processo DFD esistenti; nessuna lacuna baseline influenza l'intervento.

## 2. Classificazione del rischio

- Riferimento all'assessment: [risk.md](risk.md).
- Rischio e percorso: tutte le dimensioni low → percorso light.
- Motivazioni e dati ancora mancanti: il cambiamento è limitato a versione, changelog e metadati di release; nessun comportamento o gate della CLI cambia.

## 3. Comportamenti e contratti

- Scenari principali e criteri di accettazione:
  1. La versione del pacchetto `dfd-kit` è `0.8.0` in `Cargo.toml` e `Cargo.lock`.
  2. `CHANGELOG.md` e `it/CHANGELOG.md` contengono la sezione `## [0.8.0] - 2026-12-28` con una voce che dichiara l'assenza di modifiche funzionali rispetto alla 0.7.0.
  3. `python3 scripts/release_notes.py --check v0.8.0` termina con 0 e le note contengono le sezioni English e Italiano.
  4. `python3 scripts/check_translations.py` termina con 0 e il manifest riflette il nuovo changelog.
  5. Suite completa, doctor e mutanti restano verdi; la CI della PR e il workflow Release risultano verdi.
- Errori, failure mode e comportamenti degradati: versione, tag e changelog incoerenti fanno fallire `release_notes.py --check` e il workflow Release; il workflow non sovrascrive release esistenti. Se la CI o una suite falliscono, la promozione si ferma e la release non viene pubblicata.
- API, eventi, dati e dipendenze coinvolti: nessuna API o schema cambia; la stringa `dfd --version` diventa `0.8.0`.
- Compatibilità e migrazioni: nessuna migrazione; i formati di progetto e gli artefatti restano quelli della 0.7.0.

## 4. Allineamento alla DoD del dominio

| Criterio DoD | Applicabilità | Implementazione o motivo di esclusione | Verifica prevista |
|---|---|---|---|
| OBS-01 | esclusa | Nessun cambiamento a diagnostica, exit code o stato dei gate. | — |
| OBS-02 | esclusa | Nessun nuovo criterio di comportamento o evidenza di sviluppo; le evidenze della release restano registro e log reali. | — |
| SEC-01 | esclusa | Nessun percorso, symlink o input nuovo. | — |
| SEC-02 | esclusa | Nessuna installazione o scrittura utente nuova. | — |
| SEC-03 | esclusa | Nessuna modifica a decisioni o policy di autonomia; la decisione di release resta umana. | — |
| SLO-01 | applicabile | Versione e changelog coerenti con il tag; `release_notes.py --check v0.8.0` verifica la corrispondenza. | Test Python di `release_notes` con `-v`, `--check v0.8.0`, `check_translations`. |
| SLO-02 | applicabile | Suite, fmt, Clippy, doctor, test Python, traduzioni, mutanti e CI devono restare verdi. | Suite locale e CI reale della PR e del workflow Release. |
| SLO-03 | esclusa | Nessuna scrittura nuova o concorrente. | — |
| COST-01 | esclusa | Nessuna dipendenza, runtime o servizio nuovo. | — |
| COST-02 | esclusa | Nessun nuovo controllo oltre alla suite e alla CI già esistenti. | — |
| UX-01 | applicabile | Changelog EN e IT aggiornati con la stessa sezione; manifest delle traduzioni riallineato. | `check_translations` e test di `release_notes` sulla sezione bilingue. |
| UX-02 | esclusa | Skill e adapter non cambiano. | — |
| SLO-04 | applicabile | CI richiesta dalla policy di dominio: log reale su PR e tag. | `dfd exec --kind ci` su PR e workflow Release. |
| UX-03 | esclusa | Nessun cambiamento alle skill o agli harness; i piloti esistenti non sono modificati. | — |

## 5. Guardrail e decisioni

- Guardrail: nessuna modifica funzionale a CLI e skill; nessuna nuova dipendenza; preservare formati e compatibilità 0.7.0; il workflow Release non sovrascrive release esistenti.
- Eccezioni motivate, responsabili e decisioni: release di manutenzione senza modifiche funzionali rispetto alla 0.7.0, richiesta dal manutentore il 2026-12-28.
- Collegamenti: [contratto del toolkit](../../domains/dfd-kit/templates/contratto_toolkit.md), workflow `.github/workflows/release.yml`.

## 6. Test e validazione prevista

- Test funzionali: nessun comportamento nuovo; la verifica del versionamento usa i test Python di `scripts/release_notes.py` e `release_notes.py --check v0.8.0`.
- Test non funzionali: suite completa (fmt, Clippy, test Rust, doctor, test Python, traduzioni), mutanti curati e CI reale.
- Verifiche manuali: ispezione delle note generate per la 0.8.0 in EN e IT.
- Validazione: promozione della release GitHub con archivio `dfd-macos-arm64`, checksum, `dfd --version` = 0.8.0 e `dfd doctor` riuscito.
