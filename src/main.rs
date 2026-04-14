use reqwest::blocking::Client;
use sha1::{Digest, Sha1};
use std::env;
use std::error::Error;

const CONFIG_XML_TEMPLATE: &[u8] = include_bytes!("config.xml.template");

fn stable_scm_id(git_url: &str) -> String {
    let normalized = git_url.trim().to_lowercase();

    let mut hasher = Sha1::new();
    hasher.update(normalized.as_bytes());
    let hash = hasher.finalize();

    let mut out = String::from("git-");
    for b in &hash[..6] {
        out.push_str(&format!("{:02x}", b));
    }
    out
}

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = env::args().collect();

    if args.len() != 6 {
        eprintln!(
            "usage: {} <server> <user[:token]> <webhook_token> <git_url> <display_name>",
            args[0]
        );
        std::process::exit(1);
    }

    let server = &args[1];
    let auth = &args[2];
    let webhook_token = &args[3];
    let git_url = &args[4];
    let display_name = &args[5];

    let (user, secret) = if let Some((user, secret)) = auth.split_once(':') {
        (user, Some(secret))
    } else {
        (auth.as_str(), None)
    };

    let scm_id = stable_scm_id(git_url);

    let mut xml = String::from_utf8(CONFIG_XML_TEMPLATE.to_vec())?;
    xml = xml.replace("${DISPLAY_NAME}", display_name);
    xml = xml.replace("${GIT_URL}", git_url);
    xml = xml.replace("${WEBHOOK_TOKEN}", webhook_token);
    xml = xml.replace("${SCM_ID}", &scm_id);

    let url = format!(
        "{}/createItem?name={}",
        server.trim_end_matches('/'),
        display_name
    );

    let client = Client::new();
    let resp = client
        .post(url)
        .basic_auth(user, secret)
        .header("Content-Type", "application/xml")
        .body(xml)
        .send()?;

    if !resp.status().is_success() {
        return Err(format!("jenkins returned {}", resp.status()).into());
    }

    println!("created multibranch job '{}'", display_name);
    Ok(())
}