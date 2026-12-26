use cure_web::State;

/// The examples must pass every check that does not need an issuer chain.
#[test]
fn examples_have_no_failed_checks() {
    let now = chrono::Utc::now().timestamp_millis() as f64;
    for ex in ["tls", "csr", "roa", "mft", "cer", "crl", "asa", "gbr"] {
        let report = State::load_example(ex).unwrap().verify(vec![], now).unwrap();
        let report: serde_json::Value = serde_json::from_str(&report).unwrap();
        let bad: Vec<_> = report["checks"].as_array().unwrap().iter()
            .filter(|c| c["status"] == "fail" || c["status"] == "warn").collect();
        assert!(bad.is_empty(), "{ex}: {bad:#?}");
    }
}
