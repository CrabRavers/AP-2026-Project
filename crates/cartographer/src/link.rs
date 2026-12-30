//! A bridge thread waits on the Admiralty's channel **and** on the user's
//! commands at the same time (`select!`). It never blocks on either: a full
//! channel drops the message, a closed one ends the bridge, and
//! the GUI thread only ever calls non-blocking methods.

use std::thread::{self, JoinHandle};

use common::messages::harness_prelude::{AdmiraltyToCartographer, CartographerToAdmiralty};
use crossbeam_channel::{Receiver, Sender, TrySendError, bounded, select};

/// How many unread messages may wait for the GUI before new ones are dropped. (to cartographer)
const INBOUND_CAPACITY: usize = 1024;
/// How many commands may wait for the bridge before new ones are refused. (to admiralty)
const COMMAND_CAPACITY: usize = 64;

/// The Cartographer's side of its two channels, handed over by the harness.
#[derive(Debug)]
pub struct CartographerEnd {
    /// Channel to receive from the Admiralty
    pub from_admiralty: Receiver<AdmiraltyToCartographer>,
    /// Channel to send to the Admiralty
    pub to_admiralty: Sender<CartographerToAdmiralty>,
}

/// The Admiralty's side of the same two channels. Used by tests and by the fake Admiralty.
#[derive(Debug)]
pub struct AdmiraltyEnd {
    /// Channel to send to the cartographer
    pub to_cartographer: Sender<AdmiraltyToCartographer>,
    /// Channel to receive from the cartographer
    pub from_cartographer: Receiver<CartographerToAdmiralty>,
}

/// Creates both channels, each bounded to `capacity`, and returns the two ends.
#[must_use]
pub fn channel_pair(capacity: usize) -> (CartographerEnd, AdmiraltyEnd) {
    let (to_cartographer, from_admiralty) = bounded(capacity);
    let (to_admiralty, from_cartographer) = bounded(capacity);
    (
        CartographerEnd {
            from_admiralty,
            to_admiralty,
        },
        AdmiraltyEnd {
            to_cartographer,
            from_cartographer,
        },
    )
}

/// What the GUI thread receives from the bridge.
#[derive(Debug, PartialEq)]
pub enum Inbound {
    Message(AdmiraltyToCartographer),
    Disconnected,
}

/// Why a command could not be queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SendError {
    Full,
    Closed,
}

/// Handle used by the GUI thread. Every method returns immediately.
#[derive(Debug)]
pub struct Link {
    inbound: Receiver<Inbound>,
    commands: Option<Sender<CartographerToAdmiralty>>,
    #[cfg_attr(not(test), allow(dead_code, reason = "kept so tests can join the bridge"))]
    bridge: Option<JoinHandle<()>>,
}

impl Link {
    /// Starts the bridge thread for the GUI. `wake` is called after every message handed to the GUI,
    /// so an idle window can repaint (for egui: `ctx.request_repaint()`).
    #[must_use]
    pub fn spawn(endpoint: CartographerEnd, wake: impl Fn() + Send + 'static) -> Self {
        let (ui_tx, inbound) = bounded(INBOUND_CAPACITY);
        let (commands, cmd_rx) = bounded(COMMAND_CAPACITY);
        let bridge = thread::Builder::new()
            .name("cartographer-bridge".to_owned())
            .spawn(move || run_bridge(&endpoint, &cmd_rx, &ui_tx, &wake))
            .ok();
        if bridge.is_none() {
            log::error!(target: "cartographer", "could not start the bridge thread");
        }
        Self {
            inbound,
            commands: Some(commands),
            bridge,
        }
    }

    /// Everything that arrived since the last call, oldest first. Never blocks.
    #[must_use]
    pub fn drain(&self) -> Vec<Inbound> {
        // get all de bridge queue of messages
        self.inbound.try_iter().collect()
    }

    /// Queues a command for the Admiralty. Never blocks.
    ///
    /// # Errors
    /// [`SendError::Full`] if the queue is full (the command is dropped),
    /// [`SendError::Closed`] if the bridge has stopped.
    pub fn send(&self, command: CartographerToAdmiralty) -> Result<(), SendError> {
        let Some(tx) = &self.commands else {
            return Err(SendError::Closed);
        };
        // send to 'cmd_rx' that is the bridge one
        tx.try_send(command).map_err(|e| match e {
            TrySendError::Full(_) => SendError::Full,
            TrySendError::Disconnected(_) => SendError::Closed,
        })
    }
}

fn kind(msg: &AdmiraltyToCartographer) -> String {
    match msg {
        AdmiraltyToCartographer::State { round, .. } => format!("State round={round}"),
    }
}

fn run_bridge(
    endpoint: &CartographerEnd,
    cmd_rx: &Receiver<CartographerToAdmiralty>,
    ui_tx: &Sender<Inbound>,
    wake: &impl Fn(),
) {
    loop {
        select! { // Wait for one event and wake up to serve it
            recv(endpoint.from_admiralty) -> msg => { // Something is coming from Admiralty
                let Ok(msg) = msg else {
                    log::warn!(target: "cartographer", "admiralty disconnected");
                    tell_disconnected(ui_tx, wake);
                    return;
                };
                log::debug!(target: "cartographer", "dir=recv kind=\"{}\"", kind(&msg));
                match ui_tx.try_send(Inbound::Message(msg)) { // send the message to the 'inbound' that is the bridge one
                    Ok(()) => {}
                    Err(TrySendError::Full(_)) => {
                        log::warn!(target: "cartographer", "GUI queue full: message dropped");
                    }
                    Err(TrySendError::Disconnected(_)) => return,
                }
                wake();
            },
            recv(cmd_rx) -> cmd => { // Something is coming from GUI
                let Ok(cmd) = cmd else { return }; // the GUI closed
                let label = format!("{cmd:?}");
                match endpoint.to_admiralty.try_send(cmd) { // send to Admiralty that will read from 'from_admiralty'
                    Ok(()) => log::debug!(target: "cartographer", "dir=send kind=\"{label}\""),
                    Err(TrySendError::Full(_)) => {
                        log::warn!(target: "cartographer", "admiralty channel full: {label} dropped");
                    }
                    Err(TrySendError::Disconnected(_)) => {
                        log::warn!(target: "cartographer", "admiralty disconnected");
                        tell_disconnected(ui_tx, wake);
                        return;
                    }
                }
            },
        }
    }
}

/// The notice must not be lost, so it waits for room; it fails only if the GUI is gone.
fn tell_disconnected(ui_tx: &Sender<Inbound>, wake: &impl Fn()) {
    let _ = ui_tx.send(Inbound::Disconnected);
    wake();
}
