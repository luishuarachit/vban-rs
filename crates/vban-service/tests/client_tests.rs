use vban_service::{KindId, KindLayout, VmClient};

#[test]
fn kind_layout_basic() {
    let layout = KindLayout::for_kind(KindId::Basic);
    assert_eq!(layout.num_strips, 3);
    assert_eq!(layout.num_buses, 2);
}

#[test]
fn kind_layout_banana() {
    let layout = KindLayout::for_kind(KindId::Banana);
    assert_eq!(layout.num_strips, 5);
    assert_eq!(layout.num_buses, 5);
}

#[test]
fn kind_layout_potato() {
    let layout = KindLayout::for_kind(KindId::Potato);
    assert_eq!(layout.num_strips, 8);
    assert_eq!(layout.num_buses, 8);
}

#[test]
fn kind_id_to_u8() {
    assert_eq!(KindId::Basic as u8, 1);
    assert_eq!(KindId::Banana as u8, 2);
    assert_eq!(KindId::Potato as u8, 3);
}

#[test]
fn kind_id_from_u8() {
    assert_eq!(KindId::from_u8(1), Some(KindId::Basic));
    assert_eq!(KindId::from_u8(3), Some(KindId::Potato));
    assert_eq!(KindId::from_u8(0), None);
}

#[test]
fn vm_client_new_valid() {
    let client = VmClient::new("127.0.0.1", 6980, "Command1");
    assert!(client.is_ok());
}

#[test]
fn vm_client_new_invalid_host() {
    let client = VmClient::new("not a valid addr", 6980, "Command1");
    assert!(client.is_err());
}

#[test]
fn vm_client_new_invalid_stream_name() {
    let client = VmClient::new("127.0.0.1", 6980, "this_is_way_too_long_for_a_stream_name");
    assert!(client.is_err());
}

#[test]
fn vm_client_logout_without_login() {
    let mut client = VmClient::new("127.0.0.1", 6980, "Command1").unwrap();
    client.logout();
}

#[test]
fn param_name_strip_pattern() {
    let (kind, idx, field) = vban_service::parse_param_name("Strip[0].Mute").unwrap();
    assert_eq!(kind, 's');
    assert_eq!(idx, 0);
    assert_eq!(field, "Mute");
    let (kind, idx, field) = vban_service::parse_param_name("Bus[2].Gain").unwrap();
    assert_eq!(kind, 'b');
    assert_eq!(idx, 2);
    assert_eq!(field, "Gain");
    assert!(vban_service::parse_param_name("Invalid").is_none());
    assert!(vban_service::parse_param_name("Strip[abc].Mute").is_none());
}

#[test]
#[cfg_attr(not(feature = "e2e"), ignore)]
fn e2e_login_logout() {
    let host = std::env::var("VBAN_TEST_HOST").unwrap_or_else(|_| "127.0.0.1".into());
    let port: u16 = std::env::var("VBAN_TEST_PORT")
        .ok()
        .and_then(|p| p.parse().ok())
        .unwrap_or(6980);
    let mut client = VmClient::new(&host, port, "Command1").unwrap();
    let result = client.login(&host, port);
    if result.is_ok() {
        client.logout();
    }
}
