use reqwest::{
    Client,
    header::{COOKIE, HeaderValue},
};
use serde::Deserialize;
use std::cmp::Reverse;
use std::collections::HashMap;

#[derive(Deserialize, Debug)]
pub struct Member {
    pub name: Option<String>,
    pub local_score: u32,
    pub stars: u32,
}

#[derive(Deserialize, Debug)]
struct ParseLeaderboard {
    members: HashMap<String, Member>,
}

pub struct Leaderboard {
    pub members: Vec<Member>,
}

pub async fn fetch_leaderboard(
    client: &Client,
    lb_id: u32,
    year: i32,
    session_cookie: &HeaderValue,
) -> Result<Leaderboard, reqwest::Error> {
    let url = format!("https://adventofcode.com/{year}/leaderboard/private/view/{lb_id}.json");
    let leaderboard = client
        .get(url)
        .header(COOKIE, session_cookie.clone())
        .send()
        .await?
        .error_for_status()?
        .json::<ParseLeaderboard>()
        .await?;

    let mut members: Vec<_> = leaderboard.members.into_values().collect();
    members.sort_by_key(|member| Reverse(member.local_score));
    Ok(Leaderboard { members })
}
