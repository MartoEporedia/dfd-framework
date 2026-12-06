use clap::{CommandFactory, FromArgMatches, Parser, Subcommand, ValueEnum};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "dfd",
    version,
    about = "DFD Kit: adozione, rischio e review negli harness esistenti"
)]
pub struct Cli {
    /// Repository adottante (default: directory corrente).
    #[arg(long, global = true, default_value = ".")]
    pub project: PathBuf,
    /// Lingua dei nuovi artefatti e dei messaggi; override per questa invocazione.
    #[arg(long, global = true, value_enum)]
    pub lang: Option<crate::i18n::Language>,
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum Harness {
    ClaudeCode,
    Opencode,
    Copilot,
    Codex,
}

impl Harness {
    pub fn name(self) -> &'static str {
        match self {
            Self::ClaudeCode => "claude-code",
            Self::Opencode => "opencode",
            Self::Copilot => "copilot",
            Self::Codex => "codex",
        }
    }
    pub fn directory(self) -> &'static str {
        match self {
            Self::ClaudeCode => ".claude/skills",
            Self::Opencode => ".opencode/skills",
            Self::Copilot => ".github/skills",
            Self::Codex => ".agents/skills",
        }
    }
    pub const ALL: [Self; 4] = [Self::ClaudeCode, Self::Opencode, Self::Copilot, Self::Codex];
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Imposta la lingua del progetto preservando gli artefatti compilati.
    Language { language: crate::i18n::Language },
    /// Installa le skill o cambia l'adapter attivo, preservando lo stato.
    Install {
        #[arg(long, value_enum)]
        harness: Harness,
    },
    /// Inizializza un dominio pilota, senza migrare il legacy.
    Init {
        #[arg(long, value_enum)]
        harness: Harness,
        #[arg(long)]
        domain: String,
        #[arg(long, value_enum, default_value = "brownfield")]
        mode: crate::model::Mode,
    },
    /// Verifica la Fase 0 del dominio, prerequisito del design.
    Setup {
        #[arg(long)]
        domain: String,
    },
    /// Aggiunge un dubbio o una richiesta di decisione alla coda della feature.
    Ask {
        id: String,
        #[arg(long)]
        text: String,
        /// Opzione proposta; la prima è il default. Ripetibile.
        #[arg(long = "option")]
        option: Vec<String>,
        #[arg(long)]
        blocking: bool,
        #[arg(long, value_enum)]
        stage: crate::model::InboxStage,
        /// Percorso di contesto per chi risponde. Ripetibile.
        #[arg(long)]
        context: Vec<String>,
        #[arg(long, value_enum, default_value = "question")]
        kind: crate::model::InboxKind,
    },
    /// Elenca le voci aperte della coda, bloccanti per prime.
    Inbox { id: Option<String> },
    /// Risponde a una voce della coda; non approva alcun gate.
    Answer {
        id: String,
        item: String,
        /// Numero dell'opzione scelta (1-based).
        #[arg(long, conflicts_with = "text")]
        choice: Option<usize>,
        #[arg(long)]
        text: Option<String>,
        #[arg(long)]
        rationale: Option<String>,
        #[arg(
            long,
            value_enum,
            conflicts_with = "human_confirmed",
            required_unless_present = "human_confirmed"
        )]
        actor: Option<crate::model::Actor>,
        #[arg(long, conflicts_with = "actor", required_unless_present = "actor")]
        human_confirmed: bool,
    },
    /// Crea una feature con titolo e ambito espliciti.
    Feature {
        id: String,
        #[arg(long)]
        domain: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        scope: String,
        #[arg(long, value_enum, default_value = "feature")]
        kind: crate::model::Kind,
        /// Mantiene i fingerprint conservativi delle versioni precedenti.
        #[arg(long)]
        legacy_review: bool,
    },
    /// Crea o riprende un solo record per un fix circoscritto.
    Quick {
        id: String,
        #[arg(long)]
        domain: String,
        #[arg(long)]
        title: String,
        #[arg(long)]
        owner: String,
        #[arg(long, value_enum, default_value = "behavior-fix")]
        kind: crate::quick::ChangeKind,
    },
    /// Promuove un record rapido a una feature distinta, preservando l'origine.
    Promote {
        id: String,
        #[arg(long)]
        to: String,
    },
    /// Registra owner e riferimenti di collaborazione; facoltativo per il singolo dev.
    Context {
        id: String,
        #[arg(long)]
        owner: String,
        #[arg(long)]
        branch: String,
        #[arg(long)]
        revision: String,
        #[arg(long, default_value = "")]
        issue: String,
        #[arg(long, default_value = "")]
        pull_request: String,
    },
    /// Classifica risk.json; i dati mancanti restano da chiarire.
    Assess { id: String },
    /// Crea o riprende la specifica iterativa, senza sovrascrivere.
    Specify { id: String },
    /// Verifica il design e produce il report strutturale.
    ReviewDesign { id: String },
    /// Crea o riprende il piano TDD dopo l'approvazione del design.
    Plan {
        id: String,
        /// Riallinea il piano al design approvato, preservando i task.
        #[arg(long)]
        refresh: bool,
    },
    /// Verifica lo sviluppo locale o la prontezza per la pre-release secondo policy.
    Verify { id: String },
    /// Esegue un comando del progetto e registra il check con snapshot e log.
    Exec {
        id: String,
        /// Tipo di check: red, green, suite o ci (il comando deve attendere un run CI reale).
        #[arg(long, value_enum)]
        kind: crate::model::ExecKind,
        /// Task del piano, obbligatorio per red e green.
        #[arg(long)]
        task: Option<String>,
        /// Programma e argomenti, dopo --, eseguiti senza shell.
        #[arg(last = true, required = true)]
        command: Vec<String>,
    },
    /// Crea o riprende rollout e preparazione operativa dopo lo sviluppo.
    PreRelease {
        id: String,
        /// Riallinea i riferimenti allo sviluppo verificato, preservando il piano.
        #[arg(long)]
        refresh: bool,
    },
    /// Verifica la preparazione del rilascio e il gate di review.
    ReviewRelease { id: String },
    /// Registra una decisione umana dichiarata; non autentica il reviewer.
    Decide {
        /// Feature o record rapido; omesso con --stage setup, che usa --domain.
        id: Option<String>,
        /// Dominio di cui confermare la Fase 0, solo con --stage setup.
        #[arg(long)]
        domain: Option<String>,
        #[arg(long, value_enum, default_value = "design")]
        stage: crate::model::ReviewStage,
        #[arg(long, value_enum)]
        decision: crate::model::Verdict,
        #[arg(long)]
        reviewer: Option<String>,
        #[arg(long, value_enum)]
        role: crate::model::Role,
        #[arg(long)]
        note: String,
        /// Riferimento alla review esistente, per esempio PR o issue.
        #[arg(long)]
        reference: Option<String>,
        /// File esaminato nella review della revisione corrente. Ripetibile.
        #[arg(long)]
        file: Vec<String>,
        /// Condizione: testo|responsabile|fase. Ripetibile.
        #[arg(long)]
        condition: Vec<String>,
        /// Motivazione obbligatoria per una decisione dell'agente.
        #[arg(long)]
        rationale: Option<String>,
        /// Voci della coda chiuse dall'agente e collegate alla decisione. Ripetibile.
        #[arg(long)]
        inbox: Vec<String>,
        /// Registra la decisione come dell'agente, secondo la policy di autonomia.
        #[arg(
            long,
            value_enum,
            conflicts_with = "human_confirmed",
            required_unless_present = "human_confirmed"
        )]
        actor: Option<crate::model::Actor>,
        /// Conferma che la decisione è stata espressa dal responsabile umano.
        #[arg(long, conflicts_with = "actor", required_unless_present = "actor")]
        human_confirmed: bool,
    },
    /// Mostra stato, gate e lacune; senza ID elenca le feature.
    Status { id: Option<String> },
    /// Controlla le skill incorporate e le loro risorse.
    Doctor,
}

impl Cli {
    pub fn parse_localized() -> Self {
        let args: Vec<_> = std::env::args_os().collect();
        let language = crate::i18n::from_args(&args).unwrap_or_default();
        let _scope = crate::i18n::Scope::enter(language);
        let mut command = Self::command();
        if language == crate::i18n::Language::En {
            command = command.about("DFD Kit: adoption, risk and review in existing harnesses");
            fn localize(command: &mut clap::Command) {
                for subcommand in command.get_subcommands_mut() {
                    if let Some(about) = subcommand.get_about() {
                        let translated = crate::i18n::text(&about.to_string());
                        *subcommand = subcommand.clone().about(translated);
                    }
                    localize(subcommand);
                }
                let args: Vec<_> = command
                    .get_arguments()
                    .filter_map(|arg| {
                        arg.get_help().map(|help| {
                            (arg.get_id().clone(), crate::i18n::text(&help.to_string()))
                        })
                    })
                    .collect();
                for (id, help) in args {
                    *command = command.clone().mut_arg(id, |arg| arg.help(help));
                }
            }
            localize(&mut command);
        }
        let matches = command.get_matches_from(args);
        Self::from_arg_matches(&matches).unwrap_or_else(|error| error.exit())
    }
}
