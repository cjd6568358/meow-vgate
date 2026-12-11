//! meow-vgate VLESS/WS config hook tests. Synthetic UUIDs only.

#![cfg(feature = "server-inbound")]

use meow_config::{load_config_from_str, ListenerSpec};

const VLESS_YAML: &str = r#"
listeners:
  - name: vless-in
    type: vless
    listen: 0.0.0.0
    port: 19001
    users:
      - uuid: 00000000-0000-4000-8000-000000000001
        flow: xtls-rprx-vision
    ws-path: /ws
"#;

#[tokio::test]
async fn c01_parses_vless_ws_listener() {
    let config = load_config_from_str(VLESS_YAML)
        .await
        .expect("deployment-shaped VLESS/WS listener must parse");
    let nl = config
        .listeners
        .named
        .iter()
        .find(|nl| nl.name == "vless-in")
        .expect("vless listener present");
    assert_eq!(nl.port, 19001);
    assert_eq!(nl.spec.type_name(), "vless");
    let ListenerSpec::VlessWs(spec) = &nl.spec else {
        panic!("expected VlessWs listener spec");
    };
    assert_eq!(spec.users.len(), 1);
    assert_eq!(spec.users[0].uuid, "00000000-0000-4000-8000-000000000001");
    assert_eq!(spec.ws_path.as_deref(), Some("/ws"));
}

#[tokio::test]
async fn c02_ws_path_defaults_to_none() {
    let yaml = r#"
listeners:
  - name: minimal-vless
    type: vless
    listen: 127.0.0.1
    port: 0
    users:
      - uuid: 00000000-0000-4000-8000-000000000002
"#;
    let config = load_config_from_str(yaml)
        .await
        .expect("minimal VLESS/WS config must parse");
    let ListenerSpec::VlessWs(spec) = &config.listeners.named[0].spec else {
        panic!("expected VlessWs listener spec");
    };
    assert_eq!(spec.ws_path, None);
}

#[tokio::test]
async fn c03_empty_users_rejected() {
    let yaml = r#"
listeners:
  - name: bad-vless
    type: vless
    listen: 127.0.0.1
    port: 19001
    users: []
"#;
    assert!(load_config_from_str(yaml).await.is_err());
}
