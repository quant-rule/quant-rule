-- Durable object deletion for run and stage erases.
--
-- The record row and its retention event commit together. The object keys in
-- the event are the deletion intent; the erase route still attempts the delete
-- immediately, and a sweep retries any key the attempt did not remove. A
-- pending row is not an error: the record is already gone, and the object is
-- retried until the object store confirms it.

ALTER TABLE runs.retention_events ADD COLUMN object_keys text[];
ALTER TABLE runs.retention_events ADD COLUMN objects_deleted_at timestamptz;
ALTER TABLE stage.retention_events ADD COLUMN object_keys text[];
ALTER TABLE stage.retention_events ADD COLUMN objects_deleted_at timestamptz;

CREATE INDEX IF NOT EXISTS runs_retention_events_objects_pending_idx
    ON runs.retention_events (event_id)
    WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL;
CREATE INDEX IF NOT EXISTS stage_retention_events_objects_pending_idx
    ON stage.retention_events (event_id)
    WHERE object_keys IS NOT NULL AND objects_deleted_at IS NULL;
