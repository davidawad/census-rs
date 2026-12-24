use census::acs::Reporter;

#[test]
#[ignore = "queries the live Census Reporter API"]
fn latest_release_returns_a_state_population() {
    let (body, _) = Reporter::latest()
        .expect("client")
        .fetch(&["B01003"], &["04000US06"])
        .expect("Census Reporter response");
    let value: serde_json::Value = serde_json::from_slice(&body).expect("JSON");
    assert!(value["data"]["04000US06"]["B01003"]["estimate"]["B01003001"].is_number());
}
