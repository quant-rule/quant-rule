-- The original outbox check was created without an explicit name, so Postgres
-- named it outbox_routing_key_check. Migration 30 added the widened check but
-- left the original constraint in place; it still rejects run.finalized. Drop
-- it now. The widened runs_outbox_routing_key_check remains.
ALTER TABLE runs.outbox
    DROP CONSTRAINT IF EXISTS outbox_routing_key_check;
