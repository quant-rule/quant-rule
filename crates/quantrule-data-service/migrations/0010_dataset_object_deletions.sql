-- The dataset erase tombstone records every object key it owns, including the
-- derived ladder cache, so a failed delete can be retried without re-reading
-- the erased row.
ALTER TABLE catalog.retention_events
    ADD COLUMN IF NOT EXISTS object_keys text[];

ALTER TABLE catalog.retention_events
    ADD COLUMN IF NOT EXISTS objects_deleted_at timestamptz;

CREATE INDEX IF NOT EXISTS retention_events_pending_idx
    ON catalog.retention_events (event_id)
    WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL;
