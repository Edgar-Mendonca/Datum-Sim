//! Datum Sim engine: the model and its edits, the block library, the compiler, the solvers,
//! results, routing and sweeps. Pure Rust; the window only shows what this computes.

// Numerical code reads best with index loops and explicit NaN-rejecting comparisons.
#![allow(clippy::needless_range_loop, clippy::too_many_arguments, clippy::type_complexity, clippy::neg_cmp_op_on_partial_ord)]

pub mod api;
pub mod baseline;
pub mod blocks;
pub mod bundle;
pub mod checks;
pub mod compile;
pub mod discrete;
pub mod doc;
pub mod examples;
pub mod expr;
mod hardening;
pub mod linalg;
pub mod manifest;
pub mod linearise;
pub mod lti;
pub mod measure;
pub mod mfile;
pub mod model;
pub mod motors;
pub mod physical;
pub mod plant;
pub mod proposal;
pub mod pyblock;
pub mod report;
pub mod multibody;
pub mod urdf;
pub mod nameplate;
pub mod flight;
pub mod robot;
pub mod setup;
pub mod route;
pub mod rt;
pub mod solve;
pub mod study;
pub mod support;
pub mod sweep;
pub mod units;
mod verify;
pub mod view;
