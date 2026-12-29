//! The read-only programme and charter context.
//!
//! The record is the embedded current closed programme; the route adds the
//! profile's research links. It never parses the Markdown charter, recomputes a
//! metric, or writes.

use std::sync::Arc;

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, Programme, ProgrammeLinks};

use super::research::store as research_store;
use super::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

const PROGRAMME: &str = include_str!("../../../../contracts/programme.json");

/// Read the current closed programme and its profile-scoped links.
pub(crate) async fn get_programme(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
) -> Result<Json<Programme>, ApiFailure> {
    let profile = request_profile(&headers)?;
    let mut programme: Programme = serde_json::from_str(PROGRAMME)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    programme
        .validate()
        .map_err(|message| failure(ErrorCode::Internal, message))?;
    let improvements = research_store(&state)?;
    let rows = improvements
        .list(profile.clone(), 200)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let baselines = improvements
        .baselines(profile)
        .await
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    let matching: Vec<_> = rows
        .into_iter()
        .filter(|row| row.tier == programme.tier)
        .collect();
    let iterations_used = matching.len() as u64;
    programme.links = ProgrammeLinks {
        runs: matching.into_iter().take(10).collect(),
        baselines: baselines
            .into_iter()
            .filter(|row| row.tier == programme.tier)
            .collect(),
        iterations_used,
    };
    Ok(Json(programme))
}
