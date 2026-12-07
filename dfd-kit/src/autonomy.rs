use super::*;

#[derive(Debug, Clone)]
pub(super) struct Effective {
    pub declared: AutonomyMode,
    pub mode: AutonomyMode,
    pub agent: String,
    pub fingerprint: Option<String>,
    pub confirmed: bool,
    pub stale: bool,
    pub policy: Option<Autonomy>,
}

pub(super) struct Grant {
    pub agent: String,
    pub fingerprint: String,
}

fn mode_name(mode: AutonomyMode) -> &'static str {
    match mode {
        AutonomyMode::Interactive => "interactive",
        AutonomyMode::Supervised => "supervised",
        AutonomyMode::Autonomous => "autonomous",
    }
}

fn stage_name(stage: ReviewStage) -> &'static str {
    match stage {
        ReviewStage::Setup => "setup",
        ReviewStage::Design => "design",
        ReviewStage::Epic => "epic",
        ReviewStage::Release => "release",
        ReviewStage::Autonomy => "autonomy",
    }
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Low => "low",
        Level::Medium => "medium",
        Level::High => "high",
    }
}

pub(super) fn file(domain: &str) -> String {
    format!(".dfd/domains/{domain}/autonomy.json")
}

fn decisions_file(domain: &str) -> String {
    format!(".dfd/domains/{domain}/autonomy-decisions.json")
}

pub(super) fn declared(store: &Store, domain: &str) -> Result<Option<Autonomy>> {
    let relative = file(domain);
    if !store.path(&relative)?.exists() {
        return Ok(None);
    }
    let policy: Autonomy = store.json(&relative)?;
    if policy.mode != AutonomyMode::Interactive && !nonblank(&policy.agent) {
        return Err(Error::message(crate::localized_format!(
            "{relative}: modalità non interattiva senza nome dell'agente.",
            "{relative}: non-interactive mode without an agent name.",
            relative = relative
        )));
    }
    if policy
        .stages
        .as_ref()
        .is_some_and(|stages| stages.contains(&ReviewStage::Autonomy))
    {
        return Err(Error::message(crate::localized_format!(
            "{relative}: lo stage autonomy non è delegabile.",
            "{relative}: the autonomy stage cannot be delegated.",
            relative = relative
        )));
    }
    let mut dimensions = BTreeSet::new();
    for escalation in &policy.escalate {
        if !DIMENSIONS.contains(&escalation.dimension.as_str())
            || !dimensions.insert(escalation.dimension.as_str())
        {
            return Err(Error::message(crate::localized_format!(
                "{relative}: escalation sconosciuta o duplicata: {dimension}.",
                "{relative}: unknown or duplicate escalation: {dimension}.",
                relative = relative,
                dimension = escalation.dimension
            )));
        }
    }
    Ok(Some(policy))
}

fn decisions(store: &Store, domain: &str) -> Result<Vec<Decision>> {
    let relative = decisions_file(domain);
    if !store.path(&relative)?.exists() {
        return Ok(vec![]);
    }
    Ok(store.json::<SetupDecisions>(&relative)?.decisions)
}

fn latest_decision(store: &Store, domain: &str) -> Result<Option<Decision>> {
    Ok(decisions(store, domain)?.pop())
}

pub(super) fn effective(store: &Store, domain: &str) -> Result<Effective> {
    let policy = declared(store, domain)?;
    let Some(policy) = policy else {
        return Ok(Effective {
            declared: AutonomyMode::Interactive,
            mode: AutonomyMode::Interactive,
            agent: String::new(),
            fingerprint: None,
            confirmed: false,
            stale: false,
            policy: None,
        });
    };
    let relative = file(domain);
    let fingerprint = store.hash(&relative)?;
    let latest = latest_decision(store, domain)?;
    let confirmed = latest.as_ref().is_some_and(|decision| {
        decision.decision != Verdict::ChangesRequested && decision.fingerprint == fingerprint
    });
    let stale = latest
        .as_ref()
        .is_some_and(|decision| decision.fingerprint != fingerprint);
    let mode = match policy.mode {
        AutonomyMode::Autonomous if confirmed => AutonomyMode::Autonomous,
        AutonomyMode::Autonomous => AutonomyMode::Supervised,
        other => other,
    };
    Ok(Effective {
        declared: policy.mode,
        mode,
        agent: policy.agent.clone(),
        fingerprint: Some(fingerprint),
        confirmed,
        stale,
        policy: Some(policy),
    })
}

pub(super) fn status(store: &Store, domain: &str) -> Result<Value> {
    let effective = effective(store, domain)?;
    let stages = effective
        .policy
        .as_ref()
        .and_then(|policy| policy.stages.clone())
        .map(|stages| serde_json::to_value(stages).unwrap_or(Value::Null))
        .unwrap_or(Value::Null);
    Ok(json!({
        "declared": effective.declared,
        "mode": effective.mode,
        "agent": effective.agent,
        "fingerprint": effective.fingerprint,
        "confirmed": effective.confirmed,
        "stale": effective.stale,
        "stages": stages,
        "escalate": effective.policy.as_ref().map(|policy| serde_json::to_value(&policy.escalate).unwrap_or(Value::Null)).unwrap_or(Value::Null),
    }))
}

