//! Profile routes.
//!
//! A profile is created under the signed-in user. In open mode it is unowned;
//! in accounts mode the owner is the session user, and a duplicate id owned by
//! someone else is a conflict rather than an adoption.

use std::sync::Arc;

use axum::Extension;
use axum::extract::rejection::JsonRejection;
use axum::extract::{Json, State};
use axum::http::StatusCode;
use quantrule_api::{CreateProfileRequest, ErrorCode, ProfileId, ProfileSummary};

use crate::auth::CurrentUser;
use crate::profile::{ProfileError, ProfileRecord};
use crate::server::{ApiFailure, AppState, failure, service_failure};
use quantrule_runtime::clock;

/// Build the wire summary for one profile.
pub(crate) async fn summary(
    state: &AppState,
    record: ProfileRecord,
) -> Result<ProfileSummary, ApiFailure> {
    let profile = record.profile_id.clone();
    let datasets = match state.data.as_ref() {
        Some(data) => data
            .dataset_count(profile.clone())
            .await
            .map_err(service_failure)?,
        None => 0,
    };
    let runs = match state.runs.as_ref() {
        Some(runs) => runs
            .run_count(profile.clone())
            .await
            .map_err(service_failure)?,
        None => 0,
    };
    let simulations = match state.simulations.as_ref() {
        Some(simulations) => simulations
            .simulation_count(profile)
            .await
            .map_err(service_failure)?,
        None => 0,
    };
    Ok(ProfileSummary {
        profile_id: record.profile_id,
        name: record.name,
        datasets,
        runs,
        simulations,
    })
}

/// Create a profile, or return the existing one when this user already owns it.
pub async fn create_profile(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
    payload: Result<Json<CreateProfileRequest>, JsonRejection>,
) -> Result<(StatusCode, Json<ProfileSummary>), ApiFailure> {
    let Json(request) =
        payload.map_err(|_| failure(ErrorCode::ProfileInvalid, "the body is not a profile"))?;
    let profile_id = ProfileId::parse(request.profile_id.as_str())
        .map_err(|error| failure(ErrorCode::ProfileInvalid, error.to_string()))?;
    let name = request.name.trim();
    if name.is_empty() {
        return Err(failure(ErrorCode::ProfileInvalid, "a profile needs a name"));
    }
    let store = state
        .profiles
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no profile store is configured"))?;
    let owner = user
        .as_ref()
        .map(|Extension(current)| current.user.user_id.clone());
    let record = ProfileRecord {
        profile_id: profile_id.clone(),
        name: name.to_owned(),
        created_at: clock::now_utc().map_err(|_error| {
            failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )
        })?,
        owner_user_id: owner.clone(),
    };
    match store.create(record.clone()).await {
        Ok(()) => {
            let summary = summary(&state, record).await?;
            Ok((StatusCode::CREATED, Json(summary)))
        }
        Err(ProfileError::AlreadyExists) => match store.get(profile_id).await {
            Ok(Some(existing)) if existing.owner_user_id == owner => {
                let summary = summary(&state, existing).await?;
                Ok((StatusCode::OK, Json(summary)))
            }
            Ok(Some(_)) => Err(failure(
                ErrorCode::AuthConflict,
                "that profile id belongs to another user",
            )),
            Ok(None) => Err(failure(
                ErrorCode::Internal,
                "the profile store refused a duplicate but holds no record",
            )),
            Err(_error) => Err(failure(
                ErrorCode::Internal,
                "the gateway could not complete the request",
            )),
        },
        Err(ProfileError::Store(_error)) => Err(failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )),
    }
}

/// List the signed-in user's profiles, or every profile in open mode.
pub async fn list_profiles(
    State(state): State<Arc<AppState>>,
    user: Option<Extension<CurrentUser>>,
) -> Result<Json<Vec<ProfileSummary>>, ApiFailure> {
    let store = state
        .profiles
        .as_ref()
        .ok_or_else(|| failure(ErrorCode::Internal, "no profile store is configured"))?;
    let records = match user.as_ref() {
        Some(Extension(current)) => store.list_owned(&current.user.user_id).await,
        None => store.list().await,
    }
    .map_err(|_error| {
        failure(
            ErrorCode::Internal,
            "the gateway could not complete the request",
        )
    })?;
    let mut summaries = Vec::with_capacity(records.len());
    for record in records {
        summaries.push(summary(&state, record).await?);
    }
    Ok(Json(summaries))
}
