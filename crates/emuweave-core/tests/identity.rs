use emuweave_core::identity::LogicalSaveId;
use emuweave_core::lab::Lab;

#[test]
fn equivalent_slots_ignore_device_roots() {
    let lab = Lab::new().unwrap();
    assert_ne!(lab.device_a, lab.device_b);
    let mappings = [
        (lab.device_a, LogicalSaveId::slot("fixture", "game-a", 1)),
        (lab.device_b, LogicalSaveId::slot("fixture", "game-a", 1)),
    ];
    assert_eq!(mappings[0].1, mappings[1].1);
    assert!(lab.remote.starts_with(lab.root.path()));
    assert_ne!(mappings[0].1, LogicalSaveId::slot("fixture", "game-a", 2));
    assert_ne!(mappings[0].1, LogicalSaveId::slot("fixture", "game-b", 1));
}

#[test]
fn shared_card_has_one_identity_across_games() {
    let games = ["game-a", "game-b"];
    let cards = games.map(|_| LogicalSaveId::card("fixture", "shared"));
    assert_eq!(cards[0], cards[1]);
    assert_ne!(cards[0], LogicalSaveId::card("fixture", "other"));
    assert_ne!(cards[0], LogicalSaveId::slot("fixture", "shared", 1));
    assert_ne!(cards[0], LogicalSaveId::card("other", "shared"));
}
