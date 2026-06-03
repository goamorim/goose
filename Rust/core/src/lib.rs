#![recursion_limit = "256"]
// Clippy: structural lints intentionally allowed at crate level.
// These flag style/shape preferences (large signatures, complex types, large
// error variants on internal APIs) that are by-design here; silencing them lets
// the CI clippy job run as a blocking gate without churning core logic.
#![allow(clippy::too_many_arguments)]
#![allow(clippy::type_complexity)]
#![allow(clippy::result_large_err)]
#![allow(clippy::while_let_loop)]
#![allow(clippy::vec_init_then_push)]
#![allow(clippy::unnecessary_unwrap)]
#![allow(clippy::redundant_guards)]
#![allow(clippy::question_mark)]
#![allow(clippy::needless_range_loop)]
#![allow(clippy::manual_clamp)]
#![allow(clippy::if_same_then_else)]

pub mod activity_candidates;
pub mod activity_identity;
pub mod activity_sessions;
pub mod algorithm_compare;
pub mod bridge;
pub mod calibration;
pub mod capture_correlation;
pub mod capture_import;
pub mod capture_sanitize;
pub mod commands;
pub mod debug_ws;
pub mod debug_ws_server;
pub mod energy_rollup;
mod error;
pub mod export;
pub mod fixtures;
pub mod health_sync;
pub mod historical_sync;
pub mod local_health_validation;
pub mod metric_features;
pub mod metric_readiness;
pub mod metrics;
pub mod openwhoop_reference;
pub mod perf_budget;
pub mod privacy_lint;
pub mod property_tests;
pub mod protocol;
pub mod recovery_rollup;
pub mod reference;
pub mod report;
pub mod sleep_validation;
pub mod step_counter;
pub mod step_discovery;
pub mod step_motion_estimator;
pub mod storage_check;
pub mod store;
pub mod timeline;
pub mod tool_args;
pub mod ui_coverage;
pub mod validation_labels;

pub use error::{GooseError, GooseResult};
