use clap::{Args, Parser, Subcommand, ValueEnum};

// `Stage` and `validate_slug` live in `crate::domain`. Re-exported here so
// existing call sites that imported them via `crate::cli::*` keep working.
pub use crate::domain::{validate_slug, Stage};

/// The RoundingWell command line interface.
#[derive(Parser, Debug)]
#[command(name = "rw", about = "RoundingWell CLI", version)]
pub struct Cli {
    /// Profile name.
    #[arg(short = 'p', long, value_parser = validate_slug, global = true)]
    pub profile: Option<String>,

    /// Profile whose stored credentials should be used for this invocation.
    #[arg(short = 'A', long, value_parser = validate_slug, global = true)]
    pub auth: Option<String>,

    /// Stage to target for this invocation, overriding the profile's configured stage.
    #[arg(short = 'g', long, global = true)]
    pub stage: Option<Stage>,

    /// Output results as JSON.
    #[arg(long, global = true)]
    pub json: bool,

    /// Config directory path (must already exist).
    #[arg(short = 'c', long, global = true)]
    pub config_dir: Option<String>,

    #[command(subcommand)]
    pub command: Commands,
}

/// Top-level subcommands.
#[derive(Subcommand, Debug)]
pub enum Commands {
    /// Inspect actions.
    Actions(ActionsArgs),
    /// Authenticate with RoundingWell.
    Auth(AuthArgs),
    /// Make an API request.
    Api(ApiArgs),
    /// List artifacts.
    Artifacts(ArtifactsArgs),
    /// Manage clinicians.
    Clinicians(CliniciansArgs),
    /// List events, newest first.
    Events(EventsArgs),
    /// Manage teams.
    Teams(TeamsArgs),
    /// List roles.
    Roles(RolesArgs),
    /// List workspaces.
    Workspaces(WorkspacesArgs),
    /// Update rw to the latest version.
    Update,
    /// Manage CLI configuration, profiles, and update settings.
    Config(ConfigArgs),
    /// Manage agent skills.
    Skills(SkillsArgs),
}

/// Arguments for the `actions` subcommand.
#[derive(Args, Debug)]
pub struct ActionsArgs {
    #[command(subcommand)]
    pub command: ActionsCommands,
}

/// Subcommands for `actions`.
#[derive(Subcommand, Debug)]
pub enum ActionsCommands {
    /// Trace an action's patient, program, and form workspaces to find misalignments.
    Trace(ActionsTraceArgs),
}

/// Arguments for `actions trace`.
#[derive(Args, Debug)]
pub struct ActionsTraceArgs {
    /// Action UUID.
    pub uuid: String,
}

/// Arguments for the `artifacts` subcommand.
#[derive(Args, Debug)]
pub struct ArtifactsArgs {
    #[command(subcommand)]
    pub command: ArtifactsCommands,
}

/// Subcommands for `artifacts`.
#[derive(Subcommand, Debug)]
pub enum ArtifactsCommands {
    /// List artifacts filtered by type, path, and term.
    List(ArtifactsListArgs),
}

/// Arguments for `artifacts list`.
#[derive(Args, Debug)]
pub struct ArtifactsListArgs {
    /// Artifact type to filter by.
    pub artifact_type: String,
    /// Path filter.
    #[arg(long, required = true)]
    pub path: String,
    /// Search term filter.
    #[arg(long, required = true)]
    pub term: String,
}

/// Arguments for the `events` command.
#[derive(Args, Debug)]
pub struct EventsArgs {
    /// Include only events of this type; repeat for several types (default: all types).
    #[arg(long = "name", value_name = "NAME")]
    pub names: Vec<EventName>,
    /// Include events recorded at or after this instant (RFC 3339).
    #[arg(long)]
    pub start: Option<String>,
    /// Include events recorded at or before this instant (RFC 3339).
    #[arg(long)]
    pub end: Option<String>,
    /// Include only events for this resource UUID.
    #[arg(long)]
    pub resource: Option<String>,
    /// Include only events for this patient UUID.
    #[arg(long)]
    pub patient: Option<String>,
    /// Maximum number of events to return.
    #[arg(long, default_value_t = 25, value_parser = clap::value_parser!(u8).range(1..=100))]
    pub limit: u8,
    /// Cursor from a previous response's next cursor.
    #[arg(long)]
    pub cursor: Option<String>,
}

