# Configurazione Rollout – Release GitHub v0.5.0 di dfd-kit

> **Stato**: in review
> **Data creazione**: 2026-12-06
> **Proprietari**: Marco Martorana (manutentore)
> **Servizio / Dominio**: dfd-kit
> **Riferimenti**: [spec.md](spec.md), [rollout.json](rollout.json), PR #27, CI run 47671798565

## 1. Panoramica

Minor release con la modalità agentica della feature 016:

- policy `autonomy.json` per dominio (interactive, supervised, autonomous) con conferma umana dello stage `autonomy`;
- coda versionata `inbox.json` con `dfd ask`, `dfd inbox`, `dfd answer` e gate `awaiting-answer`;
- decisioni dell'agente con `decide --actor agent`, rationale, impronta della policy e voci collegate;
- ratifica/revoca, esclusione da `independent_review`, attore in status e report;
- skill `dfd-auto` e documentazione EN/IT delle tre modalità.

Contiene i quattro archivi (Linux x86_64 musl, macOS arm64, macOS x86_64, Windows x86_64), un `SHA256SUMS` complessivo e le note EN/IT della sezione `0.5.0`, con la nota di incompatibilità per le CLI precedenti.

- **Ambiente**: GitHub Releases del repository pubblico.
- **Revisione**: commit di merge della PR #27 su `main`; il workflow di release riesegue tutta la CI sul commit del tag.
- **Dove la versione deve essere in uso**: sul Mac del manutentore (`~/.local/bin/dfd`), installata dal binario `dfd-macos-arm64` della release.

## 2. Controllo dell'esposizione

Nessun feature flag: senza tag `v0.5.0` non esiste release. Il push del tag controlla l'esposizione; il rollback elimina release e tag.

## 3. Strategia

La strategia è diretta, in una sola fase al 100%.

- **Promozione**:
  - workflow Release verde;
  - quattro archivi e `SHA256SUMS`;
  - `dfd-macos-arm64` scaricato, con checksum verificato, `dfd --version` uguale a 0.5.0 e `dfd doctor` riuscito con 13 skill;
  - note EN e IT della 0.5.0, compresa la nota di aggiornamento.
- **Stop**: workflow fallito, archivio mancante, checksum non corrispondente o `doctor` fallito.

## 4. Segnali e soglie per criterio

| Criterio | Segnale | Soglia |
|---|---|---|
| OBS-01 | messaggi di status, inbox e review | awaiting-answer, decisioni dell'agente e pending_ratification distinti; inbox exit 2 con voce bloccante; mutanti intercettati |
| OBS-02 | decisioni e risposte registrate | attore, rationale, autonomy_fingerprint e inbox_refs presenti; CI reale successiva al green |
| SEC-01 | percorsi di autonomy.json e inbox.json | solo percorsi previsti; symlink rifiutati; nessuna riscrittura su errore |
| SEC-02 | coda dopo ask e answer | voci esistenti preservate; domanda identica aperta non duplicata; scritture atomiche |
| SEC-03 | decisioni di setup, design e release | autonomia solo con conferma umana; decisioni dell'agente marcate, mai umane o indipendenti; evidenze invariate |
| SLO-01 | compatibilità | campi opzionali; decisioni senza actor valide come umane; incompatibilità dichiarata nel CHANGELOG |
| SLO-02 | suite, mutanti, binari | fmt, Clippy, 119 test, doctor 13 skill, test Python e traduzioni verdi; 108/108 mutanti; CI della PR e workflow Release verdi |
| SLO-03 | scritture concorrenti | primitive atomiche e lock anche per inbox.json e autonomy-decisions.json |
| COST-02 | costo delle verifiche | 16 mutanti nuovi solo sui gate toccati; CI nei tempi abituali |
| UX-01 | contratto, skill e documenti | tre modalità e cosa resta umano in EN e IT; check_translations senza errori |
| UX-02 | skill negli adapter | dfd-auto installata in tutti gli adapter; doctor verde sul binario rilasciato |

Prove headless con Claude Code `-p` eseguite prima del rilascio sul binario candidato (task-14, log 44), su un progetto Python di prova:

- **supervised**: dalla creazione della feature alla review di release in quattro tornate; l'agente si è fermato su sette voci bloccanti (epic, design, commit, comunicazione, release) chiuse dal banco e non ha registrato decisioni;
- **autonomous**: design e release approvati dall'agente (`actor: agent`, rationale, impronta della policy), fermo solo sulla comunicazione reale; ratifica umana di design e release, zero decisioni da ratificare; il downgrade della policy su una copia rende le decisioni dell'agente `stale-review`.

Le prove hanno fatto emergere i task 16 (dichiarazione in testa e note EN/IT anche con condizioni) e 17 (la ratifica del design non invalida la preparazione al rilascio), corretti prima del rilascio. Una prova con Codex resta dopo la pubblicazione.

## 5. Risorse

- **Allarme** (ready): la notifica GitHub di workflow fallito, attiva su GitHub e via email. Verificata il 2026-11-18 con la feature 013.
- **Dashboard** (ready): le pagine Actions e Releases. L'evidenza è il log CI della PR #27 (run 47671798565, log 47).

## 6. Test non funzionali

- **load**: escluso, perché non c'è nessun servizio.
- **resilience**: suite completa con fmt, Clippy, 119 test, doctor, test Python e traduzioni (log 45).
- **security**: il test `agent_decisions_require_confirmed_policy_and_are_marked` verifica policy confermata, attore marcato e invalidazione su cambio policy (log 29).

## 7. Rollback

- **Trigger**: workflow fallito dopo la creazione della release, archivio mancante, checksum errato, `doctor` fallito o regressione bloccante sui progetti esistenti.
- **Procedura**:
  1. `gh release delete v0.5.0 --cleanup-tag --yes`;
  2. correzione;
  3. release `v0.5.1`.

  La v0.4.0 resta disponibile; un progetto con decisioni dell'agente deve restare sulla 0.5.x perché la 0.4.0 rifiuta il campo `actor`.
- **Verifica**: `gh release view v0.5.0` fallisce e la release successiva supera la promozione.
- **Reperibile**: Marco Martorana.

## 8. Comunicazioni

La PR #27 è pubblica e contiene piano, implementazione ed evidenze. Il manutentore ha chiesto la pre-release in chat il 2026-12-06.
