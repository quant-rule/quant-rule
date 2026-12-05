-- A global sign-in cap counts every request in a one-minute window.
--
-- The per-address index cannot serve that count, so the database would scan the
-- whole login_requests table every sign-in. The extra index keeps the cap cheap
-- on a long-lived deployment.

CREATE INDEX IF NOT EXISTS login_requests_requested_at_idx
    ON gateway.login_requests (requested_at);
