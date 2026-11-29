//! CLI tests for the v2/v3 boundary and the v3 render/check surface.
//!
//! These run the real binary. The v3 check tests inject a recorded probe
//! fixture through `QR_DEPLOY_PROBE_FIXTURE`, so the fast tier needs no
//! network, no Docker, and no real secret.
//!
//! The command families live under `tests/cases/`: `validate` covers the v2/v3
//! boundary and the flag surfaces, `render` covers the rendered tree and its
//! permissions, and `check` covers the healthy, degraded, and limited check
//! rows. The shared process and fixture helpers live in `support`.

mod cases;
