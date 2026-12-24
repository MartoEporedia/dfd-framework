---
name: dfd-plan
description: Derivare un piano di sviluppo TDD dalla specifica DFD approvata, mappando task, criteri DoD, test e strumentazione prima dell'implementazione.
---

<!-- dfd-language --> [English](../../../skills/dfd-plan/SKILL.md) | [Italiano](SKILL.md)

# Piano di sviluppo DFD

Leggere `.dfd/kit/templates/contratto_toolkit.md`, il setup del dominio e gli artefatti della feature. Eseguire `dfd status <id>`: serve una review di design approvata o approvata con condizioni, ancora attuale. Chiarire eventuali condizioni che impediscono l'avvio; non autoapprovare il design.

Usare `dfd plan <id>`. Crea `plan.md`, `plan.json` ed `evidence.json` oppure riprende il lavoro esistente senza sovrascriverlo. I task iniziali provengono dai criteri applicabili del design: raffinarli in passi eseguibili, con owner, implementazione e verifica. Tutti i criteri applicabili devono essere coperti; non reintrodurre criteri esclusi. Allineare JSON e Markdown, includendo test funzionali, non funzionali e strumentazione pertinenti al rischio.

Un task che copre solo criteri dichiarati con regression false nel design approvato può impostare `"regression": false` e una `regression_justification` che nomini la misura; `verify` richiede allora il suo green e la suite finale, ma nessun red. Non usarlo mai per saltare il red su codice con un comportamento da far fallire. Un workflow CI non ancora tra i `suite_entrypoints` è un cambiamento di design: pianificarne la riconferma. Ogni test dichiarato in `criteria[].tests` deve essere eseguito nel green di almeno un task che copre il criterio: scegliere comandi di verifica dei task che eseguano quei test.

Registrare dubbi in `plan.json.open_questions`, chiarirli iterativamente e conservarne l'esito nel piano. Se cambiano ambito, criteri o decisioni del design, aggiornare prima la specifica e riconfermare la review pertinente. Dopo una nuova approvazione usare `dfd plan <id> --refresh`: aggiorna il riferimento al design preservando i task; rivederli e rigenerare le evidenze coinvolte.

Presentare task e condizioni aperte, poi proseguire con `dfd-implement`. Il piano è un artefatto di lavoro, non prova dell'esecuzione dei test.

Leggere lifecycle.json del dominio e includere la suite finale locale o CI richiesta nel piano; una transizione di modalità invalida review, piano ed evidenze e richiede rivalutazione.

Il percorso rapido usa il solo record del cambiamento: non generare un piano separato. Il lavoro individuale non richiede PR o review indipendente; applicare tali vincoli solo se configurati.
