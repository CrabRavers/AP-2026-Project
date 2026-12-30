mod describe;
pub mod map_snapshot;

use common::{
    geometry::{Cell, Direction},
    messages::harness_prelude::{AdmiraltyToCartographer, Outcome, Relayed},
    shared::{Params, Round, Seed, ShipId, TurnMode},
    views::{Event, Report, ShipStatus, SpectatorView},
    wind::wind_at,
};
pub use describe::{describe_letter, describe_report, describe_ship, describe_terrain, summarize_outcome};

use crate::{Setup, model::map_snapshot::MapSnapshot};

pub const MIN_DEADLINE_MS: u32 = 1;
pub const MAX_DEADLINE_MS: u32 = 600_000;

// Rappresents the why a deadline was rejected
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DeadlineError {
    TooLow,
    TooHigh,
}

/// Checks a deadline typed by the user.
///
/// # Errors
/// [`DeadlineError`] when `ms` is outside `MIN_DEADLINE_MS..=MAX_DEADLINE_MS`.
pub fn validate_deadline(ms: u32) -> Result<u32, DeadlineError> {
    if ms < MIN_DEADLINE_MS {
        Err(DeadlineError::TooLow)
    } else if ms > MAX_DEADLINE_MS {
        Err(DeadlineError::TooHigh)
    } else {
        Ok(ms)
    }
}

/// State of the link with the Admiralty.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Connection {
    #[default]
    Waiting,
    Connected,
    Disconnected,
}

/// Events of one round, in the order the Admiralty reported them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RoundEvents {
    pub round: Round,
    pub reports: Vec<Report>,
}

/// One entry of a Ship's alliance history.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AllianceRecord {
    pub round: Round,
    pub with: ShipId,
    pub formed: bool,
    pub broken_by: Option<ShipId>,
}

/// Everything the GUI draws.
#[derive(Debug)]
pub struct Model {
    connection: Connection,
    params: Option<Params>,
    map: Option<MapSnapshot>,
    treasure: Option<Cell>,
    weather_seed: Seed,
    round: Round,
    mode: Option<TurnMode>,
    view: Option<SpectatorView>,
    round_events: Vec<RoundEvents>,
    letters: Vec<Relayed>,
    outcome: Option<Outcome>,
    dump: Option<String>,
    deadline_ms: Option<u32>,
    paused: bool,
}

impl Model {
    /// An empty model, waiting for the first message.
    #[must_use]
    pub fn new(setup: Setup) -> Self {
        Self {
            connection: Connection::Waiting,
            deadline_ms: Some(setup.params.round_deadline_ms),
            params: Some(setup.params),
            map: Some(setup.map),
            treasure: setup.treasure,
            weather_seed: setup.weather_seed,
            round: 0,
            mode: None,
            view: None,
            round_events: Vec::new(),
            letters: Vec::new(),
            paused: false,
            outcome: None,
            dump: None,
        }
    }

    /// Consumes a message from the Admiralty. Never panics, whatever it holds.
    pub fn apply(&mut self, msg: AdmiraltyToCartographer) {
        if self.connection == Connection::Waiting {
            self.connection = Connection::Connected;
        }
        let AdmiraltyToCartographer::State {
            round,
            state,
            events,
            mode,
            letters,
        } = msg;
        self.apply_state(round, state, events, mode, letters);
    }

    fn apply_state(
        &mut self,
        round: Round,
        mut state: SpectatorView,
        events: Vec<Event>,
        mode: TurnMode,
        letters: Vec<Relayed>,
    ) {
        if round < self.round {
            log::warn!(target: "cartographer", "ignoring stale state for round {round} (at {})", self.round);
            return;
        }
        self.round = round;
        self.mode = Some(mode);

        let reports = std::mem::take(&mut state.events);
        self.view = Some(state);

        // A repeated round replaces what the first copy contributed.
        self.round_events.retain(|r| r.round != round);
        self.letters.retain(|l| l.round != round);
        if !events.is_empty() {
            self.round_events.push(RoundEvents {
                round,
                reports: reports,
            });
        }
        self.letters.extend(letters);
    }

    /// Say that the channel with the Admiralty is closed.
    pub fn set_disconnected(&mut self) {
        self.connection = Connection::Disconnected;
    }

    /// State of the link with the Admiralty.
    #[must_use]
    pub fn connection(&self) -> Connection {
        self.connection
    }

    /// Game parameters, once the Admiralty has sent them.
    #[must_use]
    pub fn params(&self) -> Option<&Params> {
        self.params.as_ref()
    }

