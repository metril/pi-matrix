//! Living Window worlds. The shared drawing code and the [`world::World`] trait are in
//! `pi-matrix-worlds-kit`, re-exported here.

pub use pi_matrix_worlds_kit::{events, gfx, m, rng};
pub mod world;