fn escalation(policy: &Autonomy, risk: Option<&Risk>) -> Option<(String, Level)> {
    let risk = risk?;
    for escalation in &policy.escalate {
        let current = risk
            .dimensions
            .get(&escalation.dimension)
            .and_then(|dimension| dimension.level);
        if current.is_some_and(|level| level >= escalation.level) {
            return Some((escalation.dimension.clone(), current.unwrap()));
        }
    }
    None
}

fn policy_grant(store: &Store, domain: &str, rationale: Option<&str>) -> Result<Grant> {
    if !rationale.is_some_and(nonblank) {
        return Err(Error::message(crate::localized_format!(
            "Una decisione dell'agente richiede --rationale non vuota.",
            "An agent decision requires a non-empty --rationale."
        )));
    }
    let effective = effective(store, domain)?;
    if effective.mode != AutonomyMode::Autonomous {
        return Err(Error::message(crate::localized_format!(
            "Decisione dell'agente non consentita: la policy di autonomia non è confermata e autonoma (modalità effettiva: {mode}).",
            "Agent decision not allowed: the autonomy policy is not confirmed and autonomous (effective mode: {mode}).",
            mode = mode_name(effective.mode)
        )));
    }
    let fingerprint = effective.fingerprint.ok_or_else(|| {
        Error::message(crate::localized_format!(
            "Impronta della policy assente.",
            "Autonomy policy fingerprint missing."
        ))
    })?;
    Ok(Grant {
        agent: effective.agent,
        fingerprint,
    })
}

/// Checks for an agent decision: confirmed autonomous policy, delegated stage, no
/// matching escalation. Errors never write a decision.
pub(super) fn decision_grant(
    store: &Store,
    domain: &str,
    stage: ReviewStage,
    risk: Option<&Risk>,
    rationale: Option<&str>,
) -> Result<Grant> {
    if stage == ReviewStage::Autonomy {
        return Err(Error::message(crate::localized_format!(
            "Lo stage autonomy non è delegabile: serve una decisione umana.",
            "The autonomy stage cannot be delegated: a human decision is required."
        )));
    }
    let grant = policy_grant(store, domain, rationale)?;
    let effective = effective(store, domain)?;
    let policy = effective
        .policy
        .as_ref()
        .expect("confirmed policy is present");
    let allowed = policy
        .stages
        .as_ref()
        .map(|stages| stages.contains(&stage))
        .unwrap_or(true);
    if !allowed {
        return Err(Error::message(crate::localized_format!(
            "Lo stage {stage} non è delegato dalla policy di autonomia.",
            "Stage {stage} is not delegated by the autonomy policy.",
            stage = stage_name(stage)
        )));
    }
    if let Some((dimension, level)) = escalation(policy, risk) {
        return Err(Error::message(crate::localized_format!(
            "Escalation {dimension} {level}: la decisione deve restare umana.",
            "Escalation {dimension} {level}: the decision must remain human.",
            level = level_name(level),
            dimension = dimension
        )));
    }
    Ok(grant)
}

/// Agent answers to the queue: same policy checks without the stage delegation and
/// without a risk escalation on the item.
pub(super) fn answer_grant(
    store: &Store,
    domain: &str,
    risk: Option<&Risk>,
    rationale: Option<&str>,
) -> Result<Grant> {
    let grant = policy_grant(store, domain, rationale)?;
    let effective = effective(store, domain)?;
    let policy = effective
        .policy
        .as_ref()
        .expect("confirmed policy is present");
    if let Some((dimension, level)) = escalation(policy, risk) {
        return Err(Error::message(crate::localized_format!(
            "Escalation {dimension} {level}: la voce deve essere risposta da un umano.",
            "Escalation {dimension} {level}: the item must be answered by a human.",
            level = level_name(level),
            dimension = dimension
        )));
    }
    Ok(grant)
}

pub(super) fn confirm(store: &Store, domain: &str, input: HumanDecision) -> Result<(Value, i32)> {
    if input.actor.is_some() {
        return Err(Error::message(crate::localized_format!(
            "Lo stage autonomy non è delegabile: usare --human-confirmed senza --actor.",
            "The autonomy stage cannot be delegated: use --human-confirmed without --actor."
        )));
    }
    if !config(store)?.domains.iter().any(|name| name == domain) {
        return Err(Error::message(crate::localized_format!(
            "Dominio non registrato: {domain}.",
            "Domain not registered: {domain}.",
            domain = domain
        )));
    }
    if !input.files.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--file vale per le review di feature, non per la policy di autonomia.",
            "--file applies to feature reviews, not to the autonomy policy."
        )));
    }
    let relative = file(domain);
    if !store.path(&relative)?.is_file() {
        return Err(Error::message(crate::localized_format!(
            "Policy di autonomia assente: {relative}.",
            "Autonomy policy missing: {relative}.",
            relative = relative
        )));
    }
    let fingerprint = store.hash(&relative)?;
    let mut decision = decision_record(input, fingerprint.clone())?;
    decision.snapshot.insert(relative, fingerprint.clone());
    let mut history = decisions(store, domain)?;
    history.push(decision);
    store.save(
        &decisions_file(domain),
        &SetupDecisions {
            schema_version: 1,
            decisions: history,
        },
        false,
    )?;
    Ok((status(store, domain)?, 0))
}
