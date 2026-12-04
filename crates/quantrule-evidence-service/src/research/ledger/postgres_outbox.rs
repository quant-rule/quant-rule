//! The Postgres research-outbox methods.

use quantrule_api::ProfileId;
use quantrule_runtime::adapters::BoxFuture;

use super::postgres::PgImprovementStore;
use super::store::{ImprovementStoreError, ResearchNotification};

impl PgImprovementStore {
    pub(crate) fn pending_research_notifications_pg(
        &self,
        limit: usize,
    ) -> BoxFuture<Result<Vec<ResearchNotification>, ImprovementStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let limit = i64::try_from(limit).unwrap_or(i64::MAX);
            let rows: Vec<(i64, String, String, String)> = sqlx::query_as(
                "SELECT event_id, profile_id, improvement_id, decision
                   FROM research.outbox
                  WHERE published_at IS NULL
                  ORDER BY event_id
                  LIMIT $1",
            )
            .bind(limit)
            .fetch_all(&pool)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?;
            rows.into_iter()
                .map(|(event_id, profile, improvement_id, decision)| {
                    Ok(ResearchNotification {
                        event_id,
                        profile: ProfileId::parse(&profile)
                            .map_err(|error| ImprovementStoreError(error.to_string()))?,
                        improvement_id,
                        decision,
                    })
                })
                .collect()
        })
    }

    pub(crate) fn research_notification_published_pg(
        &self,
        event_id: i64,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let updated = sqlx::query(
                "UPDATE research.outbox
                    SET published_at = now(), attempts = attempts + 1, last_error = NULL
                  WHERE event_id = $1 AND published_at IS NULL",
            )
            .bind(event_id)
            .execute(&pool)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?
            .rows_affected();
            if updated == 0 {
                return Err(ImprovementStoreError(format!(
                    "research outbox event {event_id} is unknown or already published"
                )));
            }
            Ok(())
        })
    }

    pub(crate) fn research_notification_failed_pg(
        &self,
        event_id: i64,
        error: String,
    ) -> BoxFuture<Result<(), ImprovementStoreError>> {
        let pool = self.pool.clone();
        Box::pin(async move {
            let updated = sqlx::query(
                "UPDATE research.outbox
                    SET attempts = attempts + 1, last_error = $2
                  WHERE event_id = $1",
            )
            .bind(event_id)
            .bind(&error)
            .execute(&pool)
            .await
            .map_err(|error| ImprovementStoreError(error.to_string()))?
            .rows_affected();
            if updated == 0 {
                return Err(ImprovementStoreError(format!(
                    "research outbox event {event_id} is unknown"
                )));
            }
            Ok(())
        })
    }
}
