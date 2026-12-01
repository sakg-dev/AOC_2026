use std::env;
use reqwest::{
    self,
    header::COOKIE
};

pub fn get_input(day: u32) -> Result<String, Box<dyn std::error::Error>> {
    let session_id = env::var("AOC_SESSION").expect("Can't find AOC_SESSION env var, pls add it before using");
    let link = format!("https://adventofcode.com/2026/day/{}/input", day);

    let client = reqwest::blocking::Client::new();
    let res = client
        .get(link)
        .header(COOKIE, format!("session={session_id}"))
        .send()
        .expect("Unable to send request")
        .text()
        .expect("Invalid data type");

    Ok(res)
}
