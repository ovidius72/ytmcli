const BASE_API: &str = "http://localhost:13091";

// Available actions:
// the ytmcli with an option:
// e.g. ytmcli toggle
// e.g. ytmcli next
// - toggle: toggle play/pause
// - next: next song
// - prev: previous song
#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let choice = std::env::args().nth(1).expect("select an action");
    match choice.as_ref() {
        "toggle" => toggle_play().await?,
        "next" => next().await?,
        "prev" => prev().await?,
        "like" => todo!(),
        "dislike" => todo!(),
        "play" => todo!(),
        "shuffle" => todo!(),
        _ => println!("Invalid choice"),
    }

    Ok(())
}

async fn toggle_play() -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{BASE_API}/track/toggle-play-state");
    let client = reqwest::Client::new();
    client.post(url).send().await?;
    Ok(())
}

async fn next() -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{BASE_API}/track/next");
    let client = reqwest::Client::new();
    client.post(url).send().await?;
    Ok(())
}

async fn prev() -> Result<(), Box<dyn std::error::Error>> {
    let url = format!("{BASE_API}/track/prev");
    let client = reqwest::Client::new();
    client.post(url).send().await?;
    Ok(())
}
