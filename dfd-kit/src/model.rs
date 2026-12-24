use chrono::{DateTime, Utc};
use clap::ValueEnum;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

pub const DIMENSIONS: [&str; 5] = [
    "security",
    "reliability",
    "cost",
    "business",
    "architecture",
];
pub const AREAS: [&str; 6] = [
    "process",
    "observability",
    "security",
    "reliability",
    "cost",
    "culture",
];

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Mode {
    Brownfield,
    Greenfield,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Kind {
    Feature,
    Refactor,
    Incident,
    NewService,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Level {
    Low,
    Medium,
    High,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Route {
    Light,
    FullProportional,
    FullComplete,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Verdict {
    Approved,
    ApprovedWithConditions,
    ChangesRequested,
}
#[derive(Debug, Clone, Copy, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum Role {
    TechLead,
    Architect,
    Reviewer,
    /// Usually the epic approver (feature 017, A4); not bound to a stage.
    ProductOwner,
}
/// Who recorded a decision: the human (historical default) or an agent acting under a
/// confirmed autonomy policy (feature 016).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum Actor {
    Human,
    Agent,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum AutonomyMode {
    Interactive,
    Supervised,
    Autonomous,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Escalation {
    pub dimension: String,
    pub level: Level,
}
/// Domain policy from `.dfd/domains/<domain>/autonomy.json`. An absent file means
/// interactive; an unconfirmed or stale file never becomes more permissive than
/// supervised (feature 016).
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Autonomy {
    pub schema_version: u32,
    pub mode: AutonomyMode,
    #[serde(default)]
    pub agent: String,
    /// Omitted means every stage except `autonomy`; an explicit empty list delegates none.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stages: Option<Vec<ReviewStage>>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub escalate: Vec<Escalation>,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum InboxStage {
    Setup,
    Design,
    Plan,
    Implement,
    Release,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum InboxKind {
    Question,
    Decision,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum InboxStatus {
    Open,
    Answered,
    Withdrawn,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inbox {
    pub schema_version: u32,
    pub items: Vec<InboxItem>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InboxItem {
    pub id: String,
    pub kind: InboxKind,
    pub blocking: bool,
    pub stage: InboxStage,
    pub text: String,
    #[serde(default)]
    pub options: Vec<String>,
    #[serde(default)]
    pub context: Vec<String>,
    pub created_at: DateTime<Utc>,
    pub status: InboxStatus,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answer: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_by: Option<Actor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub answered_at: Option<DateTime<Utc>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum AdoptionStatus {
    Unknown,
    Gap,
    Observed,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CriterionScope {
    Changes,
    Baseline,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Applicability {
    Applicable,
    Excluded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum LifecycleMode {
    DevelopmentOnly,
    ReleasePreparation,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Lifecycle {
    pub schema_version: u32,
    pub mode: LifecycleMode,
    pub ci_required: bool,
    pub rationale: String,
    /// Substrings that raise a warning in passing evidence logs (issue #4);
    /// None means the built-in list, an empty list disables the check.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub log_markers: Option<Vec<String>>,
    /// Suite scripts whose hashes are design dependencies (issue #4).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub suite_entrypoints: Vec<String>,
    /// Source files and directories bound to the final suite (issue #3).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub source_roots: Vec<String>,
    /// File or directory names skipped at any depth under source_roots; None means
    /// the built-in list of generated directories (issue #3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_excludes: Option<Vec<String>>,
    /// Files and directories holding acceptance files (tests as data): files under
    /// them that no criterion of the domain declares raise a warning.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance_roots: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Config {
    pub schema_version: u32,
    pub mode: Mode,
    pub domains: Vec<String>,
    pub created_at: DateTime<Utc>,
    /// Domains whose Phase 0 needs a human confirmation (feature 015, G8): those
    /// initialized with a CLI that knows the setup stage. Absent in older projects.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub setup_review: Vec<String>,
}
/// Human confirmations of a domain's Phase 0 (`dfd decide --stage setup`).
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SetupDecisions {
    pub schema_version: u32,
    pub decisions: Vec<Decision>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema_version: u32,
    pub version: String,
    pub harness: String,
    pub files: BTreeMap<String, String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Area {
    pub status: AdoptionStatus,
    pub evidence: Vec<String>,
    pub notes: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Adoption {
    pub schema_version: u32,
    pub pilot: bool,
    pub current_level: u8,
    pub target_level: u8,
    pub areas: BTreeMap<String, Area>,
    pub baseline_gaps: Vec<String>,
    pub next_steps: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RiskDimension {
    pub level: Option<Level>,
    pub rationale: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Risk {
    pub schema_version: u32,
    pub dimensions: BTreeMap<String, RiskDimension>,
}
#[derive(Debug, Serialize)]
pub struct Classification {
    pub risk: Option<Level>,
    pub route: Option<Route>,
    pub missing: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct State {
    pub schema_version: u32,
    pub id: String,
    pub title: String,
    pub domain: String,
    pub kind: Kind,
    pub scope: String,
    pub phase: String,
    pub created_at: DateTime<Utc>,
    pub risk: Option<Level>,
    pub route: Option<Route>,
    pub assessment_hash: Option<String>,
    pub decisions: Vec<Decision>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub selective_review: bool,
    /// Created by 0.6.0+: the epic needs a recorded decision (feature 017, A2).
    #[serde(default, skip_serializing_if = "is_false")]
    pub epic_decision: bool,
    /// Created by 0.7.0+: applicable criteria declare their tests and the development
    /// gate looks for them in the green logs (feature 018). Absent: warnings only.
    #[serde(default, skip_serializing_if = "is_false")]
    pub criterion_tests: bool,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Condition {
    pub text: String,
    pub owner: String,
    pub due_phase: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Decision {
    pub decision: Verdict,
    pub reviewer: String,
    pub role: Role,
    pub note: String,
    pub conditions: Vec<Condition>,
    pub recorded_at: DateTime<Utc>,
    pub fingerprint: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub revision: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub files: Vec<FileEvidence>,
    /// Component → sha256 at decision time (issue #6); absent in older decisions.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub snapshot: BTreeMap<String, String>,
    /// Who recorded the decision (feature 016). Absent means a human decision.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub actor: Option<Actor>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rationale: Option<String>,
    /// Autonomy policy hash for agent decisions; a later policy change invalidates them.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub autonomy_fingerprint: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inbox_refs: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Catalog {
    pub schema_version: u32,
    pub criteria: Vec<Criterion>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Criterion {
    pub id: String,
    pub statement: String,
    pub scope: CriterionScope,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Epic {
    pub reference: String,
    pub approved_by: String,
    pub approved_at: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CriterionReference {
    pub id: String,
    pub applicability: Applicability,
    #[serde(default)]
    pub implementation: String,
    #[serde(default)]
    pub verification: String,
    #[serde(default)]
    pub justification: String,
    /// Acceptance files (tests as data) verifying the criterion: dependencies of the
    /// design and of the criterion fingerprint. Not serialized when empty, so that
    /// fingerprints of designs without acceptance files do not change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub acceptance: Vec<String>,
    /// false when the criterion is verified without a failing red (feature 015, G4),
    /// approved at design review. Absent means true, keeping older fingerprints.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regression: Option<bool>,
    /// Identifiers of the tests verifying the criterion, looked for in the green logs
    /// of the tasks covering it (feature 018). Not serialized when empty, so that
    /// fingerprints of designs without tests do not change.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub tests: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Design {
    pub schema_version: u32,
    pub owner: String,
    pub objective: String,
    pub business_metrics: Vec<String>,
    pub epic: Epic,
    pub criteria: Vec<CriterionReference>,
    pub test_plan: String,
    pub guardrails: String,
    pub open_questions: Vec<String>,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {
    pub schema_version: u32,
    pub design_fingerprint: String,
    pub tasks: Vec<Task>,
    pub open_questions: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Task {
    pub id: String,
    pub owner: String,
    pub description: String,
    pub criteria: Vec<String>,
    pub implementation: String,
    pub verification: String,
    /// false: green and suite without red, allowed only when every criterion of the
    /// task declares regression false in the design (feature 015, G4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regression: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub regression_justification: Option<String>,
}
impl Task {
    pub fn without_red(&self) -> bool {
        self.regression == Some(false)
    }
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FileEvidence {
    pub path: String,
    pub sha256: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum CheckKind {
    Red,
    Green,
    Suite,
    Ci,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TestEvidence {
    pub task: Option<String>,
    pub kind: CheckKind,
    pub command: String,
    pub executed_at: String,
    pub exit_code: i32,
    pub log: FileEvidence,
    /// Files under source_roots (path → sha256) when the check ran (issue #3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub snapshot: Option<BTreeMap<String, String>>,
    /// Design fingerprint of each criterion of the task when the check ran (issue #3).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub criteria_fingerprints: Option<BTreeMap<String, String>>,
    /// "dfd" when recorded by `dfd exec`: a declaration, not authentication.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recorded_by: Option<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub schema_version: u32,
    pub design_fingerprint: String,
    pub plan_hash: String,
    pub files: Vec<FileEvidence>,
    pub checks: Vec<TestEvidence>,
    pub refactor_notes: String,
}

/// Checks that `dfd exec` can record. For ci the project's command must wait for and
/// fetch a real CI run (e.g. `gh run watch RUN --exit-status`): its exit code is the outcome.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
pub enum ExecKind {
    Red,
    Green,
    Suite,
    Ci,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, ValueEnum)]
#[serde(rename_all = "kebab-case")]
pub enum ReviewStage {
    Design,
    /// Epic approval of a feature (feature 017).
    Epic,
    Release,
    Setup,
    /// Human confirmation of the domain autonomy policy; never delegable.
    Autonomy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum RolloutStrategy {
    Direct,
    Canary,
    Segmented,
    Combined,
}

#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RolloutStep {
    pub id: String,
    pub audience: String,
    pub percentage: u8,
    pub duration_minutes: u32,
    pub promotion: String,
    pub stop: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseCriterion {
    pub id: String,
    pub signal: String,
    pub threshold: String,
    pub verification: String,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Preparation {
    Planned,
    Ready,
    Excluded,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreparedResource {
    pub name: String,
    pub owner: String,
    pub status: Preparation,
    pub reference: String,
    pub activation_plan: String,
    pub justification: String,
    pub evidence: Vec<FileEvidence>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ExecutionEvidence {
    pub command: String,
    pub executed_at: String,
    pub exit_code: i32,
    pub log: FileEvidence,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NonFunctionalTest {
    pub area: String,
    pub applicability: Applicability,
    pub justification: String,
    pub execution: Option<ExecutionEvidence>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Communication {
    pub audience: String,
    pub owner: String,
    pub informed_at: String,
    pub reference: String,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rollout {
    pub schema_version: u32,
    pub development_fingerprint: String,
    pub owner: String,
    pub artifact: String,
    pub revision: String,
    pub environment: String,
    pub strategy: RolloutStrategy,
    pub strategy_rationale: String,
    pub steps: Vec<RolloutStep>,
    pub criteria: Vec<ReleaseCriterion>,
    pub alarms: Vec<PreparedResource>,
    pub dashboards: Vec<PreparedResource>,
    pub feature_flag: PreparedResource,
    pub rollback_trigger: String,
    pub rollback_procedure: String,
    pub rollback_verification: String,
    pub on_call: String,
    pub communications: Vec<Communication>,
    pub non_functional_tests: Vec<NonFunctionalTest>,
    pub open_questions: Vec<String>,
}
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReleaseHistory {
    pub schema_version: u32,
    pub decisions: Vec<Decision>,
}

fn is_false(value: &bool) -> bool {
    !value
}
