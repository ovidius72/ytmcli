use std::{error::Error, str::FromStr};

const BASE_API: &str = "http://localhost:13091";

// Available actions:
// the ytmcli with an option:
// e.g. ytmcli toggle
// e.g. ytmcli next
// - toggle: toggle play/pause
// - next: next song
// - prev: previous song
enum Action {
    Play,
    Toggle,
    Next,
    Prev,
    Like,
    Dislike,
    Shuffle,
}
impl FromStr for Action {
    type Err = ();
    fn from_str(input: &str) -> Result<Self, Self::Err> {
        match input {
            "play" => Ok(Action::Play),
            "toggle" => Ok(Action::Toggle),
            "next" => Ok(Action::Next),
            "prev" => Ok(Action::Prev),
            "like" => Ok(Action::Like),
            "dislike" => Ok(Action::Dislike),
            "shuffle" => Ok(Action::Shuffle),
            _ => Err(()),
        }
    }
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let choice = std::env::args().nth(1).expect("select an action");
    let action = Action::from_str(&choice);
    match action {
        Ok(result) => match result {
            Action::Toggle => toggle_play().await?,
            Action::Next => next().await?,
            Action::Prev => prev().await?,
            Action::Dislike => todo!(),
            Action::Like => todo!(),
            Action::Shuffle => shuffle().await?,
            Action::Play => play().await?,
        },
        _ => print!("Invalid choice"),
    }

    Ok(())
}

async fn post_action(url: &str) -> Result<(), Box<dyn Error>> {
    let client = reqwest::Client::new();
    client.post(url).send().await?;
    Ok(())
}
async fn toggle_play() -> Result<(), Box<dyn Error>> {
    let url = format!("{BASE_API}/track/toggle-play-state");
    post_action(&url).await
}

async fn play() -> Result<(), Box<dyn Error>> {
    let url = format!("{BASE_API}/track/play");
    post_action(&url).await
}

async fn next() -> Result<(), Box<dyn Error>> {
    let url = format!("{BASE_API}/track/next");
    post_action(&url).await
}

async fn prev() -> Result<(), Box<dyn Error>> {
    let url = format!("{BASE_API}/track/prev");
    post_action(&url).await
}

async fn shuffle() -> Result<(), Box<dyn Error>> {
    let url = format!("{BASE_API}/track/shuffle");
    post_action(&url).await
}
