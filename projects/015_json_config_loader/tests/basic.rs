use p015_json_config_loader::{load_config_str, ConfigError};

#[test]
fn loads_valid_config() {
    let config =
        load_config_str(r#"{"app_name":"lab","port":8080,"debug":true}"#).expect("valid config");
    assert_eq!(config.app_name, "lab");
    assert_eq!(config.port, 8080);
    assert!(config.debug);
}

#[test]
fn validates_config() {
    assert!(matches!(
        load_config_str(r#"{"app_name":"","port":8080,"debug":false}"#),
        Err(ConfigError::EmptyName)
    ));
    assert!(matches!(
        load_config_str(r#"{"app_name":"lab","port":0,"debug":false}"#),
        Err(ConfigError::InvalidPort)
    ));
}
