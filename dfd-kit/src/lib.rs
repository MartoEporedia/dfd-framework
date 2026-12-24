mod autonomy;
pub mod cli;
mod collaboration;
mod development;
mod epic;
pub mod i18n;
mod inbox;
pub mod model;
mod quick;
mod release;
mod store;

use chrono::{DateTime, Utc};
use cli::{Cli, Command, Harness};
use model::*;
use regex::Regex;
use serde_json::{json, Value};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt, fs,
    ops::Range,
    sync::OnceLock,
};
use store::{hash, Store};

mod bundle {
    include!(concat!(env!("OUT_DIR"), "/bundle.rs"));
}
const SKILLS: [&str; 13] = [
    "dfd-init",
    "dfd-setup",
    "dfd-feature",
    "dfd-assess",
    "dfd-specify",
    "dfd-auto",
    "dfd-review-design",
    "dfd-plan",
    "dfd-implement",
    "dfd-verify",
    "dfd-pre-release",
    "dfd-review-release",
    "dfd-status",
];
const VERSION: &str = env!("CARGO_PKG_VERSION");

#[derive(Debug)]
pub struct Error(String);
impl Error {
    pub fn message(value: impl Into<String>) -> Self {
        Self(i18n::text(&value.into()))
    }
}
impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}
impl std::error::Error for Error {}
impl From<std::io::Error> for Error {
    fn from(error: std::io::Error) -> Self {
        Self(error.to_string())
    }
}
impl From<serde_json::Error> for Error {
    fn from(error: serde_json::Error) -> Self {
        Self(error.to_string())
    }
}
pub type Result<T> = std::result::Result<T, Error>;

fn slug(value: &str) -> Result<()> {
    static RE: OnceLock<Regex> = OnceLock::new();
    if value.len() > 64
        || !RE
            .get_or_init(|| Regex::new(r"^[a-z0-9]+(?:-[a-z0-9]+)*$").unwrap())
            .is_match(value)
    {
        return Err(Error::message(
            "Identificatore non valido: lowercase e trattini, massimo 64 caratteri.",
        ));
    }
    Ok(())
}
fn nonblank(value: &str) -> bool {
    !value.trim().is_empty()
}
fn resource(name: &str) -> Result<&'static str> {
    i18n::files()
        .iter()
        .find(|(path, _)| *path == name)
        .map(|(_, body)| *body)
        .ok_or_else(|| {
            Error::message(crate::localized_format!(
                "Risorsa incorporata assente: {name}",
                "Missing embedded resource: {name}",
                name = name
            ))
        })
}
fn config(store: &Store) -> Result<Config> {
    let config: Config = store.json(".dfd/config.json")?;
    let mut seen = BTreeSet::new();
    for domain in &config.domains {
        slug(domain)?;
        if !seen.insert(domain) {
            return Err(Error::message("Domini duplicati in config.json."));
        }
    }
    Ok(config)
}
fn adoption(store: &Store, domain: &str) -> Result<Adoption> {
    slug(domain)?;
    let adoption: Adoption = store.json(&format!(".dfd/domains/{domain}/adoption.json"))?;
    if adoption.current_level > 3
        || adoption.target_level > 3
        || adoption
            .areas
            .keys()
            .map(String::as_str)
            .collect::<BTreeSet<_>>()
            != AREAS.into_iter().collect()
    {
        return Err(Error::message(
            "Assessment di adozione non valido: livelli 0–3 e sei aree richieste.",
        ));
    }
    for (name, area) in &adoption.areas {
        if matches!(area.status, AdoptionStatus::Observed)
            && (area.evidence.is_empty() || area.evidence.iter().any(|source| !nonblank(source)))
        {
            return Err(Error::message(crate::localized_format!(
                "Area osservata senza evidenze: {name}",
                "Observed area without evidence: {name}",
                name = name
            )));
        }
    }
    Ok(adoption)
}
fn state(store: &Store, id: &str) -> Result<State> {
    slug(id)?;
    let state: State = store.json(&format!(".dfd/features/{id}/state.json"))?;
    slug(&state.domain)?;
    if state.id != id || !nonblank(&state.title) || !nonblank(&state.scope) {
        return Err(Error::message(
            "Stato della feature incoerente o senza titolo/ambito.",
        ));
    }
    if !config(store)?.domains.contains(&state.domain) {
        return Err(Error::message(
            "Dominio della feature non registrato nel progetto.",
        ));
    }
    Ok(state)
}

pub fn classify(risk: &Risk, kind: Kind) -> Result<Classification> {
    if risk
        .dimensions
        .keys()
        .map(String::as_str)
        .collect::<BTreeSet<_>>()
        != DIMENSIONS.into_iter().collect()
    {
        return Err(Error::message(
            "Sono richieste esattamente le cinque dimensioni DFD.",
        ));
    }
    let missing: Vec<String> = DIMENSIONS
        .iter()
        .filter(|name| {
            let dimension = &risk.dimensions[**name];
            dimension.level.is_none() || !nonblank(&dimension.rationale)
        })
        .map(|name| name.to_string())
        .collect();
    if !missing.is_empty() {
        return Ok(Classification {
            risk: None,
            route: None,
            missing,
        });
    }
    let levels: Vec<Level> = risk
        .dimensions
        .values()
        .filter_map(|item| item.level)
        .collect();
    let level = if levels.contains(&Level::High) {
        Level::High
    } else if levels
        .iter()
        .filter(|level| **level == Level::Medium)
        .count()
        >= 2
    {
        Level::Medium
    } else {
        Level::Low
    };
    let route = if kind == Kind::NewService || level == Level::High {
        Route::FullComplete
    } else if level == Level::Medium {
        Route::FullProportional
    } else {
        Route::Light
    };
    Ok(Classification {
        risk: Some(level),
        route: Some(route),
        missing,
    })
}
fn assessment_fingerprint(store: &Store, state: &State) -> Result<String> {
    Ok(hash(&serde_json::to_vec(&json!({
        "risk": store.hash(&format!(".dfd/features/{}/risk.json", state.id))?, "kind": state.kind,
    }))?))
}
fn current_risk(store: &Store, state: &State) -> Result<Classification> {
    let risk: Risk = store.json(&format!(".dfd/features/{}/risk.json", state.id))?;
    let result = classify(&risk, state.kind)?;
    if !result.missing.is_empty()
        || state.assessment_hash.as_deref() != Some(&assessment_fingerprint(store, state)?)
    {
        return Err(Error::message(
            "Assessment assente o modificato: completare risk.json ed eseguire assess.",
        ));
    }
    if state.risk != result.risk || state.route != result.route {
        return Err(Error::message(
            "Stato incoerente con il rischio: rieseguire assess.",
        ));
    }
    Ok(result)
}

fn install(store: &Store, harness: Harness) -> Result<Value> {
    doctor()?;
    let old = if store.path(".dfd/install.json")?.exists() {
        store.json::<Manifest>(".dfd/install.json")?
    } else {
        Manifest {
            schema_version: 1,
            version: VERSION.into(),
            harness: harness.name().into(),
            files: BTreeMap::new(),
        }
    };
    let mut payload = BTreeMap::new();
    for (relative, body) in i18n::files() {
        payload.insert(format!(".dfd/kit/{relative}"), *body);
        if let Some(skill) = relative.strip_prefix("skills/") {
            payload.insert(format!("{}/{skill}", harness.directory()), *body);
        }
    }
    // Validate all ownership and conflicts before changing any managed file.
    for (relative, expected) in &old.files {
        let is_skill = Harness::ALL.iter().any(|adapter| {
            relative.starts_with(&format!("{}/dfd-", adapter.directory()))
                && relative.ends_with("/SKILL.md")
        });
        if !relative.starts_with(".dfd/kit/") && !is_skill {
            return Err(Error::message(crate::localized_format!(
                "Voce non gestibile nel manifest: {relative}",
                "Unmanaged manifest entry: {relative}",
                relative = relative
            )));
        }
        let path = store.path(relative)?;
        if path.exists() && (!path.is_file() || store.hash(relative)? != *expected) {
            return Err(Error::message(crate::localized_format!(
                "Installazione annullata; file modificato preservato: {relative}",
                "Installation cancelled; modified file preserved: {relative}",
                relative = relative
            )));
        }
    }
    for relative in payload.keys() {
        if store.path(relative)?.exists() && !old.files.contains_key(relative) {
            return Err(Error::message(crate::localized_format!(
                "Installazione annullata; file non gestito preservato: {relative}",
                "Installation cancelled; unmanaged file preserved: {relative}",
                relative = relative
            )));
        }
    }
    for adapter in Harness::ALL {
        let directory = store.path(adapter.directory())?;
        if !directory.exists() {
            continue;
        }
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let name = entry.file_name().to_string_lossy().into_owned();
            if !name.starts_with("dfd-") {
                continue;
            }
            let relative = format!("{}/{name}/SKILL.md", adapter.directory());
            let path = store.path(&relative)?;
            if path.exists() && !old.files.contains_key(&relative) {
                return Err(Error::message(crate::localized_format!(
                    "Skill DFD non gestita nel percorso di compatibilità: {relative}",
                    "Unmanaged DFD skill in compatibility path: {relative}",
                    relative = relative
                )));
            }
        }
    }
    for (relative, content) in &payload {
        store.write(relative, content.as_bytes(), false)?;
    }
    for relative in old
        .files
        .keys()
        .filter(|relative| !payload.contains_key(*relative))
    {
        let path = store.path(relative)?;
        if path.exists() {
            fs::remove_file(&path)?;
        }
        // Do not remove supporting files belonging to the team.
        if relative.ends_with("/SKILL.md") {
            let _ = fs::remove_dir(path.parent().unwrap());
        }
    }
    let files = payload
        .iter()
        .map(|(path, body)| (path.clone(), hash(body.as_bytes())))
        .collect();
    store.save(
        ".dfd/install.json",
        &Manifest {
            schema_version: 1,
            version: VERSION.into(),
            harness: harness.name().into(),
            files,
        },
        false,
    )?;
    Ok(json!({"harness": harness.name(), "version": VERSION, "skills": SKILLS.len()}))
}

const DOMAIN_TEMPLATES: [&str; 8] = [
    "dod-estesa.md",
    "specifica_feature.md",
    "review_design.md",
    "review_design_light.md",
    "review_release.md",
    "review_release_light.md",
    "configurazione_rollout.md",
    "review_indice.md",
];

fn setup_files() -> Vec<String> {
    let mut files = vec!["guardrails.md".into(), "process.md".into()];
    files.extend(
        DOMAIN_TEMPLATES
            .iter()
            .map(|name| format!("templates/{name}")),
    );
    files
}

fn lifecycle(store: &Store, domain: &str) -> Result<Lifecycle> {
    let relative = format!(".dfd/domains/{domain}/lifecycle.json");
    if !store.path(&relative)?.exists() {
        return Ok(Lifecycle {
            schema_version: 1,
            mode: LifecycleMode::ReleasePreparation,
            ci_required: true,
            rationale: crate::i18n::text(
                "Compatibilità legacy: CI richiesta prima della pre-release.",
            ),
            log_markers: None,
            suite_entrypoints: vec![],
            source_roots: vec![],
            source_excludes: None,
            acceptance_roots: vec![],
        });
    }
    let policy: Lifecycle = store.json(&relative)?;
    if !nonblank(&policy.rationale)
        || (policy.mode == LifecycleMode::DevelopmentOnly && policy.ci_required)
    {
        return Err(Error::message("Policy lifecycle: motivare la modalità e la scelta CI; development-only richiede ci_required false."));
    }
    Ok(policy)
}

