//! Profile storage behind one trait.
//!
//! A profile is an organisational scope owned by one user. The store records
//! the owner so the gateway can refuse a profile another user owns; it does not
//! duplicate the bytes scoped by the profile.

use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use quantrule_api::ProfileId;

use quantrule_runtime::adapters::BoxFuture;

/// One stored profile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProfileRecord {
    /// The validated id.
    pub profile_id: ProfileId,
    /// A human label.
    pub name: String,
    /// Server-assigned creation time, RFC 3339 UTC.
    pub created_at: String,
    /// The owning user, or `None` for a legacy unowned profile.
    pub owner_user_id: Option<String>,
}

/// Why a profile write failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProfileError {
    /// The id is already taken.
    AlreadyExists,
    /// The store refused the write.
    Store(String),
}

impl std::fmt::Display for ProfileError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::AlreadyExists => formatter.write_str("the profile already exists"),
            Self::Store(message) => formatter.write_str(message),
        }
    }
}

impl std::error::Error for ProfileError {}

/// Where profiles live.
pub trait ProfileStore: Send + Sync {
    /// Create a profile.
    fn create(&self, record: ProfileRecord) -> BoxFuture<Result<(), ProfileError>>;

    /// Read one by id.
    fn get(&self, profile_id: ProfileId) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>>;

    /// Read one by id, only when it belongs to the user.
    fn get_owned(
        &self,
        profile_id: ProfileId,
        user_id: &str,
    ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>>;

    /// List every profile, ordered by id.
    fn list(&self) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>>;

    /// List one user's profiles, ordered by id.
    fn list_owned(&self, user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>>;

    /// Assign every unowned profile to the user and return them.
    fn claim_unowned(&self, user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>>;
}

/// An in-memory store, for tests and for a local instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryProfiles {
    inner: Arc<Mutex<BTreeMap<String, ProfileRecord>>>,
}

impl MemoryProfiles {
    fn lock(
        &self,
    ) -> Result<std::sync::MutexGuard<'_, BTreeMap<String, ProfileRecord>>, ProfileError> {
        self.inner
            .lock()
            .map_err(|_| ProfileError::Store("the profile lock is poisoned".to_owned()))
    }
}

impl ProfileStore for MemoryProfiles {
    fn create(&self, record: ProfileRecord) -> BoxFuture<Result<(), ProfileError>> {
        let store = self.clone();
        Box::pin(async move {
            let mut map = store.lock()?;
            if map.contains_key(record.profile_id.as_str()) {
                return Err(ProfileError::AlreadyExists);
            }
            map.insert(record.profile_id.as_str().to_owned(), record);
            Ok(())
        })
    }

    fn get(&self, profile_id: ProfileId) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
        let store = self.clone();
        Box::pin(async move { Ok(store.lock()?.get(profile_id.as_str()).cloned()) })
    }

    fn get_owned(
        &self,
        profile_id: ProfileId,
        user_id: &str,
    ) -> BoxFuture<Result<Option<ProfileRecord>, ProfileError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            Ok(store
                .lock()?
                .get(profile_id.as_str())
                .filter(|record| record.owner_user_id.as_deref() == Some(user_id.as_str()))
                .cloned())
        })
    }

    fn list(&self) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        let store = self.clone();
        Box::pin(async move { Ok(store.lock()?.values().cloned().collect()) })
    }

    fn list_owned(&self, user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            Ok(store
                .lock()?
                .values()
                .filter(|record| record.owner_user_id.as_deref() == Some(user_id.as_str()))
                .cloned()
                .collect())
        })
    }

    fn claim_unowned(&self, user_id: &str) -> BoxFuture<Result<Vec<ProfileRecord>, ProfileError>> {
        let user_id = user_id.to_owned();
        let store = self.clone();
        Box::pin(async move {
            let mut map = store.lock()?;
            let mut claimed = Vec::new();
            for record in map.values_mut() {
                if record.owner_user_id.is_none() {
                    record.owner_user_id = Some(user_id.clone());
                    claimed.push(record.clone());
                }
            }
            claimed.sort_by(|left, right| left.profile_id.cmp(&right.profile_id));
            Ok(claimed)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(id: &str, owner: Option<&str>) -> ProfileRecord {
        ProfileRecord {
            profile_id: ProfileId::parse(id).expect("profile"),
            name: id.to_owned(),
            created_at: "2026-11-13T00:00:00Z".to_owned(),
            owner_user_id: owner.map(str::to_owned),
        }
    }

    #[tokio::test]
    async fn a_profile_round_trips() {
        let store = MemoryProfiles::default();
        let record = record("alpha", Some("u1"));
        store.create(record.clone()).await.expect("create");
        let loaded = store.get(record.profile_id.clone()).await.expect("get");
        assert_eq!(loaded, Some(record));
    }

    #[tokio::test]
    async fn the_same_id_is_refused_twice() {
        let store = MemoryProfiles::default();
        store.create(record("alpha", None)).await.expect("first");
        assert_eq!(
            store.create(record("alpha", None)).await,
            Err(ProfileError::AlreadyExists)
        );
    }

    #[tokio::test]
    async fn the_list_is_ordered_by_id_and_owned_filters() {
        let store = MemoryProfiles::default();
        store
            .create(record("beta", Some("u1")))
            .await
            .expect("beta");
        store
            .create(record("alpha", Some("u2")))
            .await
            .expect("alpha");
        let listed = store.list().await.expect("list");
        let ids: Vec<&str> = listed
            .iter()
            .map(|record| record.profile_id.as_str())
            .collect();
        assert_eq!(ids, vec!["alpha", "beta"]);
        let owned = store.list_owned("u1").await.expect("owned");
        assert_eq!(owned.len(), 1);
        assert_eq!(owned[0].profile_id.as_str(), "beta");
        assert!(
            store
                .get_owned(record("beta", Some("u1")).profile_id, "u2")
                .await
                .expect("get")
                .is_none()
        );
    }

    #[tokio::test]
    async fn an_unowned_profile_is_claimed_once() {
        let store = MemoryProfiles::default();
        store
            .create(record("default", None))
            .await
            .expect("default");
        let claimed = store.claim_unowned("legacy").await.expect("claim");
        assert_eq!(claimed.len(), 1);
        assert_eq!(claimed[0].owner_user_id.as_deref(), Some("legacy"));
        assert!(
            store
                .claim_unowned("other")
                .await
                .expect("second")
                .is_empty()
        );
    }
}
