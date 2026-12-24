use super::*;

/// Current hash of a project file, or "absent".
fn current_hash(store: &Store, path: &str) -> Result<String> {
    Ok(if store.path(path)?.is_file() {
        store.hash(path)?
    } else {
        "absent".into()
    })
}

/// Release snapshot (issue #6): the release and development fingerprint components,
/// plus every verified file and log declared in evidence.json with its current hash, so
/// a file changed after the decision is named even when evidence.json was updated.
fn snapshot(store: &Store, state: &State) -> Result<BTreeMap<String, String>> {
    let root = format!(".dfd/features/{}", state.id);
    let mut items = BTreeMap::new();
    for name in [
        "rollout.md",
        "rollout.json",
        "release-notes.md",
        "plan.md",
        "plan.json",
        "evidence.json",
    ] {
        let path = format!("{root}/{name}");
        items.insert(path.clone(), current_hash(store, &path)?);
    }
    items.insert("design".into(), design_fingerprint(store, state)?);
    items.insert(
        "design-decision".into(),
        hash(&serde_json::to_vec(&state.decisions.last())?),
    );
    let context = collaboration::context(store, &state.id)?;
    if context.is_some()
        || store
            .path(&format!(".dfd/domains/{}/team.json", state.domain))?
            .exists()
    {
        items.insert(
            "team".into(),
            hash(&serde_json::to_vec(&json!({
                "policy": collaboration::policy(store, &state.domain)?,
                "collaboration": context,
            }))?),
        );
    }
    if let Ok(evidence) = store.json::<Evidence>(&format!("{root}/evidence.json")) {
        for path in evidence
            .files
            .iter()
            .map(|file| &file.path)
            .chain(evidence.checks.iter().map(|check| &check.log.path))
        {
            items.insert(path.clone(), current_hash(store, path)?);
        }
    }
    Ok(items)
}

fn history(store: &Store, id: &str) -> Result<ReleaseHistory> {
    let file = format!(".dfd/features/{id}/release-decisions.json");
    if store.path(&file)?.exists() {
        store.json(&file)
    } else {
        Ok(ReleaseHistory {
            schema_version: 1,
            decisions: vec![],
        })
    }
}

/// Feature 016, task-17: a human ratification identical to the agent design decision
/// (same fingerprint, verdict and conditions) confirms it without changing the
/// development fingerprint; any other latest decision is used as before.
fn ratified_design_decision(decisions: &[Decision]) -> Option<&Decision> {
    let latest = decisions.last()?;
    if let [.., previous, _] = decisions {
        if latest.actor.is_none()
            && previous.actor == Some(Actor::Agent)
            && previous.fingerprint == latest.fingerprint
            && previous.decision == latest.decision
            && serde_json::to_value(&previous.conditions).ok()
                == serde_json::to_value(&latest.conditions).ok()
        {
            return Some(previous);
        }
    }
    Some(latest)
}

fn development_fingerprint(store: &Store, state: &State) -> Result<String> {
    let mut files = BTreeMap::new();
    for name in ["plan.md", "plan.json", "evidence.json"] {
        let path = format!(".dfd/features/{}/{name}", state.id);
        files.insert(path.clone(), store.hash(&path)?);
    }
    let mut value = json!({"design":design_fingerprint(store, state)?, "decision":ratified_design_decision(&state.decisions), "files":files});
    let context = collaboration::context(store, &state.id)?;
    if context.is_some()
        || store
            .path(&format!(".dfd/domains/{}/team.json", state.domain))?
            .exists()
    {
        value["team_policy"] = serde_json::to_value(collaboration::policy(store, &state.domain)?)?;
        value["collaboration"] = serde_json::to_value(context)?;
    }
    Ok(hash(&serde_json::to_vec(&value)?))
}

fn entry_errors(store: &Store, state: &State) -> Result<Vec<String>> {
    if lifecycle(store, &state.domain)?.mode == LifecycleMode::DevelopmentOnly {
        return Ok(vec![crate::i18n::text("Pre-release non prevista in development-only: passare esplicitamente a release-preparation e riconfermare design, piano ed evidenze.")]);
    }
    let development = development::status(store, state)?;
    if development["gate"] == "ready-for-pre-release" {
        return collaboration::release_errors(store, state);
    }
    let mut errors = vec![crate::i18n::text(
        "Pre-release: completare e verificare lo sviluppo attuale.",
    )];
    errors.extend(
        development["errors"]
            .as_array()
            .unwrap()
            .iter()
            .map(|error| error.as_str().unwrap().to_string()),
    );
    Ok(errors)
}

