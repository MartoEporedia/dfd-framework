# Assessment del rischio DFD

Rischio: "high"
Percorso: "full-complete"

- security: "high" — L'agente può approvare il proprio lavoro, release inclusa: l'unica barriera è che l'abilitazione dell'autonomia sia una decisione umana dichiarata, che le decisioni dell'agente restino distinguibili e che le evidenze restino reali (SEC-03).
- reliability: "high" — Tocca tutti i gate di decisione (setup, design, release): un errore può far passare una decisione dell'agente dove la policy non la consente o farla sembrare umana (falso verde).
- cost: "low" — Nessuna dipendenza, rete o servizio AI nella CLI; l'orchestrazione resta nell'harness.
- business: "medium" — Cambia un principio del framework (solo un umano approva): utile per chi usa agenti headless, ma un uso sbagliato porta a rilasci senza occhi umani; serve documentazione chiara di cosa resta umano.
- architecture: "medium" — Nuovi file versionati (autonomy.json di dominio, inbox.json di feature), nuovi comandi (ask, inbox, answer) e un attore nelle decisioni; schema 1 esteso con campi opzionali, nessun servizio nuovo.

Una sola dimensione Medium segue light; nuovi servizi seguono full completo.
