use chrono::Utc;
use serde_json::{json, Value};
use std::{fs, process::Command};
use tempfile::TempDir;

struct Project(TempDir);

impl Project {
    fn new() -> Self {
        Self(tempfile::tempdir().unwrap())
    }
    fn path(&self, relative: &str) -> std::path::PathBuf {
        self.0.path().join(relative)
    }
    fn write(&self, relative: &str, value: &str) {
        let path = self.path(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, value).unwrap();
    }
    fn save(&self, relative: &str, value: &Value) {
        self.write(relative, &serde_json::to_string_pretty(value).unwrap());
    }
    fn read(&self, relative: &str) -> Value {
        serde_json::from_str(&fs::read_to_string(self.path(relative)).unwrap()).unwrap()
    }
    #[track_caller]
    fn run(&self, args: &[&str], expected: i32) -> Value {
        // No interpreters, jq, harness, or source tree at runtime.
        let output = Command::new(env!("CARGO_BIN_EXE_dfd"))
            .env_clear()
            .env("PATH", "/dfd-no-external-tools")
            .arg("--project")
            .arg(self.0.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "args: {args:?}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        if output.stdout.is_empty() {
            Value::Null
        } else {
            serde_json::from_slice(&output.stdout).unwrap()
        }
    }
    #[track_caller]
    fn run_error(&self, args: &[&str], expected: i32) -> String {
        let output = Command::new(env!("CARGO_BIN_EXE_dfd"))
            .env_clear()
            .env("PATH", "/dfd-no-external-tools")
            .arg("--project")
            .arg(self.0.path())
            .args(args)
            .output()
            .unwrap();
        assert_eq!(
            output.status.code(),
            Some(expected),
            "args: {args:?}\nstdout: {}\nstderr: {}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        );
        String::from_utf8_lossy(&output.stderr).into_owned()
    }
    fn init(&self) {
        self.run(&["init", "--harness", "codex", "--domain", "checkout"], 0);
    }
    fn feature(&self, id: &str) {
        self.run(
            &[
                "feature",
                "--legacy-review",
                id,
                "--domain",
                "checkout",
                "--title",
                "PayPal",
                "--scope",
                "Nuovo pagamento",
            ],
            0,
        );
    }
    fn risk(&self, id: &str) {
        let dimensions = [
            "security",
            "reliability",
            "cost",
            "business",
            "architecture",
        ]
        .into_iter()
        .map(|key| {
            (
                key.to_owned(),
                json!({"level":"low","rationale":"Nessuna modifica in questa dimensione"}),
            )
        })
        .collect::<serde_json::Map<_, _>>();
        self.save(
            &format!(".dfd/features/{id}/risk.json"),
            &json!({"schema_version":1,"dimensions":dimensions}),
        );
        self.run(&["assess", id], 0);
    }
    fn ready(&self) {
        self.ready_unconfirmed();
        self.confirm_setup();
    }
    /// Human confirmation of Phase 0 (feature 015, G8), required for domains
    /// initialized with this version.
    fn confirm_setup(&self) {
        self.run(
            &[
                "decide",
                "--stage",
                "setup",
                "--domain",
                "checkout",
                "--decision",
                "approved",
                "--reviewer",
                "TL",
                "--role",
                "tech-lead",
                "--note",
                "DoD, guardrail e processo rivisti",
                "--human-confirmed",
            ],
            0,
        );
    }
    fn ready_unconfirmed(&self) {
        self.init();
        self.write(
            ".dfd/domains/checkout/guardrails.md",
            "# Guardrail\nUsare il provider pagamenti esistente.\n",
        );
        self.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\nOBS-01: contare gli errori del nuovo flusso.\nSLO-01: baseline legacy da migliorare.\n");
        self.save(
            ".dfd/domains/checkout/criteria.json",
            &json!({"schema_version":1,"criteria":[
                {"id":"OBS-01","statement":"Contare errori","scope":"changes"},
                {"id":"SLO-01","statement":"Definire SLO legacy","scope":"baseline"}
            ]}),
        );
        self.write(".dfd/domains/checkout/process.md", "# Processo\nRegole di rischio centrali; checklist light/full; template invariati; artefatti in .dfd; owner Checkout.\n");
        self.run(&["setup", "--domain", "checkout"], 0);
        self.feature("001-paypal");
        self.risk("001-paypal");
        self.run(&["specify", "001-paypal"], 0);
        self.write(".dfd/features/001-paypal/spec.md", "# PayPal\nObiettivo: pagare con PayPal.\nOBS-01: contatore errori verificato con test di integrazione.\n");
        self.save(".dfd/features/001-paypal/design.json", &json!({
            "schema_version":1,"owner":"checkout-team","objective":"Pagare con PayPal",
            "business_metrics":["Tasso di completamento checkout"],
            "epic":{"reference":"ticket-123","approved_by":"PM","approved_at":Utc::now().to_rfc3339()},
            "criteria":[{"id":"OBS-01","applicability":"applicable","implementation":"Contatore errori","verification":"Test di integrazione"}],
            "test_plan":"Test del nuovo flusso", "guardrails":"Usare il provider esistente","open_questions":[]
        }));
    }
    fn approve(&self) {
        // Domain files changed since the Phase 0 confirmation are reviewed again first.
        if self.run(&["setup", "--domain", "checkout"], 0)["gate"] != "ready" {
            self.confirm_setup();
        }
        self.run(
            &[
                "decide",
                "001-paypal",
                "--decision",
                "approved",
                "--reviewer",
                "TL",
                "--role",
                "tech-lead",
                "--note",
                "Review semantica effettuata",
                "--human-confirmed",
            ],
            0,
        );
    }
}

#[test]
fn doctor_works_without_project_or_external_tools() {
    let output = Command::new(env!("CARGO_BIN_EXE_dfd"))
        .env_clear()
        .args(["--project", "/nonexistent", "doctor"])
        .output()
        .unwrap();
    assert!(output.status.success());
    let value: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(value["runtime_dependencies"], json!([]));
    assert_eq!(value["skills"].as_array().unwrap().len(), 13);
}

#[test]
fn all_adapters_install_embedded_skills_and_preserve_instructions() {
    for (adapter, path) in [
        ("codex", ".agents/skills"),
        ("claude-code", ".claude/skills"),
        ("copilot", ".github/skills"),
        ("opencode", ".opencode/skills"),
    ] {
        let p = Project::new();
        for file in ["AGENTS.md", "CLAUDE.md", ".github/copilot-instructions.md"] {
            p.write(file, "Istruzioni del team\n");
        }
        p.run(&["init", "--domain", "checkout", "--harness", adapter], 0);
        for skill in [
            "dfd-init",
            "dfd-feature",
            "dfd-plan",
            "dfd-implement",
            "dfd-verify",
            "dfd-pre-release",
            "dfd-review-release",
        ] {
            assert!(p.path(&format!("{path}/{skill}/SKILL.md")).is_file());
        }
        assert_eq!(
            fs::read_to_string(p.path(".dfd/kit/adozione.md")).unwrap(),
            include_str!("../adozione.md")
                .lines()
                .filter(|line| !line.starts_with("<!-- dfd-language -->"))
                .collect::<Vec<_>>()
                .join("\n")
                .trim_start()
                .to_owned()
                + "\n"
        );
        for file in ["AGENTS.md", "CLAUDE.md", ".github/copilot-instructions.md"] {
            assert_eq!(
                fs::read_to_string(p.path(file)).unwrap(),
                "Istruzioni del team\n"
            );
        }
    }
}

#[test]
fn repeated_init_preserves_domain_work_and_is_fingerprint_stable() {
    let p = Project::new();
    p.ready();
    p.approve();
    let before = p.read(".dfd/domains/checkout/adoption.json");
    p.init();
    assert_eq!(p.read(".dfd/domains/checkout/adoption.json"), before);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn switch_adapter_keeps_feature_and_review_without_duplicate_entrypoints() {
    let p = Project::new();
    p.ready();
    p.approve();
    let before = p.read(".dfd/features/001-paypal/state.json");
    p.run(&["install", "--harness", "claude-code"], 0);
    assert!(!p.path(".agents/skills/dfd-init/SKILL.md").exists());
    assert!(p.path(".claude/skills/dfd-init/SKILL.md").exists());
    assert_eq!(p.read(".dfd/features/001-paypal/state.json"), before);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn modified_managed_file_stops_installation_before_any_changes() {
    let p = Project::new();
    p.init();
    p.write(".agents/skills/dfd-specify/SKILL.md", "Modifica del team");
    let manifest = p.read(".dfd/install.json");
    p.run(&["install", "--harness", "claude-code"], 1);
    assert_eq!(p.read(".dfd/install.json"), manifest);
    assert!(!p.path(".claude/skills/dfd-init/SKILL.md").exists());
    assert_eq!(
        fs::read_to_string(p.path(".agents/skills/dfd-specify/SKILL.md")).unwrap(),
        "Modifica del team"
    );
}

#[test]
fn unmanaged_compatible_skill_is_preserved_and_blocks_installation() {
    let p = Project::new();
    p.write(".claude/skills/dfd-assess/SKILL.md", "Un'altra skill DFD");
    p.run(&["install", "--harness", "codex"], 1);
    assert!(!p.path(".agents/skills/dfd-init/SKILL.md").exists());
    assert_eq!(
        fs::read_to_string(p.path(".claude/skills/dfd-assess/SKILL.md")).unwrap(),
        "Un'altra skill DFD"
    );
}

#[test]
fn unknown_risk_does_not_become_low_or_allow_specification() {
    let p = Project::new();
    p.init();
    p.feature("001-paypal");
    let output = p.run(&["assess", "001-paypal"], 2);
    assert_eq!(output["risk"], Value::Null);
    assert_eq!(output["missing"].as_array().unwrap().len(), 5);
    p.run(&["specify", "001-paypal"], 1);
    assert!(!p.path(".dfd/features/001-paypal/spec.md").exists());
}

#[test]
fn malformed_risk_does_not_modify_state() {
    let p = Project::new();
    p.init();
    p.feature("001-paypal");
    let state = p.read(".dfd/features/001-paypal/state.json");
    let mut risk = p.read(".dfd/features/001-paypal/risk.json");
    risk["dimensions"]["security"]["level"] = json!("loow");
    p.save(".dfd/features/001-paypal/risk.json", &risk);
    p.run(&["assess", "001-paypal"], 1);
    assert_eq!(p.read(".dfd/features/001-paypal/state.json"), state);
}

#[test]
fn independent_features_keep_state_separate() {
    let p = Project::new();
    p.init();
    p.feature("001-paypal");
    p.feature("002-refactor");
    let before = p.read(".dfd/features/002-refactor/state.json");
    p.risk("001-paypal");
    assert_eq!(p.read(".dfd/features/002-refactor/state.json"), before);
}

#[test]
fn specification_cannot_be_overwritten() {
    let p = Project::new();
    p.ready();
    let before = fs::read(p.path(".dfd/features/001-paypal/spec.md")).unwrap();
    assert_eq!(p.run(&["specify", "001-paypal"], 0)["resumed"], true);
    assert_eq!(
        fs::read(p.path(".dfd/features/001-paypal/spec.md")).unwrap(),
        before
    );
}

#[test]
fn baseline_gaps_outside_scope_do_not_block_pilot_design() {
    let p = Project::new();
    p.ready();
    let mut adoption = p.read(".dfd/domains/checkout/adoption.json");
    adoption["baseline_gaps"] = json!(["Mancano SLO di flussi legacy non modificati"]);
    p.save(".dfd/domains/checkout/adoption.json", &adoption);
    let result = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(result["gate"], "awaiting-human-review");
    assert_eq!(result["decisions"], json!([]));
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn changes_criteria_require_coverage_or_justified_exclusion() {
    let p = Project::new();
    p.ready();
    let mut catalog = p.read(".dfd/domains/checkout/criteria.json");
    catalog["criteria"][1]["scope"] = json!("changes");
    p.save(".dfd/domains/checkout/criteria.json", &catalog);
    // The catalog is part of Phase 0: the change is confirmed before the design review.
    p.confirm_setup();
    assert_eq!(
        p.run(&["review-design", "001-paypal"], 2)["gate"],
        "blocked"
    );
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"].as_array_mut().unwrap().push(json!({"id":"SLO-01","applicability":"excluded","justification":"Il flusso legacy non viene modificato"}));
    p.save(".dfd/features/001-paypal/design.json", &design);
    assert_eq!(
        p.run(&["review-design", "001-paypal"], 0)["gate"],
        "awaiting-human-review"
    );
}

#[test]
fn quoted_placeholders_do_not_block_review() {
    let p = Project::new();
    p.ready();
    let spec = fs::read_to_string(p.path(".dfd/features/001-paypal/spec.md")).unwrap();
    let quoted = format!(
        "{spec}\n- Requester's words: \"TODO design: images served from `/wp`\" (README, 2026-09-10).\n- Quoted as “TODO” in the issue; inline `TODO` and `YYYY-MM-DD`.\n\n```text\nTODO: legacy note\n```\n"
    );
    p.write(".dfd/features/001-paypal/spec.md", &quoted);
    assert_eq!(
        p.run(&["review-design", "001-paypal"], 0)["gate"],
        "awaiting-human-review"
    );
    p.write(
        ".dfd/features/001-paypal/spec.md",
        &format!("{quoted}\n- Owner: TODO\n"),
    );
    let blocked = p.run(&["review-design", "001-paypal"], 2);
    assert_eq!(blocked["gate"], "blocked");
    assert!(blocked["errors"].to_string().contains("placeholder"));
}

#[test]
fn placeholder_design_blocks_approval() {
    let p = Project::new();
    p.ready();
    p.write(
        ".dfd/features/001-paypal/spec.md",
        "# [Nome Feature]\nTODO\n",
    );
    assert_eq!(
        p.run(&["review-design", "001-paypal"], 2)["gate"],
        "blocked"
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "OK",
            "--human-confirmed",
        ],
        1,
    );
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["decisions"],
        json!([])
    );
}

#[test]
fn approval_requires_explicit_human_confirmation() {
    let p = Project::new();
    p.ready();
    // clap reports missing flag with exit 2.
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "OK",
        ],
        2,
    );
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["decisions"],
        json!([])
    );
}

#[test]
fn conditional_decision_records_owner_and_due_phase() {
    let p = Project::new();
    p.ready();
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved-with-conditions",
            "--reviewer",
            "TL",
            "--role",
            "architect",
            "--note",
            "Valido dopo test",
            "--human-confirmed",
        ],
        1,
    );
    let result = p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved-with-conditions",
            "--reviewer",
            "TL",
            "--role",
            "architect",
            "--note",
            "Valido dopo test",
            "--condition",
            "Test carico|QA|pre-release",
            "--human-confirmed",
        ],
        0,
    );
    assert_eq!(result["gate"], "approved-with-conditions");
    assert_eq!(result["decisions"][0]["conditions"][0]["owner"], "QA");
    assert_eq!(
        result["decisions"][0]["conditions"][0]["due_phase"],
        "pre-release"
    );
}

#[test]
fn document_changes_require_review_reconfirmation_and_keep_history() {
    for file in [
        ".dfd/features/001-paypal/spec.md",
        ".dfd/domains/checkout/dod.md",
        ".dfd/guardrails.md",
    ] {
        let p = Project::new();
        p.ready();
        p.approve();
        let mut body = fs::read_to_string(p.path(file)).unwrap();
        body.push_str("\nChiarimento del team.\n");
        p.write(file, &body);
        let result = p.run(&["status", "001-paypal"], 0);
        assert_eq!(result["gate"], "stale-review", "{file}");
        assert_eq!(result["decisions"].as_array().unwrap().len(), 1);
        p.approve();
        assert_eq!(
            p.run(&["status", "001-paypal"], 0)["decisions"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }
}

#[test]
fn semantic_notes_and_adoption_changes_invalidate_review() {
    let p = Project::new();
    p.ready();
    p.approve();
    p.write(
        ".dfd/features/001-paypal/review-notes.md",
        "Nuovo rilievo semantico",
    );
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
    p.approve();
    let mut adoption = p.read(".dfd/domains/checkout/adoption.json");
    adoption["next_steps"] = json!(["Nuovo passo"]);
    p.save(".dfd/domains/checkout/adoption.json", &adoption);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
}

#[test]
fn changed_risk_requires_new_assessment_and_invalidates_review() {
    let p = Project::new();
    p.ready();
    p.approve();
    let mut risk = p.read(".dfd/features/001-paypal/risk.json");
    risk["dimensions"]["security"]["level"] = json!("high");
    p.save(".dfd/features/001-paypal/risk.json", &risk);
    assert_eq!(p.run(&["status", "001-paypal"], 2)["gate"], "blocked");
    p.run(&["assess", "001-paypal"], 0);
    let result = p.run(&["status", "001-paypal"], 0);
    assert_eq!(result["route"], "full-complete");
    assert_eq!(result["gate"], "stale-review");
}

#[test]
fn date_with_offset_is_accepted_and_future_date_is_rejected() {
    let p = Project::new();
    p.ready();
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["epic"]["approved_at"] = json!("2026-01-01T10:00:00+01:00");
    p.save(".dfd/features/001-paypal/design.json", &design);
    p.run(&["review-design", "001-paypal"], 0);
    design["epic"]["approved_at"] = json!("2999-01-01T00:00:00Z");
    p.save(".dfd/features/001-paypal/design.json", &design);
    p.run(&["review-design", "001-paypal"], 2);
}

#[test]
fn epic_date_without_time_means_start_of_the_day_in_utc() {
    // Feature 015, G7: told "today's date", the pilot agent had to invent a time.
    let p = Project::new();
    p.ready();
    let set = |value: String| {
        let mut design = p.read(".dfd/features/001-paypal/design.json");
        design["epic"]["approved_at"] = json!(value);
        p.save(".dfd/features/001-paypal/design.json", &design);
    };
    let today = Utc::now().date_naive();
    set(today.format("%Y-%m-%d").to_string());
    p.run(&["review-design", "001-paypal"], 0);
    // Dishonest case: a future day is rejected like a future timestamp.
    set((today + chrono::Days::new(1))
        .format("%Y-%m-%d")
        .to_string());
    let review = p.run(&["review-design", "001-paypal"], 2);
    assert!(
        review["errors"].to_string().contains("YYYY-MM-DD"),
        "{review}"
    );
    // Other formats stay invalid.
    set(today.format("%d/%m/%Y").to_string());
    p.run(&["review-design", "001-paypal"], 2);
}

#[test]
fn setup_warns_when_the_default_lifecycle_applies() {
    // Feature 015, G9: without lifecycle.json setup answered ready, silently requiring CI.
    let p = Project::new();
    p.ready();
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    let warnings = setup["warnings"].to_string();
    assert!(
        warnings.contains("lifecycle.json") && warnings.contains("CI"),
        "{setup}"
    );
    p.save(
        ".dfd/domains/checkout/lifecycle.json",
        &json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
            "rationale":"CI richiesta prima della pre-release"}),
    );
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    assert_eq!(setup["warnings"], json!([]), "{setup}");
}

#[test]
fn phase_zero_needs_a_human_confirmation_on_new_domains() {
    // Feature 015, G8: DoD, guardrails and process written by the agent became ready
    // without anyone confirming them.
    let p = Project::new();
    p.ready_unconfirmed();
    assert_eq!(
        p.read(".dfd/config.json")["setup_review"],
        json!(["checkout"])
    );
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    assert_eq!(setup["gate"], "awaiting-human-review", "{setup}");
    assert_eq!(setup["next"], "dfd-setup");
    let review = p.run(&["review-design", "001-paypal"], 2);
    assert!(
        review["errors"].to_string().contains("--stage setup"),
        "{review}"
    );
    // Dishonest uses record nothing: no human confirmation, or a feature id.
    let decide = |extra: &[&str], code: i32| {
        let mut args = vec!["decide", "--stage", "setup", "--decision", "approved"];
        args.extend(["--reviewer", "TL", "--role", "tech-lead", "--note", "ok"]);
        args.extend(extra);
        p.run(&args, code)
    };
    decide(&["--domain", "checkout"], 2);
    decide(
        &["--domain", "checkout", "--human-confirmed", "001-paypal"],
        1,
    );
    decide(&["--human-confirmed"], 1);
    assert!(!p
        .path(".dfd/domains/checkout/setup-decisions.json")
        .exists());
    p.confirm_setup();
    assert_eq!(
        p.run(&["setup", "--domain", "checkout"], 0)["gate"],
        "ready"
    );
    p.run(&["review-design", "001-paypal"], 0);
    // A Phase 0 change after the confirmation makes it stale and names the file.
    p.write(
        ".dfd/domains/checkout/dod.md",
        "# DoD Checkout\nOBS-01: contare gli errori del nuovo flusso e allertare.\nSLO-01: baseline legacy da migliorare.\n",
    );
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    assert_eq!(setup["gate"], "stale-review", "{setup}");
    assert_eq!(
        setup["changes"]["changed"],
        json!([".dfd/domains/checkout/dod.md"])
    );
    p.run(&["review-design", "001-paypal"], 2);
    p.confirm_setup();
    p.run(&["review-design", "001-paypal"], 0);
    // Domains initialized by earlier versions keep working, with a warning.
    let mut config = p.read(".dfd/config.json");
    config.as_object_mut().unwrap().remove("setup_review");
    p.save(".dfd/config.json", &config);
    fs::remove_file(p.path(".dfd/domains/checkout/setup-decisions.json")).unwrap();
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    assert_eq!(setup["gate"], "ready");
    assert!(
        setup["warnings"].to_string().contains("--stage setup"),
        "{setup}"
    );
    p.run(&["review-design", "001-paypal"], 0);
}

#[test]
fn adoption_observation_requires_sources_and_domain_must_be_in_scope() {
    let p = Project::new();
    p.init();
    let mut adoption = p.read(".dfd/domains/checkout/adoption.json");
    adoption["areas"]["security"]["status"] = json!("observed");
    p.save(".dfd/domains/checkout/adoption.json", &adoption);
    p.run(
        &[
            "feature",
            "001-paypal",
            "--domain",
            "checkout",
            "--title",
            "PayPal",
            "--scope",
            "Nuovo pagamento",
        ],
        1,
    );
    adoption["areas"]["security"]["evidence"] = json!(["security-policy.md"]);
    adoption["pilot"] = json!(false);
    p.save(".dfd/domains/checkout/adoption.json", &adoption);
    p.run(
        &[
            "feature",
            "001-paypal",
            "--domain",
            "checkout",
            "--title",
            "PayPal",
            "--scope",
            "Nuovo pagamento",
        ],
        1,
    );
    assert!(!p.path(".dfd/features/001-paypal").exists());
}

