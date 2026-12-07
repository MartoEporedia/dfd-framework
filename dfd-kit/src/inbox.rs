use super::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum Gate {
    Setup,
    Design,
    Development,
    Release,
}

fn relative(id: &str) -> String {
    format!(".dfd/features/{id}/inbox.json")
}

pub(super) fn load(store: &Store, id: &str) -> Result<Inbox> {
    let path = relative(id);
    if !store.path(&path)?.exists() {
        return Ok(Inbox {
            schema_version: 1,
            items: vec![],
        });
    }
    let inbox: Inbox = store.json(&path)?;
    let mut ids = BTreeSet::new();
    for item in &inbox.items {
        if !ids.insert(item.id.as_str()) {
            return Err(Error::message(crate::localized_format!(
                "Voce duplicata in {path}: {item}.",
                "Duplicate item in {path}: {item}.",
                path = path,
                item = item.id
            )));
        }
    }
    Ok(inbox)
}

fn save(store: &Store, id: &str, inbox: &Inbox) -> Result<()> {
    store.save(&relative(id), inbox, false)
}

fn open(item: &InboxItem) -> bool {
    item.status == InboxStatus::Open
}

fn ordered(items: &[InboxItem]) -> Vec<&InboxItem> {
    let mut items: Vec<_> = items.iter().filter(|item| open(item)).collect();
    items.sort_by_key(|item| (!item.blocking, item.created_at, item.id.clone()));
    items
}

fn answer_command(feature: &str, item: &InboxItem) -> String {
    if item.options.is_empty() {
        format!(
            "dfd answer {feature} {} --text \"<risposta>\" --human-confirmed",
            item.id
        )
    } else {
        format!(
            "dfd answer {feature} {} --choice 1 --human-confirmed",
            item.id
        )
    }
}

fn item_value(feature: &str, item: &InboxItem) -> Value {
    let mut value = serde_json::to_value(item).unwrap_or(Value::Null);
    value["answer_command"] = json!(answer_command(feature, item));
    value
}

pub(super) struct AskInput {
    pub kind: InboxKind,
    pub text: String,
    pub options: Vec<String>,
    pub blocking: bool,
    pub stage: InboxStage,
    pub context: Vec<String>,
}

pub(super) struct AnswerInput {
    pub choice: Option<usize>,
    pub text: Option<String>,
    pub rationale: Option<String>,
    pub actor: Option<Actor>,
    pub human_confirmed: bool,
}

pub(super) fn ask(store: &Store, id: &str, input: AskInput) -> Result<Value> {
    let AskInput {
        kind,
        text,
        options,
        blocking,
        stage,
        context,
    } = input;
    state(store, id)?;
    let text = text.trim().to_string();
    if !nonblank(&text) {
        return Err(Error::message(crate::localized_format!(
            "La voce della coda richiede un testo non vuoto.",
            "The queue item requires a non-empty text."
        )));
    }
    if options.iter().any(|option| !nonblank(option)) {
        return Err(Error::message(crate::localized_format!(
            "Le opzioni della coda non possono essere vuote.",
            "Queue options cannot be empty."
        )));
    }
    let mut inbox = load(store, id)?;
    if let Some(existing) = inbox
        .items
        .iter()
        .find(|item| open(item) && item.stage == stage && item.text == text)
    {
        return Ok(json!({
            "feature": id,
            "duplicated": true,
            "item": item_value(id, existing),
        }));
    }
    let mut number = inbox.items.len() + 1;
    while inbox
        .items
        .iter()
        .any(|item| item.id == format!("item-{number}"))
    {
        number += 1;
    }
    let item = InboxItem {
        id: format!("item-{number}"),
        kind,
        blocking,
        stage,
        text,
        options,
        context,
        created_at: Utc::now(),
        status: InboxStatus::Open,
        answer: None,
        answered_by: None,
        answered_at: None,
        rationale: None,
    };
    inbox.items.push(item.clone());
    save(store, id, &inbox)?;
    Ok(json!({
        "feature": id,
        "duplicated": false,
        "item": item_value(id, &item),
    }))
}

