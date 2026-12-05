# Configurazione Rollout – Release GitHub v0.4.0 di dfd-kit

> **Stato**: in review  
> **Data creazione**: 2026-12-05  
> **Proprietari**: Marco Martorana (manutentore)  
> **Servizio / Dominio**: dfd-kit  
> **Riferimenti**: [spec.md](spec.md), [rollout.json](rollout.json), PR #25 (feature 015) e #26 (release v0.4.0), CI run 47503052377

## 1. Panoramica

Minor release con le lacune emerse dal pilota reale della 0.3.0 (ondata 3):

- `dfd exec --kind ci`;
- messaggio green-only per i criteri cambiati;
- avviso riassuntivo sui file non dichiarati;
- lockfile nel fingerprint di design;
- data dell'epic senza ora;
- avviso sul lifecycle di default;
- conferma umana della Fase 0;
- task senza red per criteri di sola misura.

Contiene i quattro archivi (Linux x86_64 musl, macOS arm64, macOS x86_64, Windows x86_64), un `SHA256SUMS` complessivo e le note EN/IT della sezione `0.4.0`, con due note di aggiornamento.

- **Ambiente**: GitHub Releases del repository pubblico.
- **Revisione**: il commit di merge della PR #26 su `main`, con il contenuto funzionale della PR #25 (merge `5c941ed`). Il workflow di release riesegue tutta la CI sul commit del tag.
- **Dove la versione deve essere in uso**: sul Mac del manutentore (`~/.local/bin/dfd`), installata dal binario `dfd-macos-arm64` della release.

## 2. Controllo dell'esposizione

Nessun feature flag: senza tag `v0.4.0` non esiste release. Il push del tag controlla l'esposizione; il rollback elimina release e tag.

## 3. Strategia

La strategia è diretta, in una sola fase al 100%.

- **Promozione**:
  - workflow verde;
  - quattro archivi e `SHA256SUMS`;
  - `dfd-macos-arm64` scaricato, con checksum verificato, `dfd --version` uguale a 0.4.0 e `dfd doctor` riuscito;
  - note EN e IT con le note di aggiornamento.
- **Stop**: workflow fallito, archivio mancante, checksum non corrispondente o `doctor` fallito.

## 4. Segnali e soglie per criterio

| Criterio | Segnale | Soglia |
|---|---|---|
| OBS-01 | messaggi di verify/status/setup | green-only con red valido; un avviso riassuntivo; avviso lifecycle; mutanti intercettati |
| OBS-02 | check ci con `dfd exec --kind ci` | log e snapshot reali; ci prima del green non basta |
| SEC-01 | lockfile nel fingerprint | solo accanto ai manifest dichiarati, dentro il progetto |
| SEC-02 | file del progetto | nessuna riscrittura dalla CLI |
| SEC-03 | decisioni umane | Fase 0 confermata solo con `dfd decide --stage setup --human-confirmed`; `regression: false` senza motivazione è errore |
| SLO-01 | progetti esistenti | suite verde; domini esistenti con avviso; cambio di fingerprint annunciato |
| SLO-02 | job quality, mutations, binaries | tutti success nella PR di release e nel workflow Release; 92 mutanti intercettati |
| COST-02 | costo delle verifiche | 16 mutanti nuovi; CI nei tempi abituali |
| UX-01 | note e contratto | sezioni EN e IT della 0.4.0; `check_translations` senza errori |
| UX-02 | skill | `dfd doctor` riuscito sul binario rilasciato |

La ripetizione del percorso sul pilota martoranamarco-site, prevista nella verifica del design, si fa dopo la pubblicazione con il binario rilasciato; non condiziona la promozione.

## 5. Risorse

- **Allarme** (ready): la notifica GitHub di workflow fallito, attiva su GitHub e via email. È stata verificata il 2026-11-18 con la feature 013.
- **Dashboard** (ready): le pagine Actions e Releases. L'evidenza è il log CI della PR #26 (run 47504678070).

## 6. Test non funzionali

- **load**: escluso, perché non c'è nessun servizio.
- **resilience**: suite completa con fmt, Clippy, 104 test, doctor, test Python e traduzioni (log 25).
- **security**: il test `phase_zero_needs_a_human_confirmation_on_new_domains` verifica che la Fase 0 non si confermi senza decisione umana dichiarata (log 16).

## 7. Rollback

- **Trigger**: workflow fallito dopo la creazione della release, archivio mancante, checksum errato, `doctor` fallito o regressione bloccante sui progetti esistenti.
- **Procedura**:
  1. `gh release delete v0.4.0 --cleanup-tag --yes`;
  2. correzione;
  3. release `v0.4.1`.

  La v0.3.1 resta disponibile. Un progetto creato con la 0.4.0 torna alla 0.3.1 togliendo `setup_review` da `.dfd/config.json`.
- **Verifica**: `gh release view v0.4.0` fallisce e la release successiva supera la promozione.
- **Reperibile**: Marco Martorana.

## 8. Comunicazioni

La PR #26 è pubblica e contiene il piano della v0.4.0. Il manutentore ha chiesto la release in chat il 2026-12-05.