fn resource(name: &str) -> PreparedResource {
    PreparedResource {
        name: name.into(),
        owner: String::new(),
        status: Preparation::Planned,
        reference: String::new(),
        activation_plan: String::new(),
        justification: String::new(),
        evidence: vec![],
    }
}

pub(super) fn prepare(store: &Store, id: &str, refresh: bool) -> Result<(Value, i32)> {
    let mut state = state(store, id)?;
    let errors = entry_errors(store, &state)?;
    if !errors.is_empty() {
        return Err(Error::message(errors.join("; ")));
    }
    let root = format!(".dfd/features/{id}");
    let present = ["rollout.md", "rollout.json"]
        .iter()
        .map(|name| {
            store
                .path(&format!("{root}/{name}"))
                .map(|path| path.exists())
        })
        .collect::<Result<Vec<_>>>()?;
    if present.iter().any(|exists| *exists) {
        if !present.iter().all(|exists| *exists) {
            return Err(Error::message(
                "Pre-release parziale: preservata; ripristinare rollout.md e rollout.json.",
            ));
        }
        if refresh {
            let mut rollout: Rollout = store.json(&format!("{root}/rollout.json"))?;
            rollout.development_fingerprint = development_fingerprint(store, &state)?;
            store.save(&format!("{root}/rollout.json"), &rollout, false)?;
            state.phase = "pre-release".into();
            store.save(&format!("{root}/state.json"), &state, false)?;
        }
        return Ok((
            json!({"feature":id,"resumed":true,"release":status(store, &state)?}),
            0,
        ));
    }
    let design: Design = store.json(&format!("{root}/design.json"))?;
    let rollout = Rollout {
        schema_version: 1,
        development_fingerprint: development_fingerprint(store, &state)?,
        owner: design.owner,
        artifact: String::new(),
        revision: String::new(),
        environment: "production".into(),
        strategy: if state.route == Some(Route::Light) {
            RolloutStrategy::Direct
        } else {
            RolloutStrategy::Canary
        },
        strategy_rationale: String::new(),
        steps: vec![],
        criteria: design
            .criteria
            .iter()
            .filter(|item| item.applicability == Applicability::Applicable)
            .map(|item| ReleaseCriterion {
                id: item.id.clone(),
                signal: String::new(),
                threshold: String::new(),
                verification: item.verification.clone(),
            })
            .collect(),
        alarms: vec![resource(&crate::i18n::text("Allarmi del rilascio"))],
        dashboards: vec![resource(&crate::i18n::text("Dashboard del rilascio"))],
        feature_flag: resource(&crate::i18n::text(
            "Feature flag / controllo dell'esposizione",
        )),
        rollback_trigger: String::new(),
        rollback_procedure: String::new(),
        rollback_verification: String::new(),
        on_call: String::new(),
        communications: vec![],
        non_functional_tests: ["load", "resilience", "security"]
            .iter()
            .map(|area| NonFunctionalTest {
                area: area.to_string(),
                applicability: Applicability::Applicable,
                justification: String::new(),
                execution: None,
            })
            .collect(),
        open_questions: vec![],
    };
    let template = store.read(&format!(
        ".dfd/domains/{}/templates/configurazione_rollout.md",
        state.domain
    ))?;
    store.save(&format!("{root}/rollout.json"), &rollout, true)?;
    store.write(&format!("{root}/rollout.md"), template.as_bytes(), true)?;
    state.phase = "pre-release".into();
    store.save(&format!("{root}/state.json"), &state, false)?;
    Ok((
        json!({"feature":id,"resumed":false,"phase":"pre-release","next":"dfd-pre-release"}),
        0,
    ))
}

