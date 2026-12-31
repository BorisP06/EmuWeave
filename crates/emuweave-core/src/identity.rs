//! Profile-assigned identifiers. These strings are never filesystem components.
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct LogicalSaveId {
    emulator: String,
    scope: Scope,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum Scope {
    Slot { game: String, number: u16 },
    SharedCard(String),
}

impl LogicalSaveId {
    pub fn slot(emulator: &str, game: &str, number: u16) -> Self {
        Self {
            emulator: emulator.into(),
            scope: Scope::Slot {
                game: game.into(),
                number,
            },
        }
    }

    pub fn card(emulator: &str, card: &str) -> Self {
        Self {
            emulator: emulator.into(),
            scope: Scope::SharedCard(card.into()),
        }
    }
}