fn setup_errors(store: &Store, domain: &str) -> Result<Vec<String>> {
    slug(domain)?;
    if !config(store)?.domains.contains(&domain.to_string()) {
        return Err(Error::message("Dominio non inizializzato: eseguire init."));
    }
    let root = format!(".dfd/domains/{domain}");
    let mut errors = vec![];
    let policy = lifecycle(store, domain)?;
    let mut roots = BTreeSet::new();
    for path in &policy.source_roots {
        let exists = store.path(path).ok().is_some_and(|file| file.exists());
        if !roots.insert(path) || !exists {
            errors.push(crate::localized_format!(
                "Fase 0: radice del codice assente, duplicata o fuori dal progetto: {path}.",
                "Phase 0: source root missing, duplicated or outside the project: {path}.",
                path = path
            ));
        }
    }
    let mut acceptance = BTreeSet::new();
    for path in &policy.acceptance_roots {
        let exists = store.path(path).ok().is_some_and(|file| file.exists());
        if !acceptance.insert(path) || !exists {
            errors.push(crate::localized_format!(
                "Fase 0: radice dei casi di accettazione assente, duplicata o fuori dal progetto: {path}.",
                "Phase 0: acceptance root missing, duplicated or outside the project: {path}.",
                path = path
            ));
        }
    }
    let mut entrypoints = BTreeSet::new();
    for path in &policy.suite_entrypoints {
        let file = store.path(path).ok().is_some_and(|file| file.is_file());
        if !entrypoints.insert(path) || !file {
            errors.push(crate::localized_format!(
                "Fase 0: entrypoint della suite assente, duplicato o fuori dal progetto: {path}.",
                "Phase 0: suite entrypoint missing, duplicated or outside the project: {path}.",
                path = path
            ));
        }
    }
    collaboration::policy(store, domain)?;
    for file in ["dod.md", "guardrails.md", "process.md"] {
        let relative = format!("{root}/{file}");
        if !store.path(&relative)?.is_file() {
            errors.push(crate::localized_format!(
                "Fase 0: manca {relative}; eseguire init e completare il setup.",
                "Phase 0: missing {relative}; run init and complete setup.",
                relative = relative
            ));
            continue;
        }
        let body = store.read(&relative)?;
        if !nonblank(&body)
            || [
                "TODO",
                "YYYY-MM-DD",
                "[Prodotto / Dominio / Servizio]",
                "[Product / Domain / Service]",
            ]
            .iter()
            .any(|marker| body.contains(marker))
        {
            errors.push(crate::localized_format!(
                "Fase 0: completare {relative}.",
                "Phase 0: complete {relative}.",
                relative = relative
            ));
        }
    }
    for name in DOMAIN_TEMPLATES {
        let relative = format!("{root}/templates/{name}");
        if !store.path(&relative)?.is_file() || !nonblank(&store.read(&relative)?) {
            errors.push(crate::localized_format!(
                "Fase 0: template locale assente o vuoto: {relative}.",
                "Phase 0: local template missing or empty: {relative}.",
                relative = relative
            ));
        }
    }
    let relative = format!("{root}/criteria.json");
    if !store.path(&relative)?.is_file() {
        errors.push(crate::localized_format!(
            "Fase 0: manca {relative}.",
            "Phase 0: missing {relative}.",
            relative = relative
        ));
        return Ok(errors);
    }
    let catalog: Catalog = store.json(&relative)?;
    if catalog.criteria.is_empty() {
        errors.push(crate::i18n::text("Fase 0: catalogo DoD vuoto."));
    }
    let dod = format!("{root}/dod.md");
    let dod_ids = if store.path(&dod)?.is_file() {
        criterion_ids(&store.read(&dod)?)
    } else {
        BTreeSet::new()
    };
    let mut ids = BTreeSet::new();
    for item in &catalog.criteria {
        if !valid_criterion(&item.id)
            || !nonblank(&item.statement)
            || item.statement.contains("TODO")
        {
            errors.push(crate::localized_format!(
                "Fase 0: criterio non valido: {}.",
                "Phase 0: invalid criterion: {}.",
                item.id
            ));
        }
        if !ids.insert(item.id.clone()) {
            errors.push(crate::localized_format!(
                "Fase 0: criterio duplicato: {}.",
                "Phase 0: duplicate criterion: {}.",
                item.id
            ));
        }
        if !dod_ids.contains(&item.id) {
            errors.push(crate::localized_format!(
                "Fase 0: criterio {} assente in dod.md.",
                "Phase 0: criterion {} missing in dod.md.",
                item.id
            ));
        }
    }
    for id in dod_ids.difference(&ids) {
        errors.push(crate::localized_format!(
            "Fase 0: criterio {id} assente nel catalogo.",
            "Phase 0: criterion {id} missing from catalog.",
            id = id
        ));
    }
    Ok(errors)
}

/// Inputs of the Phase 0 confirmation (feature 015, G8): domain DoD, catalog, guardrails,
/// process, lifecycle policy and the project guardrails. A missing file hashes as absent.
fn setup_snapshot(store: &Store, domain: &str) -> Result<Snapshot> {
    let mut hashes = Snapshot::new();
    for file in [
        "dod.md",
        "criteria.json",
        "guardrails.md",
        "process.md",
        "lifecycle.json",
    ] {
        let relative = format!(".dfd/domains/{domain}/{file}");
        let current = if store.path(&relative)?.is_file() {
            store.hash(&relative)?
        } else {
            "absent".into()
        };
        hashes.insert(relative, current);
    }
    hashes.insert(
        ".dfd/guardrails.md".into(),
        store.hash(".dfd/guardrails.md")?,
    );
    Ok(hashes)
}
fn setup_decisions(store: &Store, domain: &str) -> Result<Vec<Decision>> {
    let relative = format!(".dfd/domains/{domain}/setup-decisions.json");
    if !store.path(&relative)?.exists() {
        return Ok(vec![]);
    }
    Ok(store.json::<SetupDecisions>(&relative)?.decisions)
}
/// Gate of the Phase 0 confirmation, with changes when stale. None when no confirmation
/// applies: domain initialized by an earlier CLI and never confirmed.
fn setup_confirmation(store: &Store, domain: &str) -> Result<Option<(&'static str, Value)>> {
    let decisions = setup_decisions(store, domain)?;
    let required = config(store)?
        .setup_review
        .iter()
        .any(|name| name == domain);
    let Some(latest) = decisions.last() else {
        return Ok(required.then_some(("awaiting-human-review", Value::Null)));
    };
    let current = setup_snapshot(store, domain)?;
    if latest.fingerprint != hash(&serde_json::to_vec(&current)?) {
        return Ok(Some(("stale-review", snapshot_changes(latest, &current))));
    }
    // Feature 016, task-15: like design and release, a Phase 0 confirmed by the
    // agent no longer holds once the autonomy policy changes.
    if latest.actor == Some(Actor::Agent)
        && latest.autonomy_fingerprint != autonomy::effective(store, domain)?.fingerprint
    {
        return Ok(Some(("stale-review", Value::Null)));
    }
    Ok(Some((
        match latest.decision {
            Verdict::ChangesRequested => "changes-requested",
            _ => "ready",
        },
        Value::Null,
    )))
}
/// Error for design gates when the Phase 0 of the domain is not confirmed.
fn setup_confirmation_error(store: &Store, domain: &str) -> Result<Option<String>> {
    Ok(match setup_confirmation(store, domain)? {
        Some((gate, _)) if gate != "ready" => Some(crate::localized_format!(
            "Fase 0 del dominio {domain} non confermata ({gate}): rivedere DoD, guardrail e processo e registrare la decisione umana con dfd decide --stage setup --domain {domain}.",
            "Phase 0 of domain {domain} not confirmed ({gate}): review DoD, guardrails and process and record the human decision with dfd decide --stage setup --domain {domain}.",
            domain = domain,
            gate = gate
        )),
        _ => None,
    })
}
fn setup_status(store: &Store, domain: &str) -> Result<Value> {
    let errors = setup_errors(store, domain)?;
    let mut warnings = Vec::new();
    // Feature 015, G9: name the default policy instead of applying it silently.
    if !store
        .path(&format!(".dfd/domains/{domain}/lifecycle.json"))?
        .exists()
    {
        warnings.push(crate::localized_format!(
            "Manca .dfd/domains/{domain}/lifecycle.json: si applica il default release-preparation con CI richiesta prima della pre-release. Creare il file per dichiarare la policy del dominio.",
            "Missing .dfd/domains/{domain}/lifecycle.json: the default release-preparation with CI required before pre-release applies. Create the file to declare the domain policy.",
            domain = domain
        ));
    }
    let mut gate = if errors.is_empty() {
        "ready"
    } else {
        "blocked"
    };
    let mut changes = Value::Null;
    match setup_confirmation(store, domain)? {
        Some((confirmation, listed)) if errors.is_empty() => {
            gate = confirmation;
            changes = listed;
        }
        Some(_) => {}
        None => warnings.push(crate::localized_format!(
            "Fase 0 non confermata da un umano: dopo la review di DoD, guardrail e processo registrarla con dfd decide --stage setup --domain {domain}.",
            "Phase 0 not confirmed by a human: after reviewing DoD, guardrails and process record it with dfd decide --stage setup --domain {domain}.",
            domain = domain
        )),
    }
    let mut output = json!({"domain":domain,"phase":"domain-setup","gate":gate,"errors":errors,
        "warnings":warnings,"lifecycle":lifecycle(store, domain)?,
        "decisions":setup_decisions(store, domain)?,
        "next":if gate == "ready" {"dfd-assess"} else {"dfd-setup"}});
    if !changes.is_null() {
        output["changes"] = changes;
    }
    Ok(output)
}
/// `dfd decide --stage setup --domain <domain>`: human confirmation of Phase 0.
fn decide_setup(store: &Store, domain: &str, mut input: HumanDecision) -> Result<(Value, i32)> {
    if !config(store)?.domains.iter().any(|name| name == domain) {
        return Err(Error::message(crate::localized_format!(
            "Dominio non registrato: {domain}.",
            "Domain not registered: {domain}.",
            domain = domain
        )));
    }
    let errors = setup_errors(store, domain)?;
    if input.verdict != Verdict::ChangesRequested && !errors.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "Gate non approvabile: {}",
            "Gate cannot be approved: {}",
            errors.join("; ")
        )));
    }
    if !input.files.is_empty() {
        return Err(Error::message(
            "--file vale per le review di feature, non per la Fase 0.",
        ));
    }
    if !input.inbox.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--inbox vale per le decisioni di design e release, non per la Fase 0.",
            "--inbox applies to design and release decisions, not Phase 0."
        )));
    }
    let mut autonomy_fingerprint = None;
    if input.actor == Some(Actor::Agent) {
        let grant = autonomy::decision_grant(
            store,
            domain,
            ReviewStage::Setup,
            None,
            input.rationale.as_deref(),
        )?;
        input.reviewer = grant.agent;
        autonomy_fingerprint = Some(grant.fingerprint);
    }
    let snapshot = setup_snapshot(store, domain)?;
    let mut decision = decision_record(input, hash(&serde_json::to_vec(&snapshot)?))?;
    decision.snapshot = snapshot;
    decision.autonomy_fingerprint = autonomy_fingerprint;
    let mut decisions = setup_decisions(store, domain)?;
    decisions.push(decision);
    store.save(
        &format!(".dfd/domains/{domain}/setup-decisions.json"),
        &SetupDecisions {
            schema_version: 1,
            decisions,
        },
        false,
    )?;
    setup(store, domain)
}