fn complete(value: &str) -> bool {
    nonblank(value) && !value.contains("TODO") && !value.contains("YYYY-MM-DD")
}
fn date_valid(value: &str) -> bool {
    DateTime::parse_from_rfc3339(value).is_ok_and(|date| date <= Utc::now())
}
fn resource_errors(
    store: &Store,
    resource: &PreparedResource,
    allow_exclusion: bool,
) -> Result<Vec<String>> {
    let mut errors = vec![];
    if !complete(&resource.name) {
        errors.push(crate::i18n::text("Risorsa operativa senza nome."));
    }
    match resource.status {
        Preparation::Excluded => {
            if !allow_exclusion
                || !complete(&resource.justification)
                || !resource.evidence.is_empty()
            {
                errors.push(crate::localized_format!(
                    "Esclusione non ammessa o non motivata: {}.",
                    "Exclusion is not allowed or lacks justification: {}.",
                    resource.name
                ));
            }
        }
        Preparation::Planned | Preparation::Ready => {
            if !complete(&resource.owner) || !complete(&resource.reference) {
                errors.push(crate::localized_format!(
                    "Owner e riferimento richiesti: {}.",
                    "Owner and reference required: {}.",
                    resource.name
                ));
            }
            if resource.status == Preparation::Planned && !complete(&resource.activation_plan) {
                errors.push(crate::localized_format!(
                    "Piano di attivazione mancante: {}.",
                    "Missing activation plan: {}.",
                    resource.name
                ));
            }
            if resource.status == Preparation::Ready && resource.evidence.is_empty() {
                errors.push(crate::localized_format!(
                    "Risorsa dichiarata pronta senza evidenze: {}.",
                    "Resource declared ready without evidence: {}.",
                    resource.name
                ));
            }
        }
    }
    for evidence in &resource.evidence {
        errors.extend(development::file_errors(store, evidence)?);
    }
    Ok(errors)
}

