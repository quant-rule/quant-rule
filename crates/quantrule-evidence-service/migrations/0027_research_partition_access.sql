-- One-shot validation and holdout access.
--
-- The ledger records every gated partition access and every human-authorized
-- reset. The primary key makes an access index unique per profile, partition,
-- and key; a reset row opens exactly the next index.

CREATE TABLE IF NOT EXISTS research.partition_access (
    profile_id text NOT NULL,
    partition text NOT NULL,
    access_key text NOT NULL,
    access_index integer NOT NULL CHECK (access_index > 0),
    improvement_id text NOT NULL,
    accessed_at timestamptz NOT NULL,
    PRIMARY KEY (profile_id, partition, access_key, access_index),
    UNIQUE (profile_id, improvement_id)
);

CREATE TABLE IF NOT EXISTS research.partition_access_resets (
    profile_id text NOT NULL,
    partition text NOT NULL,
    access_key text NOT NULL,
    reset_index integer NOT NULL CHECK (reset_index > 0),
    improvement_id text NOT NULL,
    authorized_by text NOT NULL,
    authorized_at timestamptz NOT NULL,
    PRIMARY KEY (profile_id, partition, access_key, reset_index),
    UNIQUE (profile_id, improvement_id, reset_index)
);