fn setup(store: &Store, domain: &str) -> Result<(Value, i32)> {
    let output = setup_status(store, domain)?;
    // Waiting for the human confirmation is not a structural block (as for review-design).
    let exit = if output["gate"] == "blocked" { 2 } else { 0 };
    Ok((output, exit))
}

fn init(store: &Store, harness: Harness, domain: &str, mode: Mode) -> Result<Value> {
    slug(domain)?;
    let mut config = if store.path(".dfd/config.json")?.exists() {
        config(store)?
    } else {
        Config {
            schema_version: 1,
            mode,
            domains: vec![],
            created_at: Utc::now(),
            setup_review: vec![],
        }
    };
    if config.mode != mode {
        return Err(Error::message(
            "Progetto già inizializzato in un'altra modalità.",
        ));
    }
    let domain_root = format!(".dfd/domains/{domain}");
    let present = config.domains.iter().any(|name| name == domain);
    if store.path(&domain_root)?.exists() && !present {
        return Err(Error::message(
            "Dominio non registrato già presente: preservato.",
        ));
    }
    if present {
        adoption(store, domain)?;
    }
    // Preflight user artifact paths before installation.
    for file in ["dod.md", "criteria.json", "adoption.json", "assessment.md"] {
        store.path(&format!("{domain_root}/{file}"))?;
    }
    for file in setup_files() {
        store.path(&format!("{domain_root}/{file}"))?;
    }
    store.path(".dfd/guardrails.md")?;
    install(store, harness)?;
    if !present {
        store.write(
            &format!("{domain_root}/dod.md"),
            resource("templates/dod-estesa.md")?.as_bytes(),
            true,
        )?;
        store.save(
            &format!("{domain_root}/criteria.json"),
            &Catalog {
                schema_version: 1,
                criteria: vec![],
            },
            true,
        )?;
        let areas = AREAS
            .iter()
            .map(|name| {
                (
                    name.to_string(),
                    Area {
                        status: AdoptionStatus::Unknown,
                        evidence: vec![],
                        notes: String::new(),
                    },
                )
            })
            .collect();
        store.save(
            &format!("{domain_root}/adoption.json"),
            &Adoption {
                schema_version: 1,
                pilot: true,
                current_level: 0,
                target_level: if mode == Mode::Brownfield { 1 } else { 2 },
                areas,
                baseline_gaps: vec![],
                next_steps: vec![],
            },
            true,
        )?;
        store.write(
            &format!("{domain_root}/assessment.md"),
            resource("templates/assessment_adozione.md")?.as_bytes(),
            true,
        )?;
        config.domains.push(domain.to_string());
        config.setup_review.push(domain.to_string());
    }
    if !store.path(".dfd/guardrails.md")?.exists() {
        store.write(".dfd/guardrails.md", crate::i18n::text("# Guardrail del progetto\n\nTODO: collegare policy, architettura e vincoli esistenti.\n").as_bytes(), true)?;
    }
    for (file, source) in [
        ("guardrails.md", "guardrail_dominio.md"),
        ("process.md", "processo_dominio.md"),
    ] {
        let relative = format!("{domain_root}/{file}");
        if !store.path(&relative)?.exists() {
            store.write(
                &relative,
                resource(&format!("templates/{source}"))?.as_bytes(),
                true,
            )?;
        }
    }
    for name in DOMAIN_TEMPLATES
        .into_iter()
        .chain(["cambiamento_rapido.md", "collaborazione.md"])
    {
        let relative = format!("{domain_root}/templates/{name}");
        if !store.path(&relative)?.exists() {
            store.write(
                &relative,
                resource(&format!("templates/{name}"))?.as_bytes(),
                true,
            )?;
        }
    }
    store.save(".dfd/config.json", &config, false)?;
    Ok(
        json!({"domain": domain, "mode": mode, "harness": harness.name(), "next": crate::i18n::text("Completare la Fase 0 e verificare con dfd setup --domain <dominio>.")}),
    )
}

fn new_feature(
    store: &Store,
    id: &str,
    domain: &str,
    title: &str,
    scope: &str,
    kind: Kind,
    selective_review: bool,
) -> Result<Value> {
    slug(id)?;
    slug(domain)?;
    let config = config(store)?;
    if !config.domains.contains(&domain.to_string()) {
        return Err(Error::message("Dominio non inizializzato."));
    }
    let adoption = adoption(store, domain)?;
    if config.mode == Mode::Brownfield && !adoption.pilot && adoption.current_level < 2 {
        return Err(Error::message(
            "Dominio fuori dal pilota: definire esplicitamente l'ambito di adozione.",
        ));
    }
    if !nonblank(title) || !nonblank(scope) {
        return Err(Error::message("Titolo e ambito sono obbligatori."));
    }
    if quick::exists(store, id)? {
        return Err(Error::message("ID già usato da un record rapido."));
    }
    if store.path(&format!(".dfd/features/{id}"))?.exists() {
        return Err(Error::message(
            "Feature già presente: usare status per riprenderla.",
        ));
    }
    let state = State {
        schema_version: 1,
        id: id.into(),
        domain: domain.into(),
        title: title.into(),
        scope: scope.into(),
        kind,
        phase: "idea".into(),
        created_at: Utc::now(),
        risk: None,
        route: None,
        assessment_hash: None,
        decisions: vec![],
        selective_review,
        epic_decision: selective_review,
        criterion_tests: selective_review,
    };
    let dimensions = DIMENSIONS
        .iter()
        .map(|name| {
            (
                name.to_string(),
                RiskDimension {
                    level: None,
                    rationale: String::new(),
                },
            )
        })
        .collect();
    store.save(&format!(".dfd/features/{id}/state.json"), &state, true)?;
    store.save(
        &format!(".dfd/features/{id}/risk.json"),
        &Risk {
            schema_version: 1,
            dimensions,
        },
        true,
    )?;
    Ok(
        json!({"feature": id, "next": crate::i18n::text("Compilare risk.json, poi eseguire assess.")}),
    )
}

fn assess(store: &Store, id: &str) -> Result<(Value, i32)> {
    let mut state = state(store, id)?;
    let risk: Risk = store.json(&format!(".dfd/features/{id}/risk.json"))?;
    let result = classify(&risk, state.kind)?;
    state.risk = result.risk;
    state.route = result.route;
    state.phase = if result.missing.is_empty() {
        "assessed"
    } else {
        "idea"
    }
    .into();
    state.assessment_hash = if result.missing.is_empty() {
        Some(assessment_fingerprint(store, &state)?)
    } else {
        None
    };
    let mut report = crate::localized_format!(
        "# Assessment del rischio DFD\n\nRischio: {}\nPercorso: {}\n\n",
        "# DFD risk assessment\n\nRisk: {}\nRoute: {}\n\n",
        serde_json::to_string(&result.risk)?,
        serde_json::to_string(&result.route)?
    );
    for name in DIMENSIONS {
        let dimension = &risk.dimensions[name];
        report.push_str(&format!(
            "- {name}: {} — {}\n",
            serde_json::to_string(&dimension.level)?,
            dimension.rationale
        ));
    }
    report.push_str(&crate::i18n::text(
        "\nUna sola dimensione Medium segue light; nuovi servizi seguono full completo.\n",
    ));
    store.save(&format!(".dfd/features/{id}/state.json"), &state, false)?;
    store.write(
        &format!(".dfd/features/{id}/risk.md"),
        report.as_bytes(),
        false,
    )?;
    let exit = if result.missing.is_empty() { 0 } else { 2 };
    Ok((serde_json::to_value(result)?, exit))
}

fn specify(store: &Store, id: &str) -> Result<Value> {
    let mut state = state(store, id)?;
    let errors = setup_errors(store, &state.domain)?;
    if !errors.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "Setup del dominio incompleto: {}",
            "Incomplete domain setup: {}",
            errors.join("; ")
        )));
    }
    current_risk(store, &state)?;
    let spec_exists = store.path(&format!(".dfd/features/{id}/spec.md"))?.exists();
    let design_exists = store
        .path(&format!(".dfd/features/{id}/design.json"))?
        .exists();
    if spec_exists && design_exists {
        let design: Design = store.json(&format!(".dfd/features/{id}/design.json"))?;
        return Ok(
            json!({"feature":id,"resumed":true,"open_questions":design.open_questions,
            "next":crate::i18n::text("Riprendere spec.md e design.json: chiarire i dubbi e aggiornare entrambi iterativamente, poi review-design.")}),
        );
    }
    if spec_exists || design_exists {
        return Err(Error::message("Specifica parziale: preservata; ripristinare il file mancante prima di riprendere specify."));
    }
    let design = Design {
        schema_version: 1,
        owner: String::new(),
        objective: String::new(),
        business_metrics: vec![],
        epic: Epic {
            reference: String::new(),
            approved_by: String::new(),
            approved_at: String::new(),
        },
        criteria: vec![],
        test_plan: String::new(),
        guardrails: String::new(),
        open_questions: vec![],
    };
    store.save(&format!(".dfd/features/{id}/design.json"), &design, true)?;
    store.write(
        &format!(".dfd/features/{id}/spec.md"),
        store
            .read(&format!(
                ".dfd/domains/{}/templates/specifica_feature.md",
                state.domain
            ))?
            .as_bytes(),
        true,
    )?;
    state.phase = "design".into();
    store.save(&format!(".dfd/features/{id}/state.json"), &state, false)?;
    Ok(
        json!({"feature": id, "next": crate::i18n::text("Completare spec.md e design.json, poi review-design.")}),
    )
}