fn validate(store: &Store, state: &State) -> Result<Vec<String>> {
    let mut errors = entry_errors(store, state)?;
    let root = format!(".dfd/features/{}", state.id);
    for name in ["rollout.md", "rollout.json"] {
        if !store.path(&format!("{root}/{name}"))?.is_file() {
            errors.push(crate::localized_format!(
                "Pre-release: manca {name}; eseguire pre-release.",
                "Pre-release: missing {name}; run pre-release.",
                name = name
            ));
        }
    }
    if !errors.is_empty() {
        return Ok(errors);
    }
    let rollout: Rollout = store.json(&format!("{root}/rollout.json"))?;
    if rollout.development_fingerprint != development_fingerprint(store, state)? {
        errors.push(crate::i18n::text("Rollout riferito a uno sviluppo precedente: verificare le evidenze e usare pre-release --refresh."));
    }
    let markdown = store.read(&format!("{root}/rollout.md"))?;
    if !complete(&markdown)
        || markdown.contains("[Nome Feature]")
        || markdown.contains("[Feature Name]")
    {
        errors.push(crate::i18n::text(
            "Completare rollout.md e rimuovere i placeholder.",
        ));
    }
    for (name, value) in [
        ("owner", &rollout.owner),
        ("artifact", &rollout.artifact),
        ("revision", &rollout.revision),
        ("environment", &rollout.environment),
        ("strategy_rationale", &rollout.strategy_rationale),
        ("rollback_trigger", &rollout.rollback_trigger),
        ("rollback_procedure", &rollout.rollback_procedure),
        ("rollback_verification", &rollout.rollback_verification),
        ("on_call", &rollout.on_call),
    ] {
        if !complete(value) {
            errors.push(crate::localized_format!(
                "rollout.json: completare {name}.",
                "rollout.json: complete {name}.",
                name = name
            ));
        }
    }
    if !rollout.open_questions.is_empty() {
        errors.push(crate::i18n::text("Dubbi di pre-release ancora aperti."));
    }
    if rollout.steps.is_empty() {
        errors.push(crate::i18n::text("Definire almeno una fase di rollout."));
    }
    let mut ids = BTreeSet::new();
    let mut previous = 0;
    for step in &rollout.steps {
        slug(&step.id)?;
        if !ids.insert(&step.id)
            || !complete(&step.audience)
            || !complete(&step.promotion)
            || !complete(&step.stop)
            || step.percentage == 0
            || step.percentage > 100
            || step.percentage < previous
            || step.duration_minutes == 0
        {
            errors.push(crate::localized_format!(
                "Fase di rollout non valida: {}.",
                "Invalid rollout stage: {}.",
                step.id
            ));
        }
        previous = step.percentage;
    }
    if previous != 100 {
        errors.push(crate::i18n::text(
            "Il rollout deve terminare al 100% dell'audience prevista.",
        ));
    }
    match rollout.strategy {
        RolloutStrategy::Direct if rollout.steps.len() != 1 => errors.push(crate::i18n::text(
            "Rollout diretto: usare una sola fase al 100%.",
        )),
        RolloutStrategy::Canary | RolloutStrategy::Combined
            if rollout.steps.len() < 2
                || rollout
                    .steps
                    .first()
                    .is_none_or(|step| step.percentage >= 100) =>
        {
            errors.push(crate::i18n::text(
                "Canary: prevedere esposizione iniziale parziale e successiva promozione.",
            ))
        }
        _ => {}
    }
    let design: Design = store.json(&format!("{root}/design.json"))?;
    let applicable: BTreeSet<_> = design
        .criteria
        .iter()
        .filter(|item| item.applicability == Applicability::Applicable)
        .map(|item| item.id.as_str())
        .collect();
    let mut covered = BTreeSet::new();
    let markdown_ids = criterion_ids(&markdown);
    for criterion in &rollout.criteria {
        if !applicable.contains(criterion.id.as_str())
            || !covered.insert(criterion.id.as_str())
            || [
                &criterion.signal,
                &criterion.threshold,
                &criterion.verification,
            ]
            .iter()
            .any(|value| !complete(value))
        {
            errors.push(crate::localized_format!(
                "Criterio di rilascio sconosciuto, duplicato o incompleto: {}.",
                "Unknown, duplicate or incomplete release criterion: {}.",
                criterion.id
            ));
        }
        if !markdown_ids.contains(&criterion.id) {
            errors.push(crate::localized_format!(
                "rollout.md: manca {}.",
                "rollout.md: missing {}.",
                criterion.id
            ));
        }
    }
    for id in applicable.difference(&covered) {
        errors.push(crate::localized_format!(
            "Criterio applicabile senza validazione in produzione: {id}.",
            "Applicable criterion lacks production validation: {id}.",
            id = id
        ));
    }
    for id in markdown_ids.difference(&applicable.iter().map(|id| id.to_string()).collect()) {
        errors.push(crate::localized_format!(
            "rollout.md: criterio non applicabile o sconosciuto: {id}.",
            "rollout.md: excluded or unknown criterion: {id}.",
            id = id
        ));
    }
    if rollout.alarms.is_empty() || rollout.dashboards.is_empty() {
        errors.push(crate::i18n::text(
            "Dichiarare allarmi e dashboard, anche come esclusioni motivate nel percorso light.",
        ));
    }
    let light = state.route == Some(Route::Light);
    for resource in rollout.alarms.iter().chain(&rollout.dashboards) {
        errors.extend(resource_errors(store, resource, light)?);
    }
    errors.extend(resource_errors(store, &rollout.feature_flag, true)?);
    let mut areas = BTreeSet::new();
    for test in &rollout.non_functional_tests {
        if !["load", "resilience", "security"].contains(&test.area.as_str())
            || !areas.insert(test.area.as_str())
        {
            errors.push(crate::localized_format!(
                "Area di test non funzionale sconosciuta o duplicata: {}.",
                "Unknown or duplicate nonfunctional test area: {}.",
                test.area
            ));
        }
        match test.applicability {
            Applicability::Excluded => {
                if !complete(&test.justification) || test.execution.is_some() {
                    errors.push(crate::localized_format!(
                        "Esclusione test non motivata o incoerente: {}.",
                        "Unjustified or inconsistent test exclusion: {}.",
                        test.area
                    ));
                }
            }
            Applicability::Applicable => match &test.execution {
                None => errors.push(crate::localized_format!(
                    "Test non funzionale da eseguire: {}.",
                    "Nonfunctional test still to run: {}.",
                    test.area
                )),
                Some(execution) => {
                    if !complete(&execution.command)
                        || !date_valid(&execution.executed_at)
                        || execution.exit_code != 0
                    {
                        errors.push(crate::localized_format!(
                            "Esecuzione test non valida: {}.",
                            "Invalid test execution: {}.",
                            test.area
                        ));
                    }
                    errors.extend(development::file_errors(store, &execution.log)?);
                    if store.path(&execution.log.path)?.is_file()
                        && !nonblank(&store.read(&execution.log.path)?)
                    {
                        errors.push(crate::localized_format!(
                            "Log test vuoto: {}.",
                            "Empty test log: {}.",
                            test.area
                        ));
                    }
                }
            },
        }
    }
    if areas != ["load", "resilience", "security"].into_iter().collect() {
        errors.push(crate::i18n::text(
            "Valutare carico, resilienza e sicurezza, eseguiti oppure esclusi con motivazione.",
        ));
    }
    if rollout.communications.is_empty() {
        errors.push(crate::i18n::text(
            "Registrare la comunicazione a Supporto / stakeholder.",
        ));
    }
    // Feature 017 (G2): the queue is the channel with the reviewer and the agent does
    // not talk to support or stakeholders; a declared policy names the agent.
    let agent = crate::autonomy::declared(store, &state.domain)?
        .filter(|policy| policy.mode != AutonomyMode::Interactive)
        .map(|policy| policy.agent.trim().to_lowercase());
    for communication in &rollout.communications {
        if communication
            .reference
            .to_lowercase()
            .contains("inbox.json")
        {
            errors.push(crate::localized_format!(
                "La coda DFD non è un canale verso supporto o stakeholder: registrare la comunicazione effettivamente fatta da una persona.",
                "The DFD queue is not a channel to support or stakeholders: record the communication a person actually made."
            ));
        }
        if agent
            .as_deref()
            .is_some_and(|agent| communication.owner.trim().to_lowercase() == agent)
        {
            errors.push(crate::localized_format!(
                "L'agente non comunica con supporto o stakeholder: indicare la persona che ha comunicato ({}).",
                "The agent does not communicate with support or stakeholders: name the person who communicated ({}).",
                communication.owner.trim()
            ));
        }
        if [
            &communication.audience,
            &communication.owner,
            &communication.reference,
        ]
        .iter()
        .any(|value| !complete(value))
            || !date_valid(&communication.informed_at)
        {
            errors.push(crate::i18n::text(
                "Comunicazione incompleta o con data non valida.",
            ));
        }
    }
    if let Some(decision) = state.decisions.last() {
        for condition in &decision.conditions {
            if !matches!(condition.due_phase.as_str(), "rollout" | "post-release") {
                errors.push(crate::localized_format!("Condizione di design da risolvere prima della release: {}. Registrare la nuova decisione umana.", "Design condition to resolve before release: {}. Record the new human decision.", condition.text));
            }
        }
    }
    Ok(errors)
}