fn open_blocking(values: &[&InboxItem]) -> bool {
    values.iter().any(|item| item.blocking)
}

/// Subset of the queue that blocks a gate: open blocking items of the given stages.
pub(super) fn first_blocking(store: &Store, id: &str, gate: Gate) -> Result<Option<InboxItem>> {
    let inbox = load(store, id)?;
    let stages: &[InboxStage] = match gate {
        Gate::Setup => &[InboxStage::Setup],
        Gate::Design => &[InboxStage::Setup, InboxStage::Design],
        Gate::Development => &[
            InboxStage::Setup,
            InboxStage::Design,
            InboxStage::Plan,
            InboxStage::Implement,
        ],
        Gate::Release => &[
            InboxStage::Setup,
            InboxStage::Design,
            InboxStage::Plan,
            InboxStage::Implement,
            InboxStage::Release,
        ],
    };
    Ok(inbox
        .items
        .iter()
        .filter(|item| open(item) && item.blocking && stages.contains(&item.stage))
        .min_by_key(|item| (item.created_at, item.id.clone()))
        .cloned())
}

pub(super) fn pending_ratification(store: &Store, id: &str) -> Result<Vec<Value>> {
    let state = state(store, id)?;
    let mut pending = vec![];
    let mut push = |stage: &str, decision: &Decision| {
        if decision.actor == Some(Actor::Agent) {
            let mut value = serde_json::to_value(decision).unwrap_or(Value::Null);
            value["stage"] = json!(stage);
            pending.push(value);
        }
    };
    if let Some(decision) = state.decisions.last() {
        push("design", decision);
    }
    if let Some(decision) = crate::epic::decisions(store, id)?.last() {
        push("epic", decision);
    }
    let setup_file = format!(".dfd/domains/{}/setup-decisions.json", state.domain);
    if store.path(&setup_file)?.exists() {
        let history: SetupDecisions = store.json(&setup_file)?;
        if let Some(decision) = history.decisions.last() {
            push("setup", decision);
        }
    }
    let release_file = format!(".dfd/features/{id}/release-decisions.json");
    if store.path(&release_file)?.exists() {
        let history: SetupDecisions = store.json(&release_file)?;
        if let Some(decision) = history.decisions.last() {
            push("release", decision);
        }
    }
    Ok(pending)
}

fn feature_value(store: &Store, id: &str) -> Result<Value> {
    let inbox = load(store, id)?;
    let items = ordered(&inbox.items);
    let pending = pending_ratification(store, id)?;
    let mut value = json!({
        "feature": id,
        "items": items.iter().map(|item| item_value(id, item)).collect::<Vec<_>>(),
        "blocking": open_blocking(&items),
        "pending_ratification": pending,
    });
    if !items.is_empty() || !pending.is_empty() {
        value["next"] = json!("dfd-answer");
    }
    Ok(value)
}

pub(super) fn list(store: &Store, id: Option<&str>) -> Result<(Value, i32)> {
    if let Some(id) = id {
        let value = feature_value(store, id)?;
        let blocking = value["blocking"].as_bool().unwrap_or(false);
        return Ok((value, if blocking { 2 } else { 0 }));
    }
    let directory = store.path(".dfd/features")?;
    let mut names = vec![];
    if directory.exists() {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_type()?.is_dir() {
                names.push(entry.file_name().to_string_lossy().into_owned());
            }
        }
    }
    names.sort();
    let mut features = vec![];
    let mut any = false;
    for name in names {
        if !store
            .path(&format!(".dfd/features/{name}/state.json"))?
            .is_file()
        {
            continue;
        }
        let value = feature_value(store, &name)?;
        let blocking = value["blocking"].as_bool().unwrap_or(false);
        any |= blocking;
        if value["items"]
            .as_array()
            .is_some_and(|items| !items.is_empty())
            || value["pending_ratification"]
                .as_array()
                .is_some_and(|items| !items.is_empty())
        {
            features.push(value);
        }
    }
    Ok((
        json!({
            "features": features,
            "blocking": any,
            "next": if any { "dfd-answer" } else { "none" },
        }),
        if any { 2 } else { 0 },
    ))
}