    /// The map, once the Admiralty has sent it.
    #[must_use]
    pub fn map(&self) -> Option<&MapSnapshot> {
        self.map.as_ref()
    }

    /// Last round received (0 before the first one).
    #[must_use]
    pub fn round(&self) -> Round {
        self.round
    }

    /// Last round of the game, if the parameters are known.
    #[must_use]
    pub fn round_cap(&self) -> Option<Round> {
        self.params.map(|p| p.round_cap)
    }

    /// Scheduling mode reported by the Admiralty.
    #[must_use]
    pub fn mode(&self) -> Option<TurnMode> {
        self.mode
    }

    /// Wind of the last round received.
    #[must_use]
    pub fn wind(&self) -> Option<Direction> {
        self.view.as_ref().map(|_| wind_at(self.weather_seed, self.round))
    }

    /// Where the Treasure lies, once a state has arrived.
    #[must_use]
    pub fn treasure(&self) -> Option<Cell> {
        self.treasure
    }

    /// Every Ship with its state, in identifier order.
    pub fn ships(&self) -> impl Iterator<Item = (ShipId, &ShipStatus)> {
        (0..6)
            .map(ShipId)
            .filter_map(|id| self.ship(id).map(|status| (id, status)))
    }

    /// State of one Ship.
    #[must_use]
    pub fn ship(&self, id: ShipId) -> Option<&ShipStatus> {
        self.view
            .as_ref()?
            .ship_views
            .get(id)
            .as_ref()
            .map(|ship_view| &ship_view.ship_status)
    }

    /// The afloat Ship standing on `cell`, if any.
    #[must_use]
    pub fn ship_at(&self, cell: Cell) -> Option<ShipId> {
        self.ships().find_map(|(id, st)| match st {
            ShipStatus::Afloat { position, .. } if *position == cell => Some(id),
            _ => None,
        })
    }

    /// Events of every round
    #[must_use]
    pub fn round_events(&self) -> &[RoundEvents] {
        &self.round_events
    }

    /// Every relayed letter
    #[must_use]
    pub fn letters(&self) -> &[Relayed] {
        &self.letters
    }

    /// Letters written by `ship`.
    pub fn letters_sent(&self, ship: ShipId) -> impl Iterator<Item = &Relayed> {
        self.letters.iter().filter(move |l| l.from == ship)
    }

    /// Letters received to `ship`.
    pub fn letters_received(&self, ship: ShipId) -> impl Iterator<Item = &Relayed> {
        self.letters.iter().filter(move |l| l.to == ship)
    }

    /// Alliances `ship` formed or broke, oldest first.
    /// Alliances that ended because a Ship sank are not announced and do not appear.
    #[must_use]
    pub fn alliance_history(&self, ship: ShipId) -> Vec<AllianceRecord> {
        let mut out = Vec::new();
        for entry in &self.round_events {
            for report in &entry.reports {
                match report.event {
                    Event::AllianceFormed { proposer, accepter } if proposer == ship || accepter == ship => {
                        out.push(AllianceRecord {
                            round: entry.round,
                            with: if proposer == ship { accepter } else { proposer },
                            formed: true,
                            broken_by: None,
                        });
                    }
                    Event::AllianceBroken { by, with } if by == ship || with == ship => {
                        out.push(AllianceRecord {
                            round: entry.round,
                            with: if by == ship { with } else { by },
                            formed: false,
                            broken_by: Some(by),
                        });
                    }
                    _ => {}
                }
            }
        }
        out
    }

    /// How the game ended, once it has.
    #[must_use]
    pub fn outcome(&self) -> Option<&Outcome> {
        self.outcome.as_ref()
    }

    /// Text of the last dump the Admiralty sent.
    #[must_use]
    pub fn dump(&self) -> Option<&str> {
        self.dump.as_deref()
    }

    /// Delete the last dump.
    pub fn clear_dump(&mut self) {
        self.dump = None;
    }

    /// Deadline the Admiralty is using, in milliseconds.
    #[must_use]
    pub fn deadline_ms(&self) -> Option<u32> {
        self.deadline_ms
    }

    /// Records the deadline the Cartographer asked for.
    pub fn set_deadline_requested(&mut self, ms: u32) {
        self.deadline_ms = Some(ms);
    }

    /// Whether for the Cartographer the game is paused.
    #[must_use]
    pub fn is_paused(&self) -> bool {
        self.paused
    }

    /// Records that the user paused or resumed.
    pub fn set_paused(&mut self, paused: bool) {
        self.paused = paused;
    }
}
