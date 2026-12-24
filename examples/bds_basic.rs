//! `[CENSUS_API_KEY=...] cargo run --example bds_basic`
use census::bds::{Client, Geography};

fn main() -> Result<(), census::bds::Error> {
    let client = Client::new(key("CENSUS_API_KEY").ok(), None)?;
    let o = client.newest(&Geography::State("10".into()))?;
    println!(
        "{} job creation rate: {:?}%",
        o.year,
        o.get("JOB_CREATION_RATE")
    );
    Ok(())
}

/// `name` from the environment.
fn key(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|why| format!("{name}: {why}"))
}