/// Event types, mirroring service-quarry's `EventName`.
#[derive(ValueEnum, Clone, Copy, Debug, PartialEq)]
pub enum EventName {
    Action,
    Artifact,
    Clinician,
    Comment,
    File,
    Field,
    Flow,
    Interaction,
    Message,
    Patient,
    Program,
    System,
    Visit,
    Workspace,
}

impl EventName {
    /// The API value, e.g. `ActionEvent`.
    pub fn api_name(self) -> &'static str {
        match self {
            Self::Action => "ActionEvent",
            Self::Artifact => "ArtifactEvent",
            Self::Clinician => "ClinicianEvent",
            Self::Comment => "CommentEvent",
            Self::File => "FileEvent",
            Self::Field => "FieldEvent",
            Self::Flow => "FlowEvent",
            Self::Interaction => "InteractionEvent",
            Self::Message => "MessageEvent",
            Self::Patient => "PatientEvent",
            Self::Program => "ProgramEvent",
            Self::System => "SystemEvent",
            Self::Visit => "VisitEvent",
            Self::Workspace => "WorkspaceEvent",
        }
    }
}

/// Arguments for the `workspaces` subcommand.
#[derive(Args, Debug)]
pub struct WorkspacesArgs {
    #[command(subcommand)]
    pub command: WorkspacesCommands,
}

/// Subcommands for `workspaces`.
#[derive(Subcommand, Debug)]
pub enum WorkspacesCommands {
    /// List all workspaces.
    List(WorkspacesListArgs),
    /// Show a workspace by UUID or slug.
    Show(WorkspacesShowArgs),
}

/// Arguments for `workspaces list`.
#[derive(Args, Debug)]
pub struct WorkspacesListArgs {}

/// Arguments for `workspaces show`.
#[derive(Args, Debug)]
pub struct WorkspacesShowArgs {
    /// Workspace UUID or slug.
    pub target: String,
}

/// Arguments for the `roles` subcommand.
#[derive(Args, Debug)]
pub struct RolesArgs {
    #[command(subcommand)]
    pub command: RolesCommands,
}

/// Subcommands for `roles`.
#[derive(Subcommand, Debug)]
pub enum RolesCommands {
    /// List all roles.
    List(RolesListArgs),
    /// Show a role by UUID or name.
    Show(RolesShowArgs),
}

/// Arguments for `roles list`.
#[derive(Args, Debug)]
pub struct RolesListArgs {}

/// Arguments for `roles show`.
#[derive(Args, Debug)]
pub struct RolesShowArgs {
    /// Role UUID or name.
    pub target: String,
}

/// Arguments for the `teams` subcommand.
#[derive(Args, Debug)]
pub struct TeamsArgs {
    #[command(subcommand)]
    pub command: TeamsCommands,
}

/// Subcommands for `teams`.
#[derive(Subcommand, Debug)]
pub enum TeamsCommands {
    /// List all teams.
    List(TeamsListArgs),
    /// Show a team by UUID or abbreviation.
    Show(TeamsShowArgs),
}

/// Arguments for `teams list`.
#[derive(Args, Debug)]
pub struct TeamsListArgs {}

/// Arguments for `teams show`.
#[derive(Args, Debug)]
pub struct TeamsShowArgs {
    /// Team UUID or abbreviation.
    pub target: String,
}

/// Arguments for the `config` subcommand.
#[derive(Args, Debug)]
pub struct ConfigArgs {
    #[command(subcommand)]
    pub command: ConfigCommands,
}

/// Subcommands for `config`.
#[derive(Subcommand, Debug)]
pub enum ConfigCommands {
    /// Manage profiles.
    Profile(ConfigProfileArgs),
    /// Manage automatic update settings.
    Updates(ConfigUpdatesArgs),
    /// Manage per-profile default values.
    Default(ConfigDefaultArgs),
    /// Diagnose the active profile's configuration, credentials, and API reachability.
    Doctor,
}

/// Arguments for `config default`.
#[derive(Args, Debug)]
pub struct ConfigDefaultArgs {
    #[command(subcommand)]
    pub command: ConfigDefaultCommands,
}

/// Subcommands for `config default`.
#[derive(Subcommand, Debug)]
pub enum ConfigDefaultCommands {
    /// Set a default value for the active profile.
    Set(ConfigDefaultSetArgs),
    /// Get a default value for the active profile.
    Get(ConfigDefaultGetArgs),
    /// Remove a default value from the active profile.
    Rm(ConfigDefaultRmArgs),
    /// List all defined default values for the active profile.
    List,
}

