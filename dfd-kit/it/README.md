<!-- dfd-language --> [English](../README.md) | [Italiano](README.md)

# DFD Kit

DFD usa la Definition of Done come contratto continuo tra specifica, test e validazione in produzione. **DFD Kit** porta il percorso dentro Claude Code, OpenCode, GitHub Copilot e Codex tramite skill condivise e artefatti nel repository.

## Sviluppare questo toolkit con DFD

Il dominio `dfd-kit` è configurato in modalità brownfield nella directory `dfd-kit/`, con skill Codex installate, e dal 2026-11-12 è in preparazione al rilascio: la CI GitHub Actions è richiesta prima della pre-release e ogni versione è una release GitHub. Per ogni sviluppo riprendere il [setup del dominio](../.dfd/domains/dfd-kit/process.md), la [DoD](../.dfd/domains/dfd-kit/dod.md) e l’[assessment di adozione](../.dfd/domains/dfd-kit/assessment.md), seguendo [CONTRIBUTING.md](CONTRIBUTING.md). La Fase 0 è confermata dal manutentore; la modalità agentica è stata provata in headless con Claude Code prima della 0.5.0.

## Provare il toolkit

La CLI `dfd` è un eseguibile Rust con skill e template incorporati. Per usarlo non servono Python, Node, jq o altri runtime. La CLI copre adozione, setup di dominio, rischio, specifica, review di design, sviluppo TDD, pre-release e review di release, più una modalità agentica opzionale (0.5.0), decisioni sull'epic (0.6.0) e test dei criteri con copertura (0.7.0). La release corrente è 0.8.0, release di manutenzione da main senza modifiche funzionali rispetto alla 0.7.0. Esecuzione del rollout e apprendimento post-release saranno fasi successive.

