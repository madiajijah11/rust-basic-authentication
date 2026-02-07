use reqwest::Error;
use reqwest::blocking::Client;

fn main() -> Result<(), Error> {
    let client = Client::new();

    let username = "octocat".to_string();
    let password: Option<String> = None;

    let response = client
        .get("http://httpbin.org/get")
        .basic_auth(username, password)
        .send()?;

    println!("{:?}", response);

    Ok(())
}
