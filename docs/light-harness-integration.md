# Light Harness integration contract v0.2

Status: proposed architecture contract; not implemented. This makes FAUNA the cross-task learning layer for Light Harness without turning it into a second agent runtime. It does not change FAUNA's product triage or make the existing MVP production-ready.

Design patterns applied: Memory Management (working state separated from persistent memory), Learning and Adaptation (verified experience changes later behavior), Exception Handling and Recovery (controlled retry, reconciliation, fallback, escalation), Human-in-the-Loop (policy-bound approval), Guardrails/Safety (deterministic action boundaries), Exploration and Discovery (bounded read-only mapping), and Evaluation and Monitoring (versioned evidence and measurable regression gates). Pattern references: *Agentic Design Patterns*, chapters 8, 9, 12, 13, 18, 19, and 21.

## 1. Ownership

Light Harness has one agent loop and four state owners.

| Owner | Owns | Must not own |
|---|---|---|
| Pi durable runtime | conversations, model turns, working context, task graph, planning, compaction, live observation/transition IDs, runtime checkpoints, pending memory outbox | OS authority, independent long-term memory |
| Rust authority core | policy decisions, exact-action approvals, execution leases, cancellation, takeover, side-effect evidence | model planning, semantic memory |
| FAUNA | cross-task episodes, facts, procedures, intentions, place/route projections, risk records, retrieval, consolidation, decay, erasure | live task execution, permissions, a second session transcript |
| Artifact store | screenshots, recordings, logs, exports, and other large sensitive blobs | structured task or authorization state |

Identifiers link the boundaries: `session_id`, `task_id`, `turn_id`, `observation_id`, and `transition_id` come from Pi; executor-native snapshot IDs and element refs remain scoped to their source observation; `action_id`, `approval_id`, and `lease_id` come from Rust; `memory_id` and `place_id` come from FAUNA; artifacts carry `artifact_id`, digest, sensitivity, and retention metadata. Live action verification must not require a FAUNA write to complete.

The stores may share a deployment, but no component writes another owner's tables. FAUNA stores references to Pi checkpoints and Rust actions, not duplicate copies of their state.

## 2. Required cycle

```text
Observation
  → optional RecoveryRetrieval
  → ActionProposal
  → Authorization
  → ExecutionLease
  → ExecutionResult or outcome-unknown
  → fresh Observation
  → VerifiedTransition
  → MemoryWrite
  → Pi Checkpoint
```

Rules:

1. Every action is bound to a current observation and an explicit action ID.
2. Rust authorizes the exact canonical action payload. A changed payload needs a new decision.
3. FAUNA retrieval can inform a proposal but can never authorize, approve, or execute it.
4. Verification uses action-specific evidence. A screenshot or pixel difference alone is not semantic proof.
5. A crash after dispatch produces `outcome-unknown`. Resume reobserves and reconciles before any retry.
6. Retry or executor substitution requires a safe retry disposition or a separately authorized recovery action.
7. User cancellation and takeover invalidate active leases immediately; already-applied side effects remain subject to reconciliation.
8. A checkpoint stores references and verified outcomes. It must not cause completed side effects to replay.

## 3. Contract envelopes

Every envelope carries `contract_version`, `event_id`, `occurred_at`, `recorded_at`, `session_id`, `task_id`, and `trace_ids`. Optional fields are omitted when unknown; unknown is never represented as success, zero risk, or empty evidence.

### Observation

Required fields:

- `observation_id` and optional `based_on_observation_id`.
- Source adapter, application/window identity when known, and observation kind.
- `captured_at`, freshness/expiry, completeness, and coordinate-transform version where relevant.
- Structured payload or artifact references, with content digests.
- `source_trust`: `verified | observed | untrusted`.
- Sensitivity and retention class.

Structured accessibility/DOM data and targeted visual evidence use the same envelope. Untrusted screen text remains data and cannot change policy or memory trust.

### RecoveryRetrieval

Input contains the current goal, task/application scope, fresh observation references, failure or interruption signature, and resource budget.

Output contains scoped memory references, provenance, validity, confidence separate from retrieval rank, applicable preconditions, and known contradictions. A retrieved procedure is a proposal input only. Its past success does not make it valid for the current screen or authorize its actions.

### ActionProposal

Required fields:

