//! `zrok3`: command line client for [zrok](https://zrok.io), built on the
//! [`zrok-rs`](https://github.com/reavermodels/zrok-rust-sdk) SDK.

use clap::{Parser, Subcommand, ValueEnum};
use zrok_rs::{
    AccessRequest, BackendMode, CreateShareNameRequest, ListAccessesParams, ListSharesParams,
    NameSelection, ShareMode, ShareRequest, UnaccessRequest, UnshareRequest, UpdateShareRequest,
    ZrokClient,
};

#[derive(Parser)]
#[command(
    name = "zrok3",
    version,
    about = "Command line client for zrok, built on the zrok-rs SDK",
    long_about = "zrok3: command line client for the zrok controller api/v2, built on the\n\
                  zrok-rs SDK.\n\n\
                  Outputs JSON unless stated otherwise. Authentication uses the account API token\n\
                  (--token or ZROK2_API_TOKEN); the controller endpoint defaults to the zrok.io\n\
                  service (--api or ZROK2_API_ENDPOINT)."
)]
struct Cli {
    /// Controller endpoint, e.g. https://api-v2.zrok.io
    #[arg(long, env = "ZROK2_API_ENDPOINT", default_value = zrok_rs::client::DEFAULT_ENDPOINT)]
    api: String,

    /// Account API token
    #[arg(long, env = "ZROK2_API_TOKEN")]
    token: Option<String>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    /// Show the controller version (GET /api/v2/versions)
    Version,
    /// Show the public service configuration (no authentication required)
    Configuration,
    /// Show the account overview: environments, shares, namespaces and names
    Overview,
    /// Account operations
    Account {
        #[command(subcommand)]
        command: AccountCommand,
    },
    /// Environment operations
    Env {
        #[command(subcommand)]
        command: EnvCommand,
    },
    /// Share operations
    Share {
        #[command(subcommand)]
        command: ShareCommand,
    },
    /// Private access operations
    Access {
        #[command(subcommand)]
        command: AccessCommand,
    },
    /// Environment agent operations
    Agent {
        #[command(subcommand)]
        command: AgentCommand,
    },
    /// Controller administration (requires an admin token)
    Admin {
        #[command(subcommand)]
        command: AdminCommand,
    },
    /// Metrics
    Metrics {
        #[command(subcommand)]
        command: MetricsCommand,
    },
}

#[derive(Subcommand)]
enum AccountCommand {
    /// Invite a new account (POST /api/v2/invite)
    Invite {
        /// Email address to invite
        email: String,
        /// Invite token, when the service requires one
        #[arg(long)]
        invite_token: Option<String>,
    },
    /// Verify a registration token (POST /api/v2/verify)
    Verify {
        /// Registration token received by email
        register_token: String,
    },
    /// Log in and print the account token (POST /api/v2/login)
    Login {
        /// Account email address
        email: String,
        /// Account password (omit to type it interactively)
        #[arg(short, long)]
        password: Option<String>,
    },
}

#[derive(Subcommand)]
enum EnvCommand {
    /// Enable a new environment (POST /api/v2/enable)
    Enable {
        /// Description for the environment
        #[arg(long)]
        description: Option<String>,
        /// Host name reported for the environment
        #[arg(long)]
        host: Option<String>,
    },
    /// Disable an environment (POST /api/v2/disable)
    Disable {
        /// Ziti identity of the environment
        env_zid: String,
    },
}