fn fingerprint(store: &Store, state: &State) -> Result<String> {
    let mut files = BTreeMap::new();
    for name in ["rollout.md", "rollout.json", "release-notes.md"] {
        let path = format!(".dfd/features/{}/{name}", state.id);
        files.insert(
            path.clone(),
            if store.path(&path)?.is_file() {
                store.hash(&path)?
            } else {
                "absent".into()
            },
        );
    }
    Ok(hash(&serde_json::to_vec(
        &json!({"development":development_fingerprint(store, state)?,"files":files}),
    )?))
}

fn planned(rollout: &Rollout) -> Vec<String> {
    rollout
        .alarms
        .iter()
        .chain(&rollout.dashboards)
        .chain(std::iter::once(&rollout.feature_flag))
        .filter(|resource| resource.status == Preparation::Planned)
        .map(|resource| resource.name.clone())
        .collect()
}

pub(super) fn status(store: &Store, state: &State) -> Result<Value> {
    let root = format!(".dfd/features/{}", state.id);
    let history = history(store, &state.id)?;
    if lifecycle(store, &state.domain)?.mode == LifecycleMode::DevelopmentOnly {
        return Ok(
            json!({"gate":"not-applicable","errors":[],"decisions":history.decisions,"next":"development-complete"}),
        );
    }
    let any = store.path(&format!("{root}/rollout.json"))?.exists()
        || store.path(&format!("{root}/rollout.md"))?.exists();
    if !any && history.decisions.is_empty() {
        if let Some(item) =
            crate::inbox::first_blocking(store, &state.id, crate::inbox::Gate::Release)?
        {
            return Ok(
                json!({"gate":"awaiting-answer","errors":[],"decisions":[],"next":"dfd-answer","awaiting":item}),
            );
        }
        return Ok(
            json!({"gate":"not-started","errors":[],"decisions":[],"next":"dfd-pre-release"}),
        );
    }
    let errors = validate(store, state)?;
    let awaiting = crate::inbox::first_blocking(store, &state.id, crate::inbox::Gate::Release)?;
    let mut gate = "blocked";
    let mut next = "dfd-pre-release";
    let mut pending = vec![];
    let mut autonomy_stale = false;
    if errors.is_empty() {
        let rollout: Rollout = store.json(&format!("{root}/rollout.json"))?;
        pending = planned(&rollout);
        gate = if awaiting.is_some() {
            "awaiting-answer"
        } else if let Some(decision) = history.decisions.last() {
            if decision.fingerprint != fingerprint(store, state)? {
                "stale-review"
            } else if decision.actor == Some(Actor::Agent)
                && decision.autonomy_fingerprint
                    != crate::autonomy::effective(store, &state.domain)?.fingerprint
            {
                autonomy_stale = true;
                "stale-review"
            } else {
                match decision.decision {
                    Verdict::Approved => "approved",
                    Verdict::ApprovedWithConditions => "approved-with-conditions",
                    Verdict::ChangesRequested => "changes-requested",
                }
            }
        } else {
            "awaiting-human-review"
        };
        next = if awaiting.is_some() {
            "dfd-answer"
        } else {
            match gate {
                "approved" => "rollout",
                "approved-with-conditions" => {
                    let decision = history.decisions.last().unwrap();
                    if pending.is_empty()
                        && decision.conditions.iter().all(|condition| {
                            matches!(condition.due_phase.as_str(), "rollout" | "post-release")
                        })
                    {
                        "rollout-with-conditions"
                    } else {
                        "resolve-release-conditions"
                    }
                }
                _ => "dfd-review-release",
            }
        };
    }
    let mut output = json!({"gate":gate,"errors":errors,"next":next,"decisions":history.decisions,"pending_activation":pending,
        "checklist":if state.route == Some(Route::Light) {"review_release_light.md"} else {"review_release.md"}});
    if let Some(item) = awaiting {
        output["awaiting"] = json!(item);
    }
    if autonomy_stale {
        output["autonomy_stale"] = json!(true);
    }
    if gate == "stale-review" {
        let latest = history.decisions.last().unwrap();
        output["changes"] = snapshot_changes(latest, &snapshot(store, state)?);
    }
    Ok(output)
}