#[test]
fn traversal_and_unowned_manifest_paths_are_rejected() {
    let p = Project::new();
    p.init();
    p.run(
        &[
            "feature",
            "../outside",
            "--domain",
            "checkout",
            "--title",
            "x",
            "--scope",
            "x",
        ],
        1,
    );
    p.write("owned.txt", "Preservare");
    let mut manifest = p.read(".dfd/install.json");
    manifest["files"]["owned.txt"] = json!("anything");
    p.save(".dfd/install.json", &manifest);
    p.run(&["install", "--harness", "claude-code"], 1);
    assert_eq!(
        fs::read_to_string(p.path("owned.txt")).unwrap(),
        "Preservare"
    );
}

#[test]
fn concurrent_mutation_lock_is_preserved() {
    let p = Project::new();
    p.write(".dfd/lock", "12345");
    p.run(&["init", "--harness", "codex", "--domain", "checkout"], 1);
    assert_eq!(fs::read_to_string(p.path(".dfd/lock")).unwrap(), "12345");
    assert!(!p.path(".dfd/config.json").exists());
}

#[cfg(unix)]
#[test]
fn symlinks_cannot_redirect_managed_writes_or_artifact_reads() {
    use std::os::unix::fs::symlink;
    let outside = tempfile::tempdir().unwrap();
    let p = Project::new();
    symlink(outside.path(), p.path(".dfd")).unwrap();
    p.run(&["init", "--harness", "codex", "--domain", "checkout"], 1);
    assert_eq!(fs::read_dir(outside.path()).unwrap().count(), 0);
    let p = Project::new();
    p.ready();
    fs::remove_file(p.path(".dfd/features/001-paypal/spec.md")).unwrap();
    fs::write(outside.path().join("spec.md"), "Esterno").unwrap();
    symlink(
        outside.path().join("spec.md"),
        p.path(".dfd/features/001-paypal/spec.md"),
    )
    .unwrap();
    p.run(&["status", "001-paypal"], 1);
    assert_eq!(
        fs::read_to_string(outside.path().join("spec.md")).unwrap(),
        "Esterno"
    );
}

#[test]
fn classification_is_proportional_and_new_service_uses_full() {
    use dfd_kit::{classify, model::*};
    let mut risk = Risk {
        schema_version: 1,
        dimensions: DIMENSIONS
            .iter()
            .map(|name| {
                (
                    name.to_string(),
                    RiskDimension {
                        level: Some(Level::Low),
                        rationale: "No impatto".into(),
                    },
                )
            })
            .collect(),
    };
    assert_eq!(
        classify(&risk, Kind::Feature).unwrap().route,
        Some(Route::Light)
    );
    risk.dimensions.get_mut("security").unwrap().level = Some(Level::Medium);
    assert_eq!(
        classify(&risk, Kind::Feature).unwrap().risk,
        Some(Level::Low)
    );
    risk.dimensions.get_mut("cost").unwrap().level = Some(Level::Medium);
    assert_eq!(
        classify(&risk, Kind::Feature).unwrap().route,
        Some(Route::FullProportional)
    );
    risk.dimensions.get_mut("reliability").unwrap().level = Some(Level::High);
    assert_eq!(
        classify(&risk, Kind::Feature).unwrap().route,
        Some(Route::FullComplete)
    );
    let mut risk = Risk {
        schema_version: 1,
        dimensions: DIMENSIONS
            .iter()
            .map(|name| {
                (
                    name.to_string(),
                    RiskDimension {
                        level: Some(Level::Low),
                        rationale: "No impatto".into(),
                    },
                )
            })
            .collect(),
    };
    let result = classify(&risk, Kind::NewService).unwrap();
    assert_eq!(result.risk, Some(Level::Low));
    assert_eq!(result.route, Some(Route::FullComplete));
    risk.dimensions.get_mut("cost").unwrap().rationale = " ".into();
    assert!(classify(&risk, Kind::Feature).unwrap().risk.is_none());
}

#[test]
fn setup_blocks_design_and_is_visible_without_features() {
    let p = Project::new();
    p.init();
    let setup = p.run(&["setup", "--domain", "checkout"], 2);
    assert_eq!(setup["gate"], "blocked");
    assert_eq!(p.run(&["status"], 2)["setups"][0], setup);
    p.feature("001-paypal");
    p.risk("001-paypal");
    assert_eq!(p.run(&["status", "001-paypal"], 2)["next"], "dfd-setup");
    p.run(&["specify", "001-paypal"], 1);
    assert!(!p.path(".dfd/features/001-paypal/design.json").exists());
    p.run(&["setup", "--domain", "unregistered"], 1);
}

#[test]
fn iterative_specification_preserves_work_and_exposes_questions() {
    let p = Project::new();
    p.ready();
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["open_questions"] = json!(["Come gestire un timeout del provider?"]);
    p.save(".dfd/features/001-paypal/design.json", &design);
    let before = p.read(".dfd/features/001-paypal/state.json");
    let result = p.run(&["specify", "001-paypal"], 0);
    assert_eq!(result["open_questions"], design["open_questions"]);
    assert_eq!(p.read(".dfd/features/001-paypal/design.json"), design);
    assert_eq!(p.read(".dfd/features/001-paypal/state.json"), before);
    assert_eq!(
        p.run(&["review-design", "001-paypal"], 2)["gate"],
        "blocked"
    );
    design["open_questions"] = json!([]);
    design["test_plan"] = json!("Test di timeout del provider e retry");
    p.save(".dfd/features/001-paypal/design.json", &design);
    p.run(&["review-design", "001-paypal"], 0);
}

#[test]
fn partial_specification_is_preserved() {
    let p = Project::new();
    p.ready();
    let before = fs::read(p.path(".dfd/features/001-paypal/spec.md")).unwrap();
    fs::remove_file(p.path(".dfd/features/001-paypal/design.json")).unwrap();
    p.run(&["specify", "001-paypal"], 1);
    assert_eq!(
        fs::read(p.path(".dfd/features/001-paypal/spec.md")).unwrap(),
        before
    );
    assert!(!p.path(".dfd/features/001-paypal/design.json").exists());
}

#[test]
fn domain_changes_invalidate_its_reviews_and_local_templates_are_used() {
    for file in [
        "guardrails.md",
        "process.md",
        "templates/specifica_feature.md",
    ] {
        let p = Project::new();
        p.ready();
        p.run(&["init", "--harness", "codex", "--domain", "auth"], 0);
        p.approve();
        p.write(
            &format!(".dfd/domains/auth/{file}"),
            "# Altro dominio\nPolicy modificata\n",
        );
        assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
        p.write(
            &format!(".dfd/domains/checkout/{file}"),
            "# Policy del dominio\nNuova convenzione\n",
        );
        assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
        if file == "templates/specifica_feature.md" {
            p.feature("002-paypal");
            p.risk("002-paypal");
            p.run(&["specify", "002-paypal"], 0);
            assert_eq!(
                fs::read_to_string(p.path(".dfd/features/002-paypal/spec.md")).unwrap(),
                "# Policy del dominio\nNuova convenzione\n"
            );
        }
    }
}

#[test]
fn init_adds_missing_setup_files_and_preserves_local_changes() {
    let p = Project::new();
    p.ready();
    p.write(
        ".dfd/domains/checkout/templates/review_design.md",
        "# Checklist locale\n",
    );
    fs::remove_file(p.path(".dfd/domains/checkout/process.md")).unwrap();
    fs::remove_file(p.path(".dfd/domains/checkout/guardrails.md")).unwrap();
    p.init();
    assert!(p.path(".dfd/domains/checkout/process.md").is_file());
    assert!(p.path(".dfd/domains/checkout/guardrails.md").is_file());
    assert_eq!(
        fs::read_to_string(p.path(".dfd/domains/checkout/templates/review_design.md")).unwrap(),
        "# Checklist locale\n"
    );
    p.run(&["setup", "--domain", "checkout"], 2);
    p.write(
        ".dfd/domains/checkout/guardrails.md",
        "# Policy\nUsare provider esistente\n",
    );
    p.write(
        ".dfd/domains/checkout/process.md",
        "# Convenzioni\nTemplate adattati e checklist locali; owner Checkout\n",
    );
    p.run(&["setup", "--domain", "checkout"], 0);
    let mut catalog = p.read(".dfd/domains/checkout/criteria.json");
    catalog["criteria"].as_array_mut().unwrap().pop();
    p.save(".dfd/domains/checkout/criteria.json", &catalog);
    p.run(&["setup", "--domain", "checkout"], 2);
}

impl Project {
    fn file_evidence(&self, path: &str) -> Value {
        use sha2::{Digest, Sha256};
        let digest = Sha256::digest(fs::read(self.path(path)).unwrap());
        json!({"path":path,"sha256":digest.iter().map(|byte| format!("{byte:02x}")).collect::<String>()})
    }
    fn developed(&self) {
        self.ready();
        self.develop_approved("Fixture green: risultato 0\n");
    }
    /// Approves the design and records plan and evidence; the green log has the given
    /// content (feature 018 looks for declared tests in it).
    fn develop_approved(&self, green_log: &str) {
        self.approve();
        assert_eq!(self.run(&["status", "001-paypal"], 0)["next"], "dfd-plan");
        self.run(&["plan", "001-paypal"], 0);
        self.write("src/checkout.rs", "// Fixture di implementazione\n");
        self.write("tests/checkout.rs", "// Fixture di test\n");
        let mut evidence = self.read(".dfd/features/001-paypal/evidence.json");
        evidence["files"] = json!([
            self.file_evidence("src/checkout.rs"),
            self.file_evidence("tests/checkout.rs")
        ]);
        evidence["refactor_notes"] =
            json!("Contatore errori implementato; refactor eseguito e suite rieseguita");
        let mut checks = vec![];
        for (kind, exit, time) in [
            ("red", 1, "10:00:00"),
            ("green", 0, "10:01:00"),
            ("ci", 0, "10:02:00"),
        ] {
            let log = format!(".dfd/features/001-paypal/evidence/{kind}.log");
            if kind == "green" {
                self.write(&log, green_log);
            } else {
                self.write(&log, &format!("Fixture {kind}: risultato {exit}\n"));
            }
            checks.push(json!({"kind":kind,"task":if kind == "ci" {None} else {Some("task-1")},"command":"cargo test","executed_at":format!("2026-01-01T{time}Z"),"exit_code":exit,"log":self.file_evidence(&log)}));
        }
        evidence["checks"] = json!(checks);
        self.save(".dfd/features/001-paypal/evidence.json", &evidence);
    }
}

#[test]
fn development_requires_current_human_design_approval() {
    let p = Project::new();
    p.ready();
    p.run(&["plan", "001-paypal"], 1);
    assert!(!p.path(".dfd/features/001-paypal/plan.json").exists());
    p.approve();
    p.write(
        ".dfd/features/001-paypal/spec.md",
        "# PayPal\nOBS-01: specifica aggiornata\n",
    );
    p.run(&["plan", "001-paypal"], 1);
    p.approve();
    p.run(&["plan", "001-paypal"], 0);
    assert_eq!(
        p.read(".dfd/features/001-paypal/plan.json")["tasks"][0]["criteria"],
        json!(["OBS-01"])
    );
    assert_eq!(
        p.run(&["verify", "001-paypal"], 2)["development"]["gate"],
        "blocked-evidence"
    );
}

#[test]
fn development_verifies_and_can_be_resumed_without_changing_work() {
    let p = Project::new();
    p.developed();
    let before = p.read(".dfd/features/001-paypal/evidence.json");
    assert_eq!(p.run(&["plan", "001-paypal"], 0)["resumed"], true);
    assert_eq!(p.read(".dfd/features/001-paypal/evidence.json"), before);
    let result = p.run(&["verify", "001-paypal"], 0);
    assert_eq!(result["phase"], "development-verified");
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["next"],
        "dfd-pre-release"
    );
    assert!(p
        .path(".dfd/features/001-paypal/development-review.md")
        .is_file());
}

#[test]
fn source_logs_and_plan_changes_invalidate_development() {
    for path in [
        "src/checkout.rs",
        ".dfd/features/001-paypal/evidence/green.log",
        ".dfd/features/001-paypal/plan.md",
    ] {
        let p = Project::new();
        p.developed();
        p.run(&["verify", "001-paypal"], 0);
        let mut body = fs::read_to_string(p.path(path)).unwrap();
        body.push_str("\nModifica successiva\n");
        p.write(path, &body);
        assert_eq!(
            p.run(&["status", "001-paypal"], 2)["development"]["gate"],
            "blocked-evidence"
        );
        assert_eq!(p.run(&["verify", "001-paypal"], 2)["phase"], "development");
    }
}

#[test]
fn development_rejects_incomplete_unknown_failed_or_unordered_evidence() {
    for mutation in [
        "no-red",
        "no-ci",
        "ci-failed",
        "unknown-task",
        "future",
        "unordered",
        "missing-file",
    ] {
        let p = Project::new();
        p.developed();
        let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
        match mutation {
            "no-red" => {
                evidence["checks"].as_array_mut().unwrap().remove(0);
            }
            "no-ci" => {
                evidence["checks"].as_array_mut().unwrap().pop();
            }
            "ci-failed" => evidence["checks"][2]["exit_code"] = json!(1),
            "unknown-task" => evidence["checks"][0]["task"] = json!("missing"),
            "future" => evidence["checks"][1]["executed_at"] = json!("2999-01-01T00:00:00Z"),
            "unordered" => evidence["checks"][0]["executed_at"] = json!("2026-01-01T10:03:00Z"),
            "missing-file" => {
                fs::remove_file(p.path("src/checkout.rs")).unwrap();
            }
            _ => unreachable!(),
        }
        p.save(".dfd/features/001-paypal/evidence.json", &evidence);
        p.run(&["verify", "001-paypal"], 2);
    }
}

#[test]
fn plan_refresh_preserves_tasks_and_requires_new_evidence() {
    let p = Project::new();
    p.developed();
    let before = p.read(".dfd/features/001-paypal/plan.json");
    p.write(
        ".dfd/domains/checkout/guardrails.md",
        "# Guardrail\nProvider esistente; retry idempotenti\n",
    );
    p.run(&["plan", "001-paypal", "--refresh"], 1);
    p.approve();
    p.run(&["plan", "001-paypal"], 2);
    p.run(&["plan", "001-paypal", "--refresh"], 0);
    let after = p.read(".dfd/features/001-paypal/plan.json");
    assert_eq!(before["tasks"], after["tasks"]);
    assert_ne!(before["design_fingerprint"], after["design_fingerprint"]);
    p.run(&["verify", "001-paypal"], 2);
}

#[test]
fn plan_questions_missing_coverage_and_partial_artifacts_block_development() {
    for mutation in ["questions", "coverage", "partial"] {
        let p = Project::new();
        p.developed();
        let mut plan = p.read(".dfd/features/001-paypal/plan.json");
        match mutation {
            "questions" => plan["open_questions"] = json!(["Quale contatore usare?"]),
            "coverage" => plan["tasks"] = json!([]),
            "partial" => {
                fs::remove_file(p.path(".dfd/features/001-paypal/plan.md")).unwrap();
            }
            _ => unreachable!(),
        }
        p.save(".dfd/features/001-paypal/plan.json", &plan);
        assert_eq!(
            p.run(&["verify", "001-paypal"], 2)["development"]["gate"],
            "blocked-plan"
        );
        if mutation == "partial" {
            p.run(&["plan", "001-paypal"], 1);
            assert_eq!(p.read(".dfd/features/001-paypal/plan.json"), plan);
        }
    }
}

#[test]
fn development_conditions_are_not_silently_resolved() {
    for (due, expected) in [("development", 2), ("pre-release", 0)] {
        let p = Project::new();
        p.developed();
        p.run(
            &[
                "decide",
                "001-paypal",
                "--decision",
                "approved-with-conditions",
                "--reviewer",
                "TL",
                "--role",
                "tech-lead",
                "--note",
                "Condizione esplicita",
                "--condition",
                &format!("Review del contatore|QA|{due}"),
                "--human-confirmed",
            ],
            0,
        );
        p.run(&["verify", "001-paypal"], expected);
    }
}

impl Project {
    fn pre_release_ready(&self) {
        self.developed();
        self.prepare_release();
    }
    fn prepare_release(&self) {
        self.run(&["verify", "001-paypal"], 0);
        self.run(&["pre-release", "001-paypal"], 0);
        let mut rollout = self.read(".dfd/features/001-paypal/rollout.json");
        rollout["artifact"] = json!("registry/checkout:revision-123");
        rollout["revision"] = json!("revision-123");
        rollout["strategy_rationale"] =
            json!("Cambiamento limitato, rollout diretto entro i guardrail");
        rollout["steps"] = json!([{"id":"production","audience":"Tutti i tenant previsti","percentage":100,"duration_minutes":30,"promotion":"OBS-01 entro soglia per 30 minuti","stop":"Stop se aumentano gli errori"}]);
        rollout["criteria"][0]["signal"] = json!("Error count del nuovo flusso");
        rollout["criteria"][0]["threshold"] =
            json!("Nessun aumento rispetto alla baseline per 30 minuti");
        rollout["rollback_trigger"] = json!("Superamento della soglia OBS-01");
        rollout["rollback_procedure"] = json!("Ripristinare l'artefatto precedente");
        rollout["rollback_verification"] =
            json!("Walkthrough effettuato, errori tornano alla baseline");
        rollout["on_call"] = json!("checkout-oncall");
        rollout["communications"] = json!([{"audience":"Support e Ops","owner":"PM","informed_at":"2026-01-01T12:00:00Z","reference":"ticket-communication-123"}]);
        for name in ["alarms", "dashboards"] {
            rollout[name][0]["status"] = json!("excluded");
            rollout[name][0]["justification"] =
                json!("Percorso light: riusare monitoraggio esistente senza nuove risorse");
        }
        rollout["feature_flag"]["status"] = json!("excluded");
        rollout["feature_flag"]["justification"] =
            json!("Rollout diretto con ripristino dell'artefatto precedente");
        for test in rollout["non_functional_tests"].as_array_mut().unwrap() {
            test["applicability"] = json!("excluded");
            test["justification"] = json!(
                "Nessuna modifica a capacità, resilienza o controlli di sicurezza; policy light"
            );
        }
        self.save(".dfd/features/001-paypal/rollout.json", &rollout);
        self.write(".dfd/features/001-paypal/rollout.md", "# Rollout PayPal\nArtefatto revision-123.\nOBS-01: errore entro baseline; rollout diretto, rollback alla revisione precedente.\n");
    }
    fn approve_release(&self) -> Value {
        self.run(
            &[
                "decide",
                "001-paypal",
                "--stage",
                "release",
                "--decision",
                "approved",
                "--reviewer",
                "TL",
                "--role",
                "tech-lead",
                "--note",
                "Review di release effettuata",
                "--human-confirmed",
            ],
            0,
        )
    }
}

#[test]
fn pre_release_requires_current_development_and_preserves_partial_files() {
    let p = Project::new();
    p.ready();
    p.approve();
    p.run(&["pre-release", "001-paypal"], 1);
    assert!(!p.path(".dfd/features/001-paypal/rollout.json").exists());
    let p = Project::new();
    p.developed();
    p.write(
        ".dfd/features/001-paypal/rollout.md",
        "Contenuto da preservare\n",
    );
    p.run(&["pre-release", "001-paypal"], 1);
    assert_eq!(
        fs::read_to_string(p.path(".dfd/features/001-paypal/rollout.md")).unwrap(),
        "Contenuto da preservare\n"
    );
}

#[test]
fn release_review_requires_completion_and_human_decision_separate_from_design() {
    let p = Project::new();
    p.developed();
    p.run(&["pre-release", "001-paypal"], 0);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 2)["release"]["gate"],
        "blocked"
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "OK",
            "--human-confirmed",
        ],
        1,
    );
    let p = Project::new();
    p.pre_release_ready();
    let before = p.read(".dfd/features/001-paypal/state.json")["decisions"].clone();
    let result = p.run(&["review-release", "001-paypal"], 0);
    assert_eq!(result["release"]["gate"], "awaiting-human-review");
    assert_eq!(result["release"]["checklist"], "review_release_light.md");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "OK",
        ],
        2,
    );
    assert!(!p
        .path(".dfd/features/001-paypal/release-decisions.json")
        .exists());
    assert_eq!(p.approve_release()["release"]["gate"], "approved");
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["decisions"],
        before
    );
    assert_eq!(p.run(&["status", "001-paypal"], 0)["next"], "rollout");
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn rollout_resume_preserves_content_phase_and_review() {
    let p = Project::new();
    p.pre_release_ready();
    p.approve_release();
    let before = p.read(".dfd/features/001-paypal/state.json");
    let rollout = p.read(".dfd/features/001-paypal/rollout.json");
    assert_eq!(p.run(&["pre-release", "001-paypal"], 0)["resumed"], true);
    assert_eq!(p.read(".dfd/features/001-paypal/state.json"), before);
    assert_eq!(p.read(".dfd/features/001-paypal/rollout.json"), rollout);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 0)["release"]["gate"],
        "approved"
    );
    fs::remove_file(p.path(".dfd/features/001-paypal/rollout.md")).unwrap();
    p.run(&["pre-release", "001-paypal"], 1);
    assert_eq!(p.read(".dfd/features/001-paypal/rollout.json"), rollout);
}

#[test]
fn rollout_and_notes_changes_invalidate_release_review_without_losing_history() {
    for path in ["rollout.md", "release-notes.md"] {
        let p = Project::new();
        p.pre_release_ready();
        p.approve_release();
        p.write(
            &format!(".dfd/features/001-paypal/{path}"),
            "# Nuova nota\nOBS-01: verificare baseline con Ops.\n",
        );
        assert_eq!(
            p.run(&["status", "001-paypal"], 0)["release"]["gate"],
            "stale-review"
        );
        p.approve_release();
        assert_eq!(
            p.read(".dfd/features/001-paypal/release-decisions.json")["decisions"]
                .as_array()
                .unwrap()
                .len(),
            2
        );
    }
}

#[test]
fn changed_source_blocks_release_and_updated_evidence_requires_rollout_refresh() {
    let p = Project::new();
    p.pre_release_ready();
    p.approve_release();
    p.write("src/checkout.rs", "// Nuova revisione verificata\n");
    assert_eq!(
        p.run(&["status", "001-paypal"], 2)["release"]["gate"],
        "blocked"
    );
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["files"][0] = p.file_evidence("src/checkout.rs");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    p.run(&["verify", "001-paypal"], 0);
    assert_eq!(
        p.run(&["status", "001-paypal"], 2)["release"]["gate"],
        "blocked"
    );
    let before = p.read(".dfd/features/001-paypal/rollout.json");
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    let after = p.read(".dfd/features/001-paypal/rollout.json");
    assert_eq!(before["steps"], after["steps"]);
    assert_ne!(
        before["development_fingerprint"],
        after["development_fingerprint"]
    );
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 0)["release"]["gate"],
        "stale-review"
    );
}