#[derive(Subcommand)]
enum ShareCommand {
    /// List shares (GET /api/v2/shares)
    List {
        /// Filter by environment ziti identity
        #[arg(long)]
        env_zid: Option<String>,
        /// Filter by share mode
        #[arg(long, value_parser = parse_share_mode)]
        share_mode: Option<ShareMode>,
        /// Filter by backend mode
        #[arg(long, value_parser = parse_backend_mode)]
        backend_mode: Option<BackendMode>,
    },
    /// Show a share with full details (GET /api/v2/detail/share/{token})
    Get {
        /// Token of the share
        share_token: String,
    },
    /// Create a share (POST /api/v2/share)
    Create {
        /// Ziti identity of the environment hosting the share
        #[arg(long)]
        env_zid: String,
        /// Visibility of the share
        #[arg(long, value_enum)]
        share_mode: ShareModeChoice,
        /// Backend handling the share
        #[arg(long, value_enum)]
        backend_mode: BackendModeChoice,
        /// Backend target, e.g. http://localhost:8080
        #[arg(long)]
        target: String,
        /// Share name to register, as NAMESPACE_TOKEN:NAME
        #[arg(long = "name")]
        names: Vec<String>,
        /// Basic-auth user, as USER:PASSWORD
        #[arg(long = "basic-auth")]
        basic_auth: Vec<String>,
        /// OAuth provider, e.g. github or google
        #[arg(long)]
        oauth_provider: Option<String>,
        /// Email domain allowed by the OAuth check (repeatable)
        #[arg(long = "oauth-email-domain")]
        oauth_email_domains: Vec<String>,
        /// Interval the OAuth check refreshes at, e.g. 24h
        #[arg(long)]
        oauth_refresh_interval: Option<String>,
        /// Accounts allowed to access the share while it stays closed
        #[arg(long = "access-grant")]
        access_grants: Vec<String>,
        /// Open the share to any account (default: closed, like zrok2)
        #[arg(long)]
        open: bool,
    },
    /// Update the access grants of a share (PATCH /api/v2/share)
    Update {
        /// Token of the share
        share_token: String,
        /// Account email to add to the access grants
        #[arg(long)]
        add_grant: Vec<String>,
        /// Account email to remove from the access grants
        #[arg(long)]
        remove_grant: Vec<String>,
    },
    /// Delete a share (DELETE /api/v2/unshare)
    Delete {
        /// Ziti identity of the environment owning the share
        #[arg(long)]
        env_zid: String,
        /// Token of the share
        share_token: String,
    },
    /// List share names (GET /api/v2/share/names)
    Names,
    /// List namespaces share names can be registered in (GET /api/v2/share/namespaces)
    Namespaces,
    /// Register a share name (POST /api/v2/share/name)
    CreateName {
        /// Token of the namespace
        namespace_token: String,
        /// The share name
        name: String,
    },
}

#[derive(Subcommand)]
enum AccessCommand {
    /// List private accesses (GET /api/v2/accesses)
    List {
        /// Filter by environment ziti identity
        #[arg(long)]
        env_zid: Option<String>,
        /// Filter by accessed share token
        #[arg(long)]
        share_token: Option<String>,
    },
    /// Create a private access (POST /api/v2/access)
    Create {
        /// Ziti identity of the environment accessing the share
        #[arg(long)]
        env_zid: String,
        /// Token of the share to access
        #[arg(long)]
        share_token: String,
        /// Local address to bind the share to
        #[arg(long)]
        bind_address: String,
        /// Description of the access
        #[arg(long)]
        description: Option<String>,
    },
    /// Delete a private access (DELETE /api/v2/unaccess)
    Delete {
        /// Ziti identity of the environment owning the access
        #[arg(long)]
        env_zid: String,
        /// Token of the accessed share
        #[arg(long)]
        share_token: String,
        /// Token of the private frontend
        #[arg(long)]
        frontend_token: String,
    },
}

#[derive(Subcommand)]
enum AgentCommand {
    /// Ping the agent of an environment (POST /api/v2/agent/ping)
    Ping {
        /// Ziti identity of the environment
        env_zid: String,
    },
    /// Show the shares and accesses managed by the agent
    /// (POST /api/v2/agent/status)
    Status {
        /// Ziti identity of the environment
        env_zid: String,
    },
}

#[derive(Subcommand)]
enum AdminCommand {
    /// List all frontends (GET /api/v2/frontends)
    Frontends,
    /// List all namespaces (GET /api/v2/namespaces)
    Namespaces,
    /// List all organizations (GET /api/v2/organizations)
    Organizations,
    /// Look a share name up (GET /api/v2/name/{namespaceToken}/{name})
    GetName {
        /// Token of the namespace
        namespace_token: String,
        /// The share name
        name: String,
    },
}

