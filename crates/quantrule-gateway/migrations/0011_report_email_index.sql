-- The on-demand report-email rate limit counts one user's recent rows by kind.
--
-- The unique (user_id, kind, subject_id) key serves idempotency, but a range
-- count by created_at needs its own index. The table is small; the index keeps
-- the cap cheap on a long-lived deployment.

CREATE INDEX IF NOT EXISTS email_log_report_rate_idx
    ON gateway.email_log (user_id, kind, created_at);