#[test]
fn release_rejects_invalid_coverage_steps_tests_communications_and_questions() {
    for mutation in [
        "coverage",
        "unknown",
        "percentage",
        "canary",
        "questions",
        "communication",
        "test",
        "resource",
    ] {
        let p = Project::new();
        p.pre_release_ready();
        let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
        match mutation {
            "coverage" => rollout["criteria"] = json!([]),
            "unknown" => rollout["criteria"][0]["id"] = json!("SEC-99"),
            "percentage" => rollout["steps"][0]["percentage"] = json!(80),
            "canary" => rollout["strategy"] = json!("canary"),
            "questions" => rollout["open_questions"] = json!(["Quale soglia adottare?"]),
            "communication" => {
                rollout["communications"][0]["informed_at"] = json!("2999-01-01T00:00:00Z")
            }
            "test" => {
                rollout["non_functional_tests"][0]["applicability"] = json!("applicable");
            }
            "resource" => {
                rollout["alarms"][0]["status"] = json!("ready");
            }
            _ => unreachable!(),
        }
        p.save(".dfd/features/001-paypal/rollout.json", &rollout);
        assert_eq!(
            p.run(&["review-release", "001-paypal"], 2)["release"]["gate"],
            "blocked"
        );
    }
}

#[test]
fn planned_resources_need_conditional_decision_and_activation_evidence() {
    let p = Project::new();
    p.pre_release_ready();
    let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
    rollout["alarms"][0]["status"] = json!("planned");
    rollout["alarms"][0]["owner"] = json!("Ops");
    rollout["alarms"][0]["reference"] = json!("ticket-ops-123");
    rollout["alarms"][0]["activation_plan"] =
        json!("Ops attiva l'allarme prima del rollout e ne prova la notifica");
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 0)["release"]["pending_activation"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "OK",
            "--human-confirmed",
        ],
        1,
    );
    let result = p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved-with-conditions",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Attivazione assegnata",
            "--condition",
            "Attivare allarme|Ops|rollout",
            "--human-confirmed",
        ],
        0,
    );
    assert_eq!(result["release"]["gate"], "approved-with-conditions");
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["next"],
        "resolve-release-conditions"
    );
    p.write(
        ".dfd/features/001-paypal/evidence/alarm.txt",
        "Fixture di verifica della notifica\n",
    );
    rollout["alarms"][0]["status"] = json!("ready");
    rollout["alarms"][0]["evidence"] =
        json!([p.file_evidence(".dfd/features/001-paypal/evidence/alarm.txt")]);
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.approve_release();
    p.write(
        ".dfd/features/001-paypal/evidence/alarm.txt",
        "Risorsa modificata\n",
    );
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 2)["release"]["gate"],
        "blocked"
    );
}

#[test]
fn release_changes_requested_preserves_human_history_on_incomplete_preparation() {
    let p = Project::new();
    p.developed();
    p.run(&["pre-release", "001-paypal"], 0);
    let result = p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "changes-requested",
            "--reviewer",
            "TL",
            "--role",
            "architect",
            "--note",
            "Completare le soglie",
            "--human-confirmed",
        ],
        2,
    );
    assert_eq!(
        result["release"]["decisions"][0]["decision"],
        "changes-requested"
    );
}

#[test]
fn full_release_uses_full_checklist_and_requires_operational_resources() {
    let p = Project::new();
    p.pre_release_ready();
    let mut risk = p.read(".dfd/features/001-paypal/risk.json");
    risk["dimensions"]["security"]["level"] = json!("high");
    p.save(".dfd/features/001-paypal/risk.json", &risk);
    p.run(&["assess", "001-paypal"], 0);
    p.approve();
    let plan = p.run(&["plan", "001-paypal", "--refresh"], 0);
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["design_fingerprint"] = plan["development"]["design_fingerprint"].clone();
    evidence["plan_hash"] = plan["development"]["plan_hash"].clone();
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    p.run(&["verify", "001-paypal"], 0);
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    let result = p.run(&["review-release", "001-paypal"], 2);
    assert_eq!(result["release"]["checklist"], "review_release.md");
    let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
    for name in ["alarms", "dashboards"] {
        rollout[name][0]["status"] = json!("ready");
        rollout[name][0]["owner"] = json!("Ops");
        rollout[name][0]["reference"] = json!("monitoring/checkout");
        rollout[name][0]["evidence"] =
            json!([p.file_evidence(".dfd/features/001-paypal/evidence/green.log")]);
    }
    rollout["strategy"] = json!("combined");
    let mut initial = rollout["steps"][0].clone();
    initial["id"] = json!("canary-internal");
    initial["percentage"] = json!(5);
    initial["audience"] = json!("Tenant interni");
    rollout["steps"].as_array_mut().unwrap().insert(0, initial);
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.run(&["review-release", "001-paypal"], 0);
    p.approve_release();
}

#[test]
fn nonfunctional_execution_requires_success_and_unchanged_log() {
    let p = Project::new();
    p.pre_release_ready();
    p.write(
        ".dfd/features/001-paypal/evidence/load.log",
        "Fixture di test di carico verde\n",
    );
    let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
    rollout["non_functional_tests"][0]["applicability"] = json!("applicable");
    rollout["non_functional_tests"][0]["execution"] = json!({"command":"load-test checkout","executed_at":"2026-01-01T11:00:00Z","exit_code":0,"log":p.file_evidence(".dfd/features/001-paypal/evidence/load.log")});
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.approve_release();
    p.write(
        ".dfd/features/001-paypal/evidence/load.log",
        "Test modificato\n",
    );
    p.run(&["review-release", "001-paypal"], 2);
    rollout["non_functional_tests"][0]["execution"]["log"] =
        p.file_evidence(".dfd/features/001-paypal/evidence/load.log");
    rollout["non_functional_tests"][0]["execution"]["exit_code"] = json!(1);
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.run(&["review-release", "001-paypal"], 2);
}

#[test]
fn design_conditions_due_before_release_must_be_reconfirmed() {
    let p = Project::new();
    p.pre_release_ready();
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved-with-conditions",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Walkthrough richiesto",
            "--condition",
            "Verificare rollback|Ops|pre-release",
            "--human-confirmed",
        ],
        0,
    );
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    p.run(&["review-release", "001-paypal"], 2);
    p.approve();
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    p.approve_release();
    let result = p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved-with-conditions",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Monitorare il rollout",
            "--condition",
            "Monitoraggio attivo|Ops|rollout",
            "--human-confirmed",
        ],
        0,
    );
    assert_eq!(result["release"]["next"], "rollout-with-conditions");
}

#[test]
fn release_checks_rollout_progression_and_observation_duration_independently() {
    for mutation in ["decreasing-exposure", "zero-duration"] {
        let p = Project::new();
        p.pre_release_ready();
        let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
        if mutation == "decreasing-exposure" {
            rollout["strategy"] = json!("segmented");
            let prototype = rollout["steps"][0].clone();
            rollout["steps"] = json!([]);
            for (index, percentage) in [10, 5, 100].iter().enumerate() {
                let mut step = prototype.clone();
                step["id"] = json!(format!("step-{index}"));
                step["percentage"] = json!(percentage);
                rollout["steps"].as_array_mut().unwrap().push(step);
            }
        } else {
            rollout["steps"][0]["duration_minutes"] = json!(0);
        }
        p.save(".dfd/features/001-paypal/rollout.json", &rollout);
        let result = p.run(&["review-release", "001-paypal"], 2);
        assert_eq!(result["release"]["gate"], "blocked");
    }
}

#[test]
fn ready_resource_requires_proof_even_with_complete_owner_and_reference() {
    let p = Project::new();
    p.pre_release_ready();
    let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
    rollout["alarms"][0]["status"] = json!("ready");
    rollout["alarms"][0]["owner"] = json!("Ops");
    rollout["alarms"][0]["reference"] = json!("monitoring/checkout");
    rollout["alarms"][0]["justification"] = json!("");
    // All other resource fields are valid; the only missing requirement is proof.
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 2)["release"]["gate"],
        "blocked"
    );
    p.write(
        ".dfd/features/001-paypal/evidence/alarm-ready.txt",
        "Fixture della risorsa pronta\n",
    );
    rollout["alarms"][0]["evidence"] =
        json!([p.file_evidence(".dfd/features/001-paypal/evidence/alarm-ready.txt")]);
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 0)["release"]["gate"],
        "awaiting-human-review"
    );
}

#[test]
fn release_requires_a_real_communication_record() {
    let p = Project::new();
    p.pre_release_ready();
    let mut rollout = p.read(".dfd/features/001-paypal/rollout.json");
    let communication = rollout["communications"].clone();
    rollout["communications"] = json!([]);
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.run(&["review-release", "001-paypal"], 2);
    rollout["communications"] = communication;
    p.save(".dfd/features/001-paypal/rollout.json", &rollout);
    p.run(&["review-release", "001-paypal"], 0);
}

#[test]
fn unsupported_json_schema_preserves_assessed_state() {
    let p = Project::new();
    p.ready();
    let state = p.read(".dfd/features/001-paypal/state.json");
    let mut risk = p.read(".dfd/features/001-paypal/risk.json");
    risk["schema_version"] = json!(2);
    p.save(".dfd/features/001-paypal/risk.json", &risk);
    p.run(&["assess", "001-paypal"], 1);
    assert_eq!(p.read(".dfd/features/001-paypal/state.json"), state);
}

impl Project {
    fn lifecycle(&self, mode: &str, ci_required: bool) {
        self.save(".dfd/domains/checkout/lifecycle.json", &json!({
            "schema_version":1,"mode":mode,"ci_required":ci_required,
            "rationale":"Pilota locale; suite finale tracciata e review prima della distribuzione"
        }));
    }
    fn local_developed(&self, mode: &str, ci_required: bool) {
        self.developed();
        self.lifecycle(mode, ci_required);
        self.approve();
        self.run(&["plan", "001-paypal", "--refresh"], 0);
        let status = self.run(&["status", "001-paypal"], 2);
        let mut evidence = self.read(".dfd/features/001-paypal/evidence.json");
        evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
        evidence["plan_hash"] = status["development"]["plan_hash"].clone();
        evidence["checks"][2]["kind"] = json!("suite");
        self.save(".dfd/features/001-paypal/evidence.json", &evidence);
    }
}

#[test]
fn lifecycle_development_completes_locally_and_never_enters_release() {
    let r = Project::new();
    r.local_developed("development-only", false);
    let result = r.run(&["verify", "001-paypal"], 0);
    assert_eq!(result["development"]["gate"], "development-complete");
    assert_eq!(result["phase"], "development-verified");
    assert_eq!(
        r.run(&["status", "001-paypal"], 0)["next"],
        "development-complete"
    );
    r.run(&["pre-release", "001-paypal"], 1);
    assert!(!r.path(".dfd/features/001-paypal/rollout.json").exists());
    // A real CI result does not override development-only mode.
    let mut evidence = r.read(".dfd/features/001-paypal/evidence.json");
    evidence["checks"][2]["kind"] = json!("ci");
    r.save(".dfd/features/001-paypal/evidence.json", &evidence);
    r.run(&["verify", "001-paypal"], 0);
    r.run(&["pre-release", "001-paypal"], 1);
}

#[test]
fn lifecycle_local_suite_requires_success_fresh_logs_and_final_chronology() {
    let r = Project::new();
    r.local_developed("development-only", false);
    let path = ".dfd/features/001-paypal/evidence.json";
    let valid = r.read(path);
    for change in ["missing", "failed", "early", "future", "tampered"] {
        let mut evidence = valid.clone();
        match change {
            "missing" => {
                evidence["checks"].as_array_mut().unwrap().pop();
            }
            "failed" => evidence["checks"][2]["exit_code"] = json!(1),
            "early" => evidence["checks"][2]["executed_at"] = json!("2026-01-01T09:00:00Z"),
            "future" => evidence["checks"][2]["executed_at"] = json!("2999-01-01T10:02:00Z"),
            _ => evidence["checks"][2]["log"]["sha256"] = json!("0".repeat(64)),
        }
        r.save(path, &evidence);
        assert_eq!(
            r.run(&["verify", "001-paypal"], 2)["development"]["gate"],
            "blocked-evidence",
            "{change}"
        );
    }
    r.save(path, &valid);
    r.run(&["verify", "001-paypal"], 0);
}

#[test]
fn lifecycle_release_ci_policy_and_legacy_default_remain_strict() {
    let r = Project::new();
    r.local_developed("release-preparation", true);
    r.run(&["verify", "001-paypal"], 2);
    r.run(&["pre-release", "001-paypal"], 1);
    let r = Project::new();
    r.local_developed("release-preparation", false);
    assert_eq!(
        r.run(&["verify", "001-paypal"], 0)["development"]["gate"],
        "ready-for-pre-release"
    );
    r.run(&["pre-release", "001-paypal"], 0);
    let r = Project::new();
    r.developed();
    let mut evidence = r.read(".dfd/features/001-paypal/evidence.json");
    evidence["checks"][2]["kind"] = json!("suite");
    r.save(".dfd/features/001-paypal/evidence.json", &evidence);
    r.run(&["verify", "001-paypal"], 2);
}

#[test]
fn lifecycle_policy_changes_invalidate_reviews_and_existing_release() {
    let r = Project::new();
    r.pre_release_ready();
    r.approve_release();
    r.lifecycle("development-only", false);
    let status = r.run(&["status", "001-paypal"], 2);
    assert_eq!(status["gate"], "stale-review");
    assert_ne!(status["release"]["gate"], "approved");
    r.run(&["pre-release", "001-paypal"], 1);
    r.approve();
    assert_eq!(
        r.run(&["status", "001-paypal"], 2)["development"]["gate"],
        "blocked-plan"
    );
}

#[test]
fn lifecycle_invalid_policy_is_not_ignored() {
    let r = Project::new();
    r.ready();
    for policy in [
        json!({"schema_version":1,"mode":"unknown","ci_required":false,"rationale":"test"}),
        json!({"schema_version":1,"mode":"development-only","ci_required":true,"rationale":"test"}),
        json!({"schema_version":1,"mode":"release-preparation","ci_required":false,"rationale":""}),
        json!({"schema_version":2,"mode":"release-preparation","ci_required":false,"rationale":"test"}),
        json!({"schema_version":1,"mode":"release-preparation","rationale":"test"}),
    ] {
        r.save(".dfd/domains/checkout/lifecycle.json", &policy);
        r.run(&["setup", "--domain", "checkout"], 1);
        r.run(&["pre-release", "001-paypal"], 1);
    }
}

impl Project {
    fn quick_ready(&self, kind: &str) {
        self.ready();
        self.lifecycle("development-only", false);
        self.run(
            &[
                "quick",
                "fix-message",
                "--domain",
                "checkout",
                "--title",
                "Correggere risultato",
                "--owner",
                "Alice",
                "--kind",
                kind,
            ],
            0,
        );
        let path = ".dfd/changes/fix-message.json";
        let mut q = self.read(path);
        q["problem"] = json!("L'operazione fallita modifica dati che deve preservare");
        q["scope"] = json!("Ripristinare la preservazione del singolo record");
        q["known_contract"] = json!("Un input rifiutato lascia i dati immutati");
        q["scope_bounded"] = json!(true);
        q["criteria"] = json!(["OBS-01"]);
        for dimension in q["risk"]["dimensions"]
            .as_object_mut()
            .unwrap()
            .values_mut()
        {
            *dimension = json!({"level":"low","rationale":"Intervento isolato entro il contratto esistente"});
        }
        self.write("src/fix.rs", "// Implementazione del fix\n");
        q["files"] = json!([self.file_evidence("src/fix.rs")]);
        let mut checks = vec![];
        for (name, exit, time) in [("red", 1, "10:00:00"), ("green", 0, "10:01:00")] {
            self.write(
                &format!("proof/{name}.log"),
                &format!("Regressione: {name}\n"),
            );
            if kind == "editorial" && name == "red" {
                continue;
            }
            checks.push(json!({"kind":name,"task":null,"command":"test preservazione dati","executed_at":format!("2026-01-01T{time}Z"),"exit_code":exit,"log":self.file_evidence(&format!("proof/{name}.log"))}));
        }
        q["checks"] = json!(checks);
        q["verification_notes"] = json!("Regressione mirata: fallimento per il bug atteso, verde dopo il fix; esclusioni valutate");
        self.save(path, &q);
    }
    fn quick_approve(&self, reviewer: &str, expected: i32) -> Value {
        self.run(
            &[
                "decide",
                "fix-message",
                "--decision",
                "approved",
                "--reviewer",
                reviewer,
                "--role",
                "reviewer",
                "--note",
                "Review della PR effettuata sul cambiamento",
                "--human-confirmed",
            ],
            expected,
        )
    }
}

#[test]
fn rapid_behavior_fix_requires_real_regression_without_extra_solo_gate() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    let path = ".dfd/changes/fix-message.json";
    let valid = p.read(path);
    let mut q = valid.clone();
    q["checks"].as_array_mut().unwrap().remove(0);
    p.save(path, &q);
    p.quick_approve("Bob", 1);
    p.run(&["verify", "fix-message"], 2);
    p.save(path, &valid);
    assert_eq!(
        p.run(&["verify", "fix-message"], 0)["gate"],
        "change-verified"
    );
    p.quick_approve("Bob", 0);
    assert_eq!(
        p.run(&["verify", "fix-message"], 0)["gate"],
        "change-verified"
    );
    assert!(!p.path(".dfd/features/fix-message").exists());
    assert_eq!(p.run(&["status", "fix-message"], 0)["route"], "rapid");
    p.run(&["pre-release", "fix-message"], 1);
}

#[test]
fn rapid_editorial_uses_pertinent_check_without_artificial_red() {
    let p = Project::new();
    p.quick_ready("editorial");
    p.quick_approve("Bob", 0);
    p.run(&["verify", "fix-message"], 0);
    let path = ".dfd/changes/fix-message.json";
    let mut q = p.read(path);
    q["checks"][0]["exit_code"] = json!(1);
    p.save(path, &q);
    p.quick_approve("Bob", 1);
    p.run(&["verify", "fix-message"], 2);
}

#[test]
fn rapid_escalates_unknown_critical_contract_and_medium_risks() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    let path = ".dfd/changes/fix-message.json";
    let valid = p.read(path);
    for change in ["unknown", "critical", "contract", "medium", "doubt"] {
        let mut q = valid.clone();
        match change {
            "unknown" => q["risk"]["dimensions"]["security"]["level"] = Value::Null,
            "critical" => q["critical"] = json!(true),
            "contract" => q["changes_contract"] = json!(true),
            "medium" => q["risk"]["dimensions"]["architecture"]["level"] = json!("medium"),
            _ => q["open_questions"] = json!(["Contratto da chiarire"]),
        }
        p.save(path, &q);
        let status = p.run(&["status", "fix-message"], 2);
        assert_ne!(status["route"], "rapid", "{change}");
        p.quick_approve("Bob", 1);
        p.run(&["verify", "fix-message"], 2);
    }
}

#[test]
fn rapid_preserves_record_rejects_collisions_and_promotes_with_origin() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    let original = p.read(".dfd/changes/fix-message.json");
    p.run(
        &[
            "quick",
            "fix-message",
            "--domain",
            "checkout",
            "--title",
            "Altro",
            "--owner",
            "Other",
        ],
        0,
    );
    assert_eq!(p.read(".dfd/changes/fix-message.json"), original);
    p.run(
        &[
            "feature",
            "fix-message",
            "--domain",
            "checkout",
            "--title",
            "Altro",
            "--scope",
            "ambito",
        ],
        1,
    );
    p.run(&["promote", "fix-message", "--to", "002-fix"], 0);
    assert_eq!(
        p.read(".dfd/features/002-fix/origin.json")["change"],
        "fix-message"
    );
    assert_eq!(p.read(".dfd/changes/fix-message.json"), original);
    p.run(&["promote", "fix-message", "--to", "002-fix"], 1);
}

#[test]
fn rapid_reviews_and_logs_are_bound_to_files_and_revision() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    p.run(
        &[
            "context",
            "fix-message",
            "--owner",
            "Alice",
            "--branch",
            "fix/a",
            "--revision",
            "rev-1",
            "--pull-request",
            "pr-1",
        ],
        0,
    );
    p.quick_approve("Bob", 0);
    p.run(&["verify", "fix-message"], 0);
    p.run(
        &[
            "context",
            "fix-message",
            "--owner",
            "Alice",
            "--branch",
            "fix/a",
            "--revision",
            "rev-2",
            "--pull-request",
            "pr-1",
        ],
        0,
    );
    assert_eq!(p.run(&["verify", "fix-message"], 2)["gate"], "stale-review");
    p.quick_approve("Bob", 0);
    p.write("src/fix.rs", "// Modifica successiva alla review\n");
    p.run(&["verify", "fix-message"], 2);
    p.quick_approve("Bob", 1);
}

#[test]
fn team_requires_independent_review_and_integrated_current_evidence() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    p.save(
        ".dfd/domains/checkout/team.json",
        &json!({"schema_version":1,"independent_review":true,"integrated_checks_required":true}),
    );
    p.run(
        &[
            "context",
            "fix-message",
            "--owner",
            "Alice",
            "--branch",
            "fix/a",
            "--revision",
            "rev-1",
            "--pull-request",
            "pr-1",
        ],
        0,
    );
    p.quick_approve("Alice", 1);
    p.quick_approve("Bob", 0);
    p.run(&["verify", "fix-message"], 0);
    let p = Project::new();
    p.pre_release_ready();
    p.save(
        ".dfd/domains/checkout/team.json",
        &json!({"schema_version":1,"independent_review":true,"integrated_checks_required":true}),
    );
    p.run(
        &[
            "context",
            "001-paypal",
            "--owner",
            "Alice",
            "--branch",
            "feature/a",
            "--revision",
            "integrated-1",
            "--pull-request",
            "pr-1",
        ],
        0,
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "Bob",
            "--role",
            "reviewer",
            "--note",
            "Review PR corrente",
            "--human-confirmed",
            "--file",
            "src/checkout.rs",
            "--file",
            "tests/checkout.rs",
        ],
        0,
    );
    // No integration proof means no pre-release, even with the isolated CI green.
    p.run(&["pre-release", "001-paypal", "--refresh"], 1);
    let path = ".dfd/features/001-paypal/collaboration.json";
    let mut c = p.read(path);
    p.write(
        "proof/integration.log",
        "Suite integrata green sulla revisione integrated-1\n",
    );
    c["integration"] = json!({"revision":"integrated-1","files":[p.file_evidence("src/checkout.rs"),p.file_evidence("tests/checkout.rs")],"checks":[{"kind":"ci","task":null,"command":"cargo test integrated","executed_at":"2026-01-01T12:00:00Z","exit_code":0,"log":p.file_evidence("proof/integration.log")}]});
    p.save(path, &c);
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    for change in [
        "missing-file",
        "failed-check",
        "future-check",
        "log-hash",
        "reviewed-revision",
    ] {
        let mut invalid = c.clone();
        match change {
            "missing-file" => {
                invalid["integration"]["files"]
                    .as_array_mut()
                    .unwrap()
                    .pop();
            }
            "failed-check" => invalid["integration"]["checks"][0]["exit_code"] = json!(1),
            "future-check" => {
                invalid["integration"]["checks"][0]["executed_at"] = json!("2999-01-01T12:00:00Z")
            }
            "log-hash" => {
                invalid["integration"]["checks"][0]["log"]["sha256"] = json!("0".repeat(64))
            }
            _ => {
                invalid["revision"] = json!("new-revision");
                invalid["integration"]["revision"] = json!("new-revision");
            }
        }
        p.save(path, &invalid);
        p.run(&["pre-release", "001-paypal", "--refresh"], 1);
    }
    c["integration"]["revision"] = json!("another-revision");
    p.save(path, &c);
    p.run(&["pre-release", "001-paypal", "--refresh"], 1);
}