fn criterion_ids(markdown: &str) -> BTreeSet<String> {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"\b(?:OBS|SEC|SLO|COST|UX)-[0-9]{2,}\b").unwrap())
        .find_iter(markdown)
        .map(|item| item.as_str().to_string())
        .collect()
}
/// For each selected criterion, the dod.md units citing it (issues #5, feature 007),
/// read with a CommonMark parser: list items (with their sub-items), paragraphs outside
/// list items, table rows, headings and the section of each heading, up to the next
/// heading of the same or a higher level. Whitespace is normalized.
///
/// Fail closed: the whole dod.md is the dependency when it contains HTML, or when the
/// criterion has no defining unit of its own with at least four real words (a list
/// item or paragraph starting with the ID, a table row with the ID in its first cell,
/// or the section of a heading citing it).
fn selected_dod(markdown: &str, ids: &BTreeSet<&str>) -> BTreeMap<String, Vec<String>> {
    use pulldown_cmark::{Event, Options, Parser, Tag, TagEnd};
    #[derive(PartialEq)]
    enum Kind {
        Item,
        Paragraph,
        Row,
        Heading(usize),
        Section,
    }
    static NOISE: OnceLock<Regex> = OnceLock::new();
    static WORD: OnceLock<Regex> = OnceLock::new();
    let noise = NOISE
        .get_or_init(|| Regex::new(r"\b(?:OBS|SEC|SLO|COST|UX)-[0-9]{2,}\b|\[[ xX]\]").unwrap());
    let word = WORD.get_or_init(|| Regex::new(r"\p{Alphabetic}{3,}").unwrap());
    static LEADING_ID: OnceLock<Regex> = OnceLock::new();
    let leading_id = LEADING_ID
        .get_or_init(|| Regex::new(r"^\s*((?:OBS|SEC|SLO|COST|UX)-[0-9]{2,})\b").unwrap());
    static ID: OnceLock<Regex> = OnceLock::new();
    let id_pattern =
        ID.get_or_init(|| Regex::new(r"\b(?:OBS|SEC|SLO|COST|UX)-[0-9]{2,}\b").unwrap());
    static LEAD: OnceLock<Regex> = OnceLock::new();
    let lead = LEAD
        .get_or_init(|| Regex::new(r"^[\s>*_`\[]*(?:OBS|SEC|SLO|COST|UX)-[0-9]{2,}\b").unwrap());
    let normalize = |text: &str| text.split_whitespace().collect::<Vec<_>>().join(" ");
    let mut units: Vec<(Kind, Range<usize>)> = vec![];
    let mut first_cells: Vec<Range<usize>> = vec![];
    let mut texts: Vec<(usize, String)> = vec![];
    let mut html = false;
    let mut items = 0usize;
    let mut cell = 0usize;
    // Text as the reader sees it: escapes and entities decoded, inline markup joined,
    // blocks and line breaks separated.
    let mut rendered = String::new();
    for (event, range) in Parser::new_ext(markdown, Options::ENABLE_TABLES).into_offset_iter() {
        match &event {
            Event::Text(text) | Event::Code(text) => rendered.push_str(text),
            Event::End(
                TagEnd::Emphasis
                | TagEnd::Strong
                | TagEnd::Strikethrough
                | TagEnd::Link
                | TagEnd::Image,
            ) => {}
            Event::End(_) | Event::SoftBreak | Event::HardBreak | Event::Rule => {
                rendered.push('\n')
            }
            _ => {}
        }
        match event {
            Event::Start(Tag::Item) => {
                items += 1;
                units.push((Kind::Item, range));
            }
            Event::End(TagEnd::Item) => items -= 1,
            Event::Start(Tag::Paragraph) if items == 0 => {
                // Lines starting with a criterion ID ("OBS-01: ..." one per line form a
                // single CommonMark paragraph) open a unit of their own.
                let mut start = range.start;
                let mut offset = range.start;
                for line in markdown[range.clone()].split_inclusive('\n') {
                    if offset > start && lead.is_match(line) {
                        units.push((Kind::Paragraph, start..offset));
                        start = offset;
                    }
                    offset += line.len();
                }
                units.push((Kind::Paragraph, start..range.end));
            }
            Event::Start(Tag::TableHead | Tag::TableRow) => {
                cell = 0;
                units.push((Kind::Row, range));
            }
            Event::Start(Tag::TableCell) => {
                if cell == 0 {
                    first_cells.push(range);
                }
                cell += 1;
            }
            Event::Start(Tag::Heading { level, .. }) => {
                units.push((Kind::Heading(level as usize), range))
            }
            Event::Html(_) | Event::InlineHtml(_) => html = true,
            Event::Text(text) | Event::Code(text) => texts.push((range.start, text.into_string())),
            _ => {}
        }
    }
    static OBFUSCATED: OnceLock<Regex> = OnceLock::new();
    let obfuscated = OBFUSCATED
        .get_or_init(|| {
            Regex::new(r"\p{Cf}|(?:OBS|SEC|SLO|COST|UX)[\u{2010}-\u{2015}\u{2212}\u{FE58}\u{FE63}\u{FF0D}]")
                .unwrap()
        })
        .is_match(markdown);
    let headings: Vec<_> = units
        .iter()
        .filter_map(|(kind, range)| match kind {
            Kind::Heading(level) => Some((*level, range.clone())),
            _ => None,
        })
        .collect();
    for (index, (level, heading)) in headings.iter().enumerate() {
        // Only a heading citing a criterion binds its section.
        if criterion_ids(&markdown[heading.clone()]).is_empty() {
            continue;
        }
        let start = &heading.start;
        let end = headings[index + 1..]
            .iter()
            .find(|(next, _)| next <= level)
            .map_or(markdown.len(), |(_, next)| next.start);
        units.push((Kind::Section, *start..end));
    }
    let plain = |range: &Range<usize>| {
        texts
            .iter()
            .filter(|(offset, _)| range.contains(offset))
            .map(|(_, text)| text.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    let heading_text = |start: usize| {
        units
            .iter()
            .find(|(kind, range)| matches!(kind, Kind::Heading(_)) && range.start == start)
            .map(|(_, range)| plain(range))
            .unwrap_or_default()
    };
    let described = |text: &str| word.find_iter(&noise.replace_all(text, "")).count() >= 4;
    ids.iter()
        .map(|id| {
            let defines = |(kind, range): &(Kind, Range<usize>)| {
                let owns = match kind {
                    Kind::Item | Kind::Paragraph => leading_id
                        .captures(&plain(range))
                        .is_some_and(|c| &c[1] == *id),
                    Kind::Row => first_cells.iter().any(|cell| {
                        range.contains(&cell.start) && criterion_ids(&plain(cell)).contains(*id)
                    }),
                    Kind::Section => criterion_ids(&heading_text(range.start)).contains(*id),
                    Kind::Heading(_) => false,
                };
                owns && described(&plain(range))
            };
            // Every occurrence of the ID must lie inside a unit; otherwise (code blocks,
            // constructs that are not units) its text may escape: fail closed.
            let uncovered = id_pattern.find_iter(markdown).any(|found| {
                found.as_str() == *id
                    && !units
                        .iter()
                        .any(|(_, range)| range.contains(&found.start()))
            });
            // An ID shown to the reader but not found in the source (entities, escapes,
            // emphasis inside the ID, invisible or Unicode-hyphen variants): fail closed.
            let count = |text: &str| {
                id_pattern
                    .find_iter(text)
                    .filter(|f| f.as_str() == *id)
                    .count()
            };
            let hidden = obfuscated || count(markdown) != count(&rendered);
            let blocks = if html || hidden || uncovered || !units.iter().any(defines) {
                vec![normalize(markdown)]
            } else {
                units
                    .iter()
                    .map(|(_, range)| &markdown[range.clone()])
                    .filter(|source| criterion_ids(source).contains(*id))
                    .map(normalize)
                    .collect()
            };
            (id.to_string(), blocks)
        })
        .collect()
}
fn valid_criterion(value: &str) -> bool {
    static RE: OnceLock<Regex> = OnceLock::new();
    RE.get_or_init(|| Regex::new(r"^(?:OBS|SEC|SLO|COST|UX)-[0-9]{2,}$").unwrap())
        .is_match(value)
}
/// Specification text without quotations and code: requester's words quoted
/// verbatim may contain "TODO", template placeholders never sit in quotes.
fn without_quotations(markdown: &str) -> String {
    static RE: OnceLock<Regex> = OnceLock::new();
    let quoted = RE.get_or_init(|| Regex::new(r#"`[^`\n]*`|"[^"\n]*"|“[^”\n]*”"#).unwrap());
    let mut fenced = false;
    markdown
        .lines()
        .filter(|line| {
            if line.trim_start().starts_with("```") {
                fenced = !fenced;
                return false;
            }
            !fenced
        })
        .map(|line| quoted.replace_all(line, ""))
        .collect::<Vec<_>>()
        .join("\n")
}
fn validate_design(store: &Store, state: &State) -> Result<Vec<String>> {
    let mut errors = setup_errors(store, &state.domain)?;
    if let Err(error) = current_risk(store, state) {
        errors.push(error.to_string());
    }
    let root = format!(".dfd/features/{}", state.id);
    if !store.path(&format!("{root}/spec.md"))?.is_file()
        || !store.path(&format!("{root}/design.json"))?.is_file()
    {
        errors.push(crate::i18n::text("Specifica assente: eseguire specify."));
        return Ok(errors);
    }
    let design: Design = store.json(&format!("{root}/design.json"))?;
    let spec = store.read(&format!("{root}/spec.md"))?;
    let unquoted = without_quotations(&spec);
    for placeholder in ["TODO", "[Nome Feature]", "[Feature Name]", "YYYY-MM-DD"] {
        if unquoted.contains(placeholder) {
            errors.push(crate::i18n::text(
                "Specifica con placeholder da completare.",
            ));
            break;
        }
    }
    for (name, value) in [
        ("owner", &design.owner),
        ("objective", &design.objective),
        ("test_plan", &design.test_plan),
        ("guardrails", &design.guardrails),
    ] {
        if !nonblank(value) {
            errors.push(crate::localized_format!(
                "design.json: manca {name}.",
                "design.json: missing {name}.",
                name = name
            ));
        }
    }
    if design.business_metrics.is_empty()
        || design.business_metrics.iter().any(|value| !nonblank(value))
    {
        errors.push(crate::i18n::text(
            "Definire almeno una metrica di successo.",
        ));
    }
    if !nonblank(&design.epic.reference) || !nonblank(&design.epic.approved_by) {
        errors.push(crate::i18n::text(
            "Riferimento e approvazione dell'epic mancanti.",
        ));
    }
    if state.epic_decision {
        errors.extend(epic::gate_errors(store, state, &design)?);
    }
    match epic_date(&design.epic.approved_at) {
        Some(date) if date <= Utc::now() => {}
        _ => errors.push(crate::i18n::text(
            "Data approvazione epic non valida: usare ISO 8601 con timezone o YYYY-MM-DD, non futura.",
        )),
    }
    if !design.open_questions.is_empty() {
        errors.push(crate::i18n::text("Domande di design ancora aperte."));
    }
    let domain_root = format!(".dfd/domains/{}", state.domain);
    adoption(store, &state.domain)?;
    let catalog: Catalog = store.json(&format!("{domain_root}/criteria.json"))?;
    if catalog.criteria.is_empty() {
        errors.push(crate::i18n::text(
            "Catalogo DoD vuoto: adattare la DoD del dominio.",
        ));
        return Ok(errors);
    }
    let dod_ids = criterion_ids(&store.read(&format!("{domain_root}/dod.md"))?);
    let spec_ids = criterion_ids(&spec);
    let mut ids = BTreeSet::new();
    for item in &catalog.criteria {
        if !valid_criterion(&item.id) || !nonblank(&item.statement) {
            errors.push(crate::localized_format!(
                "Criterio DoD non valido: {}.",
                "Invalid DoD criterion: {}.",
                item.id
            ));
        }
        if !ids.insert(item.id.clone()) {
            errors.push(crate::localized_format!(
                "Criterio DoD duplicato: {}.",
                "Duplicate DoD criterion: {}.",
                item.id
            ));
        }
        if !dod_ids.contains(&item.id) {
            errors.push(crate::localized_format!(
                "Criterio {} non presente in dod.md.",
                "Criterion {} not present in dod.md.",
                item.id
            ));
        }
    }
    let mut covered = BTreeSet::new();
    let mut applicable = 0;
    for item in &design.criteria {
        if !ids.contains(&item.id) {
            errors.push(crate::localized_format!(
                "Criterio sconosciuto: {}.",
                "Unknown criterion: {}.",
                item.id
            ));
        }
        if !covered.insert(item.id.clone()) {
            errors.push(crate::localized_format!(
                "Criterio duplicato nella specifica: {}.",
                "Duplicate criterion in specification: {}.",
                item.id
            ));
        }
        match item.applicability {
            Applicability::Applicable => {
                applicable += 1;
                if !nonblank(&item.implementation) || !nonblank(&item.verification) {
                    errors.push(crate::localized_format!(
                        "Criterio {}: implementazione/verifica mancanti.",
                        "Criterion {}: missing implementation/verification.",
                        item.id
                    ));
                }
                if state.criterion_tests && item.tests.is_empty() && !nonblank(&item.justification)
                {
                    errors.push(crate::localized_format!(
                        "Criterio {}: dichiarare i test (criteria[].tests) o giustificare la verifica senza test automatici (justification).",
                        "Criterion {}: declare its tests (criteria[].tests) or justify verification without automated tests (justification).",
                        item.id
                    ));
                }
                if !spec_ids.contains(&item.id) {
                    errors.push(crate::localized_format!(
                        "Criterio {} non citato in spec.md.",
                        "Criterion {} not referenced in spec.md.",
                        item.id
                    ));
                }
            }
            Applicability::Excluded if !nonblank(&item.justification) => {
                errors.push(crate::localized_format!(
                    "Esclusione {} senza motivazione.",
                    "Exclusion {} has no justification.",
                    item.id
                ))
            }
            Applicability::Excluded => {}
        }
        if !item.acceptance.is_empty() && !matches!(item.applicability, Applicability::Applicable) {
            errors.push(crate::localized_format!(
                "Criterio {}: file di accettazione ammessi solo per criteri applicabili.",
                "Criterion {}: acceptance files are allowed only for applicable criteria.",
                item.id
            ));
        }
        if !item.tests.is_empty() && !matches!(item.applicability, Applicability::Applicable) {
            errors.push(crate::localized_format!(
                "Criterio {}: test ammessi solo per criteri applicabili.",
                "Criterion {}: tests are allowed only for applicable criteria.",
                item.id
            ));
        }
        let mut tests = BTreeSet::new();
        for test in &item.tests {
            if !nonblank(test) || !tests.insert(test.as_str()) {
                errors.push(crate::localized_format!(
                    "Criterio {id}: identificatore di test vuoto o duplicato: «{test}».",
                    "Criterion {id}: empty or duplicate test identifier: “{test}”.",
                    id = item.id,
                    test = test
                ));
            }
        }
        let mut declared = BTreeSet::new();
        for path in &item.acceptance {
            let regular = store
                .path(path)
                .ok()
                .and_then(|file| fs::symlink_metadata(file).ok())
                .is_some_and(|meta| meta.is_file());
            if !declared.insert(path) || !regular {
                errors.push(crate::localized_format!(
                    "Criterio {id}: file di accettazione assente, duplicato, non regolare o fuori dal progetto: {path}.",
                    "Criterion {id}: acceptance file missing, duplicated, not a regular file or outside the project: {path}.",
                    id = item.id,
                    path = path
                ));
            }
        }
    }
    for item in catalog
        .criteria
        .iter()
        .filter(|item| item.scope == CriterionScope::Changes && !covered.contains(&item.id))
    {
        errors.push(crate::localized_format!(
            "Criterio per il nuovo lavoro non valutato: {}.",
            "Criterion for new work has not been assessed: {}.",
            item.id
        ));
    }
    if applicable == 0 {
        errors.push(crate::i18n::text(
            "Collegare almeno un criterio DoD applicabile.",
        ));
    }
    for id in spec_ids.difference(&ids) {
        errors.push(crate::localized_format!(
            "Riferimento DoD sconosciuto in spec.md: {id}.",
            "Unknown DoD reference in spec.md: {id}.",
            id = id
        ));
    }
    Ok(errors)
}

/// Components → sha256 of a design, the context, and per-criterion detail of the
/// aggregated selective components (used only by snapshots, issue #6).
type Snapshot = BTreeMap<String, String>;
fn design_inputs(store: &Store, state: &State) -> Result<(Snapshot, Value, Snapshot)> {
    let mut detail = Snapshot::new();
    let mut hashes = BTreeMap::new();
    for file in ["spec.md", "design.json", "risk.json"] {
        let relative = format!(".dfd/features/{}/{file}", state.id);
        hashes.insert(relative.clone(), store.hash(&relative)?);
    }
    // Acceptance files are design dependencies, keyed by their path so that
    // `changes` names them. An unreadable design adds nothing: validation reports it.
    if let Ok(design) = store.json::<Design>(&format!(".dfd/features/{}/design.json", state.id)) {
        for criterion in &design.criteria {
            for path in &criterion.acceptance {
                hashes.insert(path.clone(), acceptance_hash(store, path)?);
            }
        }
    }
    if state.selective_review {
        let design: Design = store.json(&format!(".dfd/features/{}/design.json", state.id))?;
        let catalog: Catalog =
            store.json(&format!(".dfd/domains/{}/criteria.json", state.domain))?;
        let ids: BTreeSet<_> = design.criteria.iter().map(|c| c.id.as_str()).collect();
        let mut criteria: Vec<_> = catalog
            .criteria
            .iter()
            .filter(|c| ids.contains(c.id.as_str()))
            .collect();
        criteria.sort_by(|a, b| a.id.cmp(&b.id));
        hashes.insert(
            "selected-criteria".into(),
            hash(&serde_json::to_vec(&criteria)?),
        );
        for criterion in &criteria {
            detail.insert(
                format!(
                    ".dfd/domains/{}/criteria.json#{}",
                    state.domain, criterion.id
                ),
                hash(&serde_json::to_vec(criterion)?),
            );
        }
        // The DoD text people read is a dependency too (issue #5): for each selected
        // criterion, the dod.md blocks citing it, with whitespace normalized.
        let dod = store.read(&format!(".dfd/domains/{}/dod.md", state.domain))?;
        let selected = selected_dod(&dod, &ids);
        hashes.insert("selected-dod".into(), hash(&serde_json::to_vec(&selected)?));
        for (id, blocks) in &selected {
            detail.insert(
                format!(".dfd/domains/{}/dod.md#{id}", state.domain),
                hash(&serde_json::to_vec(blocks)?),
            );
        }
        let guardrails = format!(".dfd/domains/{}/guardrails.md", state.domain);
        hashes.insert(guardrails.clone(), store.hash(&guardrails)?);
    } else {
        for file in ["dod.md", "criteria.json", "adoption.json"] {
            let relative = format!(".dfd/domains/{}/{file}", state.domain);
            hashes.insert(relative.clone(), store.hash(&relative)?);
        }
        for file in setup_files() {
            let relative = format!(".dfd/domains/{}/{file}", state.domain);
            hashes.insert(
                relative.clone(),
                if store.path(&relative)?.is_file() {
                    store.hash(&relative)?
                } else {
                    "absent".into()
                },
            );
        }
    }
    // Absent policy preserves legacy fingerprints; creating or removing it invalidates reviews.
    let policy = format!(".dfd/domains/{}/lifecycle.json", state.domain);
    if store.path(&policy)?.exists() {
        hashes.insert(policy.clone(), store.hash(&policy)?);
        // Suite scripts are design dependencies (issue #4).
        for path in &lifecycle(store, &state.domain)?.suite_entrypoints {
            let current = match store.path(path) {
                Ok(file) if file.is_file() => store.hash(path)?,
                _ => "absent".into(),
            };
            hashes.insert(path.clone(), current);
            // Lockfiles next to a known manifest (feature 015, G6): only when present.
            for lockfile in manifest_lockfiles(store, path)? {
                let current = store.hash(&lockfile)?;
                hashes.insert(lockfile, current);
            }
        }
    }
    hashes.insert(
        ".dfd/guardrails.md".into(),
        store.hash(".dfd/guardrails.md")?,
    );
    if state.selective_review {
        hashes.insert(
            "project-context".into(),
            hash(&serde_json::to_vec(
                &json!({"mode":config(store)?.mode,"domain":state.domain}),
            )?),
        );
    } else {
        hashes.insert(".dfd/config.json".into(), store.hash(".dfd/config.json")?);
    }
    let notes = format!(".dfd/features/{}/review-notes.md", state.id);
    hashes.insert(
        notes.clone(),
        if store.path(&notes)?.exists() {
            store.hash(&notes)?
        } else {
            "absent".into()
        },
    );
    let context = json!({
        "id":state.id,"domain":state.domain,"title":state.title,"scope":state.scope,"kind":state.kind,"risk":state.risk,"route":state.route,
    });
    Ok((hashes, context, detail))
}
/// Design fingerprint of each criterion in design.json: its design entry, its catalog
/// entry and its DoD text (issue #3). Prose-only changes to the spec do not alter it.
fn criteria_fingerprints(store: &Store, state: &State) -> Result<BTreeMap<String, String>> {
    let design: Design = store.json(&format!(".dfd/features/{}/design.json", state.id))?;
    let catalog: Catalog = store.json(&format!(".dfd/domains/{}/criteria.json", state.domain))?;
    let dod = store.read(&format!(".dfd/domains/{}/dod.md", state.domain))?;
    let ids: BTreeSet<_> = design.criteria.iter().map(|c| c.id.as_str()).collect();
    let selected = selected_dod(&dod, &ids);
    let mut result = BTreeMap::new();
    for criterion in &design.criteria {
        let text = if state.selective_review {
            json!(selected.get(&criterion.id))
        } else {
            json!(hash(dod.as_bytes()))
        };
        let entry = catalog.criteria.iter().find(|c| c.id == criterion.id);
        let mut inputs = json!({"design":criterion,"catalog":entry,"dod":text});
        // Only when declared, so that criteria without acceptance keep their fingerprint.
        if !criterion.acceptance.is_empty() {
            let mut files = BTreeMap::new();
            for path in &criterion.acceptance {
                files.insert(path.clone(), acceptance_hash(store, path)?);
            }
            inputs["acceptance"] = json!(files);
        }
        result.insert(criterion.id.clone(), hash(&serde_json::to_vec(&inputs)?));
    }
    Ok(result)
}
/// sha256 of a declared acceptance file: "absent" when missing or not a regular
/// file, "invalid" when the path is not allowed; the design review reports both.
fn acceptance_hash(store: &Store, path: &str) -> Result<String> {
    let Ok(file) = store.path(path) else {
        return Ok("invalid".into());
    };
    match fs::symlink_metadata(&file) {
        Ok(meta) if meta.is_file() => store.hash(path),
        Ok(_) => Ok("absent".into()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok("absent".into()),
        Err(error) => Err(error.into()),
    }
}
/// Acceptance files declared by the criteria of any feature of the domain. Features
/// whose state or design cannot be read declare nothing.
fn declared_acceptance(store: &Store, domain: &str) -> Result<BTreeSet<String>> {
    let mut declared = BTreeSet::new();
    let directory = store.path(".dfd/features")?;
    if !directory.exists() {
        return Ok(declared);
    }
    for entry in fs::read_dir(directory)? {
        let id = entry?.file_name().to_string_lossy().into_owned();
        let Ok(state) = store.json::<State>(&format!(".dfd/features/{id}/state.json")) else {
            continue;
        };
        if state.domain != domain {
            continue;
        }
        if let Ok(design) = store.json::<Design>(&format!(".dfd/features/{id}/design.json")) {
            for criterion in design.criteria {
                declared.extend(criterion.acceptance);
            }
        }
    }
    Ok(declared)
}
fn design_fingerprint(store: &Store, state: &State) -> Result<String> {
    let (hashes, context, _) = design_inputs(store, state)?;
    Ok(hash(&serde_json::to_vec(
        &json!({"files":hashes,"context":context}),
    )?))
}
/// Snapshot of the design inputs: same components as the fingerprint, with the
/// selective aggregates broken down per criterion.
/// Epic approval date: RFC 3339, or YYYY-MM-DD read as the start of that day in UTC
/// (feature 015, G7), so "today" is always valid and "tomorrow" never is.
fn epic_date(value: &str) -> Option<DateTime<Utc>> {
    DateTime::parse_from_rfc3339(value)
        .map(|date| date.with_timezone(&Utc))
        .ok()
        .or_else(|| {
            chrono::NaiveDate::parse_from_str(value, "%Y-%m-%d")
                .ok()
                .filter(|_| value.len() == 10)
                .and_then(|day| day.and_hms_opt(0, 0, 0))
                .map(|start| start.and_utc())
        })
}

/// Lockfiles that pin the dependencies of a manifest declared among the suite_entrypoints,
/// present in the same directory, in name order. Symlinks and unreadable entries are errors.
fn manifest_lockfiles(store: &Store, manifest: &str) -> Result<Vec<String>> {
    let path = std::path::Path::new(manifest);
    let names: &[&str] = match path.file_name().and_then(|name| name.to_str()) {
        Some("package.json") => &[
            "bun.lock",
            "bun.lockb",
            "npm-shrinkwrap.json",
            "package-lock.json",
            "pnpm-lock.yaml",
            "yarn.lock",
        ],
        Some("Cargo.toml") => &["Cargo.lock"],
        Some("pyproject.toml") => &["pdm.lock", "poetry.lock", "uv.lock"],
        Some("composer.json") => &["composer.lock"],
        Some("Gemfile") => &["Gemfile.lock"],
        Some("go.mod") => &["go.sum"],
        _ => &[],
    };
    let parent = path
        .parent()
        .and_then(|dir| dir.to_str())
        .filter(|dir| !dir.is_empty());
    let mut found = Vec::new();
    for name in names {
        let relative = match parent {
            Some(dir) => format!("{dir}/{name}"),
            None => (*name).to_string(),
        };
        if store.path(&relative)?.exists() {
            found.push(relative);
        }
    }
    Ok(found)
}

fn design_snapshot(store: &Store, state: &State) -> Result<Snapshot> {
    let (mut hashes, context, detail) = design_inputs(store, state)?;
    hashes.remove("selected-criteria");
    hashes.remove("selected-dod");
    hashes.extend(detail);
    hashes.insert("context".into(), hash(&serde_json::to_vec(&context)?));
    Ok(hashes)
}
/// What changed since a decision: null when the decision has no snapshot.
pub(crate) fn snapshot_changes(decision: &Decision, current: &Snapshot) -> Value {
    if decision.snapshot.is_empty() {
        return Value::Null;
    }
    let recorded = &decision.snapshot;
    let changed: Vec<_> = current
        .iter()
        .filter(|(key, value)| recorded.get(*key).is_some_and(|old| old != *value))
        .map(|(key, _)| key)
        .collect();
    let added: Vec<_> = current
        .keys()
        .filter(|key| !recorded.contains_key(*key))
        .collect();
    let removed: Vec<_> = recorded
        .keys()
        .filter(|key| !current.contains_key(*key))
        .collect();
    json!({"changed":changed,"added":added,"removed":removed})
}
/// Report lines for `changes` (issue #6).
pub(crate) fn changes_report(changes: &Value) -> String {
    if changes.is_null() {
        return crate::localized_format!(
            "\n## Cambiato dopo l'ultima decisione\n\nElenco non disponibile: decisione registrata con una CLI precedente.\n",
            "\n## Changed since the last decision\n\nList not available: decision recorded by an earlier CLI.\n"
        );
    }
    let mut report = crate::localized_format!(
        "\n## Cambiato dopo l'ultima decisione\n\n",
        "\n## Changed since the last decision\n\n"
    );
    for (key, it, en) in [
        ("changed", "modificato", "changed"),
        ("added", "aggiunto", "added"),
        ("removed", "rimosso", "removed"),
    ] {
        for item in changes[key].as_array().into_iter().flatten() {
            let label = if crate::i18n::current() == crate::i18n::Language::En {
                en
            } else {
                it
            };
            report.push_str(&format!(
                "- {label}: {}\n",
                item.as_str().unwrap_or_default()
            ));
        }
    }
    report
}
fn gate(store: &Store, state: &State, errors: &[String]) -> Result<&'static str> {
    if !errors.is_empty() {
        return Ok("blocked");
    }
    if inbox::first_blocking(store, &state.id, inbox::Gate::Design)?.is_some() {
        return Ok("awaiting-answer");
    }
    let Some(latest) = state.decisions.last() else {
        return Ok("awaiting-human-review");
    };
    if latest.fingerprint != design_fingerprint(store, state)? {
        return Ok("stale-review");
    }
    if latest.actor == Some(Actor::Agent) {
        let policy = autonomy::effective(store, &state.domain)?;
        if latest.autonomy_fingerprint != policy.fingerprint {
            return Ok("stale-review");
        }
    }
    Ok(match latest.decision {
        Verdict::Approved => "approved",
        Verdict::ApprovedWithConditions => "approved-with-conditions",
        Verdict::ChangesRequested => "changes-requested",
    })
}
/// Design checks plus the Phase 0 confirmation, required to review and approve a design
/// (feature 015, G8) but not to read the state of an approved one.
fn review_errors(store: &Store, state: &State) -> Result<Vec<String>> {
    let mut errors = validate_design(store, state)?;
    if let Some(error) = setup_confirmation_error(store, &state.domain)? {
        errors.push(error);
    }
    Ok(errors)
}
pub(crate) fn verdict_name(verdict: Verdict) -> &'static str {
    match verdict {
        Verdict::Approved => "approved",
        Verdict::ApprovedWithConditions => "approved-with-conditions",
        Verdict::ChangesRequested => "changes-requested",
    }
}

pub(crate) fn decision_actor(decision: &Decision) -> String {
    match decision.actor {
        Some(Actor::Agent) => crate::localized_format!(
            "agente ({reviewer})",
            "agent ({reviewer})",
            reviewer = decision.reviewer
        ),
        _ => crate::localized_format!("umana", "human"),
    }
}

fn decisions_report(stage: ReviewStage, decisions: &[Decision]) -> String {
    if decisions.is_empty() {
        return String::new();
    }
    let mut report = match stage {
        ReviewStage::Release => crate::localized_format!(
            "\n## Decisioni di release\n\n",
            "\n## Release decisions\n\n"
        ),
        ReviewStage::Epic => {
            crate::localized_format!("\n## Decisioni sull'epic\n\n", "\n## Epic decisions\n\n")
        }
        _ => crate::localized_format!("\n## Decisioni di design\n\n", "\n## Design decisions\n\n"),
    };
    for decision in decisions {
        report.push_str(&crate::localized_format!(
            "- {}: {}, {}, {}\n",
            "- {}: {}, {}, {}\n",
            verdict_name(decision.decision),
            decision_actor(decision),
            decision.reviewer,
            decision.recorded_at.to_rfc3339()
        ));
    }
    report
}

/// Applicable criteria verified without automated tests and their justification,
/// for the design review of features with criterion_tests (feature 018, Q1).
fn untested_report(store: &Store, state: &State) -> Result<String> {
    if !state.criterion_tests {
        return Ok(String::new());
    }
    let Ok(design) = store.json::<Design>(&format!(".dfd/features/{}/design.json", state.id))
    else {
        return Ok(String::new());
    };
    let untested: Vec<_> = design
        .criteria
        .iter()
        .filter(|criterion| {
            criterion.applicability == Applicability::Applicable
                && criterion.tests.is_empty()
                && nonblank(&criterion.justification)
        })
        .collect();
    if untested.is_empty() {
        return Ok(String::new());
    }
    let mut report = crate::localized_format!(
        "\n## Criteri senza test automatici\n\n",
        "\n## Criteria without automated tests\n\n"
    );
    for criterion in untested {
        report.push_str(&format!(
            "- {}: {}\n",
            criterion.id, criterion.justification
        ));
    }
    Ok(report)
}

fn review_design(store: &Store, id: &str) -> Result<(Value, i32)> {
    let state = state(store, id)?;
    let errors = review_errors(store, &state)?;
    let gate = gate(store, &state, &errors)?;
    let mut report = crate::localized_format!(
        "# Review di design DFD\n\nGate: {gate}\n\n## Controlli strutturali\n\n",
        "# DFD design review\n\nGate: {gate}\n\n## Structural checks\n\n",
        gate = gate
    );
    let epics = epic::decisions(store, id)?;
    // Feature 017, task-4: an epic whose latest decision is the agent's says so first.
    if let Some(decision) = epics.last().filter(|decision| {
        decision.actor == Some(Actor::Agent) && decision.decision != Verdict::ChangesRequested
    }) {
        report.insert_str(
            report.find("## ").unwrap_or(report.len()),
            &crate::localized_format!(
                "> Epic approvata dall'agente {} ({}): in attesa di ratifica umana.\n\n",
                "> Epic approved by the agent {} ({}): pending human ratification.\n\n",
                decision.reviewer,
                verdict_name(decision.decision)
            ),
        );
    }
    if errors.is_empty() {
        report.push_str(&crate::i18n::text(
            "Nessuna lacuna strutturale rilevata. Serve la review semantica del responsabile.\n",
        ));
    }
    for error in &errors {
        report.push_str(&format!("- {error}\n"));
    }
    let changes = design_changes(store, &state, gate)?;
    if let Some(changes) = &changes {
        report.push_str(&changes_report(changes));
    }
    if let Some(item) = inbox::first_blocking(store, id, inbox::Gate::Design)? {
        report.push_str(&crate::localized_format!(
            "\n## In attesa di risposta\n\n- {}: {}\n",
            "\n## Awaiting an answer\n\n- {}: {}\n",
            item.id,
            item.text
        ));
    }
    report.push_str(&untested_report(store, &state)?);
    report.push_str(&decisions_report(ReviewStage::Epic, &epics));
    report.push_str(&decisions_report(ReviewStage::Design, &state.decisions));
    report.push_str(&crate::i18n::text(
        "\nI controlli non provano la qualità del design e non attribuiscono approvazioni umane.\n",
    ));
    store.write(
        &format!(".dfd/features/{id}/design-review.md"),
        report.as_bytes(),
        false,
    )?;
    let exit = if errors.is_empty() { 0 } else { 2 };
    let mut output = json!({"feature":id,"gate":gate,"errors":errors,"route":state.route,"decisions":state.decisions});
    if let Some(changes) = changes {
        output["changes"] = changes;
    }
    if let Some(item) = inbox::first_blocking(store, id, inbox::Gate::Design)? {
        output["awaiting"] = json!(item);
    }
    Ok((output, exit))
}
/// `changes` for a stale design review, None otherwise.
fn design_changes(store: &Store, state: &State, gate: &str) -> Result<Option<Value>> {
    Ok(match state.decisions.last() {
        Some(latest) if gate == "stale-review" => {
            Some(snapshot_changes(latest, &design_snapshot(store, state)?))
        }
        _ => None,
    })
}

struct HumanDecision {
    verdict: Verdict,
    reviewer: String,
    role: Role,
    note: String,
    conditions: Vec<String>,
    confirmed: bool,
    reference: Option<String>,
    files: Vec<String>,
    actor: Option<Actor>,
    rationale: Option<String>,
    inbox: Vec<String>,
}
fn decision_record(input: HumanDecision, fingerprint: String) -> Result<Decision> {
    let agent = input.actor == Some(Actor::Agent);
    if agent {
        if input.confirmed {
            return Err(Error::message(crate::localized_format!(
                "--actor agent e --human-confirmed sono alternativi.",
                "--actor agent and --human-confirmed are mutually exclusive."
            )));
        }
        if !input.rationale.as_deref().is_some_and(nonblank) {
            return Err(Error::message(crate::localized_format!(
                "Una decisione dell'agente richiede --rationale non vuota.",
                "An agent decision requires a non-empty --rationale."
            )));
        }
    } else if !input.confirmed {
        return Err(Error::message(
            "Registrare solo decisioni umane esplicite con --human-confirmed.",
        ));
    }
    if !nonblank(&input.reviewer) || !nonblank(&input.note) {
        return Err(Error::message("Reviewer e motivazione obbligatori."));
    }
    if (input.verdict == Verdict::ApprovedWithConditions) != !input.conditions.is_empty() {
        return Err(Error::message(
            "Usare approved-with-conditions e specificare almeno una condizione.",
        ));
    }
    let mut conditions = vec![];
    for condition in input.conditions {
        let parts: Vec<_> = condition.split('|').collect();
        if parts.len() != 3 || parts.iter().any(|value| !nonblank(value)) {
            return Err(Error::message(
                "Formato condizione: testo|responsabile|fase.",
            ));
        }
        conditions.push(Condition {
            text: parts[0].into(),
            owner: parts[1].into(),
            due_phase: parts[2].into(),
        });
    }
    Ok(Decision {
        decision: input.verdict,
        reviewer: input.reviewer,
        role: input.role,
        note: input.note,
        conditions,
        recorded_at: Utc::now(),
        fingerprint,
        reference: input.reference,
        revision: None,
        files: vec![],
        snapshot: BTreeMap::new(),
        actor: if agent { Some(Actor::Agent) } else { None },
        rationale: if agent { input.rationale } else { None },
        autonomy_fingerprint: None,
        inbox_refs: if agent { input.inbox } else { vec![] },
    })
}
fn decide(store: &Store, id: &str, mut input: HumanDecision) -> Result<(Value, i32)> {
    let mut state = state(store, id)?;
    let errors = review_errors(store, &state)?;
    if input.verdict != Verdict::ChangesRequested && !errors.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "Gate non approvabile: {}",
            "Gate cannot be approved: {}",
            errors.join("; ")
        )));
    }
    if input.verdict != Verdict::ChangesRequested {
        if let Some(item) = inbox::first_blocking(store, id, inbox::Gate::Design)? {
            return Err(Error::message(crate::localized_format!(
                "Gate in attesa di risposta: {} ({}). Rispondere con dfd answer.",
                "Gate awaiting an answer: {} ({}). Answer with dfd answer.",
                item.id,
                item.text
            )));
        }
    }
    let mut autonomy_fingerprint = None;
    if input.actor == Some(Actor::Agent) {
        let risk_path = format!(".dfd/features/{id}/risk.json");
        let risk: Option<Risk> = if store.path(&risk_path)?.exists() {
            Some(store.json(&risk_path)?)
        } else {
            None
        };
        let grant = autonomy::decision_grant(
            store,
            &state.domain,
            ReviewStage::Design,
            risk.as_ref(),
            input.rationale.as_deref(),
        )?;
        input.reviewer = grant.agent;
        inbox::validate_refs(store, id, InboxStage::Design, &input.inbox)?;
        autonomy_fingerprint = Some(grant.fingerprint);
    } else if !input.inbox.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--inbox vale solo per una decisione dell'agente.",
            "--inbox applies only to an agent decision."
        )));
    }
    let fingerprint = design_fingerprint(store, &state)?;
    let files = input.files.clone();
    let mut decision = decision_record(input, fingerprint)?;
    decision.snapshot = design_snapshot(store, &state)?;
    decision.autonomy_fingerprint = autonomy_fingerprint;
    let context = collaboration::context(store, id)?;
    collaboration::bind(store, context.as_ref(), &files, &mut decision)?;
    state.decisions.push(decision);
    state.phase = "design-reviewed".into();
    store.save(&format!(".dfd/features/{id}/state.json"), &state, false)?;
    review_design(store, id)
}

