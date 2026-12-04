use super::aoc_get;
use reqwest::{Client, header::HeaderValue};
use serenity::all::CommandInteraction;
use std::time::Instant;
use time::{Month, OffsetDateTime};
use tracing::{info, warn};

pub async fn aoc_command(
    command: &CommandInteraction,
    client: &Client,
    lb_id: u32,
    session_cookie: &HeaderValue,
) -> String {
    let current_date = OffsetDateTime::now_utc();
    let default_year = match current_date.month() {
        Month::December => current_date.year(),
        _ => current_date.year() - 1,
    };

    let year = command
        .data
        .options
        .iter()
        .find(|option| option.name == "year")
        .and_then(|option| option.value.as_i64())
        .and_then(|year| i32::try_from(year).ok())
        .unwrap_or(default_year);

    let started_at = Instant::now();
    let result = aoc_get::fetch_leaderboard(client, lb_id, year, session_cookie).await;
    let fetch_ms = started_at.elapsed().as_millis();
    let leaderboard = match result {
        Ok(leaderboard) => leaderboard,
        Err(error) => {
            warn!(
                interaction_id = %command.id,
                leaderboard_id = lb_id,
                year,
                fetch_ms,
                http_status = error.status().map(|status| status.as_u16()),
                %error,
                "Cannot fetch Advent of Code leaderboard"
            );
            return "Not found".to_owned();
        }
    };

    let members: Vec<_> = leaderboard
        .members
        .iter()
        .filter(|member| member.local_score > 0)
        .take(25)
        .map(|member| (member, member.name.as_deref().unwrap_or("Anonymous")))
        .collect();
    info!(
        interaction_id = %command.id,
        leaderboard_id = lb_id,
        year,
        fetch_ms,
        members_total = leaderboard.members.len(),
        members_in_reply = members.len(),
        "Fetched Advent of Code leaderboard"
    );
    let longest = members
        .iter()
        .map(|(_, name)| name.len())
        .max()
        .unwrap_or_default()
        .max("Anonymous".len());
    let leaderboard = members
        .iter()
        .enumerate()
        .map(|(i, (member, name))| {
            let medal = match i {
                0 => "🥇",
                1 => "🥈",
                2 => "🥉",
                _ => "",
            };
            let rank = i + 1;
            let dashes = "-".repeat(longest - name.len() + 3);
            format!(
                "{rank:>2}) {:>4} - {name} {dashes} {:>2} ⭐ {medal}",
                member.local_score, member.stars,
            )
        })
        .collect::<Vec<_>>()
        .join("\n");

    format!(
        "**\\🎁 \\🎅 \\🌟 Advent of Code Leaderboard {year} \\☃️ \\🎄 \\❄️**\n*https://adventofcode.com/{year}/leaderboard/private/view/{lb_id}*\n```\n{leaderboard}\n```\n*Created with \\❤️ by Koen02*"
    )
}
