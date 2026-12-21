//! The Chart: owns the truth of the Archipelago. Pure and synchronous: no threads, no channels.

#![deny(unsafe_code)]
#![deny(clippy::pedantic)]

#[allow(dead_code, reason = "called by Chart::generate, which is not written yet")]
mod generation;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "called by Chart::generate, which is not written yet")
)]
mod params;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "called by Chart::generate, which is not written yet")
)]
mod seeds;
