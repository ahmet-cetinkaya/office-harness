// SPDX-License-Identifier: AGPL-3.0-or-later

use super::*;

const SERVER: &str = ":1.7";

fn signal<Body: serde::Serialize + zbus::zvariant::DynamicType>(
    service: &str,
    name: &str,
    body: &Body,
) -> Message {
    Message::signal(PATH, SERVICE, name)
        .expect("a signal")
        .sender(service)
        .expect("a sender")
        .build(body)
        .expect("a body")
}

fn board_with(id: u32, agent_id: &str) -> Board {
    let board = Board::default();
    board.locked().insert(
        (SERVER.to_owned(), id),
        Shown {
            agent_id: Some(agent_id.to_owned()),
            token: None,
        },
    );
    board
}

fn click(agent_id: &str, token: Option<&str>) -> Click {
    Click {
        agent_id: agent_id.to_owned(),
        token: token.map(str::to_owned),
    }
}

#[test]
fn a_click_brings_the_token_that_came_before_it_once() {
    let board = board_with(4, "ana");

    assert_eq!(
        board.read(&signal(SERVER, "ActivationToken", &(4_u32, "t-1"))),
        None
    );
    let clicked = signal(SERVER, "ActionInvoked", &(4_u32, "default"));

    assert_eq!(board.read(&clicked), Some(click("ana", Some("t-1"))));
    assert_eq!(board.read(&clicked), Some(click("ana", None)));
}

#[test]
fn a_click_on_the_older_of_two_opens_its_own_agent() {
    let board = board_with(4, "ana");
    board.locked().insert(
        (SERVER.to_owned(), 5),
        Shown {
            agent_id: Some("ben".to_owned()),
            token: None,
        },
    );

    let clicked = signal(SERVER, "ActionInvoked", &(4_u32, "default"));

    assert_eq!(board.read(&clicked), Some(click("ana", None)));
}

#[test]
fn signals_of_other_notifications_and_of_a_restarted_service_say_nothing() {
    let board = board_with(4, "ana");

    for (service, id) in [(SERVER, 9_u32), (":1.99", 4)] {
        assert_eq!(
            board.read(&signal(service, "ActivationToken", &(id, "t"))),
            None
        );
        assert_eq!(
            board.read(&signal(service, "ActionInvoked", &(id, "default"))),
            None
        );
    }
}

#[test]
fn a_closed_notification_is_forgotten() {
    let board = board_with(4, "ana");

    assert_eq!(
        board.read(&signal(SERVER, "NotificationClosed", &(4_u32, 2_u32))),
        None
    );

    assert!(board.locked().is_empty());
}

#[test]
fn a_notification_without_an_agent_opens_none() {
    let board = Board::default();
    board
        .locked()
        .insert((SERVER.to_owned(), 4), Shown::default());

    let clicked = signal(SERVER, "ActionInvoked", &(4_u32, "default"));

    assert_eq!(board.read(&clicked), None);
}