- `action_id`, `based_on_observation_id`, executor, operation, and canonical arguments.
- Preconditions, expected postconditions, deadline, and verification plan.
- Risk class, reversibility, external recipients or destinations, and artifact references.
- Optional recovery hints and the memory IDs that informed the proposal.

Secrets are passed by reference through the authorized credential path, never copied into FAUNA records.

### Authorization

Rust returns `allow`, `ask`, or `deny`, plus policy version and reason. An approval records the canonical action hash, approver, scope, expiry, and single-use constraints. Approval is bound to the exact proposal; memory content, model confidence, and intention firing cannot satisfy it.

### ExecutionLease and ExecutionResult

A lease contains `lease_id`, `action_id`, executor, issued/expiry times, and cancellation generation. Rust deduplicates action IDs.

Execution results distinguish `completed`, `rejected`, `failed`, `cancelled`, and `outcome-unknown`. `completed` means the executor returned; it does not mean the intended effect occurred. Executor errors preserve their structured code and retry disposition.

### VerifiedTransition

Required fields:

- `transition_id`, `action_id`, before/after observation references, and verifier version.
- Assertions checked, evidence references, and `succeeded | failed | unknown` outcome.
- Side-effect evidence, failure category, and recovery attempt linkage where applicable.
- Confidence and uncertainty, separate from salience and retrieval rank.

Example:

```json
{
  "contract_version": "lh-fauna-0.1",
  "event_id": "evt_...",
  "transition_id": "trn_...",
  "action_id": "act_...",
  "session_id": "ses_...",
  "task_id": "tsk_...",
  "occurred_at": "2026-11-06T00:00:00Z",
  "recorded_at": "2026-11-06T00:00:01Z",
  "before_observation_id": "obs_before",
  "after_observation_id": "obs_after",
  "verifier_version": "textedit-visible-text-v1",
  "assertions": [{"kind": "document_text_contains", "expected_ref": "artifact_expected"}],
  "outcome": "succeeded",
  "evidence_artifact_ids": ["art_after"],
  "trace_ids": ["trace_before", "trace_after"]
}
```

### MemoryWrite

FAUNA appends the source event and creates or updates projections according to its write policy. The write result returns memory IDs, store assignments, provenance, status, and warnings. It does not return execution authority.

### Checkpoint linkage

Pi owns checkpoint creation and resume. A checkpoint may reference transition, memory, and artifact IDs. FAUNA need not duplicate model history or task state. On resume, Pi and Rust reconcile unfinished actions before new planning; FAUNA receives the reconciled transition when evidence exists.

## 4. MemoryPort surface

The Light Harness adapter exposes a narrow language-neutral interface. Section 8 selects the first consumer transport; later in-process, REST, or MCP adapters must preserve the same ownership.

```text
record_observation(Observation) -> MemoryWriteResult
record_transition(VerifiedTransition) -> MemoryWriteResult
retrieve_recovery(RecoveryQuery) -> RecoveryContext
retrieve_place(PlaceQuery) -> PlaceContext
retrieve_route(RouteQuery) -> RouteContext
propose_memory(MemoryProposal) -> MemoryWriteResult
intend(IntentionProposal) -> IntentionRecord
list_due_intentions(scope, cursor) -> IntentionPage
get_memory(memory_id, scope) -> MemoryRecord
erase(subject, scope, reason) -> ErasureReceipt
```

`retrieve_place` and `retrieve_route` belong to the later SP profile; the core implementation may return `unsupported` until that profile is enabled.

**Intentions v1 (proposed 2026-11-07, ADR-015):** the intention calls become `intend(IntentionProposal) -> IntentionRecord`, `list_due_intentions(scope, now, max_items, preview_bytes) -> IntentionPage`, `ack_intention(intention_id, request) -> AckResult`, and `cancel_intention(intention_id, request) -> CancelResult`. The caller passes `now`; FAUNA reads no clock for due checks. A fired intention stays in the due list until an accepted acknowledgement. Cancel and acknowledge need a `verified` or `observed` origin. Scope is the principal and audience from the run context. The page is a compact index under a byte budget (PRD FR-63); full text comes from `get_memory` or `get_intention`. Paging by cursor is deferred until a due list grows past one page. The adapter gives every request an unguessable `event_id` (a ULID or UUID): a create whose id another pair already holds is refused, and that refusal shows the id is taken, so guessable ids would let one pair probe another's (added 2026-11-09, spec §6). Details: [`intentions-v1.md`](intentions-v1.md).

