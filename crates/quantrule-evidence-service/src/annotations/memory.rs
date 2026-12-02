//! The in-memory annotation store.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::{ProfileId, RunAnnotation, RunId};
use quantrule_runtime::adapters::BoxFuture;

use super::{AnnotationStore, AnnotationStoreError};

type Rows = Arc<Mutex<BTreeMap<(String, String), Vec<RunAnnotation>>>>;

/// A memory-backed annotation history.
#[derive(Default)]
pub struct MemoryAnnotations {
    rows: Rows,
}

impl AnnotationStore for MemoryAnnotations {
    fn append(
        &self,
        profile: ProfileId,
        run_id: RunId,
        owner: String,
        note: String,
        tags: Vec<String>,
        created_at: String,
    ) -> BoxFuture<Result<RunAnnotation, AnnotationStoreError>> {
        let rows = Arc::clone(&self.rows);
        Box::pin(async move {
            let mut rows = rows
                .lock()
                .map_err(|_| AnnotationStoreError("the annotation lock is poisoned".to_owned()))?;
            let versions = rows
                .entry((profile.as_str().to_owned(), run_id.to_string()))
                .or_default();
            let version = u64::try_from(versions.len()).map_err(|_| {
                AnnotationStoreError("the annotation version overflowed".to_owned())
            })? + 1;
            let row = RunAnnotation {
                run_id,
                version,
                owner,
                note,
                tags,
                created_at,
            };
            versions.push(row.clone());
            Ok(row)
        })
    }

    fn list(
        &self,
        profile: ProfileId,
        run_id: RunId,
    ) -> BoxFuture<Result<Vec<RunAnnotation>, AnnotationStoreError>> {
        let rows = Arc::clone(&self.rows);
        Box::pin(async move {
            let rows = rows
                .lock()
                .map_err(|_| AnnotationStoreError("the annotation lock is poisoned".to_owned()))?;
            let mut versions = rows
                .get(&(profile.as_str().to_owned(), run_id.to_string()))
                .cloned()
                .unwrap_or_default();
            versions.sort_by_key(|left| std::cmp::Reverse(left.version));
            Ok(versions)
        })
    }
}
