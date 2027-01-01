use dwight_sdk::v2::SearchStrategy;

#[test]
fn root_strategy_names_round_trip() {
    for (name, strategy) in [
        ("catalog", SearchStrategy::Catalog),
        ("live", SearchStrategy::Live),
        ("hybrid", SearchStrategy::Hybrid),
    ] {
        let value = serde_json::to_value(strategy).unwrap();
        assert_eq!(value, name);
        assert_eq!(
            serde_json::from_value::<SearchStrategy>(value).unwrap(),
            strategy
        );
    }
}

#[test]
fn unknown_strategies_and_routing_modes_are_rejected() {
    for name in ["unknown", "prefix", "off"] {
        assert!(serde_json::from_value::<SearchStrategy>(name.into()).is_err());
    }
}
