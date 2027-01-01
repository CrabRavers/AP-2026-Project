//! Turns protocol values into the short sentences shown in the logs.
//! This is useful for dumps and event logs

use std::collections::BTreeSet;
use std::fmt::Write;

use common::geometry::Terrain;
use common::islandtrait::island::IslandResponse;
use common::messages::harness_prelude::{Outcome, Relayed, ShipStanding};
use common::shared::ShipId;
use common::views::{Event, Report, ShipStatus};

/// Names the Ships a report was addressed to ("Ship 3", "Ships 1, 4", "?").
fn recipients(to: &BTreeSet<ShipId>) -> String {
    match to.len() {
        0 => "?".to_owned(),
        1 => to.iter().next().map(|id| format!("{id:?}")).unwrap_or_default(),
        _ => {
            let ids: Vec<String> = to.iter().map(|s| s.0.to_string()).collect();
            format!("Ships {}", ids.join(", "))
        }
    }
}

/// One-line description of an Island's answer.
#[must_use]
fn describe_answer(answer: &IslandResponse) -> String {
    match answer {
        IslandResponse::Respond(clue) => format!("gave the clue \"{clue}\""),
        IslandResponse::Refused => "refused".to_owned(),
        IslandResponse::Wait(n) => format!("asked to wait at least {n} rounds"),
        IslandResponse::NothingMore => "has nothing more to offer".to_owned(),
        _ => String::new(),
    }
}

/// One-line description of a report, for the event log.
#[must_use]
pub fn describe_report(report: &Report) -> String {
    let who = recipients(&report.to);
    match &report.event {
        Event::Fired { by, target } => format!("{by:?} fired on {target:?}"),
        Event::Hit { target, hull_left } => format!("{target:?} was hit (hull left: {hull_left})"),
        Event::Missed { target } => format!("a shot at {target:?} missed"),
        Event::StruckRock { ship } => format!("{ship:?} struck a rock"),
        Event::Sunk { ship, by: Some(by) } => format!("{ship:?} sank, sunk by {by:?}"),
        Event::Sunk { ship, by: None } => format!("{ship:?} sank on a rock"),
        Event::Inherited { from, clues } => {
            format!("{who} inherited {} clues from {from:?}", clues.len())
        }
        Event::Moored { island } => format!("{who} moored at {island:?}"),
        Event::Repaired { island, hull } => format!("{who} repaired at {island:?} (hull: {hull})"),
        Event::Visitors { island, visits } => {
            format!("{island:?} told {who} about {} visitors", visits.len())
        }
        Event::Answered { island, answer } => {
            format!("{island:?} {} to {who}", describe_answer(answer))
        }
        Event::AllianceFormed { proposer, accepter } => {
            format!("{proposer:?} and {accepter:?} allied (proposed by {proposer:?})")
        }
        Event::AllianceBroken { by, with } => format!("{by:?} broke the alliance with {with:?}"),
        Event::Declared { ship, cell } => format!("{ship:?} declared the Treasure at {cell:?}"),
    }
}

/// One-line description of a relayed letter, clues included.
#[must_use]
pub fn describe_letter(letter: &Relayed) -> String {
    let mut line = format!("{:?} -> {:?}", letter.from, letter.to);
    if !letter.text.is_empty() {
        let _ = write!(line, ": {}", letter.text);
    }
    if !letter.clues.is_empty() {
        let clues: Vec<String> = letter.clues.iter().map(ToString::to_string).collect();
        let _ = write!(line, " [clues: {}]", clues.join("; "));
    }
    line
}

/// Name of a kind of terrain.
#[must_use]
pub fn describe_terrain(terrain: Terrain) -> String {
    match terrain {
        Terrain::Clear => "clear water".to_owned(),
        Terrain::Rock => "rock".to_owned(),
        Terrain::Island(id) => format!("{id:?}"),
        Terrain::Cliff => "cliff".to_owned(),
    }
}

/// One-line description of a Ship's state, for lists.
#[must_use]
pub fn describe_ship(status: &ShipStatus, hull_strength: Option<u32>) -> String {
    match status {
        ShipStatus::Afloat {
            hull,
            moored,
            ally,
            owned_clues,
            ..
        } => {
            let hull = hull_strength.map_or(hull.to_string(), |max| format!("{hull}/{max}"));
            let mut line = format!("hull {hull}, {} clues", owned_clues.len());
            if *moored {
                line.push_str(", moored");
            }
            if let Some(a) = ally {
                let _ = write!(line, ", allied with {a:?}");
            }
            line
        }
        ShipStatus::Sunk {
            sunk_round,
            full_strength_clues_at_sinking,
        } => {
            format!("sunk in round {sunk_round} ({full_strength_clues_at_sinking} full clues)")
        }
    }
}

/// Headline and ranking rows of the end screen. Rows are empty when the game had a winner.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct OutcomeSummary {
    /// What happened.
    pub headline: String,
    /// One `(place, ship, full clues, status)` row per Ship, best first.
    pub rows: Vec<(usize, ShipId, u8, String)>,
}

/// Builds what the end screen shows.
#[must_use]
pub fn summarize_outcome(outcome: &Outcome, round: u32) -> OutcomeSummary {
    let rank = |ranking: &[ShipStanding; 6]| {
        ranking
            .iter()
            .enumerate()
            .map(|(i, standing)| {
                let status = standing
                    .sunk_round
                    .map_or("afloat".to_owned(), |r| format!("sunk in round {r}"));
                (i + 1, standing.ship, standing.full_clues, status)
            })
            .collect()
    };
    match outcome {
        Outcome::Declared { winner, treasure } => OutcomeSummary {
            headline: format!("{winner:?} found the Treasure at {treasure:?} in round {round}"),
            rows: Vec::new(),
        },
        Outcome::RoundCap { ranking } => OutcomeSummary {
            headline: format!("Round limit reached after round {round}: nobody found the Treasure"),
            rows: rank(ranking),
        },
        Outcome::AllSunk { ranking } => OutcomeSummary {
            headline: format!("Every Ship sank by round {round}"),
            rows: rank(ranking),
        },
        _ => OutcomeSummary {
            headline: "Game ended".to_string(),
            rows: Vec::new(),
        },
    }
}
