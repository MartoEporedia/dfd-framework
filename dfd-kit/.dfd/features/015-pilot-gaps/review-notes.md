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
