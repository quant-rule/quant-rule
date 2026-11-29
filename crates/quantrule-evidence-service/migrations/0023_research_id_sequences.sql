-- Monotonic research-id allocation and erased-id tombstones.
--
-- The sequence is keyed by profile, tier, and UTC date. The row lock taken by
-- ON CONFLICT DO UPDATE makes the increment atomic, so concurrent creates
-- receive distinct ids. The tombstone table retains an erased id as evidence;
-- the sequence already prevents reuse, and the tombstone makes that auditable.

CREATE TABLE IF NOT EXISTS research.improvement_id_sequences (
    profile_id text NOT NULL,
    tier       text NOT NULL CHECK (tier IN ('model', 'strategy', 'portfolio')),
    id_date    date NOT NULL,
    next_value integer NOT NULL CHECK (next_value >= 1),
    PRIMARY KEY (profile_id, tier, id_date)
);

CREATE TABLE IF NOT EXISTS research.improvement_id_tombstones (
    profile_id     text NOT NULL,
    improvement_id text NOT NULL,
    tier           text NOT NULL CHECK (tier IN ('model', 'strategy', 'portfolio')),
    id_date        date NOT NULL,
    erased_at      timestamptz NOT NULL DEFAULT now(),
    PRIMARY KEY (profile_id, improvement_id)
);

-- Seed every sequence above the highest id that already exists, so the
-- migration itself cannot reissue an id. Erased ids are recovered from the
-- retention events that survive the record. GREATEST keeps a re-run monotonic.
WITH ids AS (
    SELECT profile_id, improvement_id AS record_id
      FROM research.improvement_runs
    UNION ALL
    SELECT profile_id, record_id
      FROM research.retention_events
     WHERE kind = 'research' AND action = 'erase'
)
INSERT INTO research.improvement_id_sequences (profile_id, tier, id_date, next_value)
SELECT profile_id,
       lower(split_part(record_id, '-', 1)),
       substring(record_id from '^[A-Z]+-(\d{4}-\d{2}-\d{2})-\d{2}$')::date,
       max(substring(record_id from '(\d{2})$')::integer) + 1
  FROM ids
 WHERE record_id ~ '^[A-Z]+-\d{4}-\d{2}-\d{2}-\d{2}$'
 GROUP BY profile_id,
          lower(split_part(record_id, '-', 1)),
          substring(record_id from '^[A-Z]+-(\d{4}-\d{2}-\d{2})-\d{2}$')
ON CONFLICT (profile_id, tier, id_date)
DO UPDATE SET next_value = GREATEST(
    research.improvement_id_sequences.next_value,
    EXCLUDED.next_value
);

CREATE OR REPLACE FUNCTION research.reject_tombstone_change() RETURNS trigger AS $$
BEGIN
    RAISE EXCEPTION 'a research id tombstone is append-only';
    RETURN NULL;
END;
$$ LANGUAGE plpgsql;

DROP TRIGGER IF EXISTS improvement_id_tombstones_immutable
    ON research.improvement_id_tombstones;
CREATE TRIGGER improvement_id_tombstones_immutable
    BEFORE UPDATE OR DELETE ON research.improvement_id_tombstones
    FOR EACH ROW EXECUTE FUNCTION research.reject_tombstone_change();