fn status_feature(store: &Store, id: &str) -> Result<Value> {
    let state = state(store, id)?;
    let errors = validate_design(store, &state)?;
    let gate = gate(store, &state, &errors)?;
    let mut output = serde_json::to_value(&state)?;
    output["gate"] = json!(gate);
    output["errors"] = json!(errors);
    if let Some(changes) = design_changes(store, &state, gate)? {
        output["changes"] = changes;
    }
    if let Some(item) = inbox::first_blocking(store, id, inbox::Gate::Design)? {
        output["awaiting"] = json!(item);
    }
    output["collaboration"] = serde_json::to_value(collaboration::context(store, id)?)?;
    output["adoption"] = serde_json::to_value(adoption(store, &state.domain)?)?;
    output["autonomy"] = autonomy::status(store, &state.domain)?;
    let mut setup = setup_status(store, &state.domain)?;
    if let Some(item) = inbox::first_blocking(store, id, inbox::Gate::Setup)? {
        setup["gate"] = json!("awaiting-answer");
        setup["item"] = json!(item);
    }
    output["setup"] = setup.clone();
    let development = development::status(store, &state)?;
    output["development"] = development.clone();
    let release = release::status(store, &state)?;
    output["release"] = release.clone();
    output["pending_ratification"] = json!(inbox::pending_ratification(store, id)?);
    if gate == "stale-review"
        && state.decisions.last().is_some_and(|decision| {
            decision.actor == Some(Actor::Agent)
                && decision.autonomy_fingerprint
                    != autonomy::effective(store, &state.domain)
                        .ok()
                        .and_then(|policy| policy.fingerprint)
        })
    {
        output["autonomy_stale"] = json!(true);
    }
    let awaiting = setup["gate"] == "awaiting-answer"
        || gate == "awaiting-answer"
        || development["gate"] == "awaiting-answer"
        || release["gate"] == "awaiting-answer";
    output["next"] = json!(if awaiting {
        "dfd-answer"
    } else if setup["gate"] != "ready" {
        "dfd-setup"
    } else if state.risk.is_none() {
        "dfd-assess"
    } else if !store.path(&format!(".dfd/features/{id}/spec.md"))?.exists() {
        "dfd-specify"
    } else if matches!(gate, "approved" | "approved-with-conditions") {
        if development["gate"] == "development-complete" {
            "development-complete"
        } else if development["gate"] == "ready-for-pre-release" {
            release["next"].as_str().unwrap()
        } else if development["gate"] == "not-started" || development["gate"] == "blocked-plan" {
            "dfd-plan"
        } else {
            "dfd-implement"
        }
    } else {
        "dfd-review-design"
    });
    output["blocking"] = json!(blocking_gates(&output));
    output["effective_phase"] = json!(effective_phase(
        store,
        &state,
        gate,
        &development,
        &release
    )?);
    Ok(output)
}

