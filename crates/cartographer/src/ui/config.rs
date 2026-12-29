pub const DEFAULT_INFO_WINDOW_SIZE: [f32; 2] = [300.0, 400.0];

/*Custom Area prop*/
pub const DEFAULT_AREA_THICKNESS: f32 = 0.1;
pub const GRADIENT_START: egui::Color32 = egui::Color32::BLACK;
pub const GRADIENT_END: egui::Color32 = egui::Color32::TRANSPARENT;
pub const INNER_MARGIN: f32 = 15.0;

/*GameOptions area (Side area)*/
pub const UPDATE_BUTTON_COLOR: egui::Color32 = egui::Color32::from_rgb(62, 114, 187);

/*PlayMode area (Top area)*/
pub const BUTTON_SIZE: [f32; 2] = [60.0, 40.0];
pub const PLAYMODE_BUTTON_COLOR: egui::Color32 = egui::Color32::from_rgb(62, 114, 187);

/*Map*/
pub const MAP_BG_COLOR: egui::Color32 = egui::Color32::from_rgb(30, 40, 60);

/*Hex Cells*/
pub const ISLAND_COLOR: egui::Color32 = egui::Color32::from_rgb(227, 157, 0);
pub const WATER_COLOR: egui::Color32 = egui::Color32::from_rgb(0, 94, 227);
pub const ROCK_COLOR: egui::Color32 = egui::Color32::from_rgb(93, 93, 93);
pub const CLIFF_COLOR: egui::Color32 = egui::Color32::from_rgb(52, 52, 58);
pub const TREASURE_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 215, 0);
pub const SELECTION_COLOR: egui::Color32 = egui::Color32::from_rgb(255, 255, 255);
pub const SHIP_COLORS: [egui::Color32; 6] = [
    egui::Color32::from_rgb(220, 70, 70),
    egui::Color32::from_rgb(80, 190, 90),
    egui::Color32::from_rgb(230, 200, 60),
    egui::Color32::from_rgb(170, 90, 220),
    egui::Color32::from_rgb(240, 130, 50),
    egui::Color32::from_rgb(70, 200, 210),
];
/// Above this many cells on screen the water is drawn as one shape, not cell by cell.
pub const MAX_DRAWN_CELLS: usize = 6000;
pub const CELL_SPACING: f32 = 20.0;
pub const CELL_RADIUS: f32 = 100.0;