/// Arguments for `config default set`.
#[derive(Args, Debug)]
pub struct ConfigDefaultSetArgs {
    /// Key to set (team, role).
    pub key: String,
    /// Value to assign.
    pub value: String,
}

/// Arguments for `config default get`.
#[derive(Args, Debug)]
pub struct ConfigDefaultGetArgs {
    /// Key to read (team, role).
    pub key: String,
}

/// Arguments for `config default rm`.
#[derive(Args, Debug)]
pub struct ConfigDefaultRmArgs {
    /// Key to remove (team, role).
    pub key: String,
}

/// Arguments for `config profile`.
#[derive(Args, Debug)]
pub struct ConfigProfileArgs {
    #[command(subcommand)]
    pub command: ConfigProfileCommands,
}

/// Subcommands for `config profile`.
#[derive(Subcommand, Debug)]
pub enum ConfigProfileCommands {
    /// List all profiles.
    List,
    /// Show the active profile.
    Show,
    /// Set a profile as the default.
    Use(ConfigProfileUseArgs),
    /// Update fields on an existing profile.
    Set(ConfigProfileSetArgs),
    /// Remove a profile.
    Rm(ConfigProfileRmArgs),
    /// Add a new profile.
    Add(ConfigProfileAddArgs),
    /// Save credentials (basic auth or client credentials) for a profile.
    Auth(ConfigProfileAuthArgs),
}

/// Arguments for `config profile use`.
#[derive(Args, Debug)]
pub struct ConfigProfileUseArgs {
    /// Profile name.
    #[arg(value_parser = validate_slug)]
    pub name: String,
}

/// Arguments for `config profile set`.
#[derive(Args, Debug)]
pub struct ConfigProfileSetArgs {
    /// Profile name.
    #[arg(value_parser = validate_slug)]
    pub name: String,
    /// Organization slug.
    #[arg(short = 'o', long, value_parser = validate_slug)]
    pub organization: Option<String>,
    /// Stage.
    #[arg(short = 'g', long)]
    pub stage: Option<Stage>,
}

/// Arguments for `config profile rm`.
#[derive(Args, Debug)]
pub struct ConfigProfileRmArgs {
    /// Profile name.
    #[arg(value_parser = validate_slug)]
    pub name: String,
    /// Skip confirmation prompt.
    #[arg(long)]
    pub yes: bool,
}

/// Arguments for `config profile add`.
#[derive(Args, Debug)]
pub struct ConfigProfileAddArgs {
    /// Profile name.
    #[arg(value_parser = validate_slug)]
    pub name: String,
    /// Organization slug.
    #[arg(short = 'o', long, value_parser = validate_slug)]
    pub organization: Option<String>,
    /// Stage.
    #[arg(short = 'g', long)]
    pub stage: Option<Stage>,
    /// Set as default profile after creation.
    #[arg(long = "use")]
    pub make_active: bool,
}

/// Arguments for `config profile auth`.
#[derive(Args, Debug)]
pub struct ConfigProfileAuthArgs {
    /// Profile name.
    #[arg(value_parser = validate_slug)]
    pub name: String,
    /// Username.
    #[arg(short = 'u', long)]
    pub username: Option<String>,
    /// Password (prompted securely if not provided).
    #[arg(short = 'P', long)]
    pub password: Option<String>,
    /// Client ID for the client credentials grant (selects client credentials over basic auth).
    #[arg(long, conflicts_with_all = ["username", "password"])]
    pub client_id: Option<String>,
    /// Client secret for the client credentials grant (prompted securely if not provided).
    #[arg(long, conflicts_with_all = ["username", "password"])]
    pub client_secret: Option<String>,
}

/// Arguments for `config updates`.
#[derive(Args, Debug)]
pub struct ConfigUpdatesArgs {
    #[command(subcommand)]
    pub command: ConfigUpdatesCommands,
}

/// Subcommands for `config updates`.
#[derive(Subcommand, Debug)]
pub enum ConfigUpdatesCommands {
    /// Show the current update setting.
    Show,
    /// Enable automatic updates.
    Enable,
    /// Disable automatic updates.
    Disable,
}

/// Arguments for the `clinician` subcommand.
#[derive(Args, Debug)]
pub struct CliniciansArgs {
    #[command(subcommand)]
    pub command: CliniciansCommands,
}