/// Gates shown by `status` that are structurally blocked (issue #7). Waiting for a
/// human (`awaiting-human-review`, `stale-review`, `changes-requested`) is not blocked.
fn blocking_gates(output: &Value) -> Vec<&'static str> {
    let mut blocking = vec![];
    if output["setup"]["gate"] == "blocked" {
        blocking.push("setup");
    }
    if output["gate"] == "blocked" {
        blocking.push("design");
    }
    if matches!(
        output["development"]["gate"].as_str(),
        Some("blocked-plan" | "blocked-evidence")
    ) {
        blocking.push("development");
    }
    if output["release"]["gate"] == "blocked" {
        blocking.push("release");
    }
    blocking
}

/// Phase derived from the current gates; `state.phase` keeps the last recorded step.
fn effective_phase(
    store: &Store,
    state: &State,
    gate: &str,
    development: &Value,
    release: &Value,
) -> Result<&'static str> {
    Ok(if state.risk.is_none() {
        "idea"
    } else if !store
        .path(&format!(".dfd/features/{}/spec.md", state.id))?
        .exists()
    {
        "assessed"
    } else if !matches!(gate, "approved" | "approved-with-conditions") {
        "design"
    } else {
        match development["gate"].as_str() {
            Some("not-started") => "design-reviewed",
            Some("development-complete") => "development-verified",
            Some("ready-for-pre-release") => match release["gate"].as_str() {
                Some("not-started") => "development-verified",
                Some("approved" | "approved-with-conditions") => "release-reviewed",
                _ => "pre-release",
            },
            _ => "development",
        }
    })
}

