-- The terminal email intent.
--
-- A run row and its owner-email intent commit in one transaction. The outbox
-- publisher delivers the intent; the gateway dedupes it with its email log, so
-- a retry or a repeated delivery cannot send a second message. Historical
-- terminal runs have no row and are never backfilled, so a deploy does not
-- email old results.
ALTER TABLE runs.outbox
    DROP CONSTRAINT IF EXISTS runs_outbox_routing_key_check;

ALTER TABLE runs.outbox
    ADD CONSTRAINT runs_outbox_routing_key_check
    CHECK (routing_key IN ('run.requested', 'run.computed', 'run.finalized'));
