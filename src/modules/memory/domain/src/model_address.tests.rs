// SPDX-License-Identifier: AGPL-3.0-or-later

#![allow(clippy::expect_used, reason = "tests fail by panicking")]

use super::*;

/// The rows of the address table of the 0120 contract with a literal address.
#[test]
fn each_address_reaches_what_the_table_says() {
    use Reach::{PrivateNetwork, ThisComputer};
    for (entered, expected) in [
        ("127.0.0.1:11434", Ok(ThisComputer)),
        ("http://[::1]:1234", Ok(ThisComputer)),
        ("http://[::ffff:127.0.0.1]", Ok(ThisComputer)),
        ("http://10.0.0.5:11434", Ok(PrivateNetwork)),
        ("http://172.16.4.2", Ok(PrivateNetwork)),
        ("http://192.168.1.20:11434", Ok(PrivateNetwork)),
        ("http://100.64.1.1:11434", Ok(PrivateNetwork)),
        ("http://169.254.10.1", Ok(PrivateNetwork)),
        ("http://[fd00::5]:11434", Ok(PrivateNetwork)),
        ("http://[::ffff:192.168.1.20]", Ok(PrivateNetwork)),
        ("http://8.8.8.8", Err(ReachFault::Public)),
        ("http://172.32.0.1", Err(ReachFault::Public)),
        ("http://100.128.0.1", Err(ReachFault::Public)),
        ("http://[2001:4860:4860::8888]", Err(ReachFault::Public)),
        ("http://[::ffff:8.8.8.8]", Err(ReachFault::Public)),
        ("http://[64:ff9b::7f00:1]", Err(ReachFault::Public)),
        ("http://0.0.0.0:11434", Err(ReachFault::Public)),
        ("http://[::]", Err(ReachFault::Public)),
    ] {
        let address = ModelAddress::parse(entered).expect(entered);
        let ip = address.host().parse().expect(entered);
        assert_eq!(Reach::of(&[ip]), expected, "{entered}");
    }
}

#[test]
fn a_name_reaches_the_farthest_of_its_addresses() {
    let ips = |texts: &[&str]| -> Vec<IpAddr> {
        texts
            .iter()
            .map(|text| text.parse().expect("address"))
            .collect()
    };
    let reach = |texts: &[&str]| Reach::of(&ips(texts));
    assert_eq!(reach(&["::1", "127.0.0.1"]), Ok(Reach::ThisComputer));
    for mixed in [["127.0.0.1", "10.0.0.1"], ["10.0.0.1", "127.0.0.1"]] {
        assert_eq!(reach(&mixed), Ok(Reach::PrivateNetwork));
    }
    for mixed in [["192.168.1.20", "8.8.8.8"], ["8.8.8.8", "192.168.1.20"]] {
        assert_eq!(reach(&mixed), Err(ReachFault::Public));
    }
    assert_eq!(reach(&[]), Err(ReachFault::Unresolved));
}

#[test]
fn an_address_has_one_form() {
    for (entered, shown) in [
        ("LocalHost:11434", "http://localhost:11434"),
        ("HTTP://10.0.0.5/", "http://10.0.0.5:80"),
        ("http://box_1.lan:8080/api//", "http://box_1.lan:8080/api"),
        ("http://[FD00:0::5]:1", "http://[fd00::5]:1"),
    ] {
        let address = ModelAddress::parse(entered).expect(entered);
        assert_eq!(address.to_string(), shown);
        assert_eq!(ModelAddress::parse(shown).as_ref(), Ok(&address));
    }
    let address = ModelAddress::parse("http://[::1]:1/a").expect("address");
    assert_eq!((address.host(), address.port()), ("::1", 1));
    assert_eq!(address.authority(), "[::1]:1");
    assert_eq!(address.path_of("/v1/models"), "/a/v1/models");
}

#[test]
fn other_texts_are_no_address() {
    for refused in [
        "",
        "http://",
        "http://user:pass@192.168.1.20",
        "ftp://192.168.1.20",
        "http://192.168.1.20?x=1",
        "http://192.168.1.20#x",
        "http://192.168.1.20/a?x",
        "http://[fe80::1%eth0]",
        "http://[::1",
        "http://::1",
        "http://[::1]x:80",
        "http://a:0",
        "http://a:",
        "http://a:+80",
        "http://a:65536",
        "http://a b",
        "http://a\r\nHost: b",
        "http://a/\r\nb",
        "http://ä",
    ] {
        assert_eq!(
            ModelAddress::parse(refused),
            Err(AddressFault::Invalid),
            "{refused:?}"
        );
    }
    for https in ["https://192.168.1.20", "HTTPS://a"] {
        assert_eq!(ModelAddress::parse(https), Err(AddressFault::Https));
    }
    let long = format!("http://a:80/{}", "a".repeat(ADDRESS_MAX_CHARS - 12));
    assert_eq!(
        ModelAddress::parse(&long).expect("address").to_string(),
        long
    );
    assert!(ModelAddress::parse(&format!("{long}a")).is_err());
    // The port that is not written counts, because the kept form names it.
    assert!(ModelAddress::parse(&long.replace(":80", "")).is_ok());
    assert!(ModelAddress::parse(&format!("a/{}", "a".repeat(190))).is_err());
}