#[derive(Subcommand)]
enum MetricsCommand {
    /// Show account metrics (GET /api/v2/metrics/account)
    Account {
        /// Metrics duration, e.g. 24h
        #[arg(long)]
        duration: Option<String>,
    },
    /// Show environment metrics (GET /api/v2/metrics/environment/{envId})
    Environment {
        /// Ziti identity of the environment
        env_id: String,
        /// Metrics duration, e.g. 24h
        #[arg(long)]
        duration: Option<String>,
    },
    /// Show share metrics (GET /api/v2/metrics/share/{shareToken})
    Share {
        /// Token of the share
        share_token: String,
        /// Metrics duration, e.g. 24h
        #[arg(long)]
        duration: Option<String>,
    },
}

/// CLI-facing share mode choices.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum ShareModeChoice {
    Public,
    Private,
}

/// CLI-facing backend mode choices.
#[derive(Clone, Copy, Debug, ValueEnum)]
enum BackendModeChoice {
    Proxy,
    Web,
    TcpTunnel,
    UdpTunnel,
    Caddy,
    Drive,
    Socks,
}

fn parse_share_mode(value: &str) -> Result<ShareMode, String> {
    value.parse()
}

fn parse_backend_mode(value: &str) -> Result<BackendMode, String> {
    value.parse()
}

/// Parses a `USER:PASSWORD` basic-auth credential.
fn parse_basic_auth(value: &str) -> Result<zrok_rs::AuthUser, String> {
    let (username, password) = value
        .split_once(':')
        .ok_or_else(|| format!("expected USER:PASSWORD, got '{value}'"))?;
    Ok(zrok_rs::AuthUser {
        username: username.to_string(),
        password: password.to_string(),
    })
}

/// Parses a `NAMESPACE_TOKEN:NAME` share name selection.
fn parse_name_selection(value: &str) -> Result<NameSelection, String> {
    let (namespace_token, name) = value
        .split_once(':')
        .ok_or_else(|| format!("expected NAMESPACE_TOKEN:NAME, got '{value}'"))?;
    Ok(NameSelection {
        namespace_token: namespace_token.to_string(),
        name: name.to_string(),
    })
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();
    if let Err(error) = run(cli).await {
        match error.downcast_ref::<zrok_rs::Error>() {
            Some(api_error) => eprintln!("error: {}", describe_error(api_error)),
            None => eprintln!("error: {error}"),
        }
        std::process::exit(1);
    }
}

async fn run(cli: Cli) -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client(&cli)?;

    match cli.command {
        Command::Version => {
            print_json(&client.metadata().version_inventory().await?);
        }
        Command::Configuration => {
            print_json(&client.metadata().configuration().await?);
        }
        Command::Overview => {
            require_token(&client)?;
            print_json(&client.metadata().overview().await?);
        }
        Command::Account { command } => run_account(client, command).await?,
        Command::Env { command } => run_env(client, command).await?,
        Command::Share { command } => run_share(client, command).await?,
        Command::Access { command } => run_access(client, command).await?,
        Command::Agent { command } => run_agent(client, command).await?,
        Command::Admin { command } => run_admin(client, command).await?,
        Command::Metrics { command } => run_metrics(client, command).await?,
    }
    Ok(())
}

/// Builds the client from the CLI arguments.
fn build_client(cli: &Cli) -> Result<ZrokClient, Box<dyn std::error::Error>> {
    let mut client = ZrokClient::new(&cli.api)?;
    if let Some(token) = &cli.token {
        client = client.with_token(token);
    }
    Ok(client)
}

async fn run_account(
    client: ZrokClient,
    command: AccountCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    match command {
        AccountCommand::Invite {
            email,
            invite_token,
        } => {
            client
                .account()
                .invite(&zrok_rs::InviteRequest {
                    email,
                    invite_token,
                })
                .await?;
            println!("invitation created");
        }
        AccountCommand::Verify { register_token } => {
            let response = client.account().verify(register_token).await?;
            print_json(&response);
        }
        AccountCommand::Login { email, password } => {
            let password = match password {
                Some(password) => password,
                None => rpassword::prompt_password("password: ")?,
            };
            let token = client
                .account()
                .login(&zrok_rs::LoginRequest { email, password })
                .await?;
            println!("{token}");
        }
    }
    Ok(())
}

