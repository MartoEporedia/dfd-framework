# Note di review – 015-pilot-gaps

Rilievi semantici dell'agente, da affiancare al report strutturale `design-review.md`. Non sono una decisione.

- Rischio principale (SEC-03): tre punti rendono un gate meno esigente. Per ognuno il piano deve avere un test sul caso disonesto:
  - `--kind ci` con un comando che non esegue un run, o che esce 0 su un run fallito (va documentato che l'esito è l'exit del comando del progetto);
  - `regression: false` su un task che cambia codice coperto da un criterio con verifica red/green;
  - data dell'epic solo giorno nel futuro.
- G8 introduce un nuovo blocco: va limitato ai domini creati con la nuova versione, altrimenti tutti i progetti esistenti si fermano dopo l'aggiornamento.
- G6 cambia il fingerprint dei domini con lockfile: le feature approvate diventano `stale-review` una volta. Effetto voluto ma visibile, da annunciare nel CHANGELOG e nella release.
- Dimensione: dieci lacune in tre giorni sono al limite dell'appetite; l'ordine del piano deve permettere di rilasciare A e B senza C.
- Verifica finale: ripetere sul pilota martoranamarco-site la registrazione della CI e lo `status`, perché i test della CLI non provano che l'attrito sia sparito per un agente.

## Rilievi aggiuntivi (2026-12-05)

Proposta di esito: approved-with-conditions. Non è una decisione.

- C1 (G4): "regression: false su un criterio la cui verifica nel design dice red/green" non ha un segnale strutturale: `criteria[].verification` è testo libero e in questo design.json è la stessa frase ("Red/green per ogni lacuna...") per tutti i criteri, quindi ogni task con `regression: false` risulterebbe errore oppure il controllo diventa una ricerca di parole. Serve un campo esplicito (per esempio `criteria[].regression: false` nel design, approvato in review) o togliere la regola.
- C2 (G7): "giornata intera" va definita: per il controllo "non futura" vale l'inizio del giorno in UTC; dire come si confronta con le altre date se un controllo di cronologia la usa.
- C3 (G6): elencare i lockfile per manifest (package.json → package-lock.json, npm-shrinkwrap.json, yarn.lock, pnpm-lock.yaml, bun.lock/bun.lockb; Cargo.toml → Cargo.lock; pyproject.toml → poetry.lock, uv.lock, pdm.lock; composer.json → composer.lock; Gemfile → Gemfile.lock; go.mod → go.sum) e cosa succede con più lockfile presenti.
- C4 (G8): `Config` ha `deny_unknown_fields`: il campo nuovo in `config.json` fa rifiutare il dominio alle CLI 0.3.x. Accettabile ma da scrivere nel CHANGELOG, come per G6.
- Le note precedenti (casi disonesti per SEC-03, G8 solo per i domini nuovi, stale-review da G6, rilascio A+B senza C, verifica sul pilota) restano valide e sono già coperte da spec §3/§6; vanno trasformate in task del piano.
