use reqwest::header::USER_AGENT;
use reqwest::Error;
use serde::Deserialize;

#[derive(Deserialize, Debug)]
struct User {
    login: String,
    id: u32,
}

#[tokio::main]
async fn main() -> Result<(), Error> {
    let request_url = format!(
        "https://api.github.com/repos/{owner}/{repo}/stargazers",
        owner = "rust-lang-nursery",
        repo = "rust-cookbook"
    );
    println!("{}", request_url);
    let client = reqwest::Client::new();
    let response = client
        .get(&request_url)
        .header(USER_AGENT, "RUST web-api-client Demo")
        .send()
        .await?;

    println!("Status: {}", response.status());

    if response.status().is_success() {
        let status = response.status();
        let text = response.text().await?;
        println!("Request failed with status {}: {}", status, text);
        return Ok(());
    }

    let users: Vec<User> = response.json().await?;
    println!("{:?}", users);
    Ok(())
}
