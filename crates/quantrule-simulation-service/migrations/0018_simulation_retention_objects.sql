-- Durable object keys for erased simulation records.
--
-- The erase transaction writes the mark-mirror keys it owns into the retention
-- event. The route attempts the delete immediately; the sweep retries every
-- pending event until the object store confirms it, then marks the event
-- complete. A crash between the commit and the delete leaves the event pending.
ALTER TABLE simulation.retention_events ADD COLUMN IF NOT EXISTS object_keys text[];
ALTER TABLE simulation.retention_events ADD COLUMN IF NOT EXISTS objects_deleted_at timestamptz;

CREATE INDEX IF NOT EXISTS simulation_retention_events_objects_pending_idx
    ON simulation.retention_events (event_id)
    WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL;