async fn run_env(
    client: ZrokClient,
    command: EnvCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    match command {
        EnvCommand::Enable { description, host } => {
            let response = client
                .environment()
                .enable(&zrok_rs::EnableRequest { description, host })
                .await?;
            print_json(&response);
        }
        EnvCommand::Disable { env_zid } => {
            client.environment().disable(env_zid).await?;
            println!("environment disabled");
        }
    }
    Ok(())
}

async fn run_share(
    client: ZrokClient,
    command: ShareCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    match command {
        ShareCommand::List {
            env_zid,
            share_mode,
            backend_mode,
        } => {
            let list = client
                .metadata()
                .list_shares(&ListSharesParams {
                    env_zid,
                    share_mode: share_mode.map(|mode| mode.to_string()),
                    backend_mode: backend_mode.map(|mode| mode.to_string()),
                    ..ListSharesParams::default()
                })
                .await?;
            print_json(&list);
        }
        ShareCommand::Get { share_token } => {
            let share = client.metadata().get_share_detail(&share_token).await?;
            print_json(&share);
        }
        ShareCommand::Create {
            env_zid,
            share_mode,
            backend_mode,
            target,
            names,
            basic_auth,
            oauth_provider,
            oauth_email_domains,
            oauth_refresh_interval,
            access_grants,
            open,
        } => {
            let name_selections = names
                .iter()
                .map(|value| parse_name_selection(value))
                .collect::<Result<Vec<_>, _>>()?;
            let basic_auth_users = basic_auth
                .iter()
                .map(|value| parse_basic_auth(value))
                .collect::<Result<Vec<_>, _>>()?;
            let mut request = ShareRequest::new(
                env_zid,
                match share_mode {
                    ShareModeChoice::Public => ShareMode::Public,
                    ShareModeChoice::Private => ShareMode::Private,
                },
                match backend_mode {
                    BackendModeChoice::Proxy => BackendMode::Proxy,
                    BackendModeChoice::Web => BackendMode::Web,
                    BackendModeChoice::TcpTunnel => BackendMode::TcpTunnel,
                    BackendModeChoice::UdpTunnel => BackendMode::UdpTunnel,
                    BackendModeChoice::Caddy => BackendMode::Caddy,
                    BackendModeChoice::Drive => BackendMode::Drive,
                    BackendModeChoice::Socks => BackendMode::Socks,
                },
                target,
            );
            if !name_selections.is_empty() {
                request.name_selections = Some(name_selections);
            }
            if !basic_auth_users.is_empty() {
                request = request.with_basic_auth(basic_auth_users);
            }
            if let Some(provider) = oauth_provider {
                request = request.with_oauth(
                    provider,
                    (!oauth_email_domains.is_empty()).then_some(oauth_email_domains),
                    oauth_refresh_interval,
                );
            }
            if !access_grants.is_empty() {
                request = request.with_access_grants(access_grants);
            }
            if open {
                request = request.with_open_permission();
            }
            let response = client.share().share(&request).await?;
            print_json(&response);
        }
        ShareCommand::Update {
            share_token,
            add_grant,
            remove_grant,
        } => {
            client
                .share()
                .update_share(&UpdateShareRequest {
                    share_token,
                    add_access_grants: (!add_grant.is_empty()).then_some(add_grant),
                    remove_access_grants: (!remove_grant.is_empty()).then_some(remove_grant),
                })
                .await?;
            println!("share updated");
        }
        ShareCommand::Delete {
            env_zid,
            share_token,
        } => {
            client
                .share()
                .unshare(&UnshareRequest {
                    env_zid,
                    share_token,
                })
                .await?;
            println!("share deleted");
        }
        ShareCommand::Names => {
            let names = client.share().list_all_names().await?;
            print_json(&names);
        }
        ShareCommand::Namespaces => {
            let namespaces = client.share().list_share_namespaces().await?;
            print_json(&namespaces);
        }
        ShareCommand::CreateName {
            namespace_token,
            name,
        } => {
            client
                .share()
                .create_share_name(&CreateShareNameRequest {
                    namespace_token,
                    name,
                })
                .await?;
            println!("name created");
        }
    }
    Ok(())
}

