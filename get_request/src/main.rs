use anyhow::Result;
use serde::Deserialize;

#[derive(Deserialize)]
struct HttpBinResponse {
    url: String,
    origin: String,
}

fn main() -> Result<()> {
    let res = reqwest::blocking::get("https://httpbin.org/get")?;

    let status = res.status();
    let headers = res.headers().clone();

    let data: HttpBinResponse = res.json()?;

    println!("Status: {}", status);
    println!("Headers:\n{:#?}", headers);
    println!("Your IP : {}", data.origin);
    println!("URL : {}", data.url);
    Ok(())
}