pub(super) fn answer(store: &Store, id: &str, item_id: &str, input: AnswerInput) -> Result<Value> {
    let AnswerInput {
        choice,
        text,
        rationale,
        actor,
        human_confirmed,
    } = input;
    let state = state(store, id)?;
    let mut inbox = load(store, id)?;
    let position = inbox
        .items
        .iter()
        .position(|item| item.id == item_id)
        .ok_or_else(|| {
            Error::message(crate::localized_format!(
                "Voce inesistente in {}: {item_id}.",
                "Unknown queue item in {}: {item_id}.",
                relative(id)
            ))
        })?;
    if inbox.items[position].status != InboxStatus::Open {
        return Err(Error::message(crate::localized_format!(
            "Voce già chiusa: {item_id}.",
            "Queue item already closed: {item_id}.",
        )));
    }
    let answer = match (choice, text) {
        (Some(choice), None) => {
            let options = &inbox.items[position].options;
            if choice == 0 || choice > options.len() {
                return Err(Error::message(crate::localized_format!(
                    "Scelta fuori intervallo: {choice} (opzioni: {}).",
                    "Choice out of range: {choice} (options: {}).",
                    options.len()
                )));
            }
            options[choice - 1].clone()
        }
        (None, Some(text)) if nonblank(&text) => text.trim().to_string(),
        (None, Some(_)) => {
            return Err(Error::message(crate::localized_format!(
                "La risposta testuale non può essere vuota.",
                "The textual answer cannot be empty."
            )))
        }
        _ => {
            return Err(Error::message(crate::localized_format!(
                "Indicare esattamente una risposta: --choice oppure --text.",
                "Provide exactly one answer: --choice or --text."
            )))
        }
    };
    let answered_by = match actor {
        Some(Actor::Agent) => {
            let risk: Option<Risk> = if store
                .path(&format!(".dfd/features/{id}/risk.json"))?
                .exists()
            {
                Some(store.json(&format!(".dfd/features/{id}/risk.json"))?)
            } else {
                None
            };
            autonomy::answer_grant(store, &state.domain, risk.as_ref(), rationale.as_deref())?;
            Actor::Agent
        }
        _ => {
            if !human_confirmed {
                return Err(Error::message(crate::localized_format!(
                    "Una risposta umana richiede --human-confirmed.",
                    "A human answer requires --human-confirmed."
                )));
            }
            Actor::Human
        }
    };
    let item = &mut inbox.items[position];
    item.status = InboxStatus::Answered;
    item.answer = Some(answer);
    item.answered_by = Some(answered_by);
    item.answered_at = Some(Utc::now());
    item.rationale = rationale;
    save(store, id, &inbox)?;
    let item = inbox.items[position].clone();
    Ok(json!({"feature": id, "item": item_value(id, &item)}))
}

/// Agent decisions may reference queue items they answered for the same stage.
pub(super) fn validate_refs(
    store: &Store,
    id: &str,
    stage: InboxStage,
    refs: &[String],
) -> Result<()> {
    if refs.is_empty() {
        return Ok(());
    }
    let inbox = load(store, id)?;
    let mut seen = BTreeSet::new();
    for reference in refs {
        if !seen.insert(reference) {
            return Err(Error::message(crate::localized_format!(
                "Voce della coda duplicata: {reference}.",
                "Duplicate queue item: {reference}."
            )));
        }
        let item = inbox
            .items
            .iter()
            .find(|item| &item.id == reference)
            .ok_or_else(|| {
                Error::message(crate::localized_format!(
                    "Voce della coda inesistente: {reference}.",
                    "Unknown queue item: {reference}."
                ))
            })?;
        if item.status != InboxStatus::Answered
            || item.answered_by != Some(Actor::Agent)
            || item.stage != stage
        {
            return Err(Error::message(crate::localized_format!(
                "La voce {reference} non è stata chiusa dall'agente per lo stage richiesto.",
                "Item {reference} was not closed by the agent for the requested stage."
            )));
        }
    }
    Ok(())
}
