# Improvement tooling

- Status: Current; the Rust improvement checks replace the retired Python stack
- Commands: `qr-governance improvement validate|index|evidence|feasibility|model-condition|model-path|model-prediction|model-claim|model-cell|claim-decision`
- Run execution: the v3 `research create` and `research submit` gateway commands; the v2 run store is historical
- Historical records: Git history and `docs/improvement/`

The Python improvement scripts and their tests were retired. They are not
current tooling and are not invoked by CI. The committed run records and the
Rust commands remain the audit trail.
