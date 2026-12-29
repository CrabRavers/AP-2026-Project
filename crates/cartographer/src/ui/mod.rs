pub mod areas;
mod config;
pub mod map;
pub mod panels;
pub mod shipwindow;
mod style;

use crate::model::Model;

use common::{geometry::Cell, shared::ShipId, views::ShipStatus};
pub use style::apply_style;

/// What the user has selected on the map or in a list.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MapSelection {
    Cell(Cell),
    Ship(ShipId),
}

/// Which tab of the log window is open.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LogTab {
    #[default]
    Events,
    Letters,
    Ships,
}

#[derive(Debug)]
pub struct UIState {
    pub deadline_input: String,
    pub ship_view_input: bool,
    pub selection: Option<MapSelection>,
    pub map: MapRect,
    pub show_log: bool,
    pub log_tab: LogTab,
    pub gameover_dismissed: bool,
    pub notice: Option<String>, // user action alert
}

impl Default for UIState {
    fn default() -> Self {
        Self {
            deadline_input: String::new(),
            ship_view_input: false,
            selection: None,
            map: MapRect::default(),
            show_log: false,
            log_tab: LogTab::default(),
            gameover_dismissed: false,
            notice: None,
        }
    }
}

impl UIState {
    /// The cell to highlight on the map: the selected cell or where the selected Ship is.
    #[must_use]
    pub fn selected_cell(&self, model: &Model) -> Option<Cell> {
        match self.selection? {
            MapSelection::Cell(c) => Some(c),
            MapSelection::Ship(id) => match model.ship(id)? {
                ShipStatus::Afloat { position, .. } => Some(position.clone()),
                ShipStatus::Sunk { .. } => None,
            },
        }
    }
}

// For implementing default trait for egui::Rect
#[derive(Debug)]
pub struct MapRect(pub egui::Rect);

impl Default for MapRect {
    fn default() -> Self {
        Self(egui::Rect::ZERO)
    }
}