async fn run_access(
    client: ZrokClient,
    command: AccessCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    match command {
        AccessCommand::List {
            env_zid,
            share_token,
        } => {
            let list = client
                .metadata()
                .list_accesses(&ListAccessesParams {
                    env_zid,
                    share_token,
                    ..ListAccessesParams::default()
                })
                .await?;
            print_json(&list);
        }
        AccessCommand::Create {
            env_zid,
            share_token,
            bind_address,
            description,
        } => {
            let response = client
                .share()
                .access(&AccessRequest {
                    env_zid,
                    share_token,
                    bind_address,
                    description,
                })
                .await?;
            print_json(&response);
        }
        AccessCommand::Delete {
            env_zid,
            share_token,
            frontend_token,
        } => {
            client
                .share()
                .unaccess(&UnaccessRequest {
                    frontend_token,
                    env_zid,
                    share_token,
                })
                .await?;
            println!("access deleted");
        }
    }
    Ok(())
}

async fn run_agent(
    client: ZrokClient,
    command: AgentCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    match command {
        AgentCommand::Ping { env_zid } => {
            let response = client.agent().ping(env_zid).await?;
            print_json(&response);
        }
        AgentCommand::Status { env_zid } => {
            let response = client.agent().remote_status(env_zid).await?;
            print_json(&response);
        }
    }
    Ok(())
}

async fn run_admin(
    client: ZrokClient,
    command: AdminCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    match command {
        AdminCommand::Frontends => {
            let frontends = client.admin().list_frontends().await?;
            print_json(&frontends);
        }
        AdminCommand::Namespaces => {
            let namespaces = client.admin().list_namespaces().await?;
            print_json(&namespaces);
        }
        AdminCommand::Organizations => {
            let organizations = client.admin().list_organizations().await?;
            print_json(&organizations);
        }
        AdminCommand::GetName {
            namespace_token,
            name,
        } => {
            let response = client.admin().get_name(&namespace_token, &name).await?;
            print_json(&response);
        }
    }
    Ok(())
}

async fn run_metrics(
    client: ZrokClient,
    command: MetricsCommand,
) -> Result<(), Box<dyn std::error::Error>> {
    require_token(&client)?;

    let metadata = client.metadata();
    let metrics = match command {
        MetricsCommand::Account { duration } => {
            metadata.get_account_metrics(duration.as_deref()).await?
        }
        MetricsCommand::Environment { env_id, duration } => {
            metadata
                .get_environment_metrics(&env_id, duration.as_deref())
                .await?
        }
        MetricsCommand::Share {
            share_token,
            duration,
        } => {
            metadata
                .get_share_metrics(&share_token, duration.as_deref())
                .await?
        }
    };
    print_json(&metrics);
    Ok(())
}

/// Prints a value as pretty JSON.
fn print_json<T: serde::Serialize>(value: &T) {
    println!(
        "{}",
        serde_json::to_string_pretty(value).expect("serializable response")
    );
}

/// Formats API errors with hints for the most common causes.
fn describe_error(error: &zrok_rs::Error) -> String {
    match error {
        zrok_rs::Error::Api { status, .. } if status.as_u16() == 401 => format!(
            "{error}\nhint: authenticate with --token or the ZROK2_API_TOKEN environment variable"
        ),
        zrok_rs::Error::Api { status, .. } if status.as_u16() == 502 => format!(
            "{error}\nhint: the environment agent is unreachable; is it enrolled and running?"
        ),
        other => other.to_string(),
    }
}

/// Ensures a token is configured before running an authenticated command.
fn require_token(client: &ZrokClient) -> Result<(), Box<dyn std::error::Error>> {
    if client.token().is_none() {
        return Err("an account token is required: pass --token or set ZROK2_API_TOKEN".into());
    }
    Ok(())
}
