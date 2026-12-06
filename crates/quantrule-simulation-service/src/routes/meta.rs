//! The indicator-at-marks meta route.
//!
//! The route is a research-plane read. It loads the run, the continuous
//! bundle, and the recorded marks, then hands the domain meta stage the
//! recorded windows. It never computes a model reading and never writes a
//! record.

use std::sync::Arc;

use axum::Json;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use quantrule_api::{ErrorCode, SimulationMeta};
use serde::Deserialize;

use crate::meta::{self, MetaOrigin};
use crate::routes::runs::load_bundle;
use crate::routes::{
    ApiFailure, failure, load_run, objects, request_profile, store, store_failure,
};
use crate::state::SimulationState;

/// The meta origin filter.
#[derive(Debug, Deserialize)]
pub(crate) struct MetaQuery {
    origin: Option<String>,
}

pub(crate) async fn get_meta(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
    query: Result<Query<MetaQuery>, QueryRejection>,
) -> Result<Json<SimulationMeta>, ApiFailure> {
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::SimulationMarkInvalid,
            "the meta query is malformed",
        )
    })?;
    let origin = MetaOrigin::parse(query.origin.as_deref())
        .map_err(|error| failure(ErrorCode::SimulationMarkInvalid, error.to_string()))?;
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let objects = objects(&state)?;
    let loaded = load_bundle(objects, &run).await?;
    let marks = store(&state)?
        .list_marks(profile, run.sim_id.clone(), None)
        .await
        .map_err(store_failure)?;
    let view = meta::view(&run, &loaded, &marks, origin)
        .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?;
    Ok(Json(view))
}
