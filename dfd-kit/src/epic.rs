//! Epic approval as a recorded decision (feature 017, G1): who approved the epic is
//! a decision with an actor, a fingerprint of the epic and ratification, not free text.
use super::*;

pub(super) fn file(id: &str) -> String {
    format!(".dfd/features/{id}/epic-decisions.json")
}

pub(super) fn decisions(store: &Store, id: &str) -> Result<Vec<Decision>> {
    let relative = file(id);
    if !store.path(&relative)?.exists() {
        return Ok(vec![]);
    }
    Ok(store.json::<SetupDecisions>(&relative)?.decisions)
}

/// sha256 of the `epic` object of design.json.
pub(super) fn fingerprint(store: &Store, id: &str) -> Result<String> {
    let design: Design = store.json(&format!(".dfd/features/{id}/design.json"))?;
    Ok(hash(&serde_json::to_vec(&design.epic)?))
}

pub(super) fn decide(store: &Store, id: &str, mut input: HumanDecision) -> Result<(Value, i32)> {
    let state = state(store, id)?;
    if !input.files.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--file vale per le review di design e release, non per l'epic.",
            "--file applies to design and release reviews, not to the epic."
        )));
    }
    let mut autonomy_fingerprint = None;
    if input.actor == Some(Actor::Agent) {
        let risk_path = format!(".dfd/features/{id}/risk.json");
        let risk: Option<Risk> = if store.path(&risk_path)?.exists() {
            Some(store.json(&risk_path)?)
        } else {
            None
        };
        let grant = crate::autonomy::decision_grant(
            store,
            &state.domain,
            ReviewStage::Epic,
            risk.as_ref(),
            input.rationale.as_deref(),
        )?;
        input.reviewer = grant.agent;
        crate::inbox::validate_refs(store, id, InboxStage::Design, &input.inbox)?;
        autonomy_fingerprint = Some(grant.fingerprint);
    } else if !input.inbox.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--inbox vale solo per una decisione dell'agente.",
            "--inbox applies only to an agent decision."
        )));
    }
    let design: Design = store.json(&format!(".dfd/features/{id}/design.json"))?;
    let fingerprint = fingerprint(store, id)?;
    let mut history = decisions(store, id)?;
    if input.verdict != Verdict::ChangesRequested {
        if let Some(item) = crate::inbox::first_blocking(store, id, crate::inbox::Gate::Design)? {
            return Err(Error::message(crate::localized_format!(
                "Gate in attesa di risposta: {} ({}). Rispondere con dfd answer.",
                "Gate awaiting an answer: {} ({}). Answer with dfd answer.",
                item.id,
                item.text
            )));
        }
        if !nonblank(&design.epic.reference) {
            return Err(Error::message(crate::localized_format!(
                "Compilare epic.reference in design.json prima di registrare la decisione sull'epic.",
                "Fill epic.reference in design.json before recording the epic decision."
            )));
        }
        // A human approving the same epic the agent approved ratifies it: the text
        // keeps the agent as approver and the history records the human.
        let ratifies = input.actor != Some(Actor::Agent)
            && history.last().is_some_and(|latest| {
                latest.actor == Some(Actor::Agent)
                    && latest.decision != Verdict::ChangesRequested
                    && latest.fingerprint == fingerprint
            });
        if !ratifies && design.epic.approved_by.trim() != input.reviewer.trim() {
            return Err(Error::message(crate::localized_format!(
                "epic.approved_by in design.json ({}) deve coincidere con il revisore della decisione ({}).",
                "epic.approved_by in design.json ({}) must match the reviewer of the decision ({}).",
                design.epic.approved_by,
                input.reviewer
            )));
        }
    }
    let mut decision = decision_record(input, fingerprint.clone())?;
    decision
        .snapshot
        .insert(format!(".dfd/features/{id}/design.json#epic"), fingerprint);
    decision.autonomy_fingerprint = autonomy_fingerprint;
    history.push(decision);
    store.save(
        &file(id),
        &SetupDecisions {
            schema_version: 1,
            decisions: history,
        },
        false,
    )?;
    // Recorded: the design gate outcome is in the output, not in the exit code.
    Ok((review_design(store, id)?.0, 0))
}

/// Design-gate errors for features created with `epic_decision` (feature 017, A1/A2).
pub(super) fn gate_errors(store: &Store, state: &State, design: &Design) -> Result<Vec<String>> {
    let id = &state.id;
    let command = format!(
        "dfd decide {id} --stage epic --decision approved --reviewer \"{}\" --role product-owner --note ... --human-confirmed",
        design.epic.approved_by
    );
    let Some(latest) = decisions(store, id)?.pop() else {
        return Ok(vec![crate::localized_format!(
            "Approvazione dell'epic non registrata: {}.",
            "Epic approval not recorded: {}.",
            command
        )]);
    };
    if latest.decision == Verdict::ChangesRequested {
        return Ok(vec![crate::localized_format!(
            "Ultima decisione sull'epic: changes-requested. Aggiornare l'epic e registrare una nuova decisione: {}.",
            "Latest epic decision: changes-requested. Update the epic and record a new decision: {}.",
            command
        )]);
    }
    if latest.fingerprint != hash(&serde_json::to_vec(&design.epic)?) {
        return Ok(vec![crate::localized_format!(
            "L'epic in design.json è cambiata dopo la decisione: registrarla di nuovo con {}.",
            "The epic in design.json changed after the decision: record it again with {}.",
            command
        )]);
    }
    if latest.actor == Some(Actor::Agent)
        && latest.autonomy_fingerprint
            != crate::autonomy::effective(store, &state.domain)?.fingerprint
    {
        return Ok(vec![crate::localized_format!(
            "La policy di autonomia è cambiata dopo la decisione dell'agente sull'epic: registrarla di nuovo.",
            "The autonomy policy changed after the agent's epic decision: record it again."
        )]);
    }
    Ok(vec![])
}
