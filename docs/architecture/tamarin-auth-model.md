# Tamarin-Style Authentication Protocol Artifact

- Status: Optional manual artifact; not a fast-gate dependency
- Part of: [`README.md`](README.md)
- Related: [`formal-models.md`](formal-models.md), [`security.md`](security.md), [`key-management.md`](key-management.md)
- Claim type: Behaviour Claim

This document records the symbolic rules and properties a Tamarin model of the
passwordless email protocol would check. It is a proof-specification artifact,
not a claim that a Tamarin proof was run in this repository or in CI.

## Protocol abstraction

Rules mirror `crates/quantrule-gateway/tests/auth_protocol_model.rs`:

1. `Issue(email, link, code, expiry)` creates a single credential pair bound to
   one email and a nonce; the plaintext link/code is sent only over email.
2. `Verify(email, code_or_link)` succeeds only before expiry, consumes the
   credential exactly once, and issues a fresh session token.
3. `Revoke(session)` and `RevokeToken(token)` permanently invalidate those
   capabilities.
4. `Rotate(token)` replaces an active token with a new token and preserves only
   the current capability.
5. `Access(profile, session, token)` requires an active, unrevealed session and
   token and a profile owned by the authenticated user.

## Properties to check

| Property | Symbolic meaning |
|---|---|
| Single use | no trace verifies the same code/link twice |
| Expiry | no accepted verification occurs after expiry |
| Replay rejection | a consumed or expired credential appears in no accepting trace |
| Session/token secrecy | only the server's stored hash/pepper and the email channel know the secret |
| Revocation | a revoked session/token appears in no authorized access |
| Ownership | authorized profile access implies the profile owner matches the authenticated user |
| Bounded guessing | at most five verification attempts before credential expiry (`MAX_LOGIN_ATTEMPTS = 5`) |
| Rotation | rotation preserves authorization only for the active replacement and never reactivates revoked credentials |

## Assumptions and limits

- Email possession is the only first factor; the model assumes the email
  channel is authentic and does not model mailbox compromise or SMTP delivery.
- Cryptography is abstracted as a perfect hash/MAC with a server-side pepper
  file; file permissions, backup exposure, host compromise, and side channels
  are outside the symbolic model and covered by security tests/docs.
- Rate-limit windows and browser cookie flags are transport/session controls,
  verified by gateway integration tests, not by the symbolic model.
- The model is a checked-in specification and rule skeleton in
  [`auth-protocol.spthy`](auth-protocol.spthy) for a future manual Tamarin run;
  no proof result is claimed until produced and recorded with tool version,
  input hash, output, and date. The Rust exhaustive model enforces the
  five-attempt short-code bound; the symbolic file leaves that bounded counter
  to the Rust model and gateway integration tests.
