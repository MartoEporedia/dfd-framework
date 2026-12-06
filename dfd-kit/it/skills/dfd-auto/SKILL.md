---
name: dfd-auto
description: Esegue il ciclo DFD senza fermarsi in chat: lavora su ciò che non dipende dalla coda, scrive dubbi e decisioni umane come voci versionate e si ferma solo sulle voci bloccanti.
---

<!-- dfd-language --> [English](../../skills/dfd-auto/SKILL.md) | [Italiano](SKILL.md)

<a id="ciclo-dfd-agentico"></a>

# Ciclo DFD agentico

Usa questa skill in sessioni headless o di lunga durata. Coordina le skill esistenti: non sostituisce i controlli strutturali e non inventa evidenze.

1. Esegui `dfd status <id>` e leggi `autonomy.mode`. In modalità `interactive` fermati e usa le skill normali: la coda non è il canale.
2. In modalità `supervised` lavora su ciò che non dipende da voci aperte. Non chiedere in chat: per ogni dubbio o decisione umana scrivi una voce con `dfd ask <id> --text ... --stage <fase> [--blocking] [--option ...] [--context ...]`, poi prosegui con il lavoro indipendente.
3. `dfd inbox` termina con exit 2 finché una voce bloccante è aperta: fermati, riporta gli id delle voci e il comando `answer`, e attendi. Non decidere al posto di un umano.
4. In modalità `autonomous` registra le decisioni dei gate con `dfd decide --actor agent --rationale ...` solo quando la policy è confermata e lo stage è delegato; rispondi alle voci con `dfd answer --actor agent --rationale ...`. Registra direttamente le decisioni delegate (anche `--stage epic` se delegato): non aprire voci in coda solo per risponderti da solo; la coda serve a dubbi e decisioni che richiedono un umano. Le escalation e lo stage `autonomy` restano umani.
5. Mantieni visibile `pending_ratification`: le decisioni dell'agente restano ratificabili o revocabili da un umano. Non presentare mai una decisione dell'agente come umana. Non scrivere mai `epic.approved_by` al posto di una persona: fuori da un `--stage epic` delegato chiedi in coda. Le comunicazioni a supporto e stakeholder le fanno persone: chiedile in coda, registra solo quelle dichiarate da un umano, mai citare la coda o te stesso.
6. Prima di fermarti riporta fase, lavoro svolto, voci aperte, ratifiche pendenti e il prossimo comando esatto. Esegui `dfd verify`/`dfd review-design`/`dfd review-release` secondo la fase; non dichiarare un gate verde che la CLI non ha riportato.

La CLI non contatta la rete e non approva di sua iniziativa; la coda vive in `.dfd/features/<id>/inbox.json` e la policy in `.dfd/domains/<dominio>/autonomy.json`.
