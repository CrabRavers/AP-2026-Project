use crate::{
    Setup,
    actions::Action,
    link::{CartographerEnd, Inbound, Link},
    model::Model,
    ui::{self as cui, UIState},
};

/// GUI data
pub struct Cartographer {
    model: Model,
    ui_state: UIState,
    link: Link,
}

impl Cartographer {
    #[must_use]
    /// Create a new Cartographer
    pub fn new(cc: &eframe::CreationContext<'_>, endpoint: CartographerEnd, setup: Setup) -> Self {
        cui::apply_style(&cc.egui_ctx);
        let ctx = cc.egui_ctx.clone();
        Self {
            model: Model::new(setup),
            ui_state: UIState::default(),
            link: Link::spawn(endpoint, move || ctx.request_repaint()),
        }
    }

    fn recv(&mut self) {
        for inbound in self.link.drain() {
            match inbound {
                Inbound::Message(msg) => self.model.apply(msg),
                Inbound::Disconnected => self.model.set_disconnected(),
            }
        }
    }

    fn execute(&mut self, actions: Vec<Action>) {
        for action in actions {
            match action.apply(&mut self.model) {
                Ok(Some(command)) => {
                    let label = format!("{command:?}");
                    match self.link.send(command) {
                        Ok(()) => self.ui_state.notice = None,
                        Err(e) => {
                            log::warn!(target: "cartographer", "command {label} not sent: {e:?}");
                            self.ui_state.notice = Some(format!("Command not sent: {e:?}"));
                        }
                    }
                }
                Ok(None) => self.ui_state.notice = None,
                Err(e) => {
                    self.ui_state.notice = Some(format!("Invalid deadline: {e:?}"));
                }
            }
        }
    }

    fn save_dump(&mut self) {
        let Some(text) = self.model.dump() else {
            return;
        };
        let dir = std::path::Path::new("dumps");
        let path = dir.join(format!("dump-round-{}.txt", self.model.round()));
        let result = std::fs::create_dir_all(dir).and_then(|()| std::fs::write(&path, text));
        match result {
            Ok(()) => self.ui_state.notice = Some(format!("Dump saved to {}", path.display())),
            Err(e) => {
                log::warn!(target: "cartographer", "dump not saved: {e}");
                self.ui_state.notice = Some(format!("Dump not saved: {e}"));
            }
        }
        self.model.clear_dump();
    }
}

impl eframe::App for Cartographer {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.recv();
        self.save_dump();
        let mut actions: Vec<Action> = Vec::new();

        cui::sea_map::map(ui, &self.model, &mut self.ui_state);

        cui::areas::top_area(ui, &self.model, &mut actions);
        cui::areas::side_area(ui, &mut self.ui_state, &self.model, &mut actions);
        cui::areas::bottom_area(ui, &self.ui_state, &self.model);

        cui::shipwindow::show_window(ui, &mut self.ui_state, &self.model, &mut actions);

        cui::panels::log_window(ui, &mut self.ui_state, &self.model);
        cui::panels::end_screen(ui, &mut self.ui_state, &self.model);

        self.execute(actions);
    }
}
/// Run the window
///
/// # Errors
///
/// Returns an error if `eframe` fails to initialize or run the native window.
pub fn run(endpoint: CartographerEnd, setup: Setup) -> eframe::Result {
    let mut viewport = egui::ViewportBuilder::default()
        .with_inner_size([1000.0, 700.0])
        .with_min_inner_size([1000.0, 700.0]);
    match eframe::icon_data::from_png_bytes(&include_bytes!("../assets/icon.png")[..]) {
        Ok(icon) => viewport = viewport.with_icon(icon),
        Err(e) => log::warn!(target: "cartographer", "icon not loaded: {e}"),
    }
    let native_options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    eframe::run_native(
        "Archipelago Map",
        native_options,
        Box::new(move |cc| {
            egui_extras::install_image_loaders(&cc.egui_ctx);
            Ok(Box::new(Cartographer::new(cc, endpoint, setup)))
        }),
    )
}
