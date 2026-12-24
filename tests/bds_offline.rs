use census::bds::{
    parse_newest, parse_newest_counties, query_for, query_for_counties, Client, Geography, Route,
};
use std::io::{Read, Write};
use std::net::TcpListener;

const FIXTURE: &str = include_str!("fixtures/bds/state.json");

#[test]
fn newest_year_with_published_values_wins_and_suppressed_rows_are_skipped() {
    let o = parse_newest(FIXTURE).expect("parse");
    assert_eq!(o.year, 2022);
    assert_eq!(o.get("JOB_CREATION_RATE"), Some(15.2));
    assert_eq!(o.get("ESTAB"), Some(26000.0));
    assert_eq!(o.get("NOPE"), None);
}

#[test]
fn non_tables_are_errors() {
    assert!(parse_newest("{}").is_err());
    assert!(parse_newest("<html>").is_err());
    assert!(parse_newest("[[\"NAME\"]]").is_err());
}

#[test]
fn queries_name_the_geography_and_all_sector_series() {
    let q = query_for(&Geography::County("10".into(), "003".into()));
    assert!(q.contains("for=county:003&in=state:10"));
    assert!(q.contains("NAICS=00"));
    assert!(query_for(&Geography::Us).contains("for=us:1"));
}

/// One-shot local server: serves `responses` in order, one per connection.
#[allow(
    clippy::expect_used,
    reason = "test helper: failing to bind is a test failure"
)]
fn serve(responses: Vec<String>) -> String {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let addr = listener.local_addr().expect("addr");
    std::thread::spawn(move || {
        for response in responses {
            let Ok((mut stream, _)) = listener.accept() else {
                return;
            };
            let mut buf = [0u8; 2048];
            let _ = stream.read(&mut buf);
            let _ = stream.write_all(response.as_bytes());
        }
    });
    format!("http://{addr}/bds")
}

fn ok(body: &str) -> String {
    format!(
        "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
        body.len()
    )
}

#[test]
fn live_success_is_api_and_failure_falls_back_to_the_fresh_cache() {
    let dir = tempfile::tempdir().expect("tempdir");
    let fail = "HTTP/1.1 404 Not Found\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let base = serve(vec![ok(FIXTURE), fail.to_string()]);
    let client =
        Client::with_base(&base, Some("secret".into()), Some(dir.path().into())).expect("client");
    let geo = Geography::State("99".into());
    let first = client.newest(&geo).expect("live");
    assert_eq!(first.source, Route::Api);
    assert!(!first.url.contains("secret"));
    let second = client.newest(&geo).expect("cache fallback");
    assert_eq!(second.source, Route::Cache);
    assert_eq!(second.year, 2022);
}

#[test]
fn redirect_to_missing_key_page_is_credential_required() {
    let redirect =
        "HTTP/1.1 302 Found\r\nLocation: /missing_key.html\r\nContent-Length: 0\r\nConnection: close\r\n\r\n";
    let base = serve(vec![redirect.to_string()]);
    let client = Client::with_base(&base, None, None).expect("client");
    let e = client.newest(&Geography::Us).expect_err("no key");
    assert!(e.to_string().contains("credential_required"));
}

const COUNTIES: &str = include_str!("fixtures/bds/counties.json");

#[test]
fn counties_table_gives_each_county_its_own_newest_published_year() {
    let counties = parse_newest_counties(COUNTIES).expect("parse");
    assert_eq!(
        counties.keys().map(String::as_str).collect::<Vec<_>>(),
        ["99001", "99002", "99003"]
    );
    // 99001: 2023 is published.
    assert_eq!(counties["99001"].year, 2023);
    assert_eq!(counties["99001"].get("JOB_CREATION_RATE"), Some(13.5));
    // 99002: 2023 is suppressed, so 2022 is its newest.
    assert_eq!(counties["99002"].year, 2022);
    assert_eq!(counties["99002"].get("JOB_CREATION_RATE"), Some(11.0));
    // 99003: one old year only, row order does not matter.
    assert_eq!(counties["99003"].year, 2019);
    // 99004 is suppressed in every year, so it is absent.
    assert!(!counties.contains_key("99004"));
}

#[test]
fn counties_table_without_geography_columns_is_an_error() {
    assert!(parse_newest_counties(FIXTURE).is_err());
    assert!(parse_newest_counties("<html>").is_err());
}

#[test]
fn county_queries_use_one_wildcard_and_an_optional_state() {
    let nation = query_for_counties(None);
    assert!(nation.contains("for=county:*") && !nation.contains("in=state"));
    assert!(nation.contains("NAICS=00"));
    assert!(query_for_counties(Some("26")).contains("for=county:*&in=state:26"));
}

#[test]
fn one_request_reads_every_county() {
    let base = serve(vec![ok(COUNTIES)]);
    let client = Client::with_base(&base, Some("secret".into()), None).expect("client");
    let counties = client.newest_counties(None).expect("live");
    assert_eq!(counties.len(), 3);
    assert!(counties.values().all(|o| o.source == Route::Api));
    assert!(counties.values().all(|o| !o.url.contains("secret")));
}
