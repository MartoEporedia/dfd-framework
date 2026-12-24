# DFD risk assessment

Risk: "medium"
Route: "full-proportional"

- security: "low" — Controllo di integrità delle evidenze, non di accesso: non concede approvazioni; un log costruito apposta per contenere i nomi resta fuori scope (offuscamento deliberato), come per i marcatori della 008.
- reliability: "medium" — La corrispondenza dei nomi di test nei log è euristica: formati diversi dei runner possono dare falsi negativi che bloccano un gate legittimo; dichiarare i test cambia il fingerprint di design e invalida review esistenti.
- cost: "low" — Lettura di log già presenti e hashati; nessuna dipendenza né esecuzione di comandi del progetto.
- business: "medium" — Il toolkit è distribuito come release GitHub (feature 011): un nuovo blocco cambia il comportamento per chi adotta. Mitigato dal solo avviso per le feature con design senza test dichiarati.
- architecture: "medium" — Nuovo campo facoltativo nel contratto condiviso design.json (test per criterio, incluso nel fingerprint del criterio), nuova regola bloccante nel gate di sviluppo e nuova sezione matrice nell'output di status/verify e nei report di review di sviluppo e release.

A single Medium dimension follows light; new services follow full complete.
