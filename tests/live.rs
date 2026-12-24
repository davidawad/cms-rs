use cms::{Client, Level};

#[test]
#[ignore = "live data.cms.gov check"]
fn fetches_newest_county_rows_from_both_datasets() {
    let client = Client::default();
    let variation = client
        .geographic_variation(Level::County, "36061")
        .expect("geographic variation request")
        .expect("New York County row");
    assert!(variation.number("TOT_MDCR_PYMT_PC").is_some());
    let opioid = client
        .opioid_prescribing(Level::County, "36061")
        .expect("opioid request")
        .expect("New York County opioid row");
    assert!(opioid.number("Opioid_Prscrbng_Rate").is_some());
    let sertraline = client
        .part_d_prescribers_by_drug(Level::State, "34", "Sertraline Hcl", "Sertraline Hcl")
        .expect("Part D prescriber request")
        .expect("New Jersey sertraline row");
    assert_eq!(sertraline.text("Prscrbr_Geo_Desc"), Some("New Jersey"));
    assert_eq!(sertraline.number("Tot_Clms"), Some(367_626.0));
    assert_eq!(sertraline.number("Tot_Benes"), Some(74_734.0));
    println!(
        "{} per-capita ${:?}; opioid {:?}%; sertraline claims {:?}",
        variation.text("YEAR").unwrap_or("?"),
        variation.number("TOT_MDCR_PYMT_PC"),
        opioid.number("Opioid_Prscrbng_Rate"),
        sertraline.number("Tot_Clms")
    );
}
