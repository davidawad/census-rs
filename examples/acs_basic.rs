use census::acs::Reporter;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let reporter = Reporter::latest()?;
    let (body, url) = reporter.fetch(&["B01003"], &["04000US06"])?;
    println!("Census Reporter response: {} bytes from {url}", body.len());

    if let Ok(key) = key("CENSUS_API_KEY") {
        if let Some(key) = census::acs::ApiKey::new(key) {
            let client = census::acs::Client::new(key)?;
            let query = census::acs::Query {
                year: 2023,
                dataset: "acs/acs5".to_owned(),
                variables: vec!["NAME".to_owned(), "B01003_001E".to_owned()],
                geography: census::acs::Geography {
                    for_clause: "state:06".to_owned(),
                    in_clauses: Vec::new(),
                },
            };
            let (body, _) = client.fetch(&query)?;
            println!(
                "Census API response: {} rows",
                census::acs::parse_api(&body)?.len()
            );
        }
    }
    Ok(())
}

/// `name` from the environment.
fn key(name: &str) -> Result<String, String> {
    std::env::var(name).map_err(|why| format!("{name}: {why}"))
}