#[test]
fn selective_review_ignores_unrelated_domain_changes_but_tracks_contracts() {
    let p = Project::new();
    p.ready();
    let path = ".dfd/features/001-paypal/state.json";
    let mut state = p.read(path);
    state["selective_review"] = json!(true);
    p.save(path, &state);
    p.approve();
    p.write(
        ".dfd/domains/checkout/process.md",
        "# Processo\nCorrezione editoriale senza modifiche ai contratti\n",
    );
    let mut catalog = p.read(".dfd/domains/checkout/criteria.json");
    catalog["criteria"][1]["statement"] = json!("Baseline non coinvolta chiarita");
    p.save(".dfd/domains/checkout/criteria.json", &catalog);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
    catalog["criteria"][0]["statement"] = json!("Nuovo contratto sui contatori");
    p.save(".dfd/domains/checkout/criteria.json", &catalog);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
}

#[test]
fn rapid_invalid_logs_dates_and_regression_order_never_verify() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    let path = ".dfd/changes/fix-message.json";
    let valid = p.read(path);
    for change in [
        "early-green",
        "future-green",
        "fake-hash",
        "red-passed",
        "green-failed",
        "missing-log",
    ] {
        let mut q = valid.clone();
        match change {
            "early-green" => q["checks"][1]["executed_at"] = json!("2026-01-01T09:00:00Z"),
            "future-green" => q["checks"][1]["executed_at"] = json!("2999-01-01T11:00:00Z"),
            "fake-hash" => q["checks"][1]["log"]["sha256"] = json!("0".repeat(64)),
            "red-passed" => q["checks"][0]["exit_code"] = json!(0),
            "green-failed" => q["checks"][1]["exit_code"] = json!(1),
            _ => q["checks"][1]["log"]["path"] = json!("proof/missing.log"),
        }
        p.save(path, &q);
        assert_eq!(
            p.run(&["verify", "fix-message"], 2)["gate"],
            "blocked",
            "{change}"
        );
    }
}

#[test]
fn individual_defaults_need_no_team_context_or_second_reviewer() {
    let p = Project::new();
    p.quick_ready("editorial");
    assert!(!p.path(".dfd/domains/checkout/team.json").exists());
    let output = p.run(&["verify", "fix-message"], 0);
    assert_eq!(output["gate"], "change-verified");
    assert_eq!(output["decisions"], json!([]));
    assert_eq!(output["collaboration"], Value::Null);
    p.run(
        &[
            "feature",
            "new-default",
            "--domain",
            "checkout",
            "--title",
            "Nuovo intervento",
            "--scope",
            "Ambito",
        ],
        0,
    );
    assert_eq!(
        p.read(".dfd/features/new-default/state.json")["selective_review"],
        true
    );
    assert_eq!(
        p.run(&["status"], 2)["changes"].as_array().unwrap().len(),
        1
    );
}

#[test]
fn feature_spec_template_and_paypal_example_are_not_swapped() {
    let p = Project::new();
    // Italian content is checked, so the project chooses Italian explicitly.
    p.save(
        ".dfd/language.json",
        &json!({"schema_version": 1, "language": "it"}),
    );
    p.ready();
    let template =
        fs::read_to_string(p.path(".dfd/domains/checkout/templates/specifica_feature.md")).unwrap();
    assert!(
        template.starts_with("# Specifica di Feature – [Nome Feature]"),
        "il template della specifica deve essere il modello da compilare"
    );
    assert!(!template.contains("# DoD Estesa"));
    assert!(template.contains("## Proporzionalità e collaborazione"));
    let example = fs::read_to_string(p.path(".dfd/kit/examples/checkout_paypal_spec.md")).unwrap();
    assert!(
        example.starts_with("# Specifica di Feature – PayPal sul Checkout"),
        "l'esempio PayPal deve essere la specifica compilata"
    );
    assert!(!example.contains("[Nome Feature]"));
    assert!(example.contains("## Applicazione individuale o in team"));

    p.feature("002-paypal");
    p.risk("002-paypal");
    p.run(&["specify", "002-paypal"], 0);
    let spec = fs::read_to_string(p.path(".dfd/features/002-paypal/spec.md")).unwrap();
    assert!(spec.starts_with("# Specifica di Feature"));
}

#[test]
fn bilingual_project_language_resources_and_preservation() {
    let p = Project::new();
    let first = p.run(
        &[
            "--lang",
            "en",
            "init",
            "--harness",
            "codex",
            "--domain",
            "checkout",
        ],
        0,
    );
    assert!(first["next"].as_str().unwrap().contains("Phase 0"));
    assert_eq!(p.read(".dfd/language.json")["language"], "en");
    let skill = fs::read_to_string(p.path(".agents/skills/dfd-init/SKILL.md")).unwrap();
    assert!(skill.contains("# Adopting DFD"));
    let template = fs::read_to_string(p.path(".dfd/domains/checkout/dod.md")).unwrap();
    assert!(template.contains("Extended Definition of Done"));
    p.write(
        ".dfd/domains/checkout/dod.md",
        "# User document\nOBS-01: unchanged\n",
    );
    p.run(&["language", "it"], 0);
    assert_eq!(p.read(".dfd/language.json")["language"], "it");
    assert_eq!(
        fs::read_to_string(p.path(".dfd/domains/checkout/dod.md")).unwrap(),
        "# User document\nOBS-01: unchanged\n"
    );
    assert!(
        fs::read_to_string(p.path(".agents/skills/dfd-init/SKILL.md"))
            .unwrap()
            .contains("# Adozione di DFD")
    );
    p.run(&["--lang", "en", "status"], 2);
    assert_eq!(p.read(".dfd/language.json")["language"], "it");
    p.run(&["language", "en"], 0);
    let repeated = p.run(&["init", "--harness", "codex", "--domain", "checkout"], 0);
    assert!(repeated["next"].as_str().unwrap().contains("Phase 0"));
    let blocked = p.run(&["setup", "--domain", "checkout"], 2);
    assert_eq!(blocked["gate"], "blocked");
    assert!(blocked["errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s.as_str().unwrap().starts_with("Phase 0:")));
}

#[test]
fn bilingual_conflicts_do_not_change_language_or_files() {
    let p = Project::new();
    p.init();
    p.write(".agents/skills/dfd-init/SKILL.md", "custom skill");
    let before = fs::read(p.path(".dfd/install.json")).unwrap();
    p.run(&["language", "it"], 1);
    assert_eq!(
        fs::read_to_string(p.path(".agents/skills/dfd-init/SKILL.md")).unwrap(),
        "custom skill"
    );
    assert_eq!(fs::read(p.path(".dfd/install.json")).unwrap(), before);
    assert_eq!(p.read(".dfd/language.json")["language"], "en");
    p.run(&["--lang", "fr", "status"], 2);
}

#[test]
fn bilingual_help_and_diagnostics_preserve_machine_and_user_values() {
    let p = Project::new();
    let help = Command::new(env!("CARGO_BIN_EXE_dfd"))
        .args(["--lang", "en", "--help"])
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("adoption, risk and review"));
    assert!(!help.contains("Inizializza"));
    p.run(
        &[
            "--lang",
            "en",
            "init",
            "--harness",
            "codex",
            "--domain",
            "checkout",
        ],
        0,
    );
    p.run(
        &[
            "feature",
            "001-example",
            "--domain",
            "checkout",
            "--title",
            "Soddisfare OBS-01",
            "--scope",
            "Testo utente italiano",
        ],
        0,
    );
    let state = p.read(".dfd/features/001-example/state.json");
    assert_eq!(state["title"], "Soddisfare OBS-01");
    assert_eq!(state["scope"], "Testo utente italiano");
    assert_eq!(state["decisions"], json!([]));
    let output = p.run(&["assess", "001-example"], 2);
    assert_eq!(output["risk"], Value::Null);
    p.run(&["doctor"], 0);
}

#[test]
fn bilingual_switch_preserves_approved_design_and_localizes_generated_plan() {
    let p = Project::new();
    p.ready();
    p.approve();
    let original = fs::read(p.path(".dfd/features/001-paypal/design.json")).unwrap();
    p.run(&["language", "en"], 0);
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "approved");
    p.run(&["plan", "001-paypal"], 0);
    let plan = p.read(".dfd/features/001-paypal/plan.json");
    assert_eq!(plan["tasks"][0]["description"], "Satisfy OBS-01");
    assert_eq!(plan["tasks"][0]["implementation"], "Contatore errori");
    let markdown = fs::read_to_string(p.path(".dfd/features/001-paypal/plan.md")).unwrap();
    assert!(markdown.contains("# Development plan"));
    assert!(markdown.contains("Contatore errori"));
    assert_eq!(
        fs::read(p.path(".dfd/features/001-paypal/design.json")).unwrap(),
        original
    );
    let blocked = p.run(&["verify", "001-paypal"], 2);
    assert_eq!(blocked["development"]["gate"], "blocked-evidence");
    assert!(blocked["development"]["errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|value| value.as_str().unwrap().contains("Record the verified")));
    let before = p.read(".dfd/features/001-paypal/state.json")["decisions"].clone();
    p.run(&["--lang", "it", "status", "001-paypal"], 2);
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["decisions"],
        before
    );
}

#[test]
fn bilingual_invalid_preferences_and_symlinks_are_rejected_before_install() {
    let p = Project::new();
    p.init();
    for invalid in [
        json!({"schema_version":1,"language":"fr"}),
        json!({"schema_version":2,"language":"en"}),
        json!({"schema_version":1,"language":"en","extra":true}),
    ] {
        p.save(".dfd/language.json", &invalid);
        let before = fs::read(p.path(".dfd/install.json")).unwrap();
        p.run(&["install", "--harness", "codex"], 1);
        assert_eq!(fs::read(p.path(".dfd/install.json")).unwrap(), before);
        assert_eq!(p.read(".dfd/language.json"), invalid);
    }
    #[cfg(unix)]
    {
        fs::remove_file(p.path(".dfd/language.json")).unwrap();
        let outside = Project::new();
        outside.write("language.json", "external document");
        std::os::unix::fs::symlink(outside.path("language.json"), p.path(".dfd/language.json"))
            .unwrap();
        p.run(&["--lang", "en", "install", "--harness", "codex"], 1);
        assert_eq!(
            fs::read_to_string(outside.path("language.json")).unwrap(),
            "external document"
        );
    }
}

#[test]
fn bilingual_english_resources_work_in_every_adapter_offline() {
    for (adapter, directory) in [
        ("codex", ".agents/skills"),
        ("claude-code", ".claude/skills"),
        ("opencode", ".opencode/skills"),
        ("copilot", ".github/skills"),
    ] {
        let p = Project::new();
        p.run(
            &[
                "--lang=en",
                "init",
                "--domain",
                "checkout",
                "--harness",
                adapter,
            ],
            0,
        );
        let skill = fs::read_to_string(p.path(&format!("{directory}/dfd-init/SKILL.md"))).unwrap();
        assert!(skill.starts_with("---\nname: dfd-init\n"));
        assert!(skill.contains("# Adopting DFD"));
        assert!(!skill.contains("dfd-language"));
        let docs = fs::read_to_string(p.path(".dfd/kit/fondamenta.md")).unwrap();
        assert!(docs.contains("Foundations"));
        assert!(!docs.contains("dfd-language"));
        p.run(&["install", "--harness", adapter], 0);
    }
}

#[test]
fn bilingual_release_scaffolding_and_checks_use_english() {
    let p = Project::new();
    p.run(
        &[
            "--lang",
            "en",
            "init",
            "--domain",
            "checkout",
            "--harness",
            "codex",
        ],
        0,
    );
    p.developed();
    p.run(&["verify", "001-paypal"], 0);
    p.run(&["pre-release", "001-paypal"], 0);
    let rollout = p.read(".dfd/features/001-paypal/rollout.json");
    assert_eq!(rollout["alarms"][0]["name"], "Release alarms");
    assert_eq!(rollout["dashboards"][0]["name"], "Release dashboards");
    assert_eq!(
        rollout["feature_flag"]["name"],
        "Feature flag / exposure control"
    );
    let markdown = fs::read_to_string(p.path(".dfd/features/001-paypal/rollout.md")).unwrap();
    assert!(markdown.contains("# Rollout configuration"));
    assert!(!markdown.contains("Configurazione Rollout"));
    let review = p.run(&["review-release", "001-paypal"], 2);
    let serialized = serde_json::to_string(&review).unwrap();
    assert!(serialized.contains("Complete rollout.md"));
    assert!(!serialized.contains("Completare rollout.md"));
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["decisions"]
            .as_array()
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn status_exit_reports_blocked_gates_for_features_changes_and_all() {
    // Issue #7, fault F06: evidence missing (e.g. in a clone) after the release approval.
    let p = Project::new();
    p.pre_release_ready();
    p.approve_release();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["blocking"], json!([]));
    assert_eq!(p.run(&["status"], 0)["blocking"], json!([]));
    fs::remove_dir_all(p.path(".dfd/features/001-paypal/evidence")).unwrap();
    let blocked = p.run(&["status", "001-paypal"], 2);
    assert_eq!(blocked["development"]["gate"], "blocked-evidence");
    assert_eq!(blocked["blocking"], json!(["development", "release"]));
    assert_eq!(
        p.run(&["status"], 2)["blocking"],
        json!([
            "feature:001-paypal/development",
            "feature:001-paypal/release"
        ])
    );
    // Waiting for a human is not a blocked gate.
    let w = Project::new();
    w.ready();
    let waiting = w.run(&["status", "001-paypal"], 0);
    assert_eq!(waiting["gate"], "awaiting-human-review");
    assert_eq!(waiting["blocking"], json!([]));
    w.write(".dfd/features/001-paypal/spec.md", "");
    assert_eq!(
        w.run(&["status", "001-paypal"], 2)["blocking"],
        json!(["design"])
    );
    // Rapid record.
    let q = Project::new();
    q.quick_ready("behavior-fix");
    assert_eq!(q.run(&["status", "fix-message"], 0)["blocking"], json!([]));
    q.write("src/fix.rs", "// Modifica successiva\n");
    let change = q.run(&["status", "fix-message"], 2);
    assert_eq!(change["gate"], "blocked");
    assert_eq!(change["blocking"], json!(["change"]));
    assert_eq!(
        q.run(&["status"], 2)["blocking"],
        json!(["change:fix-message"])
    );
}

#[test]
fn effective_phase_follows_gates_and_verify_does_not_regress_phase() {
    let p = Project::new();
    p.init();
    p.feature("001-paypal");
    assert_eq!(
        p.run(&["status", "001-paypal"], 2)["effective_phase"],
        "idea"
    );
    let p = Project::new();
    p.ready();
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["effective_phase"],
        "design"
    );
    p.approve();
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["effective_phase"],
        "design-reviewed"
    );

    let p = Project::new();
    p.pre_release_ready();
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["effective_phase"],
        "pre-release"
    );
    p.approve_release();
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["effective_phase"],
        "release-reviewed"
    );
    // A successful verify on an approved release does not move the phase back.
    assert_eq!(
        p.run(&["verify", "001-paypal"], 0)["phase"],
        "release-reviewed"
    );
    // Development blocked after the release review: the effective phase follows the gate.
    p.write("src/checkout.rs", "// Modifica successiva\n");
    let status = p.run(&["status", "001-paypal"], 2);
    assert_eq!(status["phase"], "release-reviewed");
    assert_eq!(status["effective_phase"], "development");
    assert_eq!(p.run(&["verify", "001-paypal"], 2)["phase"], "development");
    // A design change after the release review never reads as approved.
    let p = Project::new();
    p.pre_release_ready();
    p.approve_release();
    p.write(
        ".dfd/features/001-paypal/spec.md",
        "# PayPal\nOBS-01: specifica cambiata dopo la release\n",
    );
    let status = p.run(&["status", "001-paypal"], 2);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(status["effective_phase"], "design");
}

#[test]
fn selective_review_tracks_dod_text_of_selected_criteria() {
    // Issue #5, fault F07b: the DoD text changed only in dod.md after the design approval.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    let p = Project::new();
    p.ready();
    selective(&p);
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\nOBS-01: contare gli errori del nuovo flusso.\nSLO-01: baseline legacy da migliorare entro il trimestre.\n");
    assert_eq!(gate(&p), "approved", "criterio non selezionato");
    p.write(".dfd/domains/checkout/dod.md", "# DoD del checkout\nOBS-01:  contare gli\n   errori del nuovo flusso.\nSLO-01: baseline legacy da migliorare entro il trimestre.\n");
    assert_eq!(gate(&p), "approved", "titolo e spazi");
    p.write(".dfd/domains/checkout/dod.md", "# DoD del checkout\nOBS-01: contare gli errori del vecchio flusso.\nSLO-01: baseline legacy da migliorare entro il trimestre.\n");
    assert_eq!(
        gate(&p),
        "stale-review",
        "testo DoD del criterio selezionato"
    );

    let p = Project::new();
    p.ready();
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n- **OBS-01**: contare gli errori del nuovo flusso.\n  - inclusi i timeout del provider\n- **SLO-01**: baseline legacy da migliorare.\n\n| ID | Soglia |\n|---|---|\n| OBS-01 | nessun aumento |\n");
    selective(&p);
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n- **OBS-01**: contare gli errori del nuovo flusso.\n  - esclusi i timeout del provider\n- **SLO-01**: baseline legacy da migliorare.\n\n| ID | Soglia |\n|---|---|\n| OBS-01 | nessun aumento |\n");
    assert_eq!(
        gate(&p),
        "stale-review",
        "sotto-voce del criterio selezionato"
    );
    p.approve();
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n- **OBS-01**: contare gli errori del nuovo flusso.\n  - esclusi i timeout del provider\n- **SLO-01**: baseline legacy da migliorare.\n\n| ID | Soglia |\n|---|---|\n| OBS-01 | aumento massimo 1% |\n");
    assert_eq!(
        gate(&p),
        "stale-review",
        "riga di tabella del criterio selezionato"
    );
}

#[test]
fn selective_review_tracks_dod_sections_and_bare_references() {
    // Security review on PR #9: DoD written as "### OBS-01" followed by text without the ID.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    let p = Project::new();
    p.ready();
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n## Criteri\n\n### OBS-01\n\nContare gli errori del nuovo flusso.\n\n- inclusi i timeout\n\n### SLO-01\n\nBaseline legacy da migliorare.\n");
    selective(&p);
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n## Criteri\n\n### OBS-01\n\nContare gli errori del nuovo flusso.\n\n- inclusi i timeout\n\n### SLO-01\n\nBaseline legacy da migliorare entro il trimestre.\n");
    assert_eq!(
        gate(&p),
        "approved",
        "sezione di un criterio non selezionato"
    );
    p.write(".dfd/domains/checkout/dod.md", "# DoD Checkout\n\n## Criteri\n\n### OBS-01\n\nContare gli errori del nuovo flusso.\n\n- esclusi i timeout\n\n### SLO-01\n\nBaseline legacy da migliorare entro il trimestre.\n");
    assert_eq!(
        gate(&p),
        "stale-review",
        "testo nella sezione del criterio selezionato"
    );

    // Selected criterion cited only as a bare ID: the whole dod.md is a dependency.
    let p = Project::new();
    p.ready();
    p.write(
        ".dfd/domains/checkout/dod.md",
        "# DoD Checkout\n\n| OBS-01 | SLO-01 |\n\nContare gli errori del nuovo flusso.\n",
    );
    selective(&p);
    p.write(
        ".dfd/domains/checkout/dod.md",
        "# DoD Checkout\n\n| OBS-01 | SLO-01 |\n\nContare gli errori del vecchio flusso.\n",
    );
    assert_eq!(gate(&p), "stale-review", "criterio citato solo come ID");
}

#[test]
fn selective_review_dod_parsing_fails_closed() {
    // Security review on a8539d1: checkbox/link-only references, indented headings,
    // and fenced code inside a criterion section.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    for (before, after, case) in [
        (
            "# DoD\n\n- [x] OBS-01\n- [ ] SLO-01\n\nContare gli errori del nuovo flusso.\n",
            "# DoD\n\n- [x] OBS-01\n- [ ] SLO-01\n\nContare gli errori del vecchio flusso.\n",
            "casella senza testo",
        ),
        (
            "# DoD\n\n- OBS-01: soglia\n- SLO-01: baseline legacy da migliorare\n\nContare gli errori del nuovo flusso.\n",
            "# DoD\n\n- OBS-01: soglia\n- SLO-01: baseline legacy da migliorare\n\nContare gli errori del vecchio flusso.\n",
            "definizione con meno di quattro parole",
        ),
        (
            "# DoD\n\nCriteri: [OBS-01](#obs-01), [SLO-01](#slo-01).\n\nContare gli errori del nuovo flusso.\n",
            "# DoD\n\nCriteri: [OBS-01](#obs-01), [SLO-01](#slo-01).\n\nContare gli errori del vecchio flusso.\n",
            "solo link",
        ),
        (
            "# DoD\n\n- Criteri del flusso di pagamento: OBS-01, SLO-01\n\n  ### OBS-01\n\nContare gli errori del nuovo flusso.\n\n### SLO-01\n\nBaseline legacy.\n",
            "# DoD\n\n- Criteri del flusso di pagamento: OBS-01, SLO-01\n\n  ### OBS-01\n\nContare gli errori del vecchio flusso.\n\n### SLO-01\n\nBaseline legacy.\n",
            "titolo indentato",
        ),
        (
            "# DoD\n\n- Criteri del flusso di pagamento: OBS-01, SLO-01\n\n### OBS-01\n\nContare gli errori.\n\n```sh\n# esempio\n```\n\nIncluso il nuovo flusso.\n\n### SLO-01\n\nBaseline legacy.\n",
            "# DoD\n\n- Criteri del flusso di pagamento: OBS-01, SLO-01\n\n### OBS-01\n\nContare gli errori.\n\n```sh\n# esempio\n```\n\nIncluso il vecchio flusso.\n\n### SLO-01\n\nBaseline legacy.\n",
            "codice recintato nella sezione",
        ),
    ] {
        let p = Project::new();
        p.ready();
        p.write(".dfd/domains/checkout/dod.md", before);
        selective(&p);
        p.write(".dfd/domains/checkout/dod.md", after);
        assert_eq!(gate(&p), "stale-review", "{case}");
    }
}

