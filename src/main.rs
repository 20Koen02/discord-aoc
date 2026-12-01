mod aoc_command;
mod aoc_get;

use reqwest::header::HeaderValue;
use serenity::all::{
    ApplicationId, Client, Command, CommandOptionType, Context, CreateCommand, CreateCommandOption,
    CreateInteractionResponse, CreateInteractionResponseMessage, EventHandler, GatewayIntents,
    Interaction, Ready, validate_token,
};
use serenity::async_trait;
use std::{
    collections::HashMap, env, error::Error, num::NonZeroU32, process::ExitCode, time::Instant,
};
use tracing::{error, info};
use tracing_subscriber::filter::{EnvFilter, LevelFilter};

struct Handler {
    aoc_client: reqwest::Client,
    leaderboard_id: u32,
    session_cookie: HeaderValue,
}

#[async_trait]
impl EventHandler for Handler {
    async fn interaction_create(&self, ctx: Context, interaction: Interaction) {
        if let Interaction::Command(command) = interaction {
            let started_at = Instant::now();
            let content = match command.data.name.as_str() {
                "ping" => "Hey, I'm alive!".to_string(),
                "aoc" => {
                    aoc_command::aoc_command(
                        &command,
                        &self.aoc_client,
                        self.leaderboard_id,
                        &self.session_cookie,
                    )
                    .await
                }
                _ => "command not implemented :(".to_string(),
            };

            let response = CreateInteractionResponse::Message(
                CreateInteractionResponseMessage::new().content(content),
            );
            if let Err(error) = command.create_response(&ctx.http, response).await {
                error!(
                    interaction_id = %command.id,
                    command = %command.data.name,
                    elapsed_ms = started_at.elapsed().as_millis(),
                    %error,
                    "Cannot respond to slash command"
                );
            }
        }
    }

    async fn ready(&self, ctx: Context, ready: Ready) {
        info!(bot = %ready.user.name, "Connected to Discord");

        let commands = vec![
            CreateCommand::new("ping").description("A ping command"),
            CreateCommand::new("aoc")
                .description("Get the Advent of Code leaderboard")
                .add_option(CreateCommandOption::new(
                    CommandOptionType::Integer,
                    "year",
                    "The year",
                )),
        ];
        match Command::set_global_commands(&ctx.http, commands).await {
            Ok(commands) => info!(count = commands.len(), "Registered slash commands"),
            Err(error) => error!(%error, "Cannot register slash commands"),
        }
    }
}

#[tokio::main]
async fn main() -> ExitCode {
    let filter = EnvFilter::builder()
        .with_default_directive(LevelFilter::INFO.into())
        .from_env_lossy();
    tracing_subscriber::fmt().with_env_filter(filter).init();

    if let Err(error) = run().await {
        error!(%error, "Bot stopped");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}

async fn run() -> Result<(), Box<dyn Error>> {
    let file_env = match dotenvy::dotenv_iter() {
        Ok(values) => values
            .collect::<Result<HashMap<_, _>, _>>()
            .map_err(|_| "Cannot read settings from .env")?,
        Err(error) if error.not_found() => HashMap::new(),
        Err(_) => return Err("Cannot open .env".into()),
    };
    let required_env = |name: &str| {
        let value = match env::var(name) {
            Err(env::VarError::NotPresent) => file_env.get(name).cloned(),
            result => result.ok(),
        };
        value
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| format!("{name} must be set to a non-empty UTF-8 value"))
    };

    let token = required_env("DISCORD_TOKEN")?;
    validate_token(&token).map_err(|_| "DISCORD_TOKEN has an invalid format")?;

    let application_id: ApplicationId = required_env("APPLICATION_ID")?
        .parse()
        .map_err(|_| "APPLICATION_ID must be a positive Discord application ID")?;
    let leaderboard_id: NonZeroU32 = required_env("AOC_LB")?
        .parse()
        .map_err(|_| "AOC_LB must be a positive leaderboard ID")?;
    let session = required_env("AOC_SESSION")?;
    let mut session_cookie = HeaderValue::try_from(format!("session={session}"))
        .map_err(|_| "AOC_SESSION contains invalid HTTP header characters")?;
    session_cookie.set_sensitive(true);

    info!(%application_id, leaderboard_id = leaderboard_id.get(), "Starting Discord client");
    let mut client = Client::builder(token, GatewayIntents::empty())
        .event_handler(Handler {
            aoc_client: reqwest::Client::builder().build()?,
            leaderboard_id: leaderboard_id.get(),
            session_cookie,
        })
        .application_id(application_id)
        .await?;

    client.start().await?;
    Ok(())
}
