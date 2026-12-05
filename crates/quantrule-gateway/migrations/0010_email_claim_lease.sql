-- A result email is claimed before the relay is called. If the gateway crashes
-- between the claim and the outcome write, the row stays pending forever and a
-- redelivery cannot claim it. The lease timestamp makes that row retryable.
ALTER TABLE gateway.email_log
    ADD COLUMN IF NOT EXISTS claimed_at timestamptz;

CREATE INDEX IF NOT EXISTS email_log_claim_idx
    ON gateway.email_log (status, claimed_at);