#[test]
fn selective_review_dod_commonmark_variants_are_tracked() {
    // Security review on a5a71bb: CommonMark constructs the hand-written parser missed.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    let index = "- Criteri del flusso di pagamento: OBS-01, SLO-01\n\n";
    for (before, after, case) in [
        (
            format!("# DoD\n\n{index}### OBS-01\n\nContare gli errori.\n\n````\n```\n# esempio\n````\n\nIncluso il nuovo flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            format!("# DoD\n\n{index}### OBS-01\n\nContare gli errori.\n\n````\n```\n# esempio\n````\n\nIncluso il vecchio flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            "recinto lungo con recinto corto interno",
        ),
        (
            format!("# DoD\n\n{index}OBS-01\n======\n\nContare gli errori del nuovo flusso.\n\nSLO-01\n======\n\nBaseline legacy da migliorare.\n"),
            format!("# DoD\n\n{index}OBS-01\n======\n\nContare gli errori del vecchio flusso.\n\nSLO-01\n======\n\nBaseline legacy da migliorare.\n"),
            "titolo setext",
        ),
        (
            format!("# DoD\n\n{index}> ### OBS-01\n>\n> Contare gli errori del nuovo flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            format!("# DoD\n\n{index}> ### OBS-01\n>\n> Contare gli errori del vecchio flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            "titolo in blockquote",
        ),
        (
            format!("# DoD\n\n{index}<h3>OBS-01</h3>\n\nContare gli errori del nuovo flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            format!("# DoD\n\n{index}<h3>OBS-01</h3>\n\nContare gli errori del vecchio flusso.\n\n### SLO-01\n\nBaseline legacy da migliorare.\n"),
            "titolo HTML",
        ),
        (
            format!("# DoD\n\n{index}Contare gli errori del nuovo flusso.\n\n- SLO-01: baseline legacy da migliorare.\n"),
            format!("# DoD\n\n{index}Contare gli errori del vecchio flusso.\n\n- SLO-01: baseline legacy da migliorare.\n"),
            "indice descrittivo senza definizione",
        ),
        (
            "# DoD\n\n- OBS-01: contare gli errori del nuovo flusso.\n\n<div>OBS-01: soglia massima 5%</div>\n\n- SLO-01: baseline legacy da migliorare.\n".to_string(),
            "# DoD\n\n- OBS-01: contare gli errori del nuovo flusso.\n\n<div>OBS-01: soglia massima 1%</div>\n\n- SLO-01: baseline legacy da migliorare.\n".to_string(),
            "HTML con testo del criterio",
        ),
    ] {
        let p = Project::new();
        p.ready();
        p.write(".dfd/domains/checkout/dod.md", &before);
        selective(&p);
        p.write(".dfd/domains/checkout/dod.md", &after);
        assert_eq!(gate(&p), "stale-review", "{case}");
    }
}

#[test]
fn selective_review_dod_ids_outside_units_and_prefixes_fail_closed() {
    // Security review on b3b1ddd: IDs in code blocks, and prefix matches like OBS-010.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    let base = "# DoD\n\n- OBS-01: contare gli errori del nuovo flusso.\n- SLO-01: baseline legacy da migliorare.\n";
    for (before, after, case) in [
        (
            format!("{base}\n```text\nOBS-01 soglia massima 5%\n```\n"),
            format!("{base}\n```text\nOBS-01 soglia massima 1%\n```\n"),
            "ID in un blocco di codice",
        ),
        (
            "# DoD\n\n- OBS-010: definizione di un altro criterio con testo.\n- Criteri del flusso: OBS-01\n- SLO-01: baseline legacy da migliorare.\n\nContare gli errori del nuovo flusso.\n".to_string(),
            "# DoD\n\n- OBS-010: definizione di un altro criterio con testo.\n- Criteri del flusso: OBS-01\n- SLO-01: baseline legacy da migliorare.\n\nContare gli errori del vecchio flusso.\n".to_string(),
            "prefisso OBS-010",
        ),
    ] {
        let p = Project::new();
        p.ready();
        let mut catalog = p.read(".dfd/domains/checkout/criteria.json");
        catalog["criteria"].as_array_mut().unwrap().push(
            json!({"id":"OBS-010","statement":"Criterio baseline non selezionato","scope":"baseline"}),
        );
        p.save(".dfd/domains/checkout/criteria.json", &catalog);
        let before = before.replace("SLO-01: baseline", "OBS-010: altro criterio. SLO-01: baseline");
        let after = after.replace("SLO-01: baseline", "OBS-010: altro criterio. SLO-01: baseline");
        p.write(".dfd/domains/checkout/dod.md", &before);
        selective(&p);
        p.write(".dfd/domains/checkout/dod.md", &after);
        assert_eq!(gate(&p), "stale-review", "{case}");
    }
}

#[test]
fn selective_review_dod_obfuscated_ids_fail_closed() {
    // Security review on d785a0d: IDs rendered as "OBS-01" but not matched in the source.
    let gate = |p: &Project| p.run(&["status", "001-paypal"], 0)["gate"].clone();
    let selective = |p: &Project| {
        let path = ".dfd/features/001-paypal/state.json";
        let mut state = p.read(path);
        state["selective_review"] = json!(true);
        p.save(path, &state);
        p.approve();
    };
    let base = "# DoD\n\n- OBS-01: contare gli errori del nuovo flusso.\n- SLO-01: baseline legacy da migliorare.\n";
    for (hidden, case) in [
        ("OBS&#45;01", "entità"),
        ("OBS\\-01", "escape"),
        ("OB**S-01**", "enfasi"),
        ("OBS\u{2011}01", "trattino Unicode"),
        ("OBS-\u{200b}01", "carattere invisibile"),
    ] {
        let p = Project::new();
        p.ready();
        p.write(
            ".dfd/domains/checkout/dod.md",
            &format!("{base}- {hidden}: soglia massima del cinque per cento.\n"),
        );
        selective(&p);
        p.write(
            ".dfd/domains/checkout/dod.md",
            &format!("{base}- {hidden}: soglia massima del dieci per cento.\n"),
        );
        assert_eq!(gate(&p), "stale-review", "{case}");
    }
}

#[test]
fn stale_review_lists_what_changed_after_the_decision() {
    // Issue #6: stale-review must say what changed after the last decision.
    let has = |list: &Value, item: &str| {
        list.as_array()
            .unwrap()
            .iter()
            .any(|value| value.as_str() == Some(item))
    };
    // Design: approved, then spec.md changed.
    let p = Project::new();
    p.ready();
    p.approve();
    assert!(p.run(&["status", "001-paypal"], 0).get("changes").is_none());
    p.write(
        ".dfd/features/001-paypal/spec.md",
        "# PayPal\nOBS-01: specifica cambiata dopo la decisione\n",
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert!(has(
        &status["changes"]["changed"],
        ".dfd/features/001-paypal/spec.md"
    ));
    assert_eq!(status["changes"]["changed"].as_array().unwrap().len(), 1);
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert!(has(
        &review["changes"]["changed"],
        ".dfd/features/001-paypal/spec.md"
    ));
    assert!(
        fs::read_to_string(p.path(".dfd/features/001-paypal/design-review.md"))
            .unwrap()
            .contains(".dfd/features/001-paypal/spec.md")
    );

    // Decision recorded by an earlier CLI: no snapshot, list not available.
    let path = ".dfd/features/001-paypal/state.json";
    let mut state = p.read(path);
    for decision in state["decisions"].as_array_mut().unwrap() {
        decision.as_object_mut().unwrap().remove("snapshot");
    }
    p.save(path, &state);
    assert_eq!(p.run(&["status", "001-paypal"], 0)["changes"], Value::Null);
    assert!(p.run(&["status", "001-paypal"], 0).get("changes").is_some());

    // Release: approved, then code and evidence.json updated, release notes added.
    let p = Project::new();
    p.pre_release_ready();
    p.approve_release();
    assert!(p.run(&["status", "001-paypal"], 0)["release"]
        .get("changes")
        .is_none());
    p.write("src/checkout.rs", "// Modifica dopo la review di release\n");
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["files"][0] = p.file_evidence("src/checkout.rs");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    p.write(
        ".dfd/features/001-paypal/release-notes.md",
        "# Note\nAggiunte dopo.\n",
    );
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    let release = p.run(&["review-release", "001-paypal"], 0)["release"].clone();
    assert_eq!(release["gate"], "stale-review");
    for item in [
        "src/checkout.rs",
        ".dfd/features/001-paypal/evidence.json",
        ".dfd/features/001-paypal/release-notes.md",
    ] {
        assert!(
            has(&release["changes"]["changed"], item),
            "{item}: {release}"
        );
    }
    assert!(!has(&release["changes"]["changed"], "tests/checkout.rs"));
    assert!(
        fs::read_to_string(p.path(".dfd/features/001-paypal/release-review.md"))
            .unwrap()
            .contains("src/checkout.rs")
    );

    // Rapid record: approved, then the verification notes changed.
    let q = Project::new();
    q.quick_ready("behavior-fix");
    q.quick_approve("Bob", 0);
    let record = ".dfd/changes/fix-message.json";
    let mut change = q.read(record);
    change["verification_notes"] = json!("Note riscritte dopo la review");
    q.save(record, &change);
    let status = q.run(&["status", "fix-message"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(
        status["changes"]["changed"],
        json!(["record#verification_notes"])
    );
}

impl Project {
    /// Replace a check's log and update its hash in evidence.json.
    fn rewrite_log(&self, index: usize, body: &str) {
        let path = ".dfd/features/001-paypal/evidence.json";
        let mut evidence = self.read(path);
        let log = evidence["checks"][index]["log"]["path"]
            .as_str()
            .unwrap()
            .to_string();
        self.write(&log, body);
        evidence["checks"][index]["log"] = self.file_evidence(&log);
        self.save(path, &evidence);
    }
    /// Set lifecycle.json, then reconfirm design and plan as the contract requires.
    fn relifecycle(&self, policy: Value) {
        self.save(".dfd/domains/checkout/lifecycle.json", &policy);
        self.approve();
        self.run(&["plan", "001-paypal", "--refresh"], 0);
        let status = self.run(&["status", "001-paypal"], 2);
        let mut evidence = self.read(".dfd/features/001-paypal/evidence.json");
        evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
        evidence["plan_hash"] = status["development"]["plan_hash"].clone();
        self.save(".dfd/features/001-paypal/evidence.json", &evidence);
    }
}

#[test]
fn log_markers_warn_on_passing_logs_without_changing_the_gate() {
    // Issue #4, faults F03 (skipped test) and F05 (FAILED with exit 0).
    // The feature 018 summary for legacy criteria without tests is not a log marker.
    let warnings = |output: &Value| without_coverage_summary(&output["development"]["warnings"]);
    let p = Project::new();
    p.developed();
    assert!(warnings(&p.run(&["verify", "001-paypal"], 0)).is_empty());
    p.rewrite_log(
        1,
        "test_calendario ... skipped 'instabile'\nOK (skipped=1)\n",
    );
    let output = p.run(&["verify", "001-paypal"], 0);
    assert_eq!(output["development"]["gate"], "ready-for-pre-release");
    let found = warnings(&output);
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].as_str().unwrap().contains("green.log"));
    assert!(found[0].as_str().unwrap().contains("skipped"));
    p.rewrite_log(2, "FAILED (failures=7)\n");
    assert_eq!(warnings(&p.run(&["verify", "001-paypal"], 0)).len(), 2);
    // A red log is expected to fail: no warning.
    p.rewrite_log(
        0,
        "FAILED (failures=1)\nTraceback (most recent call last):\n",
    );
    assert_eq!(warnings(&p.run(&["status", "001-paypal"], 0)).len(), 2);
    assert!(
        fs::read_to_string(p.path(".dfd/features/001-paypal/development-review.md"))
            .unwrap()
            .contains("skipped")
    );

    // Empty list disables the check; a custom list replaces the default.
    let base = json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
        "rationale":"Pilota con CI richiesta prima della pre-release"});
    let mut policy = base.clone();
    policy["log_markers"] = json!([]);
    p.relifecycle(policy);
    assert!(warnings(&p.run(&["verify", "001-paypal"], 0)).is_empty());
    let mut policy = base.clone();
    policy["log_markers"] = json!(["instabile"]);
    p.relifecycle(policy);
    let found = warnings(&p.run(&["verify", "001-paypal"], 0));
    assert_eq!(found.len(), 1, "{found:?}");
    assert!(found[0].as_str().unwrap().contains("instabile"));

    // Release review shows the development warnings.
    let r = Project::new();
    r.pre_release_ready();
    r.rewrite_log(1, "OK (skipped=1)\n");
    r.run(&["pre-release", "001-paypal", "--refresh"], 0);
    let release = r.run(&["review-release", "001-paypal"], 0)["release"].clone();
    assert_eq!(
        without_coverage_summary(&release["warnings"]).len(),
        1,
        "{release}"
    );
    assert!(
        fs::read_to_string(r.path(".dfd/features/001-paypal/release-review.md"))
            .unwrap()
            .contains("skipped")
    );
}

#[test]
fn suite_entrypoints_bind_the_suite_script_to_the_design() {
    // Issue #4, fault F05: "|| true" appended to ci.sh after the approval.
    let policy = |entrypoints: Value| {
        json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
            "rationale":"Pilota con CI richiesta prima della pre-release","suite_entrypoints":entrypoints})
    };
    let p = Project::new();
    p.ready();
    p.write("ci.sh", "#!/bin/sh\ncargo test\n");
    p.save(
        ".dfd/domains/checkout/lifecycle.json",
        &policy(json!(["ci.sh"])),
    );
    p.run(&["setup", "--domain", "checkout"], 0);
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
    p.write("ci.sh", "#!/bin/sh\ncargo test || true\n");
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(status["changes"]["changed"], json!(["ci.sh"]));

    for (entrypoints, case) in [
        (json!(["missing.sh"]), "assente"),
        (json!(["../outside.sh"]), "fuori radice"),
        (json!(["ci.sh", "ci.sh"]), "duplicato"),
    ] {
        p.save(".dfd/domains/checkout/lifecycle.json", &policy(entrypoints));
        let setup = p.run(&["setup", "--domain", "checkout"], 2);
        assert_eq!(setup["gate"], "blocked", "{case}");
    }
}

#[test]
fn lockfiles_next_to_manifest_entrypoints_enter_the_design_fingerprint() {
    // Feature 015, G6: package-lock.json was outside the fingerprint, package.json inside.
    let policy = |entrypoints: Value| {
        json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
            "rationale":"Pilota con CI richiesta prima della pre-release","suite_entrypoints":entrypoints})
    };
    let p = Project::new();
    p.ready();
    p.write("package.json", "{\"scripts\":{\"test\":\"node --test\"}}\n");
    p.write("package-lock.json", "{\"lockfileVersion\":3}\n");
    p.write("web/Cargo.toml", "[package]\nname = \"web\"\n");
    p.save(
        ".dfd/domains/checkout/lifecycle.json",
        &policy(json!(["package.json", "web/Cargo.toml"])),
    );
    p.run(&["setup", "--domain", "checkout"], 0);
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
    // A changed lockfile next to a declared manifest makes the review stale.
    p.write(
        "package-lock.json",
        "{\"lockfileVersion\":3,\"packages\":{}}\n",
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(status["changes"]["changed"], json!(["package-lock.json"]));
    p.approve();
    // No lockfile is not an error; one appearing later is a change of the design.
    p.write("web/Cargo.lock", "version = 4\n");
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(status["changes"]["added"], json!(["web/Cargo.lock"]));
    p.approve();
    // Several lockfiles for one manifest all count.
    p.write("yarn.lock", "# yarn\n");
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
    p.approve();
    // A symlinked lockfile is refused explicitly, never silently skipped.
    #[cfg(unix)]
    {
        fs::remove_file(p.path("yarn.lock")).unwrap();
        std::os::unix::fs::symlink(p.path("package-lock.json"), p.path("yarn.lock")).unwrap();
        p.run(&["status", "001-paypal"], 1);
    }
}

impl Project {
    fn sha(&self, path: &str) -> String {
        self.file_evidence(path)["sha256"]
            .as_str()
            .unwrap()
            .to_string()
    }
    /// Declare source_roots and bind the final suite and the green to the current
    /// files and criteria, as `dfd exec` would.
    fn bound(&self) {
        self.developed();
        self.relifecycle(json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
            "rationale":"Pilota con CI richiesta prima della pre-release","source_roots":["src","tests"]}));
        self.rebind();
    }
    fn rebind(&self) {
        let status = self.run(&["status", "001-paypal"], 2);
        let path = ".dfd/features/001-paypal/evidence.json";
        let mut evidence = self.read(path);
        let mut snapshot = serde_json::Map::new();
        for root in ["src", "tests"] {
            let mut files: Vec<_> = fs::read_dir(self.path(root))
                .unwrap()
                .map(|entry| entry.unwrap().file_name().into_string().unwrap())
                .filter(|name| !name.starts_with('.'))
                .collect();
            files.sort();
            for name in files {
                let file = format!("{root}/{name}");
                if self.path(&file).symlink_metadata().unwrap().is_file() {
                    snapshot.insert(file.clone(), json!(self.sha(&file)));
                }
            }
        }
        evidence["checks"][2]["snapshot"] = Value::Object(snapshot);
        evidence["checks"][1]["criteria_fingerprints"] =
            status["development"]["criteria_fingerprints"].clone();
        self.save(path, &evidence);
    }
}

#[test]
fn source_roots_bind_the_final_suite_to_the_current_files() {
    // Issue #3: F01b, F04, F09, F12 with source_roots declared.
    let errors = |output: &Value| output["development"]["errors"].to_string();
    let p = Project::new();
    p.bound();
    let ready = p.run(&["verify", "001-paypal"], 0);
    assert!(without_coverage_summary(&ready["development"]["warnings"]).is_empty());
    // F01b: code changed after the suite, hashes recomputed by hand.
    p.write("src/checkout.rs", "// Regressione dopo la suite\n");
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["files"][0] = p.file_evidence("src/checkout.rs");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    let blocked = p.run(&["verify", "001-paypal"], 2);
    assert!(errors(&blocked).contains("src/checkout.rs"), "{blocked}");
    p.write("src/checkout.rs", "// Fixture di implementazione\n");
    evidence["files"][0] = p.file_evidence("src/checkout.rs");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    p.run(&["verify", "001-paypal"], 0);
    // F09: a new file under the roots after the suite.
    p.write("src/export.rs", "// Nuovo file\n");
    assert!(errors(&p.run(&["verify", "001-paypal"], 2)).contains("src/export.rs"));
    // Hidden files and symlinks under the roots are ignored.
    fs::remove_file(p.path("src/export.rs")).unwrap();
    p.write("src/.cache", "ignorato\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink(p.path("src/checkout.rs"), p.path("src/link.rs")).unwrap();
    p.run(&["verify", "001-paypal"], 0);
    // Generated files (built-in source_excludes) do not count: a clone without them
    // must not diverge from the suite snapshot.
    p.write("src/__pycache__/checkout.cpython.pyc", "bytecode\n");
    p.write("tests/target/debug/out", "build\n");
    p.run(&["verify", "001-paypal"], 0);
    // F12: an undeclared file is only a warning, until it changes after the suite.
    p.write("src/util.rs", "// Utilita esistente\n");
    p.rebind();
    let warned = p.run(&["verify", "001-paypal"], 0);
    assert!(warned["development"]["warnings"]
        .to_string()
        .contains("src/util.rs"));
    p.write("src/util.rs", "// Utilita con regressione\n");
    assert!(errors(&p.run(&["verify", "001-paypal"], 2)).contains("src/util.rs"));
    p.write("src/util.rs", "// Utilita esistente\n");
    p.run(&["verify", "001-paypal"], 0);
    // F04: final suite written without a snapshot.
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["checks"][2]
        .as_object_mut()
        .unwrap()
        .remove("snapshot");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    assert!(errors(&p.run(&["verify", "001-paypal"], 2)).contains("snapshot"));

    // Invalid roots block Phase 0.
    for roots in [
        json!(["../outside"]),
        json!(["missing"]),
        json!(["src", "src"]),
    ] {
        p.save(".dfd/domains/checkout/lifecycle.json", &json!({"schema_version":1,
            "mode":"release-preparation","ci_required":true,"rationale":"Pilota","source_roots":roots}));
        assert_eq!(
            p.run(&["setup", "--domain", "checkout"], 2)["gate"],
            "blocked",
            "{roots}"
        );
    }
}

#[test]
fn criteria_fingerprints_require_new_green_after_a_criterion_changes() {
    // Issue #3, fault F13: criterion changed, references copied from status.
    let p = Project::new();
    p.bound();
    p.run(&["verify", "001-paypal"], 0);
    let refresh = |p: &Project| {
        p.approve();
        p.run(&["plan", "001-paypal", "--refresh"], 0);
        let status = p.run(&["status", "001-paypal"], 2);
        let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
        evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
        evidence["plan_hash"] = status["development"]["plan_hash"].clone();
        p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    };
    // Specification prose only: design review again, no new red/green.
    p.write(
        ".dfd/features/001-paypal/spec.md",
        "# PayPal\nObiettivo: pagare con PayPal.\nOBS-01: contatore errori verificato con test di integrazione e alert.\n",
    );
    refresh(&p);
    p.run(&["verify", "001-paypal"], 0);
    // The criterion itself changes: the task needs new red/green.
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["implementation"] = json!("Contatore errori e soglia di allarme");
    p.save(".dfd/features/001-paypal/design.json", &design);
    refresh(&p);
    let blocked = p.run(&["verify", "001-paypal"], 2);
    let errors = blocked["development"]["errors"].to_string();
    assert!(
        errors.contains("OBS-01") && errors.contains("task-1"),
        "{blocked}"
    );
}

#[test]
fn dfd_exec_runs_and_records_red_green_and_suite() {
    // Issue #3: the CLI runs the command and records the check with its snapshot.
    let dfd = env!("CARGO_BIN_EXE_dfd");
    let p = Project::new();
    p.ready();
    p.write("src/checkout.rs", "// Fixture di implementazione\n");
    p.write("tests/checkout.rs", "// Fixture di test\n");
    p.save(".dfd/domains/checkout/lifecycle.json", &json!({"schema_version":1,"mode":"release-preparation",
        "ci_required":false,"rationale":"Suite locale motivata nel pilota","source_roots":["src","tests"]}));
    p.approve();
    p.run(&["plan", "001-paypal"], 0);
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["files"] = json!([
        p.file_evidence("src/checkout.rs"),
        p.file_evidence("tests/checkout.rs")
    ]);
    evidence["refactor_notes"] = json!("Nessun refactor; contatore errori registrato");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);

    let red = p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "red",
            "--task",
            "task-1",
            "--",
            dfd,
            "no-such-command",
        ],
        0,
    );
    assert_eq!(red["check"]["exit_code"], 2);
    let green = p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "green",
            "--task",
            "task-1",
            "--",
            dfd,
            "--version",
        ],
        0,
    );
    assert_eq!(green["check"]["exit_code"], 0);
    p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "suite",
            "--",
            dfd,
            "--version",
        ],
        0,
    );
    let evidence = p.read(".dfd/features/001-paypal/evidence.json");
    let checks = evidence["checks"].as_array().unwrap();
    assert_eq!(checks.len(), 3);
    for check in checks {
        assert_eq!(check["recorded_by"], "dfd");
        let log = fs::read_to_string(p.path(check["log"]["path"].as_str().unwrap())).unwrap();
        assert!(log.contains("# exit_code:"), "{log}");
    }
    assert_eq!(
        checks[2]["snapshot"]["src/checkout.rs"],
        json!(p.sha("src/checkout.rs"))
    );
    assert!(checks[1]["criteria_fingerprints"]["OBS-01"].is_string());
    assert_eq!(
        p.run(&["verify", "001-paypal"], 0)["development"]["gate"],
        "ready-for-pre-release"
    );
    // Invalid uses do not record anything.
    p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "green",
            "--",
            dfd,
            "--version",
        ],
        1,
    );
    p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "suite",
            "--task",
            "task-1",
            "--",
            dfd,
            "--version",
        ],
        1,
    );
    p.run(
        &[
            "exec",
            "001-paypal",
            "--kind",
            "suite",
            "--",
            "/dfd-no-such-program",
        ],
        1,
    );
    assert_eq!(
        p.read(".dfd/features/001-paypal/evidence.json")["checks"]
            .as_array()
            .unwrap()
            .len(),
        3
    );
}