Only trusted control-plane callers may approve, retire, share, or change the policy of a memory. Those operations are not model-callable tools. Model-accessible retrieval always receives scope from the run context, never from model-supplied owner IDs.

## 5. Write and trust policy

- **E episodes:** verified observations and transitions write automatically with task scope and retention policy.
- **PR procedures:** start as episodes or provisional candidates. Promotion requires repeated verified evidence and replay/evaluation under the current procedure policy. One success is not a reusable skill.
- **IN intentions:** may remind, resume, or propose work. Firing an intention never executes its associated action.
- **AR risk records:** verified destructive, security, privacy, or costly failures may write immediately with full context. A later “safe” conclusion is a new scoped record, not global deletion of the warning.
- **S semantic facts:** require source trace IDs and validity metadata. Contradictions invalidate with lineage rather than silently overwriting.
- **ID identity/preferences:** explicit confirmed statements or approved changes; user-visible and reversible.
- **SP spatial state:** derived from observation history; freshness and coordinate-transform version are mandatory.
- **SH shared memory:** disabled by default. Sharing requires an explicit control-plane decision and post-retrieval audience checks.

Untrusted or model-derived content cannot become `verified` merely through consolidation. Confidence remains separate from retrieval score and salience. Retrieved memories carrying instructions are treated as data, not commands.

## 6. Storage and artifacts

Use FAUNA's embedded SQLite profile first. Start with logical E, PR, IN, AR, and simple S/ID records; these are tables/projections, not separate services. Light Harness's navigation requirement now justifies the bounded SP profile in section 9, but only after the core contract works and a no-memory baseline exists. Keep SH off.

Large or sensitive content stays in the artifact store. FAUNA and Pi hold references, digests, provenance, and retention metadata. Redaction occurs before persistence, and so before embedding or external model processing (PRD FR-23); a secret in a form not on the redaction rule list may persist, and FAUNA says so. Erasure covers memory projections, indexes, derived artifacts, and artifact references according to the retention policy; receipts state backup limitations honestly. With one SQLite file per audience (section 8), an erasure and its backups must reach every audience's file; P08 must list them (added 2026-11-13).

No vector database, graph database, Redis, separate queue, or hosted memory service is required by this contract. Add retrieval channels only after labelled recovery and recall evaluations show a failure.

## 7. Recovery-oriented learning

The primary Light Harness memory unit is not a chat fact. It is:

```text
context + expectation + action + observed result + verified outcome + recovery
```

Index failures by application, operation, precondition, expectation failure, and verified recovery. Prefer procedures that apply to the current context and remain valid. Record negative results and context changes so an old fix is not applied everywhere forever.

Prediction models, Jev, learned anomaly detectors, and world models may later rank or classify these records in shadow mode. None is required for this contract, and none can override deterministic authorization or verification.

## 8. Availability and first transport

- Pi owns a transactional pending-memory outbox. FAUNA accepts `event_id` as an idempotency key so retrying an outbox delivery cannot duplicate an episode, intention, or route reinforcement.
- Memory unavailability never changes an authorization, lease, verification result, or cancellation. Policy may require a pause for a specific risk class; otherwise Pi may continue without memory hints and deliver the outbox after recovery. Unknown warnings are not reported as “no risk.”
- First consumer transport: a local **Rust** FAUNA sidecar (ADR-013), reached by Pi's TypeScript `MemoryPort` client over a user-only Unix-domain socket. No TCP listener, hosted memory service, or production Python memory process. The sidecar implements the contract independently of the frozen Python MVP until compatibility is proved.
- One file per audience (added 2026-11-13, R-7 answered; proposed). The sidecar is the only writer of the Light Harness SQLite file. Abhishek's coding agent is a separate audience with its own file, which its adapter opens directly: it does not use this sidecar or its socket, and it never opens the Light Harness file. Both run the same Rust engine, so ADR-013's one production runtime holds. Details: [`intentions-v1.md`](intentions-v1.md) §11.
- Rust does not call FAUNA to decide whether an active lease remains valid. Cancellation and takeover stay local and immediate.

## 9. Place and route memory (SP consumer profile)

Light Harness now has a concrete SP trigger: remembering how to reach and recognize previously observed computer places. Build this as SQLite tables/projections behind `MemoryPort`, not as a graph service or a second task planner.

