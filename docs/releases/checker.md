# Release Checker

`qr-governance check --checker releases` checks:

- release note file names and dates;
- the `- Tag:` line;
- changelog alignment for releases at or after the 2026-11-07 baseline;
- the five supply-chain fields for releases at or after `v1.5.10`, with
  `pending` allowed only before `Status: Released` and the signature field
  `none (ADR-PC-001)` for releases at or after `v1.6.3`;
- duplicate release notes and duplicate changelog versions.

Historical releases before the baseline are exempt from the changelog
requirement; releases before `v1.5.10` are exempt from the supply-chain fields.
The checker does not create or move a Git tag; tag creation remains a
human-authorized Git operation.
