#![cfg(target_os = "linux")]

use ardisa_core::application::{
    AppError, DesktopHost, UiAction, UiEvent, UiEventKind, UiNode, UiNodeKind, UiTree,
};
use ardisa_desktop::{DesktopConfig, MinifbDesktopHost};

fn tree() -> UiTree {
    let mut tree = UiTree::new(
        UiNode {
            id: 1,
            parent: None,
            kind: UiNodeKind::Window,
            accessible_name: "Main window".into(),
            text: "Synthetic acceptance".into(),
            enabled: true,
        },
        8,
    )
    .expect("valid synthetic window tree");
    tree.add(UiNode {
        id: 2,
        parent: Some(1),
        kind: UiNodeKind::Button,
        accessible_name: "Save".into(),
        text: "Save".into(),
        enabled: true,
    })
    .expect("valid synthetic button");
    tree
}

fn host(max_nodes: usize) -> MinifbDesktopHost {
    MinifbDesktopHost::new(DesktopConfig {
        width: 320,
        height: 240,
        title: "Ardisa desktop acceptance",
        max_nodes,
    })
    .expect("virtual-display desktop window")
}

#[test]
fn close_action_emits_one_window_closed_event_after_presenting_ui() {
    let mut host = host(8);
    let tree = tree();

    host.present(&tree).expect("present shared UI tree");
    host.apply(&UiAction::CloseWindow).expect("request close");
    host.present(&tree).expect("process close request");

    assert_eq!(
        host.next_event().expect("read close event"),
        Some(UiEvent {
            node_id: None,
            kind: UiEventKind::WindowClosed,
        }),
    );
    assert_eq!(host.next_event().expect("no duplicate close event"), None);
    host.present(&tree).expect("closed host remains terminal");
    assert_eq!(host.next_event().expect("no repeated close event"), None);
}

#[test]
fn desktop_host_rejects_ui_tree_over_its_node_limit() {
    let mut host = host(1);
    assert!(matches!(
        host.present(&tree()),
        Err(AppError::InvalidUiTree(_)),
    ));
}

#[test]
fn desktop_host_rejects_oversized_text_actions() {
    let mut host = host(8);
    let result = host.apply(&UiAction::SetText {
        node_id: 2,
        text: "x".repeat(4097),
    });
    assert!(matches!(result, Err(AppError::InvalidUiTree(_))));
}