fn status(store: &Store, id: Option<&str>) -> Result<Value> {
    let config = config(store)?;
    if let Some(id) = id {
        if quick::exists(store, id)? {
            return quick::status(store, id);
        }
        return status_feature(store, id);
    }
    let directory = store.path(".dfd/features")?;
    let mut ids = vec![];
    if directory.exists() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            let id = entry.file_name().to_string_lossy().into_owned();
            if store.path(&format!(".dfd/features/{id}"))?.is_dir() {
                ids.push(id);
            }
        }
    }
    ids.sort();
    let features: Vec<_> = ids
        .iter()
        .map(|id| status_feature(store, id))
        .collect::<Result<_>>()?;
    let setups = config
        .domains
        .iter()
        .map(|domain| setup_status(store, domain))
        .collect::<Result<Vec<_>>>()?;
    let changes = quick::list(store)?;
    let mut blocking = vec![];
    for setup in &setups {
        if setup["gate"] == "blocked" {
            blocking.push(format!(
                "setup:{}",
                setup["domain"].as_str().unwrap_or_default()
            ));
        }
    }
    for feature in &features {
        for gate in feature["blocking"].as_array().into_iter().flatten() {
            if gate != "setup" {
                blocking.push(format!(
                    "feature:{}/{}",
                    feature["id"].as_str().unwrap_or_default(),
                    gate.as_str().unwrap_or_default()
                ));
            }
        }
    }
    for change in &changes {
        if change["gate"] == "blocked" {
            blocking.push(format!(
                "change:{}",
                change["change"].as_str().unwrap_or_default()
            ));
        }
    }
    Ok(
        json!({"version":VERSION,"mode":config.mode,"domains":config.domains,"setups":setups,"features":features,"changes":changes,"blocking":blocking}),
    )
}