/// Subcommands for `clinician`.
#[derive(Subcommand, Debug)]
pub enum CliniciansCommands {
    /// Assign a clinician to a team by UUID or email.
    Assign(CliniciansAssignArgs),
    /// Grant a role to a clinician by UUID or email.
    Grant(CliniciansGrantArgs),
    /// Enable a clinician by UUID or email.
    Enable(CliniciansTargetArgs),
    /// Disable a clinician by UUID or email.
    Disable(CliniciansTargetArgs),
    /// Prepare a clinician with the appropriate role, team, and workspace memberships.
    Prepare(CliniciansTargetArgs),
    /// Register a new clinician.
    Register(CliniciansRegisterArgs),
    /// Show a clinician by UUID, email, or "me".
    Show(CliniciansTargetArgs),
    /// Update a clinician attribute by UUID, email, or "me".
    Update(CliniciansUpdateArgs),
}

/// Arguments for `clinicians assign`.
#[derive(Args, Debug)]
pub struct CliniciansAssignArgs {
    /// Clinician UUID or email address.
    pub target: String,
    /// Team UUID or abbreviation.
    pub team: String,
}

/// Arguments for `clinicians grant`.
#[derive(Args, Debug)]
pub struct CliniciansGrantArgs {
    /// Clinician UUID or email address.
    pub target: String,
    /// Role UUID or name.
    pub role: String,
}

/// Arguments for `clinician enable` / `clinician disable`.
#[derive(Args, Debug)]
pub struct CliniciansTargetArgs {
    /// Clinician UUID or email address.
    pub target: String,
}

/// Arguments for `clinicians update`.
#[derive(Args, Debug)]
pub struct CliniciansUpdateArgs {
    /// Clinician UUID, email address, or "me".
    pub target: String,
    /// Field to update (name, email, npi, credentials).
    #[arg(long)]
    pub field: String,
    /// New value for the field (omit to clear npi or credentials).
    #[arg(long)]
    pub value: Option<String>,
}

/// Arguments for `clinicians register`.
#[derive(Args, Debug)]
pub struct CliniciansRegisterArgs {
    /// Email address for the new clinician.
    pub email: String,
    /// Full name of the new clinician.
    pub name: String,
    /// Role UUID or name.
    #[arg(long)]
    pub role: Option<String>,
    /// Team UUID or abbreviation.
    #[arg(long)]
    pub team: Option<String>,
}

/// Arguments for the `auth` subcommand.
#[derive(Args, Debug)]
pub struct AuthArgs {
    #[command(subcommand)]
    pub command: AuthCommands,
}

/// Subcommands for `auth`.
#[derive(Subcommand, Debug)]
pub enum AuthCommands {
    /// Log in to RoundingWell.
    Login,
    /// Show current authentication status.
    Status,
    /// Print the Authorization header value for the current profile.
    Header,
    /// Log out and remove stored credentials.
    Logout,
}

/// Arguments for the `api` subcommand.
#[derive(Args, Debug)]
pub struct ApiArgs {
    /// API endpoint path (e.g., "clinicians").
    pub endpoint: String,

    /// HTTP method to use.
    #[arg(short = 'X', long = "method", default_value = "GET")]
    pub method: String,

    /// Additional HTTP headers (e.g., "Accept: application/json").
    #[arg(short = 'H', long = "header")]
    pub headers: Vec<String>,

    /// Request body fields as key=value pairs, sent as application/vnd.api+json
    /// unless -H sets Content-Type (implies POST if no method set).
    #[arg(short = 'f', long = "field")]
    pub fields: Vec<String>,

    /// Output raw JSON without pretty-printing.
    #[arg(long)]
    pub raw: bool,
}

/// Arguments for the `skills` subcommand.
#[derive(Args, Debug)]
pub struct SkillsArgs {
    #[command(subcommand)]
    pub command: SkillsCommands,
}

/// Subcommands for `skills`.
#[derive(Subcommand, Debug)]
pub enum SkillsCommands {
    /// Install the rw agent skill for Claude Code.
    Install(SkillsInstallArgs),
}

/// Arguments for `skills install`.
#[derive(Args, Debug)]
pub struct SkillsInstallArgs {
    /// Install to `.claude/` instead of global `~/.claude/`.
    #[arg(long)]
    pub local: bool,

