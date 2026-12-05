---
name: dfd-specify
description: Scrivere o aggiornare una specifica di feature DFD dopo l'assessment del rischio, collegando obiettivi, criteri DoD, test e guardrail.
---

<!-- dfd-language --> [English](../../../skills/dfd-specify/SKILL.md) | [Italiano](SKILL.md)

# Specifica guidata dalla DoD

Leggere stato e rischio della feature, `.dfd/domains/<dominio>/dod.md`, `criteria.json`, `guardrails.md`, `process.md` e `templates/` dello stesso dominio. Usare `.dfd/kit/templates/contratto_toolkit.md` per il formato strutturato. Leggere `.dfd/kit/processo-e2e.md` solo per chiarire i prerequisiti del design.

1. Verificare con `dfd setup --domain <dominio>` che la Fase 0 sia pronta; completare le lacune con `dfd-setup`. Verificare che il rischio sia completo e attuale con `dfd status <id>`. Se cambia il rischio, aggiornare `risk.json` e rieseguire `assess`.
2. Usare `dfd specify <id>` per creare o riprendere gli artefatti. La CLI non sovrascrive una specifica; restituisce i dubbi aperti se esiste già. Usare il template locale del dominio.
3. Costruire la specifica iterativamente. Registrare dubbi, assunzioni e alternative in `design.json.open_questions`; formulare domande mirate, incorporare le risposte in entrambi gli artefatti e ripetere il ciclo. Procedere intanto sulle sezioni indipendenti. Non chiedere di riconfermare risposte già espresse e non trasformare assunzioni in fatti. Rimuovere un dubbio solo quando chiarito e conservarne l'esito nella specifica. La presenza di dubbi non impedisce di lavorare alla bozza; blocca il gate di approvazione. Riportare le parole del richiedente alla lettera, con fonte e data, e tenere le proprie scelte come assunzioni; fare al massimo tre domande alla volta, ciascuna con opzioni concrete e il default per primo.
4. Compilare `spec.md` con contesto, obiettivo, ambito, scenari, contratti, rischi e piano di test. Per light usare il dettaglio necessario al cambiamento. Per full dettagliare dipendenze, failure mode, sicurezza, SLO, costo e validazione futura del rilascio. Restare proporzionati al rischio. Definire la reazione agli stati non previsti: fallimento esplicito e osservabile e recupero, mai prosecuzione silenziosa o default inventati. Applicare i vincoli per tipo di cambiamento della DoD di dominio pertinenti, come vincoli e non come casi da elencare. Ogni verifica prevista indica un risultato osservabile; evitare "correttamente", "funziona" o "come previsto" fuori da una citazione.
5. Compilare `design.json` in coerenza con il Markdown: owner, obiettivo, metriche di successo, riferimento all'epic, criteri applicabili/esclusi, test e guardrail. Usare solo criteri presenti nella DoD del dominio. Ogni criterio `changes` deve essere valutato; ogni esclusione deve essere motivata. Le lacune `baseline` non coinvolte dal cambiamento restano nel piano di adozione.
6. Per ogni criterio applicabile descrivere implementazione e verifica prevista. La verifica è un piano, non un test già eseguito. Se il progetto verifica il criterio con casi di accettazione (test come dati), scriverli ora, prima del codice, e dichiararli in `criteria[].acceptance`: sono parte del design e il responsabile li leggerà alla review. Conservare domande aperte come tali; non inventare approvazioni dell'epic, metriche di produzione o risultati CI.
7. Eseguire `dfd review-design <id>` per rilevare lacune strutturali. Aggiornare entrambi gli artefatti quando cambia il design. Completare script della suite e workflow CI dichiarati tra i `suite_entrypoints` prima della review di design: aggiungere un passo CI dopo cambia il fingerprint del design e richiede la riconferma. Per un criterio verificato solo da misure prima e dopo, senza un comportamento che possa fallire prima, proporre `"regression": false` in `design.json` motivandolo in `spec.md`.

Presentare la specifica e i punti aperti per la review. Non trasformare il completamento dei documenti in approvazione del design.

In modalità `supervised`/`autonomous` scrivere i dubbi nella coda con `dfd ask` invece di chiederli in chat; usare voci bloccanti per le scelte che fermano la fase. Una voce bloccante di design rende il gate `awaiting-answer` finché non si esegue `dfd answer`.
