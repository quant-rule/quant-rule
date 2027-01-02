# Development Method and Evidence Contract

- Status: Current
- Part of: [`README.md`](README.md)
- Related: [`../workflows/execution-plan.md`](../workflows/execution-plan.md), [`../workflows/improvement-workflow.md`](../workflows/improvement-workflow.md), [`evidence-spine.md`](evidence-spine.md)
- Claim type: Behaviour Claim

## 1. Method is a context choice

The layered decision model is explicit: context -> constraints -> methodology ->
framework -> practice -> tools. QuantRule's tensions are recorded, not hidden:
predictability vs adaptability (frozen evidence vs iterative platform),
speed vs quality (automated gates, not skipped checks), and autonomy vs
alignment (task worktrees/packs vs shared contracts). No universal method is
claimed; a plan records its uncertainty type and lifecycle choice in the
methodology decision record template
[`docs/workflows/templates/methodology-decision.md`](../workflows/templates/methodology-decision.md).

Lifecycle fit: problem uncertainty -> incremental evidence/user research;
solution uncertainty -> iterative prototype/experiment; integration uncertainty
-> dependency/contract checks; environment uncertainty -> adaptive monitoring
with review triggers; stable scope/cost -> plan-driven. QuantRule uses an
iterative/incremental research loop with frozen one-shot confirmation
partitions; platform work is incremental.

## 2. Systems thinking and flow

A queue is a stock; submissions and completions are flows; waiting is a delay;
a failed gate is a balancing feedback loop; a regression review is a reinforcing
loop until corrected. The system is governed by **WIP = throughput × lead time**:
high WIP/utilisation increases waiting even when throughput looks busy. WIP is
kept small (one active leaf task per branch/person), queue depth and worker count
are observed in `/ready` and metrics, and research campaign cells are recorded
before running. Operational flow mapping: `quantrule_queue_depth` (queue stock),
`quantrule_workers` (service capacity), run submitted/completed timestamps
(throughput/lead time), retry/reconnect counters (rework), and failed-gate
counts (balancing loop). These are operational metadata; they never enter model
readings, strategy decisions, or the canonical digest. The closure test
`crates/quantrule-governance/tests/security_hardening.rs` checks the
operational-only boundary references.

## 3. Claims, evidence, limits, skills

Use the course claim layers: Problem Claim (user friction), Behaviour Claim
(verifiable system rule), Outcome Claim (real-world impact), or ADR. A claim is
written in the template:

`For [user] in [context], the system will [bounded expectation], measured by [observation], with limitation [specific limitation].`

Every plan/PR/decision records evidence and its limit; a claim without
evidence is a wish. The research manifest's pre-registered hypothesis, green
criteria, partition, and stopping rule are the evidence contract. Change one
tier at a time; do not rescue a failed strategy by editing the model.

## 4. Quality, testing and review

QA prevents/reveals/learns from defects; QC evaluates artifacts; testing
examines selected behavior. Tests use an explicit oracle and scope from the
[`testable-claim` template](../workflows/templates/testable-claim.md) and its
test-selection matrix:
`Given [initial conditions], When [action], Then [observable result], Oracle [rule/reference], Scope [not covered]`.
Prefer equivalence classes, boundaries, invariants, negative/denied-path tests
and independent goldens over implementation-detail assertions. Coverage is a
map, not proof; flaky/brittle tests are defects. AI-generated code and tests are
untrusted until an independent rule/oracle checks them; never accept a test that
shares the code's wrong assumption. New plan and AI-log records use the
prospective contract sections enforced by the `execution-plans` checker.

Review loop: propose -> inspect -> discuss -> revise if needed -> decide ->
recheck. Decisions are approve, revise, narrow, or seek context; ask for
`Claim / Scope / Evidence / Limit`. Check for automation bias, anchoring,
authority bias and diffusion of responsibility; review the rule, not only diff
style. The gate is the review control; a red gate or review comment blocks
merge.

## 5. Documentation and essential complexity

Document types: proposal (what might we build), decision (why this option),
current specification (what the system does now), process (how to repeat work).
Views: technical, user, project, process. Documentation must help someone act
(find a rule, decide, run, or recover), stay findable and current, and be
checked by the existing link/doc-length/terms gates. Separate essential domain
complexity from accidental duplication/representation cost; remove accidental
complexity before adding abstraction.

## 6. Data governance and schema evolution

Data models have conceptual (entities/relationships), logical (keys/attributes),
and physical (storage types/indexes) levels. Normalize for update integrity;
denormalize only deliberately with update/synchronization cost recorded.
Governance covers availability, integrity, security, privacy, lineage, audit and
retention; account emails/backups are PII and retention sweeps must be tested.
The full inventory, lineage, PII and retention map is
[`data-governance.md`](data-governance.md). `quantrule.*/v1` contracts use
additive, versioned evolution; the policy and checked-in compatibility fixtures
are in [`schema-evolution.md`](schema-evolution.md). Type and semantic conflicts
are resolved explicitly (ETL/federation/MDM where needed); matching syntax does
not prove shared meaning. `docs/architecture/data-authority.md` owns
source-of-truth and freshness; never create a second truth or direct cross-schema
access.