I binari per Linux x86_64 (musl), macOS arm64 e x86_64 e Windows x86_64 sono pubblicati nelle [release GitHub](https://github.com/MartoEporedia/dfd-framework/releases), con `SHA256SUMS` e le note del [changelog](CHANGELOG.md). Su altri sistemi compilare con `cargo build --locked --release`. Dopo aver ottenuto il binario per il proprio sistema, posizionarlo nel PATH con nome `dfd`, oppure invocarlo tramite il suo percorso.

```sh
dfd doctor
dfd --project /percorso/prodotto init --harness codex --domain checkout --mode brownfield
# Completare DoD, guardrail e convenzioni nella cartella del dominio
dfd --project /percorso/prodotto setup --domain checkout
dfd --project /percorso/prodotto feature 001-paypal --domain checkout --title "PayPal" --scope "Nuovo metodo di pagamento"
```

Su macOS/Linux il binario deve avere il permesso di esecuzione (`chmod +x dfd`); su Windows usare `dfd.exe`. Per compilare da sorgente e contribuire, vedere [CONTRIBUTING.md](CONTRIBUTING.md).

`init` prepara `.dfd/` e installa tredici skill: `dfd-init`, `dfd-setup`, `dfd-feature`, `dfd-assess`, `dfd-specify`, `dfd-auto`, `dfd-review-design`, `dfd-plan`, `dfd-implement`, `dfd-verify`, `dfd-pre-release`, `dfd-review-release`, `dfd-status`. `dfd-auto` coordina le sessioni headless/supervisionate tramite la coda e la policy di autonomia opzionali; i domini interattivi usano le skill normali. La Fase 0 è il riferimento condiviso del dominio, paragonabile alla constitution di SDD: definisce DoD, guardrail, template locali e convenzioni di processo. Compilare l'assessment di adozione e gli artefatti in `.dfd/domains/<dominio>/`, poi verificare con `dfd setup --domain <dominio>`. `specify` richiede un setup strutturalmente pronto; idea e rischio possono essere raccolti prima. Le lacune legacy fuori ambito restano nel piano di adozione. Le skill guidano l'agente dell'harness; la CLI esegue i controlli in modo deterministico.

| Harness | Opzione | Directory di installazione |
|---|---|---|
| Claude Code | `--harness claude-code` | `.claude/skills/` |
| OpenCode | `--harness opencode` | `.opencode/skills/` |
| GitHub Copilot | `--harness copilot` | `.github/skills/` |
| Codex | `--harness codex` | `.agents/skills/` |

Invocare le skill con la sintassi del proprio harness, per esempio `/dfd-init` in Claude Code o `$dfd-init` in Codex. L'installazione dei file è verificata dai test; discovery e comportamento dell'agente richiedono ancora un pilota negli harness reali.

È attivo un adapter per repository: `dfd install --harness claude-code` lo cambia senza perdere le feature. I file modificati dal team causano un conflitto esplicito, senza sovrascrittura. Le istruzioni esistenti (`AGENTS.md`, `CLAUDE.md`, Copilot) vengono preservate.

Nel brownfield partire da 1–2 domini pilota e 3–5 interventi, come descritto in [adozione.md](adozione.md). Le lacune baseline fuori ambito restano nel piano di adozione. Il gate distingue controlli automatici e decisione umana: una review superata diventa da riconfermare quando cambiano gli artefatti verificati.

Per formati JSON, comandi, regole di rischio e limiti del gate, vedere [il contratto del toolkit](templates/contratto_toolkit.md).

La specifica si costruisce in modo iterativo: `dfd specify <id>` crea gli artefatti oppure li riprende senza sovrascriverli, mostrando `open_questions` da `design.json`. Chiarire i dubbi con domande mirate e aggiornare insieme `spec.md` e `design.json`; i dubbi aperti impediscono l'approvazione del design, ma non la revisione della bozza. Il setup evolve allo stesso modo: modifiche a criteri pertinenti, guardrail o lifecycle richiedono riconferma delle review interessate; template e convenzioni descrittivi non invalidano le nuove review selettive. Le feature legacy mantengono il fingerprint conservativo.

Per domini creati con la versione precedente, rieseguire `init` con lo stesso dominio e modalità: aggiunge gli artefatti mancanti preservando quelli esistenti. I guardrail comuni in `.dfd/guardrails.md` restano disponibili; collegarli nei guardrail del dominio quando pertinenti.

## Apertura e sviluppo delle feature

`dfd-feature` guida la creazione di una feature, chiarendo titolo, dominio, ambito e tipo prima di chiamare `dfd feature`. Riprende gli interventi già esistenti; rischio e specifica seguono con le rispettive skill.

Dopo una review di design approvata e attuale:

```sh
dfd plan 001-paypal
# Raffinare plan.md e plan.json; usare dfd-implement nell'harness
# Eseguire il ciclo TDD registrando i check con dfd exec, oppure salvare log e compilare evidence.json
dfd exec 001-paypal --kind red --task task-1 -- cargo test checkout_metrics
dfd exec 001-paypal --kind green --task task-1 -- cargo test checkout_metrics
dfd exec 001-paypal --kind suite -- cargo test --locked
dfd verify 001-paypal
dfd status 001-paypal
```

`dfd-plan` deriva task e test dai criteri DoD applicabili. `dfd-implement` esegue lo sviluppo nell'harness: test rosso, codice, test verde, refactor e strumentazione. `dfd-verify` controlla le evidenze prima della pre-release. La CLI verifica copertura dei criteri, riferimenti al design/piano, esiti e hash dei log e dei file; esegue un comando del progetto solo con `dfd exec`, richiesto esplicitamente, e non certifica l'autenticità dei risultati dichiarati. Con `source_roots` la suite finale è legata allo snapshot dei file e ogni green ai fingerprint dei suoi criteri. Una suite CI ancora da eseguire lascia lo sviluppo aperto solo se richiesta dalla policy del dominio; in development-only una suite finale locale tracciata consente development-complete.

`status` espone separatamente gate di design e gate di sviluppo e indica la prossima skill. Esce con 2 quando un gate mostrato è bloccato e lo elenca in `blocking`; `effective_phase` deriva la fase dai gate attuali. Con una review `stale-review`, `changes` elenca componenti e file cambiati dopo l’ultima decisione; `warnings` riporta i marcatori sospetti nei log verdi (test saltati, `FAILED` con exit 0). Quando design, piano, codice o log cambiano, le evidenze interessate devono essere aggiornate dopo nuove verifiche. Dopo una nuova approvazione del design, `dfd plan <id> --refresh` riallinea il piano preservando i task. `ready-for-pre-release` significa che si può preparare il rilascio; non lo approva.

Per installare le nuove skill in un progetto già inizializzato, usare il binario aggiornato ed eseguire `dfd install --harness <adapter>`.

Dalla 0.7.0, le feature create da quella versione (`criterion_tests` in state.json) devono dichiarare almeno un test in `criteria[].tests` per ogni criterio applicabile, oppure `tests: []` con una giustificazione per la verifica manuale, prima della review di design; la review di design blocca se manca questa dichiarazione. In sviluppo, un test dichiarato assente dal log green più recente dei task che coprono il criterio blocca il gate. `status` e `verify` espongono `development.coverage`, una matrice criterio → test → log green riportata anche nelle review di sviluppo e di release; le feature create prima ricevono solo avvisi. Per schema e regole di ricerca esatte vedere il [contratto](templates/contratto_toolkit.md).

## Pre-release e review di release

Con sviluppo verificato e attuale, usare `dfd-pre-release` per preparare artefatto, revisione, fasi di esposizione, criteri di promozione/stop, rollback, on-call, allarmi e dashboard. La skill usa il template locale e permette di chiarire i dubbi iterativamente. Registrare evidenze dei test non funzionali pertinenti e riferimenti alle comunicazioni realmente effettuate.

```sh
dfd pre-release 001-paypal
# Completare rollout.md e rollout.json con la skill dfd-pre-release
dfd review-release 001-paypal
# Dopo la decisione del responsabile umano:
dfd decide 001-paypal --stage release --decision approved --reviewer "TL" --role tech-lead --note "Review di release effettuata" --human-confirmed
dfd status 001-paypal
```

`dfd-review-release` usa la checklist light/full del dominio. Un controllo strutturale positivo attende ancora la decisione umana. Le risorse ancora da attivare possono avere un piano esplicito, ma richiedono `approved-with-conditions`; `status` ne mostra le attivazioni e le condizioni. Il gate di release vive in `release.gate`, separato da design e sviluppo, con uno storico di decisioni dedicato.

Dopo cambiamenti allo sviluppo, rieseguire le verifiche precedenti e `dfd pre-release <id> --refresh`, che conserva il piano e aggiorna i riferimenti. La review di release va riconfermata dopo modifiche agli artefatti verificati. La CLI prepara e controlla i documenti: configurazione dei servizi, comunicazioni e rollout si svolgono negli strumenti del team con l'autorizzazione pertinente.

## Modalità agentica

Per default ogni dominio è `interactive`: i dubbi passano dalla chat e solo un umano registra le decisioni dei gate. Un dominio può dichiarare `.dfd/domains/<dominio>/autonomy.json`:

```json
{
  "schema_version": 1,
  "mode": "supervised",
  "agent": "claude-code headless",
  "stages": ["setup", "design", "release"],
  "escalate": [{"dimension": "security", "level": "high"}]
}
```

- `supervised`: l'agente continua sul lavoro che non dipende da te e scrive dubbi e decisioni nella coda versionata `.dfd/features/<id>/inbox.json`; si ferma solo sulle voci bloccanti e le decisioni dei gate restano umane.
- `autonomous`: l'agente può anche registrare le decisioni degli `stages` delegati con `dfd decide --actor agent --rationale ...`, marcate `actor: agent`; `escalate` riporta la decisione a un umano quando il rischio raggiunge il livello indicato.

La policy vale solo dopo la conferma di un umano; lo stage `autonomy` non è mai delegabile e, fino alla conferma (o dopo ogni modifica del file), il dominio si comporta come `supervised`:

```sh
dfd decide --stage autonomy --domain checkout --decision approved --reviewer "TL" --role tech-lead --note "Policy di autonomia rivista" --human-confirmed
dfd ask 001-paypal --text "Quale provider?" --option Stripe --option Adyen --blocking --stage design
dfd inbox            # esce con 2 finché una voce bloccante è aperta
dfd answer 001-paypal item-1 --choice 1 --human-confirmed
dfd status 001-paypal   # autonomy, awaiting, pending_ratification
```

I gate non cambiano: impronte, evidenze, cronologia TDD, CI e condizioni valgono anche per le decisioni dell'agente. Un cambio della policy invalida le decisioni dell'agente (Fase 0 compresa); le decisioni dell'agente non contano mai come review indipendente. Una decisione umana successiva sullo stesso stage ratifica (`approved`) o revoca (`changes-requested`) quella dell'agente; le review di release e le note generate dichiarano in testa un rilascio approvato dall'agente. La skill [dfd-auto](skills/dfd-auto/SKILL.md) guida il ciclo; i prompt pronti sono nel [README del framework](../../it/README.md#usare-dfd-nel-lavoro-quotidiano-i-prompt). I progetti con decisioni dell'agente richiedono la 0.5.0. Dalla 0.6.0 anche l'approvazione dell'epic di una nuova feature è una decisione (`dfd decide <id> --stage epic`, con il ruolo `product-owner` disponibile), delegabile all'agente solo come stage `epic`; le comunicazioni di rollout non possono citare la coda o l'agente.

## Organizzazione

Il toolkit è contenuto in `dfd-kit/`; nella radice del repository restano i documenti originali del framework. I documenti DFD, i template e gli esempi in questa directory sono le copie usate dal toolkit, con gli adattamenti necessari al workflow. La build li incorpora nel binario.

## Maturità e CI

Il dominio `dfd-kit` è in `release-preparation`: la CI GitHub Actions è richiesta prima della pre-release e ogni versione è una release GitHub. La modalità `development-only` chiude con `development-complete` e nessuna pre-release; il passaggio a `release-preparation` rivaluta rischio e policy CI e richiede la riconferma di review, piano ed evidenze invalidati. Vedere il [contratto](templates/contratto_toolkit.md).

## Fix rapidi, singolo sviluppatore e team

Per un fix circoscritto usare `dfd quick <id> --domain <dominio> --title "..." --owner "..."`: un solo record, rischio motivato e test di regressione pertinenti. Le modifiche editoriali richiedono una verifica utile, senza red artificiale. Il singolo dev non deve aprire PR o ottenere una review indipendente; il [contesto team](templates/collaborazione.md) è facoltativo. Cambiamenti critici o dubbi impongono light/full; `dfd promote <id> --to <feature-id>` conserva l’origine. Per comandi, gate e prove integrate vedere il [contratto](templates/contratto_toolkit.md#percorso-rapido).

## Scegliere la lingua

L’inglese è il default: un progetto senza `.dfd/language.json` usa l’inglese, e `init`/`install` lo salvano se non esiste una preferenza. Usare `dfd --lang it init ...` per un nuovo progetto italiano, o `dfd language it` per passare all’italiano un progetto esistente. `dfd language it` o `dfd language en` cambia preferenza e risorse gestite con l’adapter attuale. Anche `install --lang` salva la scelta; negli altri comandi `--lang` è un override temporaneo. La preferenza è in `.dfd/language.json`.

Documenti e template locali già presenti rimangono preservati, anche nella lingua originale; i nuovi domini usano quella selezionata. Per cambiare la lingua di un dominio esistente rivedere esplicitamente i suoi template. Comandi, chiavi JSON, enum, ID, exit code e testo utente restano invariati. Vedere [glossario e manutenzione](../../it/glossario.md).