fn doctor_language() -> Result<Value> {
    let mut names = vec![];
    let reference = Regex::new(r"`\.dfd/kit/([^`<> ]+\.md)`").unwrap();
    for (path, body) in i18n::files()
        .iter()
        .filter(|(path, _)| path.starts_with("skills/"))
    {
        let name = path.split('/').nth(1).unwrap();
        slug(name)?;
        let lines: Vec<_> = body.lines().take(4).collect();
        if lines.len() != 4
            || lines[0] != "---"
            || lines[1] != format!("name: {name}")
            || lines[3] != "---"
            || !lines[2].starts_with("description: ")
            || lines[2].len() > 1037
            || lines[2] == "description: "
        {
            return Err(Error::message(crate::localized_format!(
                "Frontmatter skill non valido: {path}",
                "Invalid skill frontmatter: {path}",
                path = path
            )));
        }
        for capture in reference.captures_iter(body) {
            resource(&capture[1])?;
        }
        names.push(name);
    }
    if names.iter().copied().collect::<BTreeSet<_>>() != SKILLS.into_iter().collect() {
        return Err(Error::message("Skill del workflow mancanti o inattese."));
    }
    Ok(
        json!({"version":VERSION,"skills":names,"resources":i18n::files().len(),"runtime_dependencies":[]}),
    )
}

fn doctor() -> Result<Value> {
    let selected = i18n::current();
    for language in [i18n::Language::It, i18n::Language::En] {
        let _scope = i18n::Scope::enter(language);
        doctor_language()?;
    }
    let _scope = i18n::Scope::enter(selected);
    doctor_language()
}

pub fn execute(cli: Cli) -> Result<(Value, i32)> {
    let _explicit_scope = i18n::Scope::enter(cli.lang.unwrap_or_default());
    if matches!(cli.command, Command::Doctor) {
        return Ok((doctor()?, 0));
    }
    execute_inner(cli)
}

fn execute_inner(cli: Cli) -> Result<(Value, i32)> {
    // Doctor does not depend on a working repository or external resources.
    if matches!(cli.command, Command::Doctor) {
        return Ok((doctor()?, 0));
    }
    let store = Store::new(&cli.project)?;
    let _lock = if matches!(cli.command, Command::Status { .. }) {
        None
    } else {
        Some(store.lock()?)
    };
    let language = cli.lang.unwrap_or(i18n::project_language(&store)?);
    let _scope = i18n::Scope::enter(language);
    match cli.command {
        Command::Language { language } => {
            config(&store)?;
            store.path(".dfd/language.json")?;
            let manifest: Manifest = store.json(".dfd/install.json")?;
            let harness = Harness::ALL
                .into_iter()
                .find(|h| h.name() == manifest.harness)
                .ok_or_else(|| Error::message("Harness installato sconosciuto."))?;
            let _scope = i18n::Scope::enter(language);
            install(&store, harness)?;
            i18n::save(&store, language)?;
            Ok((
                json!({"language": language, "existing_artifacts": "preserved"}),
                0,
            ))
        }
        Command::Install { harness } => {
            let preference = store.path(".dfd/language.json")?;
            let output = install(&store, harness)?;
            // An explicit choice, or the default when no preference exists yet; never overwrite.
            if cli.lang.is_some() || !preference.exists() {
                i18n::save(&store, i18n::current())?;
            }
            Ok((output, 0))
        }
        Command::Init {
            harness,
            domain,
            mode,
        } => {
            let preference = store.path(".dfd/language.json")?;
            let output = init(&store, harness, &domain, mode)?;
            if cli.lang.is_some() || !preference.exists() {
                i18n::save(&store, i18n::current())?;
            }
            Ok((output, 0))
        }
        Command::Feature {
            id,
            domain,
            title,
            scope,
            kind,
            legacy_review,
        } => Ok((
            new_feature(&store, &id, &domain, &title, &scope, kind, !legacy_review)?,
            0,
        )),
        Command::Quick {
            id,
            domain,
            title,
            owner,
            kind,
        } => Ok((
            quick::create(&store, &id, &domain, &title, &owner, kind)?,
            0,
        )),
        Command::Promote { id, to } => Ok((quick::promote(&store, &id, &to)?, 0)),
        Command::Context {
            id,
            owner,
            branch,
            revision,
            issue,
            pull_request,
        } => Ok((
            collaboration::set(
                &store,
                &id,
                collaboration::Context {
                    schema_version: 1,
                    owner,
                    branch,
                    revision,
                    issue,
                    pull_request,
                    integration: None,
                },
            )?,
            0,
        )),
        Command::Setup { domain } => setup(&store, &domain),
        Command::Ask {
            id,
            text,
            option,
            blocking,
            stage,
            context,
            kind,
        } => Ok((
            inbox::ask(
                &store,
                &id,
                inbox::AskInput {
                    kind,
                    text,
                    options: option,
                    blocking,
                    stage,
                    context,
                },
            )?,
            0,
        )),
        Command::Inbox { id } => inbox::list(&store, id.as_deref()),
        Command::Answer {
            id,
            item,
            choice,
            text,
            rationale,
            actor,
            human_confirmed,
        } => Ok((
            inbox::answer(
                &store,
                &id,
                &item,
                inbox::AnswerInput {
                    choice,
                    text,
                    rationale,
                    actor,
                    human_confirmed,
                },
            )?,
            0,
        )),
        Command::Assess { id } => {
            if quick::exists(&store, &id)? {
                let output = quick::status(&store, &id)?;
                let exit = if output["route"] == "unknown" { 2 } else { 0 };
                Ok((output, exit))
            } else {
                assess(&store, &id)
            }
        }
        Command::Specify { id } => Ok((specify(&store, &id)?, 0)),
        Command::ReviewDesign { id } => {
            if quick::exists(&store, &id)? {
                let output = quick::status(&store, &id)?;
                let exit = if output["errors"].as_array().unwrap().is_empty() {
                    0
                } else {
                    2
                };
                Ok((output, exit))
            } else {
                review_design(&store, &id)
            }
        }
        Command::Plan { id, refresh } => development::plan(&store, &id, refresh),
        Command::Exec {
            id,
            kind,
            task,
            command,
        } => development::exec(&store, &id, kind, task, &command),
        Command::Verify { id } => {
            if quick::exists(&store, &id)? {
                quick::verify(&store, &id)
            } else {
                development::verify(&store, &id)
            }
        }
        Command::PreRelease { id, refresh } => release::prepare(&store, &id, refresh),
        Command::ReviewRelease { id } => release::review(&store, &id),
        Command::Decide {
            id,
            domain,
            stage,
            decision,
            reviewer,
            role,
            note,
            reference,
            file,
            condition,
            human_confirmed,
            rationale,
            inbox: inbox_refs,
            actor,
        } => {
            let input = HumanDecision {
                verdict: decision,
                reviewer: reviewer.unwrap_or_default(),
                role,
                note,
                conditions: condition,
                confirmed: human_confirmed,
                reference,
                files: file,
                actor,
                rationale,
                inbox: inbox_refs,
            };
            match (stage, id, domain) {
                (ReviewStage::Setup, None, Some(domain)) => decide_setup(&store, &domain, input),
                (ReviewStage::Setup, _, _) => Err(Error::message(
                    "La Fase 0 si conferma con --stage setup --domain <dominio>, senza ID.",
                )),
                (ReviewStage::Autonomy, None, Some(domain)) => {
                    autonomy::confirm(&store, &domain, input)
                }
                (ReviewStage::Autonomy, _, _) => Err(Error::message(
                    "La policy di autonomia si conferma con --stage autonomy --domain <dominio>, senza ID.",
                )),
                (ReviewStage::Epic, Some(id), None) if !quick::exists(&store, &id)? => {
                    epic::decide(&store, &id, input)
                }
                (ReviewStage::Epic, _, _) => Err(Error::message(crate::localized_format!(
                    "L'epic si approva con --stage epic e l'ID di una feature, senza --domain; i record rapidi non hanno epic.",
                    "The epic is approved with --stage epic and a feature ID, without --domain; quick records have no epic."
                ))),
                (_, Some(id), None) => (match stage {
                    ReviewStage::Design => {
                        if quick::exists(&store, &id)? {
                            quick::decide
                        } else {
                            decide
                        }
                    }
                    _ => release::decide,
                })(&store, &id, input),
                _ => Err(Error::message(
                    "Indicare l'ID della feature o del record; --domain vale solo con --stage setup o autonomy.",
                )),
            }
        }
        Command::Status { id } => {
            let output = status(&store, id.as_deref())?;
            let exit = if output["blocking"].as_array().is_some_and(|b| !b.is_empty()) {
                2
            } else {
                0
            };
            Ok((output, exit))
        }
        Command::Doctor => unreachable!(),
    }
}

#[cfg(test)]
mod dod_tests {
    use super::selected_dod;
    use std::collections::BTreeSet;

    #[test]
    fn dod_units_bind_definitions_and_fail_closed() {
        let ids: BTreeSet<&str> = ["OBS-01"].into_iter().collect();
        let dod = "# DoD\n\n- OBS-01: contare gli errori del flusso\n  - inclusi i timeout\n- SLO-01: soglia legacy da migliorare\n";
        assert_eq!(
            selected_dod(dod, &ids)["OBS-01"],
            ["- OBS-01: contare gli errori del flusso - inclusi i timeout"]
        );
        let whole = |markdown: &str| {
            selected_dod(markdown, &ids)["OBS-01"]
                == [markdown.split_whitespace().collect::<Vec<_>>().join(" ")]
        };
        assert!(whole(
            "# DoD\n\n<b>nota</b>\n\n- OBS-01: contare gli errori del flusso\n"
        ));
        assert!(whole(
            "# DoD\n\n- [x] OBS-01\n\nContare gli errori del flusso.\n"
        ));
        assert!(whole(
            "# DoD\n\n- Criteri del flusso di pagamento: OBS-01\n\nContare gli errori.\n"
        ));
        assert!(!whole(
            "| ID | Testo |\n|---|---|\n| OBS-01 | contare gli errori del flusso |\n"
        ));
        assert!(!whole("OBS-01\n======\n\nContare gli errori del flusso.\n"));
    }
}