    /// Do not overwrite an existing skill file.
    #[arg(long)]
    pub no_clobber: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_profile_auth_client_flags_conflict_with_basic_flags() {
        use clap::Parser;
        assert!(Cli::try_parse_from([
            "rw",
            "config",
            "profile",
            "auth",
            "demo",
            "--client-id",
            "a",
            "--username",
            "b",
        ])
        .is_err());
        assert!(Cli::try_parse_from([
            "rw",
            "config",
            "profile",
            "auth",
            "demo",
            "--client-secret",
            "a",
            "--password",
            "b",
        ])
        .is_err());
    }

    #[test]
    fn test_profile_auth_client_flags_parse() {
        use clap::Parser;
        assert!(Cli::try_parse_from([
            "rw",
            "config",
            "profile",
            "auth",
            "demo",
            "--client-id",
            "a",
            "--client-secret",
            "b",
        ])
        .is_ok());
    }

    #[test]
    fn test_auth_flag_long() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "--auth", "mercy", "auth", "status"]).unwrap();
        assert_eq!(cli.auth.as_deref(), Some("mercy"));
    }

    #[test]
    fn test_auth_flag_short() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "-A", "mercy", "auth", "status"]).unwrap();
        assert_eq!(cli.auth.as_deref(), Some("mercy"));
    }

    #[test]
    fn test_auth_flag_default_none() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "auth", "status"]).unwrap();
        assert!(cli.auth.is_none());
    }

    #[test]
    fn test_auth_flag_validates_slug() {
        use clap::Parser;
        // Uppercase letter should fail slug validation.
        let err = Cli::try_parse_from(["rw", "-A", "Mercy", "auth", "status"]).unwrap_err();
        assert!(err.to_string().contains("not a valid slug"));
    }

    #[test]
    fn test_auth_flag_propagates_to_subcommands() {
        use clap::Parser;
        // The flag is global, so it works after the subcommand too.
        let cli = Cli::try_parse_from(["rw", "auth", "status", "-A", "mercy"]).unwrap();
        assert_eq!(cli.auth.as_deref(), Some("mercy"));
    }

    #[test]
    fn test_stage_flag_long() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "--stage", "dev", "auth", "status"]).unwrap();
        assert_eq!(cli.stage, Some(Stage::Dev));
    }

    #[test]
    fn test_stage_flag_short() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "-g", "local", "auth", "status"]).unwrap();
        assert_eq!(cli.stage, Some(Stage::Local));
    }

    #[test]
    fn test_stage_flag_default_none() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "auth", "status"]).unwrap();
        assert!(cli.stage.is_none());
    }

    #[test]
    fn test_stage_flag_rejects_unknown_stage() {
        use clap::Parser;
        let err = Cli::try_parse_from(["rw", "-g", "staging", "auth", "status"]).unwrap_err();
        assert!(err.to_string().contains("invalid value"));
    }

    #[test]
    fn test_stage_flag_propagates_to_subcommands() {
        use clap::Parser;
        // The flag is global, so it works after the subcommand too.
        let cli = Cli::try_parse_from(["rw", "clinicians", "show", "me", "-g", "dev"]).unwrap();
        assert_eq!(cli.stage, Some(Stage::Dev));
    }

    #[test]
    fn test_config_profile_add_keeps_its_own_stage_flag() {
        use clap::Parser;
        // clap skips propagating a global arg into a subcommand that already
        // declares the same arg id, so `add` keeps its local `-g`.
        let cli =
            Cli::try_parse_from(["rw", "config", "profile", "add", "demo", "-g", "prod"]).unwrap();
        let Commands::Config(config_args) = cli.command else {
            panic!("expected the config subcommand");
        };
        let ConfigCommands::Profile(profile_args) = config_args.command else {
            panic!("expected the profile subcommand");
        };
        let ConfigProfileCommands::Add(add_args) = profile_args.command else {
            panic!("expected the add subcommand");
        };
        assert_eq!(add_args.stage, Some(Stage::Prod));
    }

    #[test]
    fn test_config_profile_set_keeps_its_own_stage_flag() {
        use clap::Parser;
        let cli = Cli::try_parse_from(["rw", "config", "profile", "set", "demo", "-g", "sandbox"])
            .unwrap();
        let Commands::Config(config_args) = cli.command else {
            panic!("expected the config subcommand");
        };
        let ConfigCommands::Profile(profile_args) = config_args.command else {
            panic!("expected the profile subcommand");
        };
        let ConfigProfileCommands::Set(set_args) = profile_args.command else {
            panic!("expected the set subcommand");
        };
        assert_eq!(set_args.stage, Some(Stage::Sandbox));
    }
}