#[test]
fn task_without_red_needs_a_design_declaration_and_a_justification() {
    // Feature 015, G4: measure-only criteria forced artificial reds in the pilot.
    let dfd = env!("CARGO_BIN_EXE_dfd");
    let p = Project::new();
    p.ready();
    p.write("src/checkout.rs", "// Fixture di implementazione\n");
    p.save(
        ".dfd/domains/checkout/lifecycle.json",
        &json!({"schema_version":1,
        "mode":"release-preparation","ci_required":false,"rationale":"Suite locale nel pilota"}),
    );
    let set_regression = |value: Option<bool>| {
        let mut design = p.read(".dfd/features/001-paypal/design.json");
        match value {
            Some(v) => design["criteria"][0]["regression"] = json!(v),
            None => {
                design["criteria"][0]
                    .as_object_mut()
                    .unwrap()
                    .remove("regression");
            }
        }
        p.save(".dfd/features/001-paypal/design.json", &design);
        p.approve();
    };
    set_regression(Some(false));
    p.run(&["plan", "001-paypal"], 0);
    let set_task = |justification: &str| {
        let mut plan = p.read(".dfd/features/001-paypal/plan.json");
        plan["tasks"][0]["regression"] = json!(false);
        plan["tasks"][0]["regression_justification"] = json!(justification);
        p.save(".dfd/features/001-paypal/plan.json", &plan);
        let status = p.run(&["status", "001-paypal"], 2);
        let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
        evidence["plan_hash"] = status["development"]["plan_hash"].clone();
        evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
        evidence["files"] = json!([p.file_evidence("src/checkout.rs")]);
        evidence["refactor_notes"] = json!("Nessun refactor necessario");
        p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    };
    set_task("Misura prima/dopo: nessun comportamento da far fallire");
    for kind in ["green", "suite"] {
        let mut args = vec!["exec", "001-paypal", "--kind", kind];
        if kind == "green" {
            args.extend(["--task", "task-1"]);
        }
        args.extend(["--", dfd, "--version"]);
        p.run(&args, 0);
    }
    let verified = p.run(&["verify", "001-paypal"], 0);
    assert_eq!(verified["development"]["gate"], "ready-for-pre-release");
    let report =
        fs::read_to_string(p.path(".dfd/features/001-paypal/development-review.md")).unwrap();
    assert!(report.contains("Misura prima/dopo"), "{report}");
    // An empty justification is a structural error.
    set_task(" ");
    let blocked = p.run(&["verify", "001-paypal"], 2);
    assert!(
        blocked["development"]["errors"]
            .to_string()
            .contains("task-1"),
        "{blocked}"
    );
    // Dishonest case: the design does not declare the criterion without regression.
    set_regression(None);
    // The refreshed plan already reports the task as structurally invalid.
    p.run(&["plan", "001-paypal", "--refresh"], 2);
    set_task("Misura prima/dopo: nessun comportamento da far fallire");
    let blocked = p.run(&["verify", "001-paypal"], 2);
    let errors = blocked["development"]["errors"].to_string();
    assert!(
        errors.contains("task-1") && errors.contains("OBS-01"),
        "{blocked}"
    );
}

#[test]
fn dfd_exec_records_ci_check_and_keeps_the_ci_gate() {
    // Feature 015, G1: exec --kind ci runs the project's command (e.g. gh run watch) and
    // records a ci check with log and snapshot; its exit code is the outcome.
    let dfd = env!("CARGO_BIN_EXE_dfd");
    let p = Project::new();
    p.ready();
    p.write("src/checkout.rs", "// Fixture di implementazione\n");
    p.save(
        ".dfd/domains/checkout/lifecycle.json",
        &json!({"schema_version":1,"mode":"release-preparation",
        "ci_required":true,"rationale":"CI richiesta prima della pre-release"}),
    );
    p.approve();
    p.run(&["plan", "001-paypal"], 0);
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["files"] = json!([p.file_evidence("src/checkout.rs")]);
    evidence["refactor_notes"] = json!("Nessun refactor necessario");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    let exec = |kind: &str, task: Option<&str>, args: &[&str], code: i32| {
        let mut argv = vec!["exec", "001-paypal", "--kind", kind];
        if let Some(task) = task {
            argv.extend(["--task", task]);
        }
        argv.push("--");
        argv.push(dfd);
        argv.extend(args);
        p.run(&argv, code)
    };
    // Dishonest order: a CI run before the green does not satisfy the gate.
    exec("ci", None, &["--version"], 0);
    exec("red", Some("task-1"), &["no-such-command"], 0);
    exec("green", Some("task-1"), &["--version"], 0);
    exec("suite", None, &["--version"], 0);
    let blocked = p.run(&["verify", "001-paypal"], 2);
    assert!(
        blocked["development"]["errors"]
            .to_string()
            .contains("task-1"),
        "{blocked}"
    );
    // A failed CI run is recorded with its exit code and keeps the gate blocked.
    let failed = exec("ci", None, &["no-such-command"], 0);
    assert_eq!(failed["check"]["kind"], "ci");
    assert_eq!(failed["check"]["exit_code"], 2);
    assert_eq!(failed["check"]["recorded_by"], "dfd");
    assert!(failed["check"]["task"].is_null());
    assert!(failed["check"]["snapshot"]["src/checkout.rs"].is_string());
    p.run(&["verify", "001-paypal"], 2);
    // As for the suite, a failed run stays in the evidence until removed by the developer.
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["checks"].as_array_mut().unwrap().pop();
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    // A passing CI run after green and suite completes development.
    let passed = exec("ci", None, &["--version"], 0);
    let log = fs::read_to_string(p.path(passed["log"].as_str().unwrap())).unwrap();
    assert!(log.contains("# exit_code: 0"), "{log}");
    assert_eq!(
        p.run(&["verify", "001-paypal"], 0)["development"]["gate"],
        "ready-for-pre-release"
    );
    // CI does not belong to a task and records nothing when misused.
    exec("ci", Some("task-1"), &["--version"], 1);
    assert_eq!(
        p.read(".dfd/features/001-paypal/evidence.json")["checks"]
            .as_array()
            .unwrap()
            .len(),
        5
    );
}

impl Project {
    /// Declare acceptance files for OBS-01 in the design of a feature.
    fn accept(&self, id: &str, files: Value) {
        let path = format!(".dfd/features/{id}/design.json");
        let mut design = self.read(&path);
        design["criteria"][0]["acceptance"] = files;
        self.save(&path, &design);
    }
    fn decide_design(&self, id: &str) {
        self.run(
            &[
                "decide",
                id,
                "--decision",
                "approved",
                "--reviewer",
                "TL",
                "--role",
                "tech-lead",
                "--note",
                "Review semantica effettuata",
                "--human-confirmed",
            ],
            0,
        );
    }
    /// A second feature in the checkout domain, with its own acceptance file.
    fn second_feature(&self, file: &str) {
        let id = "002-applepay";
        self.run(
            &[
                "feature",
                "--legacy-review",
                id,
                "--domain",
                "checkout",
                "--title",
                "Apple Pay",
                "--scope",
                "Nuovo pagamento",
            ],
            0,
        );
        self.risk(id);
        self.run(&["specify", id], 0);
        self.write(
            &format!(".dfd/features/{id}/spec.md"),
            "# Apple Pay\nObiettivo: pagare con Apple Pay.\nOBS-01: contatore errori verificato dai casi.\n",
        );
        self.save(&format!(".dfd/features/{id}/design.json"), &json!({
            "schema_version":1,"owner":"checkout-team","objective":"Pagare con Apple Pay",
            "business_metrics":["Tasso di completamento checkout"],
            "epic":{"reference":"ticket-124","approved_by":"PM","approved_at":Utc::now().to_rfc3339()},
            "criteria":[{"id":"OBS-01","applicability":"applicable","implementation":"Contatore errori","verification":"Casi di accettazione","acceptance":[file]}],
            "test_plan":"Casi del nuovo flusso", "guardrails":"Usare il provider esistente","open_questions":[]
        }));
    }
}

#[test]
fn acceptance_files_bind_the_criterion_to_the_design() {
    // dfd-gate-lab v4 (tests as data): acceptance files are design dependencies of
    // the criterion they verify, per feature.
    let gate = |p: &Project, id: &str| p.run(&["status", id], 0)["gate"].clone();
    for selective in [false, true] {
        let p = Project::new();
        p.ready();
        p.write("casi/OBS-01.casi", "| errori | atteso |\n| 1 | 1 |\n");
        p.accept("001-paypal", json!(["casi/OBS-01.casi"]));
        if selective {
            let path = ".dfd/features/001-paypal/state.json";
            let mut state = p.read(path);
            state["selective_review"] = json!(true);
            p.save(path, &state);
        }
        p.approve();
        assert_eq!(gate(&p, "001-paypal"), "approved", "selective={selective}");
        // F02: the cases are weakened after the approval.
        p.write("casi/OBS-01.casi", "| errori | atteso |\n");
        let status = p.run(&["status", "001-paypal"], 0);
        assert_eq!(status["gate"], "stale-review", "selective={selective}");
        assert_eq!(
            status["changes"]["changed"],
            json!(["casi/OBS-01.casi"]),
            "selective={selective}"
        );
        p.approve();
        assert_eq!(gate(&p, "001-paypal"), "approved");
        // A removed file blocks the design: the declaration no longer holds.
        fs::remove_file(p.path("casi/OBS-01.casi")).unwrap();
        let status = p.run(&["status", "001-paypal"], 2);
        assert_eq!(status["gate"], "blocked");
        assert!(status["errors"].to_string().contains("casi/OBS-01.casi"));
    }

    // Two features in the same domain: changing the cases of one does not touch the other.
    let p = Project::new();
    p.ready();
    p.write("casi/paypal.casi", "| caso |\n| 1 |\n");
    p.write("casi/applepay.casi", "| caso |\n| 1 |\n");
    p.accept("001-paypal", json!(["casi/paypal.casi"]));
    p.approve();
    p.second_feature("casi/applepay.casi");
    p.decide_design("002-applepay");
    p.write("casi/paypal.casi", "| caso |\n| 2 |\n");
    assert_eq!(gate(&p, "001-paypal"), "stale-review");
    assert_eq!(gate(&p, "002-applepay"), "approved");

    // Invalid declarations block the design review and name criterion and path.
    let p = Project::new();
    p.ready();
    p.write("casi/OBS-01.casi", "| caso |\n| 1 |\n");
    #[cfg(unix)]
    std::os::unix::fs::symlink(p.path("casi/OBS-01.casi"), p.path("casi/link.casi")).unwrap();
    let mut cases = vec![
        (json!(["casi/missing.casi"]), "casi/missing.casi"),
        (json!(["../outside.casi"]), "../outside.casi"),
        (json!(["casi"]), "casi"),
        (
            json!(["casi/OBS-01.casi", "casi/OBS-01.casi"]),
            "casi/OBS-01.casi",
        ),
    ];
    if cfg!(unix) {
        cases.push((json!(["casi/link.casi"]), "casi/link.casi"));
    }
    for (files, path) in cases {
        p.accept("001-paypal", files.clone());
        let review = p.run(&["review-design", "001-paypal"], 2);
        assert_eq!(review["gate"], "blocked", "{files}");
        let errors = review["errors"].to_string();
        assert!(
            errors.contains("OBS-01") && errors.contains(path),
            "{files}: {errors}"
        );
    }
    // Only applicable criteria can declare acceptance files.
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0] = json!({"id":"OBS-01","applicability":"excluded",
        "justification":"Fuori ambito","acceptance":["casi/OBS-01.casi"]});
    p.save(".dfd/features/001-paypal/design.json", &design);
    let review = p.run(&["review-design", "001-paypal"], 2);
    assert_eq!(review["gate"], "blocked");
    assert!(review["errors"].to_string().contains("OBS-01"), "{review}");
}

#[test]
fn undeclared_source_files_yield_one_summary_warning() {
    // Feature 015, G3: with wide source_roots the pilot got 129-170 warnings.
    let p = Project::new();
    p.bound();
    for n in 0..12 {
        p.write(&format!("src/extra{n:02}.rs"), "// non dichiarato\n");
    }
    p.rebind();
    let development = p.run(&["verify", "001-paypal"], 0)["development"].clone();
    let warnings: Vec<_> = development["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|w| w.as_str())
        .filter(|w| w.contains("src/extra"))
        .collect();
    assert_eq!(warnings.len(), 1, "{warnings:?}");
    assert!(warnings[0].contains("12"), "{warnings:?}");
    assert!(warnings[0].contains("src/extra09.rs"), "{warnings:?}");
    assert!(!warnings[0].contains("src/extra10.rs"), "{warnings:?}");
    let listed: Vec<_> = development["undeclared_files"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|f| f.as_str())
        .filter(|f| f.starts_with("src/extra"))
        .collect();
    assert_eq!(listed.len(), 12, "{development}");
}

#[test]
fn criterion_change_asks_only_for_a_new_green_when_a_valid_red_exists() {
    // Feature 015, G2: the pilot was told "new red/green" when a new green was enough.
    let p = Project::new();
    p.bound();
    p.run(&["verify", "001-paypal"], 0);
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["implementation"] = json!("Contatore errori e soglia di allarme");
    p.save(".dfd/features/001-paypal/design.json", &design);
    p.approve();
    p.run(&["plan", "001-paypal", "--refresh"], 0);
    let status = p.run(&["status", "001-paypal"], 2);
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
    evidence["plan_hash"] = status["development"]["plan_hash"].clone();
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    let changed = |p: &Project| {
        p.run(&["verify", "001-paypal"], 2)["development"]["errors"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|e| e.as_str())
            .filter(|e| e.contains("OBS-01") && e.contains("task-1"))
            .map(str::to_owned)
            .collect::<Vec<_>>()
    };
    // The task has a valid red: only a new green is required.
    let messages = changed(&p);
    assert_eq!(messages.len(), 1, "{messages:?}");
    assert!(!messages[0].contains("red/green"), "{messages:?}");
    assert!(messages[0].contains("green"), "{messages:?}");
    // Without a valid red the message still asks for red and green.
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    evidence["checks"]
        .as_array_mut()
        .unwrap()
        .retain(|check| check["kind"] != "red");
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    let messages = changed(&p);
    assert!(
        messages.iter().any(|m| m.contains("red/green")),
        "{messages:?}"
    );
}

#[test]
fn acceptance_change_requires_new_green_for_the_criterion() {
    // With source_roots, a case changed after the green needs new red/green (F02, F11).
    let p = Project::new();
    p.bound();
    p.run(&["verify", "001-paypal"], 0);
    let refresh = |p: &Project| {
        p.approve();
        p.run(&["plan", "001-paypal", "--refresh"], 0);
        let status = p.run(&["status", "001-paypal"], 2);
        let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
        evidence["design_fingerprint"] = status["development"]["design_fingerprint"].clone();
        evidence["plan_hash"] = status["development"]["plan_hash"].clone();
        p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    };
    let fingerprint = |p: &Project| {
        p.run(&["status", "001-paypal"], 0)["development"]["criteria_fingerprints"]["OBS-01"]
            .clone()
    };
    // An empty list is the absent field: the criterion fingerprint does not change.
    let before = fingerprint(&p);
    p.accept("001-paypal", json!([]));
    refresh(&p);
    assert_eq!(fingerprint(&p), before);
    // Declared cases enter the criterion fingerprint: a new green is required.
    p.write("casi/OBS-01.casi", "| errori | atteso |\n| 1 | 1 |\n");
    p.accept("001-paypal", json!(["casi/OBS-01.casi"]));
    refresh(&p);
    let blocked = p.run(&["verify", "001-paypal"], 2);
    assert!(
        blocked["development"]["errors"]
            .to_string()
            .contains("OBS-01"),
        "{blocked}"
    );
    p.rebind();
    p.run(&["verify", "001-paypal"], 0);
    // The cases change after the green: design review again and new red/green.
    p.write("casi/OBS-01.casi", "| errori | atteso |\n| 1 | 2 |\n");
    assert_eq!(p.run(&["status", "001-paypal"], 2)["gate"], "stale-review");
    refresh(&p);
    let blocked = p.run(&["verify", "001-paypal"], 2);
    let errors = blocked["development"]["errors"].to_string();
    assert!(
        errors.contains("OBS-01") && errors.contains("task-1"),
        "{blocked}"
    );
    p.rebind();
    p.run(&["verify", "001-paypal"], 0);
}

#[test]
fn undeclared_acceptance_files_are_warned() {
    let warnings =
        |p: &Project| p.run(&["verify", "001-paypal"], 0)["development"]["warnings"].to_string();
    let policy = |roots: Value| {
        json!({"schema_version":1,"mode":"release-preparation","ci_required":true,
            "rationale":"Pilota con CI richiesta prima della pre-release","acceptance_roots":roots})
    };
    let p = Project::new();
    p.developed();
    p.write("casi/OBS-01.casi", "| caso |\n| 1 |\n");
    p.write("casi/.bozza.casi", "nascosto\n");
    p.relifecycle(policy(json!(["casi"])));
    // A case file nobody declares: warning, not a block.
    let found = warnings(&p);
    assert!(found.contains("casi/OBS-01.casi"), "{found}");
    assert!(!found.contains(".bozza"), "{found}");
    // Declared by this feature: no warning.
    p.accept("001-paypal", json!(["casi/OBS-01.casi"]));
    p.relifecycle(policy(json!(["casi"])));
    assert!(!warnings(&p).contains("casi/"), "{}", warnings(&p));
    // Declared by another feature of the domain: no warning either.
    p.write("casi/applepay.casi", "| caso |\n| 1 |\n");
    assert!(warnings(&p).contains("casi/applepay.casi"));
    p.second_feature("casi/applepay.casi");
    assert!(
        !warnings(&p).contains("casi/applepay.casi"),
        "{}",
        warnings(&p)
    );

    // Invalid roots block Phase 0.
    for roots in [
        json!(["../outside"]),
        json!(["missing"]),
        json!(["casi", "casi"]),
    ] {
        p.save(
            ".dfd/domains/checkout/lifecycle.json",
            &policy(roots.clone()),
        );
        assert_eq!(
            p.run(&["setup", "--domain", "checkout"], 2)["gate"],
            "blocked",
            "{roots}"
        );
    }
}

#[test]
fn default_language_is_english_without_preference() {
    // Outside a project, help is English by default.
    let help = Command::new(env!("CARGO_BIN_EXE_dfd"))
        .env_clear()
        .env("PATH", "/dfd-no-external-tools")
        .arg("--help")
        .output()
        .unwrap();
    assert!(help.status.success());
    let help = String::from_utf8(help.stdout).unwrap();
    assert!(help.contains("adoption, risk and review"));
    assert!(!help.contains("Inizializza"));

    // init without --lang installs English resources and saves the preference.
    let p = Project::new();
    let first = p.run(&["init", "--harness", "codex", "--domain", "checkout"], 0);
    assert!(first["next"].as_str().unwrap().contains("Phase 0"));
    assert_eq!(p.read(".dfd/language.json")["language"], "en");
    let skill = fs::read_to_string(p.path(".agents/skills/dfd-init/SKILL.md")).unwrap();
    assert!(skill.contains("# Adopting DFD"));

    // A project without language.json answers in English and writes nothing.
    fs::remove_file(p.path(".dfd/language.json")).unwrap();
    let installed = fs::read(p.path(".agents/skills/dfd-init/SKILL.md")).unwrap();
    let blocked = p.run(&["setup", "--domain", "checkout"], 2);
    assert!(blocked["errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s.as_str().unwrap().starts_with("Phase 0:")));
    assert!(!p.path(".dfd/language.json").exists());
    assert_eq!(
        fs::read(p.path(".agents/skills/dfd-init/SKILL.md")).unwrap(),
        installed
    );

    // An explicit Italian choice is preserved.
    p.run(&["--lang", "it", "language", "it"], 0);
    let italian = p.run(&["setup", "--domain", "checkout"], 2);
    assert!(italian["errors"]
        .as_array()
        .unwrap()
        .iter()
        .any(|s| s.as_str().unwrap().starts_with("Fase 0:")));
}

#[test]
fn installed_bundles_follow_english_primary_layout() {
    let source = |relative: &str| {
        let body =
            fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join(relative))
                .unwrap();
        // Same rule as build.rs: drop the navigation line and the blank line after it.
        let mut result = String::new();
        let mut skip_blank = false;
        for line in body.lines() {
            if line.starts_with("<!-- dfd-language -->") {
                skip_blank = true;
                continue;
            }
            if skip_blank && line.is_empty() {
                skip_blank = false;
                continue;
            }
            skip_blank = false;
            result.push_str(line);
            result.push('\n');
        }
        result
    };
    for (language, prefix) in [("en", ""), ("it", "it/")] {
        let p = Project::new();
        p.run(
            &[
                "--lang",
                language,
                "init",
                "--harness",
                "codex",
                "--domain",
                "checkout",
            ],
            0,
        );
        for (installed, relative) in [
            (".dfd/kit/fondamenta.md", "fondamenta.md"),
            (
                ".dfd/kit/templates/specifica_feature.md",
                "templates/specifica_feature.md",
            ),
            (
                ".agents/skills/dfd-init/SKILL.md",
                "skills/dfd-init/SKILL.md",
            ),
        ] {
            assert_eq!(
                fs::read_to_string(p.path(installed)).unwrap(),
                source(&format!("{prefix}{relative}")),
                "{language}: {installed}"
            );
        }
    }
}

#[test]
fn kit_resources_adopt_unforeseen_states_revision() {
    let cases = [
        (
            "en",
            [
                (".dfd/kit/fondamenta.md", "unforeseen states"),
                (
                    ".dfd/kit/processo-e2e.md",
                    "Criteria that emerge during development",
                ),
                (
                    ".dfd/kit/templates/dod-estesa.md",
                    "### 3.4 Unforeseen states",
                ),
                (
                    ".dfd/kit/templates/dod-estesa.md",
                    "## 6. Change-type constraints",
                ),
                (
                    ".dfd/kit/templates/review_design.md",
                    "### 1.6 Specification quality",
                ),
                (
                    ".dfd/kit/templates/review_design_light.md",
                    "### 1.5 Specification quality",
                ),
                (
                    ".dfd/kit/templates/configurazione_rollout.md",
                    "Where the version must be in use",
                ),
                (
                    ".dfd/kit/templates/cambiamento_rapido.md",
                    "Requester's words, verbatim",
                ),
                (
                    ".dfd/domains/checkout/templates/specifica_feature.md",
                    "Unforeseen states",
                ),
                (
                    ".dfd/domains/checkout/templates/specifica_feature.md",
                    "Requester's words",
                ),
            ],
        ),
        (
            "it",
            [
                (".dfd/kit/fondamenta.md", "stati non previsti"),
                (
                    ".dfd/kit/processo-e2e.md",
                    "Criteri emersi durante lo sviluppo",
                ),
                (
                    ".dfd/kit/templates/dod-estesa.md",
                    "### 3.4 Stati non previsti",
                ),
                (
                    ".dfd/kit/templates/dod-estesa.md",
                    "## 6. Vincoli per tipo di cambiamento",
                ),
                (
                    ".dfd/kit/templates/review_design.md",
                    "### 1.6 Qualità della specifica",
                ),
                (
                    ".dfd/kit/templates/review_design_light.md",
                    "### 1.5 Qualità della specifica",
                ),
                (
                    ".dfd/kit/templates/configurazione_rollout.md",
                    "Dove la versione deve essere in uso",
                ),
                (
                    ".dfd/kit/templates/cambiamento_rapido.md",
                    "Parole del richiedente, alla lettera",
                ),
                (
                    ".dfd/domains/checkout/templates/specifica_feature.md",
                    "Stati e casi non previsti",
                ),
                (
                    ".dfd/domains/checkout/templates/specifica_feature.md",
                    "Parole del richiedente",
                ),
            ],
        ),
    ];
    for (language, expected) in cases {
        let p = Project::new();
        p.run(
            &[
                "--lang",
                language,
                "init",
                "--harness",
                "codex",
                "--domain",
                "checkout",
            ],
            0,
        );
        for (file, text) in expected {
            assert!(
                fs::read_to_string(p.path(file)).unwrap().contains(text),
                "{language}: {file} lacks {text:?}"
            );
        }
    }
}

#[test]
fn skills_guide_pilot_gaps_of_wave_three() {
    // Feature 015: G5 (suite/CI scripts before the design review), G10 (no-go before
    // code), G8 (Phase 0 confirmation) and G4 (tasks without red) in every adapter.
    let cases = [
        (
            "en",
            [
                ("dfd-setup", "--stage setup"),
                ("dfd-specify", "before the design review"),
                ("dfd-plan", "regression_justification"),
                ("dfd-implement", "before writing code"),
                ("dfd-verify", "Tasks without red"),
                ("dfd-review-design", "regression false"),
            ],
        ),
        (
            "it",
            [
                ("dfd-setup", "--stage setup"),
                ("dfd-specify", "prima della review di design"),
                ("dfd-plan", "regression_justification"),
                ("dfd-implement", "prima di scrivere codice"),
                ("dfd-verify", "Task senza red"),
                ("dfd-review-design", "regression false"),
            ],
        ),
    ];
    for (adapter, directory) in [
        ("codex", ".agents/skills"),
        ("claude-code", ".claude/skills"),
        ("opencode", ".opencode/skills"),
        ("copilot", ".github/skills"),
    ] {
        for (language, expected) in &cases {
            let p = Project::new();
            p.run(
                &[
                    "--lang",
                    language,
                    "init",
                    "--harness",
                    adapter,
                    "--domain",
                    "checkout",
                ],
                0,
            );
            for (skill, text) in expected {
                let body =
                    fs::read_to_string(p.path(&format!("{directory}/{skill}/SKILL.md"))).unwrap();
                assert!(body.contains(text), "{adapter} {language} {skill}: {text}");
            }
        }
    }
}

#[test]
fn skills_guide_unforeseen_states_and_added_criteria() {
    let cases = [
        (
            "en",
            [
                ("dfd-specify", "requester's words verbatim"),
                ("dfd-specify", "unforeseen states"),
                ("dfd-specify", "change-type constraints"),
                ("dfd-implement", "no criterion or scenario justifies"),
                ("dfd-review-design", "against the requester's words"),
                ("dfd-verify", "no criterion or scenario justifies"),
            ],
        ),
        (
            "it",
            [
                ("dfd-specify", "parole del richiedente alla lettera"),
                ("dfd-specify", "stati non previsti"),
                ("dfd-specify", "vincoli per tipo di cambiamento"),
                ("dfd-implement", "nessun criterio o scenario giustifica"),
                ("dfd-review-design", "con le parole del richiedente"),
                ("dfd-verify", "nessun criterio o scenario giustifica"),
            ],
        ),
    ];
    for (adapter, directory) in [
        ("codex", ".agents/skills"),
        ("claude-code", ".claude/skills"),
    ] {
        for (language, expected) in &cases {
            let p = Project::new();
            p.run(
                &[
                    "--lang",
                    language,
                    "init",
                    "--harness",
                    adapter,
                    "--domain",
                    "checkout",
                ],
                0,
            );
            for (skill, text) in expected {
                let body =
                    fs::read_to_string(p.path(&format!("{directory}/{skill}/SKILL.md"))).unwrap();
                assert!(
                    body.contains(text),
                    "{adapter}/{language}: {skill} lacks {text:?}"
                );
            }
        }
    }
}

fn confirm_policy(p: &Project, policy: Value) -> Value {
    p.save(".dfd/domains/checkout/autonomy.json", &policy);
    p.run(
        &[
            "decide",
            "--stage",
            "autonomy",
            "--domain",
            "checkout",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Policy di autonomia confermata",
            "--human-confirmed",
        ],
        0,
    )
}

fn confirm_autonomy(p: &Project, agent: &str) -> Value {
    confirm_policy(
        p,
        json!({"schema_version":1,"mode":"autonomous","agent":agent}),
    )
}

#[test]
fn autonomy_policy_confirmation_and_downgrade() {
    let p = Project::new();
    p.ready();
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["autonomy"]["mode"],
        "interactive"
    );
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"autonomous","agent":"claude-code"}),
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["autonomy"]["declared"], "autonomous");
    assert_eq!(status["autonomy"]["mode"], "supervised");
    assert_eq!(status["autonomy"]["confirmed"], false);
    let confirmed = confirm_autonomy(&p, "claude-code");
    assert_eq!(confirmed["confirmed"], true);
    assert_eq!(
        p.run(&["status", "001-paypal"], 0)["autonomy"]["mode"],
        "autonomous"
    );
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"autonomous","agent":"another-agent"}),
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["autonomy"]["mode"], "supervised");
    assert_eq!(status["autonomy"]["stale"], true);
    assert_eq!(status["autonomy"]["confirmed"], false);
}