pub(super) fn review(store: &Store, id: &str) -> Result<(Value, i32)> {
    let state = state(store, id)?;
    let mut output = status(store, &state)?;
    // Development log warnings stay visible at the release review (issue #4).
    let development = development::status(store, &state)?;
    output["warnings"] = development
        .get("warnings")
        .cloned()
        .unwrap_or_else(|| json!([]));
    let mut report = crate::localized_format!(
        "# Review di release DFD\n\nGate: {}\n\n",
        "# DFD release review\n\nGate: {}\n\n",
        output["gate"]
    );
    // Feature 016, task-16: a release whose latest decision is the agent's says so first.
    let releases = history(store, id)?;
    if let Some(decision) = releases.decisions.last().filter(|decision| {
        decision.actor == Some(Actor::Agent) && decision.decision != Verdict::ChangesRequested
    }) {
        report.push_str(&crate::localized_format!(
            "> Rilascio approvato dall'agente {} ({}): in attesa di ratifica umana.\n\n",
            "> Release approved by the agent {} ({}): pending human ratification.\n\n",
            decision.reviewer,
            crate::verdict_name(decision.decision)
        ));
    }
    for error in output["errors"].as_array().unwrap() {
        report.push_str(&format!("- {}\n", error.as_str().unwrap()));
    }
    if let Some(changes) = output.get("changes") {
        report.push_str(&changes_report(changes));
    }
    for warning in output["warnings"].as_array().into_iter().flatten() {
        report.push_str(&crate::localized_format!(
            "- Avviso: {}\n",
            "- Warning: {}\n",
            warning.as_str().unwrap_or_default()
        ));
    }
    for pending in output["pending_activation"]
        .as_array()
        .into_iter()
        .flatten()
    {
        report.push_str(&crate::localized_format!(
            "- Attivazione pianificata: {}\n",
            "- Planned activation: {}\n",
            pending.as_str().unwrap()
        ));
    }
    // Feature 018: the criterion coverage matrix stays visible at the release review.
    report.push_str(&development::coverage_report(&development["coverage"]));
    if let Ok(plan) = store.json::<Plan>(&format!(".dfd/features/{id}/plan.json")) {
        report.push_str(&development::without_red_report(&plan));
    }
    report.push_str(&crate::decisions_report(
        ReviewStage::Design,
        &state.decisions,
    ));
    report.push_str(&crate::decisions_report(
        ReviewStage::Release,
        &releases.decisions,
    ));
    report.push_str(&crate::i18n::text("\nControlli strutturali: serve la review semantica del responsabile. La CLI non comunica agli stakeholder, configura risorse o esegue il rollout.\n"));
    store.write(
        &format!(".dfd/features/{id}/release-review.md"),
        report.as_bytes(),
        false,
    )?;
    let exit = if matches!(output["gate"].as_str(), Some("blocked" | "not-started")) {
        2
    } else {
        0
    };
    Ok((json!({"feature":id,"release":output}), exit))
}