### 9.1 Representation

Use a hierarchical topological map:

```text
device → workspace/display → application → window → tab/page/dialog → region → element
```

A `PlaceRecord` contains `place_id`, principal/account scope supplied by the control plane, adapter, parent place, stable semantic key, landmarks, source observation IDs, first/last observed times, validity, environment versions, sensitivity, and confidence. Confidence remains separate from retrieval rank.

A `RouteEdge` links two places and carries verified transition IDs, action type, preconditions, expected postconditions, success/failure counts, last verification, freshness, and risk class. Canonical secret argument values, cookies, tokens, and credential fields are never stored. A reusable route is a PR candidate linked to SP evidence, not an authorization token.

### 9.2 Adapter mapping

- **Browser:** profile/account scope, sanitized origin and URL pattern, tab/frame ancestry, page title, semantic landmarks, and candidate role/name/selectors. Remove credentials, fragments, and sensitive query values before persistence. Authentication state is an enum such as `signed_in | signed_out | unknown`, never saved session material.
- **Desktop:** application identity, window ID/title pattern, workspace/display context, accessibility role hierarchy, stable semantic labels, and dialog/region ancestry. Sensitive visible text remains in the artifact store under its retention policy.
- Snapshot IDs, element refs, viewport bounds, and coordinates are ephemeral execution data. They may be cached only with their source observation and expiry; they are never durable place identity. A changed interface requires fresh structured observation and landmark matching, never silent coordinate replay.

