# DFD risk assessment

Risk: "high"
Route: "full-complete"

- security: "high" — Chiude un falso positivo di attribuzione: oggi l'agente può scrivere in design.json un'approvazione dell'epic attribuita a una persona e dichiarare come comunicazione una voce della coda; il gate deve rendere ogni approvazione dell'epic una decisione registrata con attore (SEC-03).
- reliability: "medium" — Tocca il gate di review-design per tutte le nuove feature e la validazione del rollout: un errore blocca feature legittime o lascia passare un'approvazione dell'epic non registrata; le feature esistenti devono restare invariate.
- cost: "low" — Nessuna dipendenza, rete o servizio AI nella CLI.
- business: "medium" — Ogni nuova feature richiede un passo in più (decisione registrata sull'epic) e le comunicazioni di rollout diventano più severe: attrito per chi usa DFD in modalità interattiva, da documentare bene.
- architecture: "medium" — Nuovo stage epic in decide e nella policy di autonomia, nuovo file epic-decisions.json per feature e nuovo flag in state.json; nessun servizio nuovo, stessi meccanismi di fingerprint e ratifica della 016.

A single Medium dimension follows light; new services follow full complete.
