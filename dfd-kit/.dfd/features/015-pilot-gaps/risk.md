# DFD risk assessment

Risk: "high"
Route: "full-complete"

- security: "medium" — La registrazione della CI non deve permettere di attestare run inesistenti o di altri commit; la conferma della Fase 0 è una decisione umana che la CLI registra senza autenticare (SEC-03).
- reliability: "high" — Cambiano gate e invalidazioni: un errore può approvare evidenze non pertinenti (falso verde) o bloccare feature valide; richiede red/green per ogni gate toccato e mutanti mirati.
- cost: "low" — Nessuna dipendenza o servizio nuovo; l'eventuale lettura della CI usa gh già presente, senza rete nella CLI se si registra da file.
- business: "medium" — Tocca il flusso quotidiano degli agenti negli harness: meno attrito (CI, avvisi) ma anche nuovi blocchi (conferma della Fase 0, lifecycle esplicito) che possono fermare progetti esistenti.
- architecture: "medium" — Aggiunge un comando o un'opzione per registrare la CI, cambia il calcolo del fingerprint (lockfile, suite_entrypoints) e lo stato della Fase 0; contratto JSON e schemi da estendere in modo compatibile.

A single Medium dimension follows light; new services follow full complete.