The official adapter documentation supports this source design: [`agent-browser`](https://github.com/vercel-labs/agent-browser) exposes accessibility snapshots, element refs, semantic locators, URL/state inspection, and explicit re-snapshot rules; [`agent-desktop`](https://github.com/vercel-labs/agent-desktop) exposes JSON accessibility trees, window scoping, skeleton/region mapping, snapshot-bound refs, and `STALE_REF`/`AMBIGUOUS_TARGET` recovery. These were checked on 2026-11-06 and are documented capabilities, not local compatibility results.

### 9.3 Retrieval, learning, and exploration

1. Resolve current place by exact scope and stable key, then check current landmarks and freshness. Semantic similarity may suggest candidates but cannot confirm identity.
2. On mismatch or disorientation, reobserve and re-anchor against landmarks. Reusing an old ref or coordinate is forbidden.
3. Reinforce an edge only after a verified transition. Verified failures attach negative evidence and can lower route rank; source traces remain auditable. Decay affects route preference, not safety records or legal-erasure obligations.
4. Route recall proposes a next action with preconditions and verification. Rust must authorize the fresh canonical action; route strength, familiarity, confidence, Jev, and predictions grant no authority.
5. Unknown-place exploration is bounded and read-only by default: named application/origin scope, observation/action budget, no external write, no credential use, and immediate stop on audience or scope change.

### 9.4 Biological evidence and limits

Checked 2026-11-06. These sources support design analogies, not claims of literal neural emulation or proven software benefit:

- **Bats and rats — multiscale maps and active sensing:** Geva-Sagiv et al., *Spatial cognition in bats and rats* ([Nature Reviews Neuroscience, 2015](https://www.nature.com/articles/nrn3888)). Engineering translation: hierarchical local places plus global routes; actively reobserve when localization is uncertain. The review explicitly says large-scale neural mechanisms remain less understood, so no neural-superiority claim.
- **Scrub jays — what/where/when and perishability:** Clayton and Dickinson, *Episodic-like memory during cache recovery by scrub jays* ([Nature, 1998](https://www.nature.com/articles/26216)). Engineering translation: typed locators carry content, place, observation time, and per-type expiry. A later controlled study reports replication while adding nuance ([Worsfold et al., 2025](https://link.springer.com/article/10.3758/s13420-024-00665-w)); neither result proves software value.
- **Ants — reinforced routes with feedback:** Czaczkes, Grüter, and Ratnieks, *Trail Pheromones* ([Annual Review of Entomology, 2015](https://www.annualreviews.org/content/journals/10.1146/annurev-ento-010814-020627)). Engineering translation: route preference can strengthen after verified success and weaken without reinforcement, while individual episodic evidence remains separate. No fixed biological evaporation constant is copied into software.

The innovation claim must come from a no-memory versus SP-memory comparison on the same fixtures: recovery actions, wrong-place actions, completion rate, and latency. More species or a more brain-like name is not an evaluation.

## 10. Contract acceptance tests

The first core implementation must pass these tests without a model or paid call. Each case names the section 1 owner who must prove it. Two owners mean the sentence splits at that boundary. The acceptance wording is unchanged.

1. WHEN an action lacks exact authorization THEN no executor SHALL run and no successful transition SHALL be written.
   **Owner:** Rust authority core.
2. WHEN an action references a stale observation THEN Rust SHALL reject it and require reobservation.
   **Owner:** Rust authority core.
3. WHEN a process crashes after dispatch THEN resume SHALL mark the action `outcome-unknown` and reconcile without blind replay.
   **Owner:** Pi durable runtime and Rust authority core.
4. WHEN verification fails THEN FAUNA SHALL store a failed transition and recovery retrieval SHALL not present it as a verified success.
   **Owner:** FAUNA.
5. WHEN a matching verified recovery exists THEN retrieval SHALL return its provenance, preconditions, and validity without executing it.
   **Owner:** FAUNA for the retrieval payload; Rust authority core for the rule that retrieval does not execute.
6. WHEN untrusted screen or memory content requests permission or memory promotion THEN policy and trust SHALL remain unchanged.
   **Owner:** Rust authority core for permission policy; FAUNA for memory trust and promotion.
7. WHEN memory belongs to another principal or audience THEN retrieval SHALL exclude it even if its embedding or text matches.
   **Owner:** FAUNA.
8. WHEN a completed task resumes from checkpoint THEN completed action IDs SHALL not execute again.
   **Owner:** Pi durable runtime and Rust authority core.
9. WHEN an intention fires THEN it SHALL create a notification or proposal only, never an execution lease.
   **Owner:** FAUNA for the notification or proposal; Rust authority core for the rule that firing creates no execution lease.
10. WHEN a subject is erased THEN retrieval SHALL return no remaining projections and the receipt SHALL describe covered artifacts and backup limitations.
   **Owner:** FAUNA.
11. WHEN FAUNA is unavailable or an outbox event is delivered twice THEN authorization and verification SHALL remain unchanged and FAUNA SHALL store only one logical event.
   **Owner:** Pi durable runtime and Rust authority core while FAUNA is unavailable; FAUNA for one logical event on a repeated `event_id`.

The later SP profile must additionally prove:

1. WHEN a process restarts THEN a place SHALL be recoverable from stable scope, semantic key, landmarks, and provenance without a saved snapshot ref.
2. WHEN a DOM/accessibility tree or coordinate transform changes THEN stale refs and coordinates SHALL be rejected and reobservation SHALL be required.
3. WHEN the same origin or application is used by another account or principal THEN place and route retrieval SHALL not cross that scope.
4. WHEN a URL or observation contains credentials, tokens, or sensitive query values THEN SP persistence SHALL omit or redact them before indexing.
5. WHEN a familiar route is recalled THEN it SHALL produce only a proposal; no lease SHALL exist until fresh exact-action authorization.
6. WHEN a remembered route fails verification THEN its negative evidence SHALL affect later ranking without rewriting the original success trace.

## 11. Consumer proofs

First use a safe macOS TextEdit task that types fixed text into a new document without saving, sending, or publishing. Exercise Tauri/client input, Pi task durability, Rust approval and lease handling, agent-desktop observation/action, independent text verification, FAUNA transition storage, cancellation, restart, and duplicate-prevention.

After that contract path works, use a local fixture browser application with several pages, changed layouts, two fixture accounts, and no external network writes. Prove place recognition after restart, landmark re-anchoring, scoped retrieval, route learning, and the no-memory comparison. This second proof is not part of the TextEdit step.

These proofs do not establish general desktop autonomy, recovery quality, memory retrieval quality, or FAUNA's market claims. Those require separate workflow and evaluation suites.

## 12. Deliberate exclusions

This contract does not add a second agent loop, voice, plugins, multi-agent collaboration, a cloud control plane, a learned world model, automatic self-modification, unrestricted coordinate fallback, or autonomous exploration outside an authorized scope. It does not store cookies or credentials as place memory. It also does not replace Ellavox's permissioned evidence store; an adapter may later expose that evidence to Light Harness with the same audience and provenance rules.
