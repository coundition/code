use crate::paths::Paths;
use crate::{epic, gog};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Store {
    Epic,
    Gog,
}

impl Store {
    pub const ALL: [Store; 2] = [Store::Epic, Store::Gog];

    pub fn id(self) -> &'static str {
        match self {
            Store::Epic => "epic",
            Store::Gog => "gog",
        }
    }

    pub fn umu(self) -> &'static str {
        match self {
            Store::Epic => "egs",
            Store::Gog => "gog",
        }
    }

    pub fn of(paths: &Paths, game: &str) -> Store {
        if gog::library::knows(paths, game) { Store::Gog } else { Store::Epic }
    }

    pub fn account(self, paths: &Paths) -> Option<String> {
        match self {
            Store::Epic => epic::auth::account(paths),
            Store::Gog => gog::auth::account(paths),
        }
    }
}
