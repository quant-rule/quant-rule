//! Per-object locks shared by artifact commits and retention deletes.
//!
//! A content-addressed blob is written before its artifact row commits. The
//! deletion sweep must not delete a blob after checking that no row owns it and
//! before a concurrent run or stage commits its row. Both sides take the same
//! per-object lock: the writer holds it across verification and the row commit,
//! and the sweep holds it across the owner recheck and the object delete. The
//! lock namespace is content-key based, so two replicas coordinate through
//! PostgreSQL session advisory locks; the memory implementation preserves the
//! same contract for tests and database-less instances.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::{Arc, Mutex, PoisonError};

use quantrule_runtime::adapters::BoxFuture;
use quantrule_runtime::adapters::postgres::ADVISORY_RETRY_INTERVAL;
use sqlx::pool::PoolConnection;
use sqlx::{PgPool, Postgres};
use tokio::sync::OwnedMutexGuard;

/// Why a per-object lock could not be taken.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ObjectLockError(pub String);

impl std::fmt::Display for ObjectLockError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        formatter.write_str(&self.0)
    }
}

impl std::error::Error for ObjectLockError {}

enum GuardInner {
    Empty,
    Memory {
        _guards: Vec<OwnedMutexGuard<()>>,
    },
    Postgres {
        connection: Option<PoolConnection<Postgres>>,
        keys: Vec<i64>,
    },
}

/// One held set of per-object locks.
///
/// Dropping the guard releases every lock it acquired. A PostgreSQL session
/// lock is released on a spawned unlock or, if that fails, by closing the
/// session when the connection drops.
pub struct ObjectLocksGuard {
    inner: Option<GuardInner>,
}

impl Drop for ObjectLocksGuard {
    fn drop(&mut self) {
        let Some(GuardInner::Postgres { connection, keys }) = self.inner.take() else {
            return;
        };
        let Some(mut connection) = connection else {
            return;
        };
        connection.close_on_drop();
        if let Ok(handle) = tokio::runtime::Handle::try_current() {
            handle.spawn(async move {
                for key in keys {
                    if let Err(error) =
                        sqlx::query("SELECT pg_advisory_unlock($1)")
                            .bind(key)
                            .execute(&mut *connection)
                            .await
                    {
                        tracing::warn!(key, %error, "the object lock unlock failed; closing session");
                    }
                }
            });
        }
    }
}

/// The per-object lock seam.
pub trait ObjectLocks: Send + Sync {
    /// Acquire the locks for every key in deterministic order.
    ///
    /// Duplicate keys are collapsed, and the caller keeps the guard until its
    /// check and write (or delete) have both finished.
    fn lock_keys(&self, keys: &[String]) -> BoxFuture<Result<ObjectLocksGuard, ObjectLockError>>;
}

/// In-process per-key locks, used by tests and a database-less instance.
#[derive(Debug, Clone, Default)]
pub struct MemoryObjectLocks {
    locks: Arc<Mutex<BTreeMap<String, Arc<tokio::sync::Mutex<()>>>>>,
}

fn memory_mutex(
    map: &Mutex<BTreeMap<String, Arc<tokio::sync::Mutex<()>>>>,
    key: &str,
) -> Arc<tokio::sync::Mutex<()>> {
    let mut locks = map.lock().unwrap_or_else(PoisonError::into_inner);
    Arc::clone(
        locks
            .entry(key.to_owned())
            .or_insert_with(|| Arc::new(tokio::sync::Mutex::new(()))),
    )
}

impl ObjectLocks for MemoryObjectLocks {
    fn lock_keys(&self, keys: &[String]) -> BoxFuture<Result<ObjectLocksGuard, ObjectLockError>> {
        let unique: BTreeSet<String> = keys.iter().cloned().collect();
        let mut guards = Vec::with_capacity(unique.len());
        let locks = Arc::clone(&self.locks);
        Box::pin(async move {
            for key in unique {
                let mutex = memory_mutex(&locks, &key);
                guards.push(mutex.lock_owned().await);
            }
            Ok(ObjectLocksGuard {
                inner: Some(if guards.is_empty() {
                    GuardInner::Empty
                } else {
                    GuardInner::Memory { _guards: guards }
                }),
            })
        })
    }
}

