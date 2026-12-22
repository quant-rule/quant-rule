//! The human-versus-oracle review route.
//!
//! The service owns the pairing and the quality comparison. Both clients read
//! the same document; neither recomputes the matrix.

use std::sync::Arc;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use quantrule_api::{ProfileId, SimulationReview};

use crate::review;
use crate::routes::{ApiFailure, load_run, request_profile, store, store_failure};
use crate::state::SimulationState;

/// Read the deterministic review of one run's human and oracle marks.
pub(crate) async fn get_review(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
) -> Result<Json<SimulationReview>, ApiFailure> {
    let profile = request_profile(&headers)?;
    Ok(Json(load_review(&state, &profile, &sim_id).await?))
}

/// Build the human-versus-oracle review for one run and profile.
///
/// The JSON route and the PDF document route share this loader, so both
/// present the same pairings, cells, and windows.
pub(crate) async fn load_review(
    state: &SimulationState,
    profile: &ProfileId,
    sim_id: &str,
) -> Result<SimulationReview, ApiFailure> {
    let run = load_run(state, profile, sim_id).await?;
    let marks = store(state)?
        .list_marks(profile.clone(), run.sim_id.clone(), None)
        .await
        .map_err(store_failure)?;
    Ok(review::build(&run.sim_id, &marks))
}