pub(super) fn decide(store: &Store, id: &str, mut input: HumanDecision) -> Result<(Value, i32)> {
    let mut state = state(store, id)?;
    let errors = validate(store, &state)?;
    if input.verdict != Verdict::ChangesRequested && !errors.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "Release non approvabile: {}",
            "Release cannot be approved: {}",
            errors.join("; ")
        )));
    }
    if input.verdict != Verdict::ChangesRequested {
        if let Some(item) = crate::inbox::first_blocking(store, id, crate::inbox::Gate::Release)? {
            return Err(Error::message(crate::localized_format!(
                "Gate in attesa di risposta: {} ({}). Rispondere con dfd answer.",
                "Gate awaiting an answer: {} ({}). Answer with dfd answer.",
                item.id,
                item.text
            )));
        }
    }
    if input.verdict == Verdict::Approved {
        let rollout: Rollout = store.json(&format!(".dfd/features/{id}/rollout.json"))?;
        if !planned(&rollout).is_empty() {
            return Err(Error::message("Risorse ancora da attivare: registrare approved-with-conditions con owner e fase, oppure completare l'attivazione."));
        }
    }
    let mut autonomy_fingerprint = None;
    if input.actor == Some(Actor::Agent) {
        if crate::collaboration::policy(store, &state.domain)?.independent_review {
            return Err(Error::message(crate::localized_format!(
                "La policy team richiede una review indipendente: una decisione di release dell'agente non è ammessa. Registrare una decisione umana.",
                "Team policy requires independent review: an agent release decision is not allowed. Record a human decision."
            )));
        }
        let risk_path = format!(".dfd/features/{id}/risk.json");
        let risk: Option<Risk> = if store.path(&risk_path)?.exists() {
            Some(store.json(&risk_path)?)
        } else {
            None
        };
        let grant = crate::autonomy::decision_grant(
            store,
            &state.domain,
            ReviewStage::Release,
            risk.as_ref(),
            input.rationale.as_deref(),
        )?;
        input.reviewer = grant.agent;
        crate::inbox::validate_refs(store, id, InboxStage::Release, &input.inbox)?;
        autonomy_fingerprint = Some(grant.fingerprint);
    } else if !input.inbox.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--inbox vale solo per una decisione dell'agente.",
            "--inbox applies only to an agent decision."
        )));
    }
    let mut decision = decision_record(input, fingerprint(store, &state)?)?;
    decision.snapshot = snapshot(store, &state)?;
    decision.autonomy_fingerprint = autonomy_fingerprint;
    let mut history = history(store, id)?;
    history.decisions.push(decision);
    store.path(&format!(".dfd/features/{id}/release-review.md"))?;
    store.save(
        &format!(".dfd/features/{id}/release-decisions.json"),
        &history,
        false,
    )?;
    state.phase = "release-reviewed".into();
    store.save(&format!(".dfd/features/{id}/state.json"), &state, false)?;
    review(store, id)
}