/// The advisory-lock key for one object key.
///
/// FNV-1a over a domain prefix and the key text gives every replica the same
/// 64-bit advisory key for the same object. A collision only serializes two
/// unrelated object operations; it never skips a lock.
fn object_lock_key(key: &str) -> i64 {
    let mut hash = 0xcbf2_9ce4_8422_2325_u64;
    for byte in b"quantrule.object-lock.".iter().chain(key.as_bytes()) {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash as i64
}

/// PostgreSQL session advisory locks, one connection per lock set.
#[derive(Debug, Clone)]
pub struct PgObjectLocks {
    pool: PgPool,
}

impl PgObjectLocks {
    /// Build the lock service over an existing pool.
    #[must_use]
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ObjectLocks for PgObjectLocks {
    fn lock_keys(&self, keys: &[String]) -> BoxFuture<Result<ObjectLocksGuard, ObjectLockError>> {
        let pool = self.pool.clone();
        let key_set: BTreeSet<i64> = keys.iter().map(|key| object_lock_key(key)).collect();
        Box::pin(async move {
            if key_set.is_empty() {
                return Ok(ObjectLocksGuard {
                    inner: Some(GuardInner::Empty),
                });
            }
            let ordered: Vec<i64> = key_set.into_iter().collect();
            loop {
                let mut connection = pool
                    .acquire()
                    .await
                    .map_err(|error| ObjectLockError(error.to_string()))?;
                let mut acquired = Vec::with_capacity(ordered.len());
                let mut all = true;
                for key in &ordered {
                    let locked: bool = match sqlx::query_scalar("SELECT pg_try_advisory_lock($1)")
                        .bind(*key)
                        .fetch_one(&mut *connection)
                        .await
                    {
                        Ok(locked) => locked,
                        Err(error) => {
                            connection.close_on_drop();
                            return Err(ObjectLockError(error.to_string()));
                        }
                    };
                    if locked {
                        acquired.push(*key);
                    } else {
                        all = false;
                        break;
                    }
                }
                if all {
                    return Ok(ObjectLocksGuard {
                        inner: Some(GuardInner::Postgres {
                            connection: Some(connection),
                            keys: ordered,
                        }),
                    });
                }
                // A waiting caller must not hold a pooled connection while the
                // holder needs one for its own check or commit. Release every
                // partial lock before sleeping and retrying.
                let mut clean = true;
                for key in acquired.iter().rev() {
                    let unlocked: bool = sqlx::query_scalar("SELECT pg_advisory_unlock($1)")
                        .bind(*key)
                        .fetch_one(&mut *connection)
                        .await
                        .unwrap_or_default();
                    if !unlocked {
                        clean = false;
                    }
                }
                if clean {
                    drop(connection);
                } else {
                    connection.close_on_drop();
                }
                tokio::time::sleep(ADVISORY_RETRY_INTERVAL).await;
            }
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[tokio::test]
    async fn the_memory_locks_serialize_one_key_and_leave_other_keys_free() {
        let locks = MemoryObjectLocks::default();
        let key = "evidence/artifacts/abc".to_owned();
        let first = locks
            .lock_keys(std::slice::from_ref(&key))
            .await
            .expect("first");
        assert!(
            tokio::time::timeout(
                Duration::from_millis(10),
                locks.lock_keys(std::slice::from_ref(&key))
            )
            .await
            .is_err(),
            "the same object key must wait for its holder"
        );
        let other = locks
            .lock_keys(&["stages/blobs/def".to_owned()])
            .await
            .expect("a distinct object key is not blocked");
        drop(other);
        drop(first);
        let reacquired = locks.lock_keys(&[key]).await.expect("the released key");
        drop(reacquired);
    }

    #[tokio::test]
    async fn acquiring_a_set_is_order_independent_and_deduplicated() {
        let locks = MemoryObjectLocks::default();
        let one = "evidence/artifacts/one".to_owned();
        let two = "evidence/artifacts/two".to_owned();
        let first = locks
            .lock_keys(&[two.clone(), one.clone(), two.clone()])
            .await
            .expect("the first set");
        assert!(
            tokio::time::timeout(
                Duration::from_millis(10),
                locks.lock_keys(&[one.clone(), two.clone()])
            )
            .await
            .is_err(),
            "a second holder of either key must wait"
        );
        drop(first);
        let reacquired = locks
            .lock_keys(&[one.clone(), two.clone()])
            .await
            .expect("the released set");
        drop(reacquired);
    }

    #[test]
    fn the_lock_key_is_stable_and_distinct_for_distinct_keys() {
        assert_eq!(
            object_lock_key("evidence/artifacts/abc"),
            object_lock_key("evidence/artifacts/abc")
        );
        assert_ne!(
            object_lock_key("evidence/artifacts/abc"),
            object_lock_key("stages/blobs/abc")
        );
    }
}