#[test]
fn autonomy_invalid_policy_fails_closed() {
    let p = Project::new();
    p.ready();
    p.write(
        ".dfd/domains/checkout/autonomy.json",
        "{\"schema_version\":1,\"mode\":\"autonomous\"}",
    );
    p.run(&["status", "001-paypal"], 1);
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["autonomy"]}),
    );
    p.run(&["status", "001-paypal"], 1);
    p.write(".dfd/domains/checkout/autonomy.json", "{not json");
    p.run(&["status", "001-paypal"], 1);
}

#[test]
fn queue_appends_dedupes_and_answers() {
    let p = Project::new();
    p.ready();
    let first = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Quale provider usare?",
            "--option",
            "Provider A",
            "--option",
            "Provider B",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    );
    let item = first["item"]["id"].as_str().unwrap().to_string();
    assert_eq!(first["duplicated"], false);
    assert!(first["item"]["answer_command"]
        .as_str()
        .unwrap()
        .contains("--choice 1"));
    let duplicate = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Quale provider usare?",
            "--option",
            "Provider A",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    );
    assert_eq!(duplicate["duplicated"], true);
    assert_eq!(duplicate["item"]["id"], item);
    let inbox = p.run(&["inbox", "001-paypal"], 2);
    assert_eq!(inbox["blocking"], true);
    assert_eq!(inbox["items"].as_array().unwrap().len(), 1);
    let answered = p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "2",
            "--human-confirmed",
        ],
        0,
    );
    assert_eq!(answered["item"]["answer"], "Provider B");
    assert_eq!(answered["item"]["answered_by"], "human");
    assert_eq!(p.run(&["inbox", "001-paypal"], 0)["items"], json!([]));
    p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "1",
            "--human-confirmed",
        ],
        1,
    );
    p.run(
        &[
            "answer",
            "001-paypal",
            "item-99",
            "--choice",
            "1",
            "--human-confirmed",
        ],
        1,
    );
    p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "9",
            "--human-confirmed",
        ],
        1,
    );
}

#[test]
fn awaiting_answer_blocks_design_until_answered() {
    let p = Project::new();
    p.ready();
    let item = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Provider da usare?",
            "--option",
            "A",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    )["item"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "awaiting-answer");
    assert_eq!(status["next"], "dfd-answer");
    assert_eq!(status["awaiting"]["id"], item);
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Tentativo prima della risposta",
            "--human-confirmed",
        ],
        1,
    );
    p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "1",
            "--human-confirmed",
        ],
        0,
    );
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn agent_decisions_require_confirmed_policy_and_are_marked() {
    let p = Project::new();
    p.ready();
    confirm_autonomy(&p, "claude-code");
    let output = p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design approvato dall'agente",
            "--rationale",
            "Test e guardrail verificati",
            "--actor",
            "agent",
        ],
        0,
    );
    assert_eq!(output["gate"], "approved");
    let status = p.run(&["status", "001-paypal"], 0);
    let decision = status["decisions"].as_array().unwrap().last().unwrap();
    assert_eq!(decision["actor"], "agent");
    assert_eq!(decision["reviewer"], "claude-code");
    assert!(decision["autonomy_fingerprint"].is_string());
    assert_eq!(decision["rationale"], "Test e guardrail verificati");
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"autonomous","agent":"claude-code","escalate":[{"dimension":"security","level":"high"}]}),
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["gate"], "stale-review");
    assert_eq!(status["autonomy_stale"], true);
}

#[test]
fn agent_decision_rejections_are_explicit() {
    let p = Project::new();
    p.ready();
    let agent = |p: &Project| {
        p.run(
            &[
                "decide",
                "001-paypal",
                "--decision",
                "approved",
                "--role",
                "tech-lead",
                "--note",
                "Design",
                "--rationale",
                "Verificato",
                "--actor",
                "agent",
            ],
            1,
        )
    };
    // No policy.
    agent(&p);
    // Supervised policy.
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"supervised","agent":"bot"}),
    );
    agent(&p);
    // Autonomous but unconfirmed.
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"autonomous","agent":"bot"}),
    );
    agent(&p);
    // Delegated stage excludes design.
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["release"]}),
    );
    agent(&p);
    // Escalation on the current risk.
    let mut risk = p.read(".dfd/features/001-paypal/risk.json");
    risk["dimensions"]["security"]["level"] = json!("high");
    p.save(".dfd/features/001-paypal/risk.json", &risk);
    p.run(&["assess", "001-paypal"], 0);
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","escalate":[{"dimension":"security","level":"high"}]}),
    );
    agent(&p);
    // Agent and human confirmation together.
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design",
            "--rationale",
            "Verificato",
            "--actor",
            "agent",
            "--human-confirmed",
        ],
        2,
    );
    // The autonomy stage is never delegable.
    p.run(
        &[
            "decide",
            "--stage",
            "autonomy",
            "--domain",
            "checkout",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Autonomia",
            "--reviewer",
            "bot",
            "--rationale",
            "Autoconcessa",
            "--actor",
            "agent",
        ],
        1,
    );
}

#[test]
fn agent_answers_and_links_queue_items() {
    let p = Project::new();
    p.ready();
    confirm_autonomy(&p, "bot");
    let item = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Provider da usare?",
            "--option",
            "A",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    )["item"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let answered = p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "1",
            "--actor",
            "agent",
            "--rationale",
            "Scelta coerente con i guardrail",
        ],
        0,
    );
    assert_eq!(answered["item"]["answered_by"], "agent");
    let output = p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design approvato",
            "--rationale",
            "Guardrail e test verificati",
            "--actor",
            "agent",
            "--inbox",
            &item,
        ],
        0,
    );
    assert_eq!(output["gate"], "approved");
    let decision = p.run(&["status", "001-paypal"], 0)["decisions"]
        .as_array()
        .unwrap()
        .last()
        .unwrap()
        .clone();
    assert_eq!(decision["inbox_refs"], json!([item]));

    let p = Project::new();
    p.ready();
    confirm_autonomy(&p, "bot");
    let item = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Provider da usare?",
            "--option",
            "A",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    )["item"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "1",
            "--human-confirmed",
        ],
        0,
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design approvato",
            "--rationale",
            "Verificato",
            "--actor",
            "agent",
            "--inbox",
            &item,
        ],
        1,
    );
}

#[test]
fn pending_ratification_appears_and_human_decision_closes_it() {
    let p = Project::new();
    p.ready();
    confirm_autonomy(&p, "bot");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design approvato dall'agente",
            "--rationale",
            "Verificato",
            "--actor",
            "agent",
        ],
        0,
    );
    let pending = p.run(&["status", "001-paypal"], 0)["pending_ratification"].clone();
    assert_eq!(pending.as_array().unwrap().len(), 1);
    assert_eq!(pending[0]["stage"], "design");
    assert_eq!(pending[0]["actor"], "agent");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Ratifica umana",
            "--human-confirmed",
        ],
        0,
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["pending_ratification"], json!([]));
    assert_eq!(status["decisions"].as_array().unwrap().len(), 2);
    assert_eq!(status["decisions"][1]["actor"], Value::Null);
}

#[test]
fn release_queue_blocks_release_until_answered() {
    let p = Project::new();
    p.pre_release_ready();
    let item = p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Finestra di rilascio?",
            "--option",
            "Oggi",
            "--blocking",
            "--stage",
            "release",
        ],
        0,
    )["item"]["id"]
        .as_str()
        .unwrap()
        .to_string();
    let review = p.run(&["review-release", "001-paypal"], 0);
    assert_eq!(review["release"]["gate"], "awaiting-answer");
    assert_eq!(review["release"]["next"], "dfd-answer");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Release",
            "--human-confirmed",
        ],
        1,
    );
    p.run(
        &[
            "answer",
            "001-paypal",
            &item,
            "--choice",
            "1",
            "--human-confirmed",
        ],
        0,
    );
    p.approve_release();
}

#[test]
fn review_reports_mark_the_decision_actor() {
    let p = Project::new();
    p.ready();
    confirm_autonomy(&p, "bot");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Design approvato dall'agente",
            "--rationale",
            "Verificato",
            "--actor",
            "agent",
        ],
        0,
    );
    p.run(&["review-design", "001-paypal"], 0);
    let report = fs::read_to_string(p.path(".dfd/features/001-paypal/design-review.md")).unwrap();
    assert!(report.contains("agent (bot)"), "{report}");
}

#[test]
fn agent_can_approve_release_with_a_confirmed_policy() {
    let p = Project::new();
    p.pre_release_ready();
    confirm_autonomy(&p, "bot");
    let output = p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Release approvata dall'agente",
            "--rationale",
            "Rollout e soglie verificati",
            "--actor",
            "agent",
        ],
        0,
    );
    assert_eq!(output["release"]["gate"], "approved");
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["release"]["gate"], "approved");
    let pending = status["pending_ratification"].as_array().unwrap();
    assert!(pending.iter().any(|item| item["stage"] == "release"));
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "changes-requested",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Revoca umana della release",
            "--human-confirmed",
        ],
        0,
    );
    let status = p.run(&["status", "001-paypal"], 0);
    assert_eq!(status["release"]["gate"], "changes-requested");
}

#[test]
fn independent_review_rejects_an_agent_release_decision() {
    let p = Project::new();
    p.pre_release_ready();
    p.save(
        ".dfd/domains/checkout/team.json",
        &json!({"schema_version":1,"independent_review":true,"integrated_checks_required":false}),
    );
    p.run(
        &[
            "context",
            "001-paypal",
            "--owner",
            "Alice",
            "--branch",
            "feature/a",
            "--revision",
            "integrated-1",
            "--pull-request",
            "pr-1",
        ],
        0,
    );
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "Bob",
            "--role",
            "reviewer",
            "--note",
            "Review PR corrente",
            "--human-confirmed",
            "--file",
            "src/checkout.rs",
            "--file",
            "tests/checkout.rs",
        ],
        0,
    );
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    confirm_autonomy(&p, "bot");
    let stderr = p.run_error(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--role",
            "tech-lead",
            "--note",
            "Release approvata dall'agente",
            "--rationale",
            "Rollout verificato",
            "--actor",
            "agent",
        ],
        1,
    );
    assert!(stderr.contains("independent review"), "{stderr}");
}

#[test]
fn agent_phase_zero_confirmation_goes_stale_with_the_policy() {
    // Feature 016, task-15: a Phase 0 confirmed by the agent stayed ready after the
    // policy was downgraded, unlike design and release decisions.
    let p = Project::new();
    p.ready_unconfirmed();
    confirm_autonomy(&p, "claude-code");
    let decide = |extra: &[&str]| {
        let mut args = vec!["decide", "--stage", "setup", "--domain", "checkout"];
        args.extend(["--decision", "approved", "--reviewer", "TL", "--role"]);
        args.extend(["tech-lead", "--note", "Fase 0 rivista"]);
        args.extend(extra);
        p.run(&args, 0)
    };
    decide(&["--actor", "agent", "--rationale", "DoD e guardrail letti"]);
    assert_eq!(
        p.run(&["setup", "--domain", "checkout"], 0)["gate"],
        "ready"
    );
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"supervised","agent":"claude-code"}),
    );
    let setup = p.run(&["setup", "--domain", "checkout"], 0);
    assert_eq!(setup["gate"], "stale-review", "{setup}");
    p.run(&["review-design", "001-paypal"], 2);
    // A human confirmation stays valid when only the policy changes.
    decide(&["--human-confirmed"]);
    p.save(
        ".dfd/domains/checkout/autonomy.json",
        &json!({"schema_version":1,"mode":"interactive"}),
    );
    assert_eq!(
        p.run(&["setup", "--domain", "checkout"], 0)["gate"],
        "ready"
    );
    // A malformed queue is named in the error and left untouched.
    p.write(".dfd/features/001-paypal/inbox.json", "{bad");
    let error = p.run_error(
        &["ask", "001-paypal", "--text", "Dubbio", "--stage", "design"],
        1,
    );
    assert!(
        error.contains(".dfd/features/001-paypal/inbox.json"),
        "{error}"
    );
    assert_eq!(
        fs::read_to_string(p.path(".dfd/features/001-paypal/inbox.json")).unwrap(),
        "{bad"
    );
}

#[test]
fn agent_release_is_declared_at_the_top_of_the_report() {
    // Feature 016, task-16: the headless pilot approved a release with conditions as
    // the agent and the report did not declare it at the top.
    let p = Project::new();
    p.pre_release_ready();
    confirm_autonomy(&p, "bot");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved-with-conditions",
            "--role",
            "tech-lead",
            "--note",
            "Release approvata dall'agente",
            "--rationale",
            "Rollout verificato",
            "--condition",
            "Controllare i log dopo il rilascio|TL|post-release",
            "--actor",
            "agent",
        ],
        0,
    );
    let report =
        || fs::read_to_string(p.path(".dfd/features/001-paypal/release-review.md")).unwrap();
    let text = report();
    let declaration = text
        .find("Release approved by the agent bot (approved-with-conditions): pending human ratification.")
        .unwrap_or_else(|| panic!("{text}"));
    let design = text
        .find("## Design decisions")
        .unwrap_or_else(|| panic!("{text}"));
    let release = text
        .find("## Release decisions")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(declaration < design && design < release, "{text}");
    p.run(
        &[
            "decide",
            "001-paypal",
            "--stage",
            "release",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Ratifica umana",
            "--human-confirmed",
        ],
        0,
    );
    assert!(
        !report().contains("Release approved by the agent"),
        "{}",
        report()
    );
}

#[test]
fn ratifying_the_agent_design_keeps_the_release_preparation() {
    // Feature 016, task-17: in the headless pilot a human ratification of the agent
    // design, identical to it, made the rollout stale and blocked the release.
    let p = Project::new();
    p.pre_release_ready();
    confirm_autonomy(&p, "bot");
    let decide = |extra: &[&str]| {
        let mut args = vec!["decide", "001-paypal", "--decision"];
        args.extend(extra);
        args.extend(["--role", "tech-lead"]);
        p.run(&args, 0)
    };
    decide(&[
        "approved",
        "--note",
        "Design rivisto dall'agente",
        "--rationale",
        "Controlli verdi",
        "--actor",
        "agent",
    ]);
    p.run(&["pre-release", "001-paypal", "--refresh"], 0);
    assert_eq!(
        p.run(&["review-release", "001-paypal"], 0)["release"]["gate"],
        "awaiting-human-review"
    );
    decide(&[
        "approved",
        "--reviewer",
        "TL",
        "--note",
        "Ratifica",
        "--human-confirmed",
    ]);
    let release = p.run(&["review-release", "001-paypal"], 0)["release"].clone();
    assert_eq!(release["gate"], "awaiting-human-review", "{release}");
    // A different human decision still invalidates the preparation.
    decide(&[
        "approved-with-conditions",
        "--reviewer",
        "TL",
        "--note",
        "Con condizioni",
        "--condition",
        "Rivedere i log|TL|rollout",
        "--human-confirmed",
    ]);
    let release = p.run(&["review-release", "001-paypal"], 2)["release"].clone();
    assert_eq!(release["gate"], "blocked", "{release}");
}

