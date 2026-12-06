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

pub(super) fn decide(store: &Store, id: &str, input: HumanDecision) -> Result<(Value, i32)> {
    state(store, id)?;
    if !input.files.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--file vale per le review di design e release, non per l'epic.",
            "--file applies to design and release reviews, not to the epic."
        )));
    }
    if input.actor == Some(Actor::Agent) {
        return Err(Error::message(crate::localized_format!(
            "Decisione dell'agente sull'epic non consentita.",
            "Agent decision on the epic not allowed."
        )));
    }
    if !input.inbox.is_empty() {
        return Err(Error::message(crate::localized_format!(
            "--inbox vale solo per una decisione dell'agente.",
            "--inbox applies only to an agent decision."
        )));
    }
    let design: Design = store.json(&format!(".dfd/features/{id}/design.json"))?;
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
        if design.epic.approved_by.trim() != input.reviewer.trim() {
            return Err(Error::message(crate::localized_format!(
                "epic.approved_by in design.json ({}) deve coincidere con il revisore della decisione ({}).",
                "epic.approved_by in design.json ({}) must match the reviewer of the decision ({}).",
                design.epic.approved_by,
                input.reviewer
            )));
        }
    }
    let fingerprint = fingerprint(store, id)?;
    let mut decision = decision_record(input, fingerprint.clone())?;
    decision
        .snapshot
        .insert(format!(".dfd/features/{id}/design.json#epic"), fingerprint);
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
pub(super) fn gate_errors(store: &Store, id: &str, design: &Design) -> Result<Vec<String>> {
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
    Ok(vec![])
}