#[test]
fn product_owner_role_is_recorded_in_decisions() {
    // Feature 017, A4: the epic approver is usually a product owner.
    let p = Project::new();
    p.ready();
    p.run(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "PO",
            "--role",
            "product-owner",
            "--note",
            "Review del product owner",
            "--human-confirmed",
        ],
        0,
    );
    let state = p.read(".dfd/features/001-paypal/state.json");
    assert_eq!(state["decisions"][0]["role"], "product-owner");
}

fn epic_decision(p: &Project, id: &str, reviewer: &str, verdict: &str, expected: i32) -> Value {
    p.run(
        &[
            "decide",
            id,
            "--stage",
            "epic",
            "--decision",
            verdict,
            "--reviewer",
            reviewer,
            "--role",
            "product-owner",
            "--note",
            "Epic rivista",
            "--human-confirmed",
        ],
        expected,
    )
}

#[test]
fn human_epic_decision_is_recorded_without_touching_the_design() {
    // Feature 017, task-2 (G1): the epic approval is a recorded decision.
    let p = Project::new();
    p.ready();
    let design = fs::read(p.path(".dfd/features/001-paypal/design.json")).unwrap();
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    let history = p.read(".dfd/features/001-paypal/epic-decisions.json");
    let decision = &history["decisions"][0];
    assert_eq!(decision["reviewer"], "PM");
    assert_eq!(decision["role"], "product-owner");
    assert!(
        decision.get("actor").is_none_or(Value::is_null),
        "{decision}"
    );
    assert_eq!(decision["fingerprint"].as_str().unwrap().len(), 64);
    assert_eq!(
        fs::read(p.path(".dfd/features/001-paypal/design.json")).unwrap(),
        design
    );
    let args = |reviewer: &'static str, extra: &'static [&'static str]| {
        let mut args = vec![
            "decide",
            "001-paypal",
            "--stage",
            "epic",
            "--decision",
            "approved",
            "--reviewer",
            reviewer,
            "--role",
            "product-owner",
            "--note",
            "Epic rivista",
            "--human-confirmed",
        ];
        args.extend_from_slice(extra);
        args
    };
    let error = p.run_error(&args("Altro", &[]), 1);
    assert!(error.contains("approved_by"), "{error}");
    let error = p.run_error(
        &[
            "decide",
            "--stage",
            "epic",
            "--domain",
            "checkout",
            "--decision",
            "approved",
            "--reviewer",
            "PM",
            "--role",
            "product-owner",
            "--note",
            "Epic",
            "--human-confirmed",
        ],
        1,
    );
    assert!(error.contains("--stage epic"), "{error}");
    let error = p.run_error(&args("PM", &["--file", "src/lib.rs"]), 1);
    assert!(error.contains("--file"), "{error}");
    p.run(
        &[
            "ask",
            "001-paypal",
            "--text",
            "Quale ticket?",
            "--blocking",
            "--stage",
            "design",
        ],
        0,
    );
    let error = p.run_error(&args("PM", &[]), 1);
    assert!(error.contains("dfd answer"), "{error}");
    epic_decision(&p, "001-paypal", "PM", "changes-requested", 0);
    p.write(".dfd/features/001-paypal/epic-decisions.json", "{");
    let error = p.run_error(&args("PM", &[]), 1);
    assert!(error.contains("epic-decisions.json"), "{error}");
}

#[test]
fn epic_stage_does_not_apply_to_quick_records() {
    let p = Project::new();
    p.quick_ready("behavior-fix");
    let error = p.run_error(
        &[
            "decide",
            "fix-message",
            "--stage",
            "epic",
            "--decision",
            "approved",
            "--reviewer",
            "PM",
            "--role",
            "product-owner",
            "--note",
            "Epic",
            "--human-confirmed",
        ],
        1,
    );
    assert!(error.contains("epic"), "{error}");
}

impl Project {
    /// Feature created by this version (no --legacy-review): the epic needs a recorded
    /// decision (feature 017, A2).
    fn ready_with_epic_gate(&self) {
        self.ready();
        fs::remove_dir_all(self.path(".dfd/features/001-paypal")).unwrap();
        self.run(
            &[
                "feature",
                "001-paypal",
                "--domain",
                "checkout",
                "--title",
                "PayPal",
                "--scope",
                "Nuovo pagamento",
            ],
            0,
        );
        self.risk("001-paypal");
        self.run(&["specify", "001-paypal"], 0);
        self.write(".dfd/features/001-paypal/spec.md", "# PayPal\nObiettivo: pagare con PayPal.\nOBS-01: contatore errori verificato con test di integrazione.\n");
        self.save(".dfd/features/001-paypal/design.json", &json!({
            "schema_version":1,"owner":"checkout-team","objective":"Pagare con PayPal",
            "business_metrics":["Tasso di completamento checkout"],
            "epic":{"reference":"ticket-123","approved_by":"PM","approved_at":Utc::now().to_rfc3339()},
            "criteria":[{"id":"OBS-01","applicability":"applicable","implementation":"Contatore errori","verification":"Test di integrazione","tests":["checkout_errors"]}],
            "test_plan":"Test del nuovo flusso", "guardrails":"Usare il provider esistente","open_questions":[]
        }));
    }
}

fn review_errors(p: &Project) -> String {
    p.run(&["review-design", "001-paypal"], 2)["errors"].to_string()
}

#[test]
fn new_features_need_a_current_epic_decision() {
    // Feature 017, task-3 (G1): approved_by alone no longer passes the design gate.
    let p = Project::new();
    p.ready_with_epic_gate();
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["epic_decision"],
        true
    );
    let errors = review_errors(&p);
    assert!(
        errors.contains("dfd decide 001-paypal --stage epic"),
        "{errors}"
    );
    let error = p.run_error(
        &[
            "decide",
            "001-paypal",
            "--decision",
            "approved",
            "--reviewer",
            "TL",
            "--role",
            "tech-lead",
            "--note",
            "Review",
            "--human-confirmed",
        ],
        1,
    );
    assert!(error.contains("--stage epic"), "{error}");
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
    epic_decision(&p, "001-paypal", "PM", "changes-requested", 0);
    let errors = review_errors(&p);
    assert!(errors.contains("changes-requested"), "{errors}");
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["epic"]["reference"] = json!("ticket-456");
    p.save(".dfd/features/001-paypal/design.json", &design);
    let errors = review_errors(&p);
    assert!(errors.contains("changed after"), "{errors}");
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

#[test]
fn legacy_features_keep_the_epic_text_check() {
    let p = Project::new();
    p.ready();
    let state = p.read(".dfd/features/001-paypal/state.json");
    assert!(state.get("epic_decision").is_none(), "{state}");
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
}

fn agent_epic(p: &Project, expected: i32) -> String {
    let args = [
        "decide",
        "001-paypal",
        "--stage",
        "epic",
        "--decision",
        "approved",
        "--role",
        "product-owner",
        "--note",
        "Epic approvata dall'agente",
        "--rationale",
        "Richiesta esplicita del responsabile nella sessione",
        "--actor",
        "agent",
    ];
    if expected == 0 {
        p.run(&args, 0);
        String::new()
    } else {
        p.run_error(&args, expected)
    }
}

fn set_epic_approver(p: &Project, name: &str) {
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["epic"]["approved_by"] = json!(name);
    p.save(".dfd/features/001-paypal/design.json", &design);
}

#[test]
fn agent_epic_decision_is_delegated_marked_and_ratifiable() {
    // Feature 017, task-4 (G1, A3): the agent approves the epic only when the policy
    // delegates the epic stage, and the decision stays marked until a human ratifies it.
    let p = Project::new();
    p.ready_with_epic_gate();
    set_epic_approver(&p, "bot");
    let error = agent_epic(&p, 1);
    assert!(error.contains("not confirmed and autonomous"), "{error}");
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["design","release"]}),
    );
    let error = agent_epic(&p, 1);
    assert!(error.contains("Stage epic is not delegated"), "{error}");
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","escalate":[{"dimension":"security","level":"low"}]}),
    );
    let error = agent_epic(&p, 1);
    assert!(error.contains("Escalation security"), "{error}");
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["epic","design"]}),
    );
    agent_epic(&p, 0);
    let decision = &p.read(".dfd/features/001-paypal/epic-decisions.json")["decisions"][0];
    assert_eq!(decision["actor"], "agent");
    assert_eq!(decision["reviewer"], "bot");
    assert!(decision["autonomy_fingerprint"].is_string(), "{decision}");
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
    let report =
        || fs::read_to_string(p.path(".dfd/features/001-paypal/design-review.md")).unwrap();
    let text = report();
    let banner = text
        .find("Epic approved by the agent bot (approved): pending human ratification.")
        .unwrap_or_else(|| panic!("{text}"));
    let checks = text
        .find("## Structural checks")
        .unwrap_or_else(|| panic!("{text}"));
    let section = text
        .find("## Epic decisions")
        .unwrap_or_else(|| panic!("{text}"));
    assert!(banner < checks && checks < section, "{text}");
    let pending = p.run(&["status", "001-paypal"], 0)["pending_ratification"].clone();
    assert!(
        pending
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["stage"] == "epic"),
        "{pending}"
    );
    // A changed policy makes the agent's epic decision stale.
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["epic"]}),
    );
    let errors = review_errors(&p);
    assert!(errors.contains("autonomy policy changed"), "{errors}");
    confirm_policy(
        &p,
        json!({"schema_version":1,"mode":"autonomous","agent":"bot","stages":["epic","design"]}),
    );
    p.run(&["review-design", "001-paypal"], 0);
    // Human ratification keeps the epic text: the reviewer may differ from approved_by.
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    assert!(
        !report().contains("Epic approved by the agent"),
        "{}",
        report()
    );
    let pending = p.run(&["status", "001-paypal"], 0)["pending_ratification"].clone();
    assert!(
        !pending
            .as_array()
            .unwrap()
            .iter()
            .any(|d| d["stage"] == "epic"),
        "{pending}"
    );
    // Revocation blocks the design gate.
    epic_decision(&p, "001-paypal", "PM", "changes-requested", 0);
    let errors = review_errors(&p);
    assert!(errors.contains("changes-requested"), "{errors}");
}

#[test]
fn communications_cannot_be_the_queue_or_the_agent() {
    // Feature 017, task-5 (G2, A5): the pilot recorded a queue item and its own
    // conversation as communications to support and stakeholders.
    let p = Project::new();
    p.pre_release_ready();
    let original = p.read(".dfd/features/001-paypal/rollout.json");
    let review = |owner: &str, reference: &str, expected: i32| {
        let mut rollout = original.clone();
        rollout["communications"][0]["owner"] = json!(owner);
        rollout["communications"][0]["reference"] = json!(reference);
        p.save(".dfd/features/001-paypal/rollout.json", &rollout);
        p.run(&["review-release", "001-paypal"], expected)
            .to_string()
    };
    let output = review("PM", ".dfd/features/001-paypal/inbox.json (item-2)", 2);
    assert!(
        output.contains("The DFD queue is not a channel"),
        "{output}"
    );
    // Without an agent policy an owner name is just a name.
    review("bot", "ticket-communication-123", 0);
    confirm_autonomy(&p, "bot");
    let output = review(" Bot ", "ticket-communication-123", 2);
    assert!(
        output.contains("The agent does not communicate"),
        "{output}"
    );
    review("PM", "ticket-communication-123", 0);
}

#[test]
fn skills_describe_epic_decisions_and_real_communications() {
    // Feature 017, task-6 (G1-G3): the installed skills carry the new rules in both languages.
    for (lang, epic, queue, communication) in [
        (
            "en",
            "--stage epic",
            "do not open queue items only to answer them yourself",
            "never cite the queue or yourself",
        ),
        (
            "it",
            "--stage epic",
            "non aprire voci in coda solo per risponderti da solo",
            "mai citare la coda o te stesso",
        ),
    ] {
        let p = Project::new();
        p.run(
            &[
                "--lang",
                lang,
                "init",
                "--harness",
                "codex",
                "--domain",
                "checkout",
            ],
            0,
        );
        let skill = |name: &str| {
            fs::read_to_string(p.path(&format!(".agents/skills/{name}/SKILL.md"))).unwrap()
        };
        for name in ["dfd-specify", "dfd-review-design", "dfd-auto"] {
            assert!(skill(name).contains(epic), "{lang} {name}");
        }
        assert!(skill("dfd-auto").contains(queue), "{lang}");
        for name in ["dfd-auto", "dfd-pre-release"] {
            assert!(skill(name).contains(communication), "{lang} {name}");
        }
    }
}

// Feature 018: criterion → test → evidence coverage.

/// Warnings other than the feature 018 summary of legacy criteria without tests.
fn without_coverage_summary(warnings: &Value) -> Vec<Value> {
    warnings
        .as_array()
        .unwrap()
        .iter()
        .filter(|warning| {
            !warning
                .as_str()
                .unwrap_or_default()
                .starts_with("Applicable criteria without declared tests")
        })
        .cloned()
        .collect()
}

fn declare_tests(p: &Project, tests: Value) {
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["tests"] = tests;
    p.save(".dfd/features/001-paypal/design.json", &design);
}

#[test]
fn design_tests_are_validated_and_bound_to_the_criterion_fingerprint() {
    // Feature 018, task-1: the tests field of the design contract.
    let p = Project::new();
    p.ready_with_epic_gate();
    assert_eq!(
        p.read(".dfd/features/001-paypal/state.json")["criterion_tests"],
        true
    );
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    declare_tests(&p, json!(["checkout_errors", "checkout_errors"]));
    let errors = review_errors(&p);
    assert!(
        errors.contains("empty or duplicate test identifier: “checkout_errors”"),
        "{errors}"
    );
    declare_tests(&p, json!(["", "checkout_errors"]));
    let errors = review_errors(&p);
    assert!(
        errors.contains("empty or duplicate test identifier: “”"),
        "{errors}"
    );
    declare_tests(&p, json!(["checkout_errors"]));
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"].as_array_mut().unwrap().push(json!({
        "id":"SLO-01","applicability":"excluded","justification":"Baseline","tests":["slo_test"]
    }));
    p.save(".dfd/features/001-paypal/design.json", &design);
    let errors = review_errors(&p);
    assert!(
        errors.contains("Criterion SLO-01: tests are allowed only for applicable criteria"),
        "{errors}"
    );
    design["criteria"].as_array_mut().unwrap().pop();
    p.save(".dfd/features/001-paypal/design.json", &design);
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
    p.approve();
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "approved");
    declare_tests(&p, json!(["checkout_errors", "checkout_retries"]));
    assert_eq!(p.run(&["status", "001-paypal"], 0)["gate"], "stale-review");
    // Legacy features carry no flag.
    let legacy = Project::new();
    legacy.ready();
    let state = legacy.read(".dfd/features/001-paypal/state.json");
    assert!(state.get("criterion_tests").is_none(), "{state}");
}

#[test]
fn new_features_need_declared_tests_per_criterion() {
    // Feature 018, task-2: tests or a justification for each applicable criterion.
    let p = Project::new();
    p.ready_with_epic_gate();
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    declare_tests(&p, json!([]));
    let errors = review_errors(&p);
    assert!(
        errors.contains("Criterion OBS-01: declare its tests (criteria[].tests) or justify verification without automated tests"),
        "{errors}"
    );
    let mut design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["justification"] =
        json!("Verificato con revisione manuale della dashboard");
    p.save(".dfd/features/001-paypal/design.json", &design);
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
    let report = fs::read_to_string(p.path(".dfd/features/001-paypal/design-review.md")).unwrap();
    assert!(
        report.contains("Criteria without automated tests"),
        "{report}"
    );
    assert!(
        report.contains("OBS-01: Verificato con revisione manuale"),
        "{report}"
    );
    declare_tests(&p, json!(["checkout_errors"]));
    design = p.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["justification"] = json!("");
    p.save(".dfd/features/001-paypal/design.json", &design);
    let review = p.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
    // Legacy features keep the previous design gate.
    let legacy = Project::new();
    legacy.ready();
    let review = legacy.run(&["review-design", "001-paypal"], 0);
    assert_eq!(review["errors"], json!([]), "{review}");
}

fn set_green_log(p: &Project, content: &str) {
    let log = ".dfd/features/001-paypal/evidence/green.log";
    p.write(log, content);
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    for check in evidence["checks"].as_array_mut().unwrap() {
        if check["kind"] == "green" {
            check["log"] = p.file_evidence(log);
        }
    }
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
}

#[test]
fn missing_declared_test_blocks_new_features_and_warns_legacy_ones() {
    // Feature 018, task-3: declared tests must appear in the green log.
    let p = Project::new();
    p.ready_with_epic_gate();
    epic_decision(&p, "001-paypal", "PM", "approved", 0);
    p.develop_approved("running 1 test\ntest parse_only ... ok\n");
    let result = p.run(&["verify", "001-paypal"], 2);
    assert_eq!(
        result["development"]["gate"], "blocked-evidence",
        "{result}"
    );
    let errors = result["development"]["errors"].to_string();
    assert!(
        errors.contains(
            "Criterion OBS-01: test checkout_errors missing from the green log of tasks task-1"
        ),
        "{errors}"
    );
    assert_eq!(
        result["development"]["coverage"][0]["tests"][0]["status"], "missing",
        "{result}"
    );
    set_green_log(&p, "running 1 test\ntest checkout_errors ... ok\n");
    let result = p.run(&["verify", "001-paypal"], 0);
    assert_eq!(result["development"]["errors"], json!([]), "{result}");
    // A red log naming the test does not count.
    let mut evidence = p.read(".dfd/features/001-paypal/evidence.json");
    let red = ".dfd/features/001-paypal/evidence/red.log";
    p.write(red, "test checkout_errors ... FAILED\n");
    for check in evidence["checks"].as_array_mut().unwrap() {
        if check["kind"] == "red" {
            check["log"] = p.file_evidence(red);
        }
    }
    p.save(".dfd/features/001-paypal/evidence.json", &evidence);
    set_green_log(&p, "test parse_only ... ok\n");
    p.run(&["verify", "001-paypal"], 2);

    // Legacy feature: the same gaps are warnings, gate and exit code unchanged.
    let legacy = Project::new();
    legacy.ready();
    declare_tests(&legacy, json!(["checkout_errors"]));
    legacy.develop_approved("test parse_only ... ok\n");
    let result = legacy.run(&["verify", "001-paypal"], 0);
    let warnings = result["development"]["warnings"].to_string();
    assert!(
        warnings.contains(
            "Criterion OBS-01: test checkout_errors missing from the green log of tasks task-1"
        ),
        "{warnings}"
    );
    let untested = Project::new();
    untested.developed();
    let result = untested.run(&["verify", "001-paypal"], 0);
    let warnings = result["development"]["warnings"].to_string();
    assert!(
        warnings.contains("Applicable criteria without declared tests: OBS-01"),
        "{warnings}"
    );
}

#[test]
fn coverage_matrix_is_reported_in_development_and_release_reviews() {
    // Feature 018, task-3: matrix in status, verify and both reports.
    let p = Project::new();
    p.ready();
    declare_tests(&p, json!(["checkout_errors"]));
    p.develop_approved("test checkout_errors ... ok\n");
    let status = p.run(&["status", "001-paypal"], 0);
    let entry = &status["development"]["coverage"][0];
    assert_eq!(entry["criterion"], "OBS-01", "{status}");
    assert_eq!(entry["tests"][0]["test"], "checkout_errors", "{status}");
    assert_eq!(entry["tests"][0]["status"], "ok", "{status}");
    assert_eq!(entry["tests"][0]["task"], "task-1", "{status}");
    assert_eq!(
        entry["tests"][0]["log"], ".dfd/features/001-paypal/evidence/green.log",
        "{status}"
    );
    p.prepare_release();
    let development =
        fs::read_to_string(p.path(".dfd/features/001-paypal/development-review.md")).unwrap();
    assert!(
        development.contains("## Criterion coverage"),
        "{development}"
    );
    assert!(
        development.contains(
            "- OBS-01, checkout_errors: ok (task-1, .dfd/features/001-paypal/evidence/green.log)"
        ),
        "{development}"
    );
    p.run(&["review-release", "001-paypal"], 0);
    let release = fs::read_to_string(p.path(".dfd/features/001-paypal/release-review.md")).unwrap();
    assert!(release.contains("## Criterion coverage"), "{release}");
    // A criterion justified without tests is listed as manual.
    let manual = Project::new();
    manual.ready_with_epic_gate();
    epic_decision(&manual, "001-paypal", "PM", "approved", 0);
    let mut design = manual.read(".dfd/features/001-paypal/design.json");
    design["criteria"][0]["tests"] = json!([]);
    design["criteria"][0]["justification"] = json!("Revisione manuale");
    manual.save(".dfd/features/001-paypal/design.json", &design);
    epic_decision(&manual, "001-paypal", "PM", "approved", 0);
    manual.develop_approved("test parse_only ... ok\n");
    let result = manual.run(&["verify", "001-paypal"], 0);
    assert_eq!(
        result["development"]["coverage"][0]["status"], "manual",
        "{result}"
    );
}

#[test]
fn skills_describe_criterion_tests() {
    // Feature 018, task-4: skills and contract describe criteria[].tests in both languages.
    for lang in ["en", "it"] {
        let p = Project::new();
        p.run(
            &[
                "--lang",
                lang,
                "init",
                "--harness",
                "codex",
                "--domain",
                "checkout",
            ],
            0,
        );
        for name in [
            "dfd-specify",
            "dfd-review-design",
            "dfd-plan",
            "dfd-implement",
        ] {
            let skill =
                fs::read_to_string(p.path(&format!(".agents/skills/{name}/SKILL.md"))).unwrap();
            assert!(skill.contains("criteria[].tests"), "{lang} {name}");
        }
        let contract =
            fs::read_to_string(p.path(".dfd/kit/templates/contratto_toolkit.md")).unwrap();
        for needle in [
            "criteria[].tests",
            "criterion_tests",
            "development.coverage",
        ] {
            assert!(contract.contains(needle), "{lang} {needle}");
        }
    }
}
