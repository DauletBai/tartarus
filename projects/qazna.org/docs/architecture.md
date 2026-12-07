# Qazna architecture

The [geographic research layer](geographic-baseline.md) uses a pinned observation snapshot and a read-only Rust calculation. It reconciles country, regional and district counts before deriving needs. Published harvest precision and independently rounded national totals constrain the combined shortfall when a region has no observation. The same offline study checks whole-tonne national supply and use, carries two stock accounts across years and withholds a transfer ceiling when evidence does not reconcile. Deposit balances, issuance and operator decisions are outside its execution path.

Decision of 2 November 2026: the MVP and industrial development use the same Rust core. A temporary Go server followed by a Rust rewrite is outside the plan. The earlier Qazna repository provides requirements and test scenarios; its implementations are not automatically included in this runtime.

The bilateral warehouse example uses the existing dated lot book for a single commodity, both inventories and the quantity in transit. It rebuilds state from agreement-scoped events. Partial receipts leave the outstanding quantity in transit, and each event ID retains its original payload.

The [world food calculation](world-food.md) reads frozen releases by statistical area, solves five land allocations and verifies their physical bounds offline. Two cases constrain how much food grain each subregion produces for its own residents. A separate Kazakhstan daily balance carries edible grain through three harvests and calculates the opening stock needed for timely service. The Rust loading trial allocates one shared lot and dated terminal slot across two approved receivers. Neither path posts money or reserves live inventory.

The [Kazaly flour study](world-food.md#what-reached-kazaly-district) reconciles the operator's cumulative reports in whole kilograms. Linked receipts stay on their dates while the remaining volume moves between the earliest and latest possible day. The model calculates daily order service when opening stock, dated orders and linked receipts cover its programme window. It runs offline.

The read-only community study computes dated entitlements from a life record and its schedule of assessed needs. A separate function evaluates the mandate using a roster, ballots and dated review evidence. A disputed or invalid ballot cannot suppress an otherwise valid entitlement. The public portal uses a bundled fictional fixture. Neither the role holder nor the example has a credential to post to the ledger. The existing operator settlement API remains a technical prototype and still requires operator actions.

Migration 0026 connects the mother's resident account to a private pregnancy episode. A trusted local command records registration before attempting the first credit. An append-only closure sets the first day outside prenatal funding. Ordinary double-entry transfers and their dated receipts commit together under a per-episode lock. Recovery derives the next unpaid day from the contiguous committed prefix. The common journal holds the ordinary transfer payload. The public portal reads fictional examples only. See [maternal funding](development.md#maternal-funding).

Migration 0027 ties a dedicated child account to the birth event and the effective prenatal closure. A single transaction records both rights at the boundary. Settlement uses the existing treasury transfer with a separate dated receipt for each child. The birth command and daily batch use the same settlement code. The last living day remains payable. The private registry records assessed financial needs only. Physical delivery and a guardian’s authority to use the account require separate evidence.

Migration 0028 records a verified majority date. For every payable day before that date, the payee is the mother already linked to the pregnancy. Starting on the majority date the payee is the person. The child remains the beneficiary throughout. The restricted statement joins each child's receipt to its actual credit. The database checks the applicable recipient before accepting a new receipt, including during catch-up. Existing 0027 records require a verified date before settlement resumes.

Migration 0029 preserves birth amounts and adds immutable dated assessments with a basis reference. Assessment and settlement serialize on the same birth record. The database selects the assessment in force on each unpaid day. With no revision, prior records continue using their original rate. The private statement exposes the effective date and supporting reference. See [child provision](child-provision.md) for the scope of the physical reference catalogue and local valuation.

## Technology boundaries

| Component | Technology | Status |
| --- | --- | --- |
| Accounting, provisioning and HTTP API | Rust, Tokio, Axum | Implemented core modules |
| Persistent storage | PostgreSQL 16+, SQLx, SQL migrations | Implemented; tested against real PostgreSQL |
| Economic optimization | Python, NumPy, SciPy HiGHS | Research code exists; integration pending |
| Advisory AI tests | ChatGPT-authenticated Codex CLI, isolated Python adapter | Opt-in synthetic tests; no model execution authority |
| Web interface | Axum + Askama (Rust), HTML and CSS | Public research pages, an authenticated national demo dashboard and separate household trial. The database-backed service provides a private membership record and an aggregate observer snapshot. See [running the interface](../README.md#open-the-treasury-interface). |
| Resident standing | Rust, Axum, SQLx, PostgreSQL | Assisted enrollment, separate registrar credentials, personal and time-limited delegated reads, and two-party jurisdiction handover on a shared ledger. External identity proofing and public deployment are open. |
| Background work | PostgreSQL jobs and transactional outbox | Implemented for ordered Rust planning; Python integration pending |

The [organism analogy](organism.md) guides the domain. One Rust application currently contains domain, ledger, provisioning, needs, production, completion, planning, draft application, coordination and API modules. A future Python worker will receive versioned inputs and return a plan; it will not have write access to ledger postings. Neither a solver nor a language model determines authoritative balances.

Cargo.lock pins dependencies. The declared minimum Rust version is 1.88; the verified toolchain is 1.97.0. SQLx is 0.8.6. Library upgrades must pass tests without requiring a language or database migration. References: [Axum](https://docs.rs/axum/0.8.9/axum/), [SQLx](https://docs.rs/sqlx/0.8.6/sqlx/).

## Exact accounting

The core uses integer minor units; their economic denomination and relation to the provisioning basket remain undecided. One ledger has one accounting unit and no currency conversion. Transfers range from 1 through 9223372036854775807; ordinary balances range from zero through that maximum. JSON amounts are strings. Fractions, exponents, leading zeros and JSON numeric amounts are rejected.

`accounts` defines account types, `journal_transactions` records commands, and `postings` records signed changes. Balances are derived from postings rather than stored in an independently mutable cache. PostgreSQL numeric aggregates prevent overflow during summation.

Commands lock the global idempotency key with a PostgreSQL transaction advisory lock, compare the normalized request, then lock accounts in UUID order before writing. READ COMMITTED is explicit. Repeating a key and request returns the original receipt; changed content conflicts. Technical failures roll back the command and leave its key reusable. A lost response is retried with the original key.

Deferred constraints enforce balanced postings, at least two entries and valid balances. Entries can only be appended in the transaction that created their journal operation. UPDATE, DELETE and TRUNCATE are rejected for history tables. A database owner or superuser can override these protections; they do not replace access control, backups or independent audit.

There is no application issuance endpoint. API account creation and transfers exclude the issuer. Initial money is introduced only by a synthetic fixture in an empty demo database. The fixture establishes no monetary policy.

## Provisioning and needs

Migration 0002 adds allocations, physical lots, reservations and terminal events while preserving the original ledger. Resident settlement couples physical consumption to matching accounting postings; cancellation releases both holds. Old transfer keys keep their original receipts. See [provisioning](provisioning.md).

Migration 0003 adds immutable units, provider assignments, needs and provisioning attempts. Need registration never checks money or stock. A successful attempt creates its reservation and need link atomically; a blocked attempt stores reasons and observed availability. Blocked business observations consume their idempotency key, unlike technical failures. Coverage separates promised and received quantities. See [needs](needs.md).

The normal order is command key, need when applicable, reservation for a terminal operation, accounts in UUID order, then the resource lot. Unit trees require existing parents and cannot be silently reorganized. Provisioning is restricted to the assigned unit and descendants. Reports group physical units separately.

## Production planning and completion

Migration 0004 adds daily capacity pools, immutable recipes and atomic capacity/input reservations. Residents and production share one physical inventory. An assessment is a consistent, read-only REPEATABLE READ snapshot; a plan rechecks under locks. Expected output is not stock. See [planning](production.md).

Migration 0005 adds terminal production completion, input losses and output provenance. Completion consumes every reserved input and the planned capacity. Usable output is created in the same transaction and must match the recipe and executing unit. Zero-output completion creates no empty lot. Capacity projections distinguish reserved and consumed capacity; completing work does not make used daily capacity available again. See [completion](completion.md).

Production planning locks its command key, capacity and input lots in UUID order. Cancellation locks the plan first. Completion locks the plan, capacity, output producer account, then input lots. It never acquires an existing account lock after an input lot lock. Database constraints supplement application checks and serialize competing terminal actions. Historical migrations remain byte-identical; updates are additive.

## Readiness boundary

The service binds only to loopback and requires a local operator token. The token permits all operator operations and is not an end-user authorization model. Version 0.11 added a restricted runtime database group, attestor revocation and a logical restore rehearsal. Before an external pilot, implement OIDC, roles and account ownership, protected transport, load limits, production monitoring, operational backup/PITR and threat review. The [6 November review](architecture-review.md) records current source findings, test limits, legacy mechanisms worth reimplementing in Rust and international collaboration boundaries.

The same technology stack does not imply immediate industrial readiness. Economic hypotheses and infrastructure guarantees are verified separately. Operator declarations and production confirmations are recorded evidence claims, not independent verification or automatic permission to issue money.

## Next work

The [national implementation order](completion-roadmap.md#national-implementation-order) connects dated final needs to physical and monetary feasibility. The [grain reconciliation](organism.md#national-grain-reconciliation) reuses the Rust population, field, equipment and settlement calculations. The research executable has no ledger posting authority. A downstream [regional grain replay](organism.md#regional-grain-receipts) takes the verified monthly national withdrawals as its input. It tracks quantities and deadlines by depot and crop without posting a second payment or counting another unit of national production. The next feasibility check must bind these departures to transport resources shared with other services.
Resident identity, corrections/disputes, accessible interfaces, operational load
limits and disaster recovery remain prerequisites for consequential external use.
The offline experiments do not automatically close these runtime gaps.

## Norms and proposal selection

Migration 0006 records immutable norm revision chains and atomically links applied norms to new needs. Existing needs are never rewritten by a revised norm. Read-only proposal selection uses a consistent snapshot and shared budgets for stock and capacity, with explicit caller order and separate accounting gaps. Expected output remains a forecast. See [norms and planning](norms-and-planning.md) for policy, limits and application boundaries. The [local Git workflow](git-workflow.md) provides commits and IDE tracking while preserving the workspace's separate manuscript material.

## Reviewed draft application

Migration 0007 persists server-generated proposal snapshots and their explicit applied/discarded decisions. Application locks all participating needs, capacities, accounts and resource lots in that class order, then reuses transaction-scoped reservation and production services. It requires unchanged proposal observations (excluding the snapshot timestamp), sufficient aggregate accounting measure and at least one action. Selected holds, terminal event, action links and the idempotent response commit together. No production output or resident receipt is inferred.

Database constraints verify complete action attribution and prohibit retrospective links. Consistent reads provide the immutable proposal and current state; creation replay retains the original response. See [drafts](drafts.md) for contracts, recovery and outstanding forecast limitations.

## Coordination and advisory AI

Migration 0008 adds a transactional command outbox, immutable monitor scopes, recoverable calculation jobs and saved results. The background worker produces draft proposals using `ordered-planner-v1`, without applying them. Leases fence stale workers; changed calculations generate drafts and identical results reuse their previous draft. This is bounded coordination, not a global optimizer or a trained economic model.

An optional one-shot Python adapter runs Codex with the author's ChatGPT authentication for synthetic live tests. It minimizes input and accepts only completed, tool-free structured commentary. Rust independently checks each cited quantity/subject before appending a report. Model prose remains untrusted and does not alter economic state. See [coordination](coordination.md) and [AI safety](ai-safety.md).

## Operational feedback (v0.9)

Migration 0009 exposes active need-linked commitments and permits versioned planner v2 results without changing historical migrations. Current calculations use v2; historical v1 proposals remain immutable and require a fresh review before application. Scoped machine tokens separate aggregate observation and review from operator action. Consistent status queries and [synthetic exercises](exercises.md) make failures and known evidence gaps visible. The comprehensive [organism audit](organism-audit.md) separates implemented responsibilities from missing infrastructure and governance.

## Coupled research matrix (7 November 2026)

The offline `horizon` module now compiles retained equipment, housing and qualified
capacity into shared-use rows, with explicit withdrawals and delayed availability
of new assets. `verify_cash_links` independently matches every priced input,
resident provision and completed public-capital obligation to a physical plan.
These verifiers do not write ledger entries or replace the operator API.
`examples/coupled_study.rs` combines these constraints with exact circulation
prefix bounds and an independent physical replay. See [equations, scenarios and
limits](physical-circulation.md). The live system still needs an explicit, reviewed
integration of this time-expanded planning model.

Brand source and generated favicons live only in `assets/brand/`. README uses
relative references; a future web build should serve or copy those same assets
at build time. Local technology badges derive from Cargo metadata and declared
requirements, not an unverified claim that a release is the latest available.

## Offline plan improvement

`optimization::trim_plan` accepts only an exactly verified seed. It reduces integer
process starts with an incremental stock replay, cached next-period capability
floors and terminal reserve constraints. Every accepted pass is independently
checked against the original matrix. Process order and the pass budget are explicit;
a no-change pass establishes coordinate irreducibility only. The coupled example
reconstructs goods/payment links and exact opening funds after improvement. This
module has no database access, HTTP endpoint, solver dependency or AI authority.
The [comparison and counterexample](physical-circulation.md#reducing-excess-production-while-preserving-provision)
explain why it is a research improvement procedure rather than a global optimizer.


### Causal commitment and recovery experiment

`replanning::ProductionPipeline` records accepted process starts and pending outputs
with exact delayed release, sequential periods and idempotent command keys. It
rejects changed retries and checks all arithmetic before mutation. It is an offline
research component, not a persistent runtime queue. The coupled example adds slower
reserve transport routes and daily feedback from current capacity/inventory, with
prefix comparisons between scenarios that share observations but differ in future
outage duration. Independent full physical and payment replay verifies each trace.
The physical policy is causal; its separately calculated prefunding bound is still
retrospective. Production loss/expiry, a fixed cash envelope and global rolling
optimization remain open. See [results and equations](physical-circulation.md#causal-recovery-through-reserve-routes).


### Common scenario funding

`mathematics::common_schedule_opening` computes exact accountwise worst-prefix
requirements over bounded named schedules and returns attaining witnesses. The
coupled study replays six causal physical scenarios with the same opening money,
checks their identical initial asset/norm/recipe basis and reduces each positive
opening coordinate by one to exercise necessity. This is an offline fixed-family
certificate; it does not optimize reserves, authorize issuance or cover disabled
payment edges. The cash-only normal-funding counterfactual does not re-solve
physical outcomes after blocked payments.


## Offline reserve lifecycle

`Horizon::compile_reserves` adds closing-stock constraints tied to completed storage
assets on top of existing physical/capability/withdrawal rows. `reserve_loss` and
`required_reserve` provide exact rounded losses and a minimal component sizing
recurrence. The coupled research example now has 18 dimensions/17 processes and
retains an independent stock/loss replay and full goods/payment reconciliation.
Storage-aware refill respects built space and prioritizes current provision; standby
conversion protects restart fuel. A defective fill policy remains a negative case.
These are offline research controls, not new runtime endpoints or permissions.
Food expiry, transport losses and equipment maintenance are still separate work.

## Offline physical lifecycle boundary

`lifecycle` provides exact dated-lot transitions and finite-resource standby
maintenance. Lot IDs and expiry survive transfers; FEFO consumption, partial
transit damage, late-arrival expiry and contiguous periods preserve physical
conservation. Maintenance pauses when labour is missing and has no capacity during
service or overdue periods. `coupled_study` invokes a separate five-year lifecycle
submodel and publishes it alongside the existing coupled calculations. It does not
change the database lot schema, enforce expiry on live reservations, modify
payments or grant AI execution rights. See [lifecycle results](physical-circulation.md#dated-food-transport-loss-and-standby-maintenance).

The full coupled experiment also uses `DatedStock` and an explicit generator-cohort
history. Dated eligibility and service availability constrain actual starts;
expiry/damage enter the aggregate matrix as discard, maintenance consumes
endogenously produced metal/energy and shared capacities, and input/provision
cash links are rebuilt. The first integrated 19-resource, 18-process stage had no automatic
execution route; aggregate LP feasibility is checked alongside lifecycle guards.


The schema-9 target food scenario uses 21 dimensions and 20 processes, including
constructed grain and packaged-food storage. Its processing recipe consumes
packaging metal and additional energy; it creates a dated preserved product.
Transport retains the source deadline. Future stock positions exclude expired or
late-arriving lots. A tested restart allowance covers the power/processing/route
lead chain; the nominal-only failure remains recorded. The live API is unchanged.
Storage method, package, climate, food safety and nutrient profiles are specification
gates rather than inferred properties of a long numerical expiry date.


The schema-10 offline extension adds first-phase repair stock and a separately
capacity-constrained second workday (22 dimensions, 21 processes). Qualified
work is charged on each day; paused repairs cannot create completion certificates.
The matrix and an independent queue replay verify the same traces. See
[daily work constraints](physical-circulation.md#daily-maintenance-work-and-unavailable-technical-teams).
This adds no live service endpoint or execution privilege.

## Offline nutrient and order requirements

`nutrition` now models typed nutrient definitions/units, reference profiles,
uncertain composition/retention, per-profile constraints and explicit daily
household-order snapshots. It compiles complete nutrient rows into the existing
exact matrix verifier; incomplete evidence cannot certify a basket. Production
requirements use edible yields and losses, with named upstream input dimensions.
Cooking and delivery are independent order properties. This is a pure Rust
calculation annex: no new API, migration, automatic substitution, ledger mutation
or food-safety approval. The live provisioning graph still uses its existing
resource definitions. See [nutrition scope and results](physical-circulation.md#nutrient-needs-agricultural-requirements-and-household-orders).

## Offline seasonal production constraints

`seasonal` extends `Horizon` with explicit crop calendars, shared occupied land,
stage irrigation budgets, mandatory delivery of every declared need and closing
stock floors. Matrix compilation and independent chronological replay check the
same proposed plan by separate paths; arithmetic is integer/checked. Growth-term
limits bound extension size. A 60-month cereal/feed annex derives demand from
existing orders and tests harvest loss, restoration, irrigation and unavailable
feed capacity. Its model assumes preserved stock without deterioration; dated
lot/retention integration and other food sectors remain open. No endpoint,
migration, autonomous crop allocation or monetary action was added.
`nutrition::sequential_retention` propagates unknown stages and outward-rounded
bounds; sourced preparation estimates retain raw-mass basis and uncertainty.
See [seasonal formulas and limits](physical-circulation.md#seasonal-cereal-and-feed-balance--11-november-2026).

## Shared seasonal capabilities and automation scenarios

`Seasonal::compile_with_capabilities` composes mandatory seasonal provisioning
with `Horizon`'s shared prior-period stock capacities. Its paired replay checks
use independently; completion cannot supply current-period machine/crew capacity.
No withdrawal API is added to this composition, preventing inconsistent stock
balance semantics between compilers. Existing seasonal results are unchanged.

`examples/support/automation_study.rs` connects the seasonal cereal/feed model
to identity gross-equivalent preservation/distribution routes, installed cells,
training capacity and resource consumption. Fixed schedules have exact matrix,
chronological and FEFO checks; shortages remain visible. This is an offline
research annex, not a general automation optimizer or a runtime plan. Existing
APIs, migrations, permissions and operator-confirmed application are unchanged.
See [formulas, assumptions and limits](physical-circulation.md#automation-seasonal-output-and-dated-distribution--11-november-2026).

## Upstream capital cohorts

`capital::CapitalCycle` wraps `Seasonal` with `AssetLife`, shared capabilities and
`StoragePool`. Compilation constrains asset discard to scheduled retirement,
removes start-of-period expiries from usable capacity and checks shared storage.
The independent replay schedules cohort expiries from actual proposed starts and
checks the same stock/capacity/storage facts without evaluating matrix rows.
Assets cannot also be consumed early or injected as untracked boundary supplies.
One storage pool per asset resource prevents double allocation of warehouses.

The upstream example replaces recurring industrial boundary supplies in the
rapid-automation scenario with explicit finite-deposit production and replacement
construction. A bounded demand-matching candidate demonstrates the difference
between failure of a fixed schedule and feasibility of another. Calculation is
still offline and aggregate; no authoritative service or accounting behavior is
changed. See [formulas and limits](physical-circulation.md#upstream-production-and-finite-life-capital--11-november-2026).

### Offline continuation and constituent validation

`rolling::RollingCapital` freezes a verified prefix of a `CapitalCycle` on its
original timeline. Future scenario inputs may change; historical facts and recipe,
capital-life and storage schemas may not. Starts before the boundary retain their
completion/expiry and crop-stage commitments. Snapshots expose opening stocks,
work in progress and cohort dates. They are diagnostic views, not importable or
authenticated execution snapshots. Full-prefix matrices remain bounded by Horizon
limits; compact state and reviewed runtime persistence are future work.

`materials::MaterialBasis` checks exact per-recipe constituent conservation and
per-boundary stock/delivery/disposal/work-in-progress identities. It requires
explicit unit/source metadata and rejects unrecorded losses or invented recovery
mass. The example's kg subchain is separate from the synthetic upstream graph;
it does not certify chemistry, safety, or monetary issuance. See the maintained
[rolling/material experiment](physical-circulation.md#rolling-commitments-and-conserved-material--11-november-2026).

### Offline identity-preserving food state

`dated::DatedFlow` tracks a single declared physical unit across resource locations,
immutable origins, future births, movements and withdrawal/loss counters. Its
versioned canonical JSON can be restored only against independently trusted bytes,
matching scope/revision and structural/conservation validation. That reference is
an explicit caller precondition, not implemented storage/authentication. Updates
are transactional on an in-memory copy; ID history survives expiry and restoration.

The scenario adapter verifies every boundary of the existing 60-month food path.
This prepares a state contract for a future reviewed runtime integration; it does
not add a database snapshot table or bypass the 16 KiB HTTP limit. Original food
safety, observation authenticity and identity-route assumptions remain explicit.


## Persistent reviewed dated scenarios — 11 November 2026

Migration 0013 and `scenarios` / `scenario_service` add an operator-only research
state store. It is separate from real inventory, provision and the monetary ledger.
The immutable definition binds a UUID scope, format version 1, physical unit,
ordered unique resource/location names and an assumption basis. Creation stores an
empty generation zero. It cannot import a claimed opening inventory as fact.

A proposal supplies the expected store generation and 1–64 typed commands:
advance, introduce a declared origin, transfer, withdraw or record movement loss.
Rust reads the current approved canonical bytes from PostgreSQL, validates their
scope/unit/resource count/revision, replays the commands and saves immutable
candidate bytes. The flow revision counts commands; the store generation counts
approved batches. A pending candidate is never the current state.

The operator subsequently resolves a committed draft with an explicit basis.
Application locks its scenario, rejects a changed base generation, replays again
and compares the exact candidate before appending an outcome. A different operator
request cannot silently rebase the draft. A stale candidate can be discarded; a
closed candidate cannot be reopened. Only applied outcomes select current state;
historical reads do not roll it back. Global idempotency records share the same
transaction, including deferred failures. Scenario rows, drafts and outcomes reject
UPDATE/DELETE/TRUNCATE; database constraints also require sequential generations,
matching scope and a draft committed before its decision transaction. The latter
check also consults the local inserting transaction's commit status, with the
32-bit tuple XID mapped to a nearby full XID. A restored historical stamp that
happens to equal the new cluster's current XID does not block a committed draft;
SAVEPOINT creation or release does not bypass the separate-commit gate. PostgreSQL's
[XID status implementation](https://github.com/postgres/postgres/blob/REL_16_STABLE/src/backend/utils/adt/xid8funcs.c)
is the reference for this exceptional check; the integration tests cover both
restored collisions and current nested transactions. Historical stamps alone are
not a portable proof that a row was created in the current database transaction.

Dated-command HTTP requests remain limited to **16 KiB**. There is **no raw snapshot upload**.
Clients submit bounded command batches; internal canonical checkpoints are capped
at **256 KiB** (the offline helper's larger limit is not the service contract).
Large scenarios must be explicitly redesigned/partitioned, not silently truncated.
Checkpoints are returned as JSON strings so their exact canonical bytes survive
transport. Do not parse large integer quantities through a floating-point client
and resubmit them without exact-integer handling.

The trusted store is the application-controlled PostgreSQL history. This is not a
signature system or protection against a database administrator rewriting dumps,
disabling triggers or changing code. Database login credentials are not participant
credentials; the operator token remains a local service credential, not a named
human identity or a multi-party approval system. Introductions are reviewed
scenario declarations, not independently attested harvests. No route changes
real lots, transfers, allocations, normative registries or issuance.

The next section extends persistent history to the physical model. Monetary
scenario association remains the next integration stage.


## Reviewed physical model versions

Migration **0014** adds immutable model definitions, proposed input/plan checkpoints
and approval outcomes. A definition fixes ordered resource names and units, period
unit, absolute time origin, provenance and optional dated-state mappings. Generation
zero is an empty model slot, not a zero-stock physical model. Each proposal supplies
a complete `CapitalCycle`, plan, rolling boundary, material bases and expected dated
generations. Rust compiles exact constraints, checks the candidate vector, independently
replays the physical chain and audits each declared material constituent. The service
validates candidates; it does not yet search for or optimize a new plan.

An approved version retains all seasonal/capital inputs, planned stocks, original
asset cohorts, pending starts, constituent evidence and exact referenced dated
checkpoints. Quantities are not summed across different units. Canonical checkpoints
travel as JSON strings, preserving i128 totals that exceed JavaScript's exact integer
range or u64. Arbitrary authoritative checkpoint uploads are not accepted.

On replanning, the new boundary cannot retreat or exceed the old plan. The service
freezes the old plan through the **new** boundary before testing a replacement: newly
promoted history cannot be rewritten in the same proposal. Resource identity, initial
stock, recipes, asset lifetime rules and material bases remain fixed. Future supplies,
needs, capacities and an extended horizon may change when the existing rolling verifier
permits them. Boundary zero preserves initial stock and cohort ages with no committed
starts. Changing the fixed physical schema requires a distinct scenario, not a hidden
revision. Observation corrections and emergency reconciliation remain future work.

Each optional dated binding fixes a single-unit location-to-resource mapping and a
basis for calendar alignment. The candidate must reference the current approved dated
generation, match its period to `boundary - 1` (unstarted at boundary zero), and match
selected opening-stock quantities and units. Model and dated rows remain locked through
approval; dated locks are taken in sorted UUID order. A changed dated generation makes
a pending proposal stale, even if total stock is unchanged. Historic accepted snapshots
stay readable after dated state advances. This verifies **selected boundary-stock
agreement and pinned history**, not a causal match of every lot movement to a production
process. Unmapped stocks, material identity across transformations, physical attestation
are not supplied by this gate. The separate coupling layer below adds monetary association.

The model proposal route alone allows **1 MiB** request bodies; other routes retain
16 KiB. Generated checkpoints are capped at **2 MiB**. Preflight bounds are 32 resources,
48 processes, 120 periods, 16 land pools, 48 crop entries/stock limits, 32 asset lives/
stores and eight material bases/dated bindings. A conservative `T*T*max(P,1)*R` budget
is capped at 20 million before compilation. Four process-wide blocking calculation
slots prevent an unbounded CPU queue; excess work receives retryable 503 `scenario_busy`.
These are bounded demonstrator limits, not national-scale performance guarantees.

A committed proposal requires a later operator decision. Application repeats validation
against the locked approved head and compares exact candidate bytes before appending the
outcome and idempotency response in one transaction. The same immutable-history,
separate-transaction and sequential-generation rules as dated scenarios apply. The
trusted boundary is the service and PostgreSQL deployment; a privileged database owner
can still rewrite data or code. No model route creates inventory, real deliveries,
ledger postings, participant entitlements or monetary issuance.


## Reviewed physical and monetary coupling

Migration 0015 adds immutable `coupled_scenarios`, `coupled_scenario_drafts` and
`coupled_scenario_outcomes`. A definition pins a physical scenario and one explicit
circulation policy: account roles, resource suppliers, process operators/order,
capital resources, unit norms, common-entitlement norms and opening measure.
These are versioned experimental assumptions about common productive ownership,
not taxes, interest, trading money or a universal economic law. Changing them
requires a distinct scenario. Source attribution is recorded in the policy basis.

The operator names an approved physical generation and optional unavailable event
indices; the server derives the schedule. It does not accept a client-supplied
payment list. Each period orders completed-capital payments, resident provision
and process inputs in the declared process order. Capital is paid at completion;
inputs at release; provision at the planned delivery. Each external valued flow
has exactly one goods payment. A same-unit input remains in the physical/valuation
register but creates no fictitious transfer or common receipt. Zero-norm resources
remain in physical verification and create no monetary event. Resource quantities
are multiplied by fixed integer norms; these are not market prices.

For quantity `q`, unit norm `v` and common-entitlement norm `c`, the goods
movement is `G = q*v` and the dependent common movement is `C = q*c`, with
`0 <= c <= v`. Each settled event updates exactly two balances by `-amount`
and `+amount`; hence `sum(balance[t]) = sum(opening)` at every event boundary.
For fixed full-settlement cumulative net movements `N[a,k]`, the opening bound is
`E[a] = max(0, max_k(-N[a,k]))`. It does not guarantee survival of arbitrary
interrupted schedules or steady-state reproduction; those require their own replay.


`Horizon::verify_cash_links` checks physical completeness and exact quantities.
A separate event reconciler checks amounts, endpoints, uniqueness, missing events
and the dependency of common circulation on the goods payment. Common measure
cannot circulate from a failed receipt. The chronological account replay is checked
against the independent schedule replay. Balances/totals use exact integers and
canonical strings; no floating point or implicit issuance is used.

For the fixed fully settling event order, the existing worst-prefix calculation
returns a componentwise minimum opening vector. The supplied opening measure is
not silently increased to that vector. Differences, unavailable events and
insufficient funds are reported; failed transfers move nothing. Per-period balances,
aggregate conservation, resident end-of-period measure and failed event causes are
retained. A funded schedule can meet this synthetic circulation condition; an
underfunded schedule remains a valid **failed research result**. Invalid physical
plans cannot become approved physical versions. Neither result is actual delivery,
a cancellation of needs, nor proof of sufficient national provision.

Proposal and approval lock the coupled root, physical root and sorted dated roots.
They require the current approved physical head and its still-current dated anchors;
a dated change alone makes pending coupling stale. Physical feasibility, independent
replay and constituent checks run again. A later physical boundary freezes the old
physical and monetary prefix through that boundary, including old unavailable events.
Approved history remains readable. Foreign keys bind drafts to approved physical
generations and their own definition; immutable triggers and separate-transaction
review preserve the same approval boundary as the physical layer.

Requests retain the 16 KiB route limit. Policies allow at most 64 accounts; schedules
at most 20,000 events and 256 unavailable indices; canonical evidence at most 8 MiB.
Calculations share the four bounded blocking slots with physical proposals. Runtime
permissions must be reapplied after migration. No coupled endpoint posts to the real
ledger, issues measure, changes a needs entitlement or certifies physical custody.

The maintained synthetic fixture covers 14 periods, three resource dimensions and
two processes: material, food and finite-life equipment replacement. It produces
35 valued physical links and 84 events, with opening measure 160 and settled volume
198. The latter is repeated circulation, not new money or economic output. This
small fixture remains a regression case. The selected extended integration below
now binds the upstream graph and its declared food routes.


### Extended physical/dated integration

`ModelInput.food_routes` optionally declares tracked resource indices, opening-stock
remaining lives, crop processes and origin-preserving 1:1 processing/transport
routes. `src/food_routes.rs` derives dated events from the submitted physical plan;
it does not accept a client-authored authoritative checkpoint. Every process touching
a tracked resource must have exactly one valid rule. Only a declared seasonal crop
with seed input and larger same-resource output can introduce a new harvest origin.
Other tracked routes preserve origin and expiry. Unmapped routes, external food
supplies and incompatible units are rejected. Each period reconciles dated stocks
and expiry with the physical balances and declared disposal.

Rules are immutable across an existing model history, including adding/removing
them. Approval and coupled calculation repeat the audit. Derived evidence records
seed withdrawals separately from final deliveries, expiry, final transit/stock and
the canonical dated state. Optional fields are omitted when absent, preserving old
format-1 checkpoint bytes. No migration or new execution authority is introduced.

The initial `model_scenarios::preview` and `coupled::preview` helpers expose the
same checked calculation for reproducible local examples. They are pure calculations,
not stored approvals: they do not authenticate a supplied physical snapshot, resolve
live dated anchors, post money or establish custody. Runtime routes still lock and
check current approved generations and recompute before review.

The selected fixture has 31 resources, 44 processes and 60 periods. A conserved
packaging-material basis joins finite primary ore, recovery, packaging and explicit
residue/waste; both recovery stages consume energy and shared factory/work capacity.
Food routes currently support same-resource seed/harvest and 1:1 preservation or
transport. Nutrient loss, arbitrary blends, measured spoilage, recalls and empirical
shelf-life certification need separate assumptions and future mappings. Declared
shelf life is not evidence of food safety. The model still does not establish actual
physical delivery or an indefinitely repeatable monetary circulation policy.


### Field rotation in the grain study

Each fixed field group is a seasonal land pool. Its crop processes carry
phase-specific admissible sowing dates and share the monthly irrigation budget.
The seasonal matrix and the independent stock replay check the same candidate.
The food-route audit also accepts a standalone seasonal graph so the crop
study can verify dates and expiry without asserting a funded capital plan.
[Five-year field study](physical-circulation.md#five-years-of-deliveries-under-field-rotation).

### Population registry and demand binding

The offline horizon calculation compares projected demand with physical supply
in each resource's unit. It reports the minimum extra arrivals for fixed net
flows and a separate necessary supply bound over all start schedules. Inputs
come from the baseline stocks, activities, capacities and dates. See the
[supply deadline study](physical-circulation.md#population-demand-and-supply-deadlines).
The [January experiment](physical-circulation.md#january-provision-from-the-previous-harvest)
reads the central population targets for the two food nodes. Its rolling snapshot
separates opening shelves from unfinished transport. It replays the same plan
through the dated food, material and payment checks.

`src/population.rs` defines bounded, source-described parameters with rational
lower/central/upper assumptions and an explicit unknown state. Entries carry an ID,
unit, region, reference period, recording date, source locator/version and basis.
Illustrative mode allows synthetic inputs. Source-attributed mode rejects inputs
labelled synthetic; it does not authenticate their provenance or certify calibration.
Unknown required demographic inputs prevent projection. Unknown need coefficients
retain missing IDs and a missing central/upper aggregate rather than becoming zero.

The monthly age array has 1,561 bins (0 through an open-ended 130+ bin), at most
32 complete disjoint age groups, 32 need items, 512 parameters and 120 periods.
Opening counts are common and fixed across variants; births and migration counts
are scenario inputs. Mortality uses bounded rates, exact fractional carry per age
group and largest-remainder apportionment across ages. No person disappears at the
last age bin. Fractions use bounded integer ratios and checked wide products;
serialized resulting totals are strings. An explicit 20-billion-person research
ceiling prevents unsupported scales. Gregorian month lengths, including leap years,
determine exposure. Whole opening-month counts contribute need; exits, ageing,
births and arrivals are booked at the end boundary. Inbound ages refer to that
boundary. This coarse exposure convention is not a continuous individual record.

`ModelInput.population` optionally includes the complete study and item/resource
mappings. Mapped units, calendar origin, period count and central projected needs
must match the physical model exactly. Coverage records distinguish requirement,
planned delivery and unmet quantity; unmapped items stay visible. The pure mapping
audit can expose a prospective shortfall using physical balance constraints, but
full model proposal/approval retains the stricter seasonal all-needs gate. It cannot
approve that shortfall as successful provision. The demonstrated old upstream plan
fails this gate for new demand, despite settled payments under its original needs.

Population inputs and mappings cannot be silently changed or removed within an
approved model history. New evidence currently requires a new explicit scenario;
controlled future revisions are still rolling-feedback work. Canonical checkpoints
store derived population evidence. Approval recomputes it and preserves the existing
operator, idempotency, transaction and stale-generation boundaries. The optional
fields are omitted when absent, so earlier checkpoint bytes remain compatible.
No migration, dependency, live entitlement or monetary authority is introduced.

For input status, demographic timing and remaining calibration, see the shared
[input assumptions](input-assumptions.md). Regional and life-stage binding extends
this foundation below.


### Regional and life-stage binding

`PopulationBinding.profiles` is optional; absent fields preserve previous serialized
bytes. `need_profiles.rs` validates a complete disjoint partition of every monthly
age-group's person-days across named regions and joint profiles. Limits are 16
regions, 16 profiles and 256 exposure cells; the registry and calendar retain their
existing bounds. A profile pairs a life stage with support needs, allowing pregnancy
and assisted care together without double counting. Exposure source metadata and
coefficient sources are stored in the approved input.

Each cell/item rule explicitly inherits the age norm or replaces it with a complete
profile norm. Replacement is not an extra baseline. The complete matrix is required;
missing entries, duplicate cells, extra fields and invalid units fail. Zero exposure
contributes zero, while an unknown coefficient for positive exposure propagates
unknown central/upper need. Equal parameter references are aggregated within a
region before integer ceiling; total national need sums regional rounded need.
Distinct parameters are not silently treated as interchangeable.

For group g and month t, `sum(c in g) exposure[c,t] = opening[g,t] * days[t]`.
For region r and item k, `need[r,k,t] = sum(norm buckets b) ceil(exposure[b,t] * norm[b,k])`.
The new profile totals replace the base age totals for mapped physical needs; both
base evidence and profile evidence remain separately visible in the checkpoint.

`local_delivery` covers exactly each declared region and mapped item for every
period. Its sum must equal physical deliveries. The audit reports local shortages
without netting them against another region's surplus; full proposal/approval rejects
any positive mapped shortage. No unrecorded interregional transfer is inferred.
All profile inputs are pinned by the existing immutable population binding and are
recomputed at approval. No migration, dependency, AI authority or ledger mutation
is added. Runtime and checkpoint size limits remain unchanged.

Classification accuracy, lifecycle transitions and actual local access are separate
from these arithmetic checks; see [input assumptions](input-assumptions.md).

## Non-storable services and shared capacity

`src/services.rs` audits an optional `ModelInput.services` against independently
replayed physical/capital state and derived population profiles. `ModelCheckpoint.services`
stores coverage, capacity and operating-input evidence. Absent fields preserve
previous checkpoint serialization. No migration, dependency or new authority is
introduced.

Each service rule binds a region and need item to a complete monthly provision
schedule, same-region capacity pools and operating inputs. All regions must have
each selected service. Unbound needs remain listed. Asset identity is unique
across pools and cannot also back the older independent capacity/storage limits.
Service use and all active development/training commitments share the same monthly
capacity ledger. Expired cohorts and unfinished future capacity cannot contribute.
Operating needs reconcile exactly to designated physical end-use rows.

A shortage blocks preview/proposal approval; a failed candidate does not consume
the retry key or change accepted history. Services require population evidence.
Removing services or changing needs, norms, pool identities and calendars in an
existing history is rejected. Future availability changes require the exact
revision record described below.
The pending and accepted service input/evidence survive restart and logical
backup/restore. Controlled availability revisions and bounded batch repair are implemented below.

## Controlled service feedback

`ServicePlan.revisions` is an append-only list embedded in the reviewed model input.
A revision names the rolling boundary, basis, source reference and exact ordered
pool/period changes with old and new basis-point values. The runtime compares
against its own accepted checkpoint. Only availability at or after the new boundary
may change; registry, coefficients, working days, pool identities and service needs/
provision remain fixed. The complete prior revision prefix must match. Missing,
extra, reordered, empty or retroactive changes fail validation. Initial scenarios
cannot inject revision history. A continuation without changes keeps the same log.
The log is bounded to 128 revisions, each change set to 4,096 cells, with existing
request/checkpoint byte limits still applied. Empty logs are omitted to preserve
previous checkpoint bytes.

`service_feedback::repair_service_batch` is an offline bounded proposal helper:
it tries at most 24 start dates for one entire unstarted development batch and
returns the earliest fully verified candidate or explicit rejection reasons.
`defer_batch` changes activity timing and the corresponding input/output stock
balance; it is not an approval function. Every repair candidate passes the ordinary
physical matrix, chronological replay, service-capacity and rolling-prefix checks.
Ongoing work, consumed inputs, resource origins and accepted past rows cannot be
removed. No endowment, provision norm, supply or payment is created by this search.

`preview_continuation` is a pure calculation helper, not checkpoint authentication.
Runtime routes continue to load accepted versions from PostgreSQL, enforce expected
generation and require separate operator review. Competing candidates cannot both
advance one head. Declared source references are traceability, not independent
proof of actual absence. Pending repaired versions and their review survive process
restart and logical database restoration. Dated external anchors still require the
runtime route; the offline repair helper does not resolve them.

The durable journal below now retains declarations independently of successful
repair. The accepted scenario remains a reviewed plan, not a live observation feed;
a link to that plan is never presented as observed recovery.


## Durable service incidents and reviewed circulation

Migration 0016 adds append-only `service_incidents` and `service_incident_plans`.
Declarations reference an approved physical generation and an exact proposed
availability revision. They validate pool identity, old/new values, order, bounds,
source/basis and the committed boundary, but deliberately do not require a feasible
repair. Complete workforce unavailability can therefore remain durable and open.
Declarations neither replace the approved model nor automatically block unrelated
scenario work. They describe operator-declared evidence, not authenticated sensors.

All routes below require the local **operator** credential. POST requires the
usual `Idempotency-Key`; the default 16 KiB body limit applies.

| Route | Request / result |
| --- | --- |
| `POST /v1/scenarios/models/{id}/incidents` | `id`, `expected_generation`, `revision: ServiceRevision`; returns durable record |
| `GET /v1/scenarios/models/{id}/incidents?after=0&limit=50` | Keyset page, ordered by sequence; limit 1–100; next cursor is the last record's sequence |
| `GET /v1/service-incidents/{id}` | Declaration, base generation, sequence, state and optional immutable plan link |
| `POST /v1/service-incidents/{id}/plan` | `model_generation`, `coupled_id`, `coupled_generation`, `basis` |

A declaration accepts 1–128 changed cells and otherwise uses the existing exact
revision verifier. Model locking orders concurrent declarations before sequence
allocation; per-model pagination follows committed service writes. Empty pages are
valid; nonexistent model scopes return not found. A retry with the same key returns
the originally saved response, even if a later link changed the GET representation.
Different request contents with that key are rejected.

A plan link requires current, approved physical and coupled generations, unchanged
dated anchors, the same model scope, the baseline revision prefix and the declared
revision at the next position. The coupled checkpoint must contain that exact
physical version and settle all scheduled payments. Pending, stale, unmatched and
failed-circulation candidates cannot link. Locks follow coupled → physical → sorted
dated scopes, matching existing review paths. Each incident has at most one link;
parallel callers cannot create two decisions. Initially state is `open` or `plan_linked`;
corrections below add `superseded` and `withdrawn`, never `resolved`. A later model generation does not rewrite a historical link.

PostgreSQL foreign keys enforce approved generation/scope references. A structural
trigger verifies current heads, matching revision position/prefix and settled money;
UPDATE, DELETE and TRUNCATE are forbidden on both journal tables. Numerical checking
remains in the Rust review path. A database owner able to disable triggers or forge
approved outcomes remains outside this trust boundary. References and arithmetic
alone cannot prove real absence, delivery or recovery.

Coupled recomputation now revalidates a stored physical version against its own
approved checkpoint instead of treating it as generation zero. This retains service
revision history while replaying the full physical calculation. Offline previews
remain caller-owned research calculations, not authenticity/approval evidence.
The journal and links do not post live money, create issuance, assign staff or
execute a repair. Named institutional identities, independent dispute adjudication
and multi-batch repair remain subsequent integration work.


## Incident combinations and corrections

Migration 0017 adds append-only `service_incident_supersessions`. Each source has
at most one disposition: `replaced`, `withdrawn`, or `merged`. A replacement has a
larger journal sequence in the same model, so cycles are impossible. Old source
bytes, base generations and existing reviewed plan links remain intact.

| Operator POST route | Request |
| --- | --- |
| `/v1/scenarios/models/{id}/incidents/combine` | `id`, `expected_generation`, `incidents` (2–16 distinct IDs), `basis` |
| `/v1/service-incidents/{id}/correct` | `expected_generation`, `replacement_id` (UUID for correction, null for withdrawal), `basis` |

Both require `Idempotency-Key`, use the default 16 KiB request bound and reject
unknown fields. Correction may withdraw an old or already plan-linked source. A
replacement must be a newer open declaration at the current model generation,
without incoming replacement links. Declare the corrected statement first, then
explicitly supersede its predecessor; neither command applies a physical plan.

Combination accepts only open sources at the current approved base and one common
rolling boundary. Rust validates each exact revision, forms a canonical union in
pool/period order and validates it again. Equal overlapping cells are deduplicated;
conflicting old/new values reject the entire operation. The result has at most 128
changed cells and a 15 KiB serialized revision, with generated source reference
`qazna:incident-combination:{id}`. No averaging, percentage addition, minimum-value
selection or implicit source priority is performed. Basis text is operator supplied.

The new declaration and all source dispositions commit together under the physical
model lock. PostgreSQL checks same-model references, current generation, sequence
direction, active targets, exact cell union and 2–16 incoming members at commit.
Transaction IDs prevent later additions to a committed combination. SQL also rejects
conflicting cells and mutation of disposition history. These are structural guards;
the Rust path still owns numerical validation, and a database owner can bypass
triggers. An invalid group or competing command cannot leave a partial combination.
Plan linking retains coupled → model locking and rejects terminal sources.

GET includes optional `disposition` and `supersedes` (immediate predecessor IDs,
sorted by UUID). State is `superseded` or `withdrawn` when a disposition exists;
a historical `plan` can still be present. Follow predecessor IDs to inspect earlier
links; history is not flattened. Old idempotent requests return their original saved
response, while GET shows the current disposition. Absent new fields are omitted,
preserving earlier response shapes. A source's replacement does not cancel a plan,
rewrite approvals, confirm recovery or move ledger funds. Reviewing a new physical
and monetary continuation remains a separate operator action.

A combined declaration uses the existing repair/review/link workflow. It is a
lineage-aware input mechanism, not a new optimizer. The compound experiment below
shows why a correct combination may still have no feasible single-batch repair.

## Joint service repair and protected reserves

`service_feedback::repair_service_batches` searches up to four entire unstarted
batches together. Each window has at most 24 dates; a request evaluates at most
256 schedules. Dates are enumerated lexicographically in the caller's batch order.
The result distinguishes `found`, `exhausted` within the declared windows, and
`budget_exceeded`. It records every examined schedule and rejection. This is a
bounded feasibility search, not an optimum or proof of global infeasibility.

`defer_batches` reads all quantities from the original plan and accumulates exact
activity and stock deltas before conversion to the stored integer representation.
Moving a batch onto another batch's original source therefore neither duplicates
nor accidentally moves that second quantity. Duplicate sources, committed starts,
backward moves, invalid indices and completion beyond the horizon are rejected.
Every search candidate passes `preview_continuation`, including resource limits,
operating inputs, pending commitments and unchanged population needs. The helper
returns a proposal and has no persistence or execution authority.

`ServicePlan.reserves` optionally declares protected free capacity per pool and
period, in that pool's existing unit, with a basis and source reference. Staff
minutes cannot substitute for equipment minutes or another region's capacity.
For available capacity A, service use S, development use D and reserve floor R:

```
service_shortage = max(S + D - A, 0)
free_capacity   = max(A - S - D, 0)
reserve_shortfall = max(R - free_capacity, 0)
feasible iff service_shortage = 0 and reserve_shortfall = 0 for every pool/period
```

Availability is computed from active opening stock, calendar, throughput and
reported availability. The reserve does not add stock, money, daily throughput
or unused capacity from another period. Reserve evidence is persisted with the
checkpoint; an otherwise balanced schedule fails if it consumes protected reserve.
Reserve floors cannot be removed, reduced or re-attributed during continuation.
The emergency-release extension below adds a separately reviewed exception. Empty reserve fields are
omitted so existing checkpoint/evidence serialization is unchanged.

Joint proposals use the existing generation-bound runtime model-draft API and
operator approval. Simultaneous approval admits only one competing candidate;
failures retain old history and do not consume a retry key. Monetary continuation
is independently calculated under the same fixed policy; service-search success
alone never authorizes a posting. No new database table or migration is required.


## Incident-bound emergency reserve release

`ServicePlan.releases` is an append-only log embedded in the existing immutable
model input/checkpoint. One continuation may append one release with a new exact
availability revision. Each release has its own UUID, incident UUID, revision
index, boundary, exclusive recovery period, basis/source and up to 128 pool/period
cells. History is bounded to 128 releases. Old floors and release records cannot
be removed, rewritten or extended. Initial approval cannot inject prior releases.

For each affected pool and period, with original floor R and authorized draw E:

```
0 <= E <= R
service_shortage = max(S + D - A, 0)
effective_floor  = R - E
reserve_shortfall = max(effective_floor - max(A - S - D, 0), 0)
recovery_shortfall(pool, deadline) = max(R_deadline - free_capacity_deadline, 0)
```

Every shortage must be zero. E changes only the protected headroom threshold,
never A, S, D, physical stock, need or monetary policy. Draws must correspond to
an exact decreased-availability cell in the associated revision, within the
release window. Duplicate cells, overlapping release cells, unknown pools,
excess amounts and deadlines outside the horizon fail. Recovery checks the full
original floor for every affected pool at the deadline even if a later release
would otherwise lower that period's threshold. Thus chained authorizations cannot
conceal an unfulfilled earlier recovery obligation. Periods/units are those of
the model; no time carryover or cross-region/cross-resource substitution occurs.

Under the model lock, both proposal and application authenticate every new release
against an open durable incident: same model, base generation and exact revision.
Incident withdrawal/supersession shares that lock. A pending release cannot apply
after withdrawal; if approval wins first, correction using the old generation is
stale. Later correction retains applied history; subsequent unchanged continuation
still audits the original recovery obligations. A standalone offline preview
checks mathematics and record shape, not database identity or observation truth.

The existing operator-only draft resolution approves the release together with
the whole physical plan. It makes no live postings or real resource assignments.
Discarding a draft is not release approval. No migration or additional database
privilege is required. Empty new fields are omitted, preserving old checkpoint
bytes. Database-owner access remains a separate trust boundary.

## Cycle continuity research boundary

The pure Rust `recurrence` module extends an already validated physical candidate
on absolute dates and replays re-derived coupled payments with carried account
balances. It reports physical deficits separately from payment failure. An opt-in
offline renewal rule transfers existing treasury measure to exact next-cycle
prefix deficits, records every transfer and stops before an unfunded renewal.
It never posts to PostgreSQL. See [cycle continuity](physical-circulation.md#repeating-production-cycles-without-resets--18-november-2026)
for formulas, counterexamples and the remaining continuous-production gate.

The extended scenario now exercises prospective physical and monetary continuation at period 57 and verifies a treasury-funded suffix in an offline replay. See the [63-month calculation](physical-circulation.md#three-additional-months--19-november-2026).

The same five-year parent now has two verified 72-month continuations. Both use the existing physical and monetary continuation code and the offline treasury replay. A follow-on resource bound checks whether an identical packaging schedule can recur. See the [sixth-year calculation](physical-circulation.md#sixth-year-harvest-and-reserve-renewal).

### Reviewed treasury funding

An operator submits `fund_from_treasury: true` on the existing coupled draft
endpoint with both expected versions. The service loads the approved physical
plan and committed balances, orders all remaining payments and calculates the
minimum opening balance for each account. It allocates only the productive
units' deficits after reserving the treasury's own future obligations. The
period comes from the physical plan's open boundary. Unavailable events,
unsettled committed history, insufficient treasury or an unnecessary allocation
reject the funding request. A given boundary can be funded once.

The operator inspects `candidate.checkpoint` and approves or discards the saved
draft in a separate request. Approval locks both current versions and verifies
the candidate again. The existing append-only tables and idempotency keys store
the decision and the funded research scenario. They create no live postings.
Later versions carry approved allocations and verify all earlier closing balances.
Existing unfunded requests and checkpoints preserve their canonical encoding.

Evidence lists transfers in `treasury_allocations` with the period, productive
account index and decimal amount. The common treasury is account zero. Physical
event IDs in `events`, `failed` and `unavailable_events` retain their original
numbering. The money report and opening bound cover the combined sequence, with
treasury transfers preceding physical payments in their period. Its
`first_blocked_event` indexes this combined sequence.


The [district food portfolio](physical-circulation.md#greenhouse-freshwater-and-coastal-production)
replays 60 monthly orders against finite groundwater, power, heat, feed, cold
storage and freight. It is an offline comparison with no ledger capability.
The [grain study](physical-circulation.md#scheduling-construction-and-payments-together)
retains the inherited timetable as a failed case. It schedules whole replacement
modules against the monthly load, verifies all physical balances and passes the
same plan through the existing coupled preview. At the first cash shortfall it
uses the funded continuation with the carried treasury balance. Both calculations
run offline and leave the ledger untouched.

The [packaging continuation](physical-circulation.md#packaging-after-december-2031)
starts at the verified December 2031 checkpoint. It carries separate stocks for
used, rejected, sorted and finished material and preserves both processing delays.
Collection trials consume finite energy and share the remaining factory and labour
capacity within the packaging study. The subsequent monetary plan remains open.

The [return-freight comparison](physical-circulation.md#grain-deliveries-and-return-freight-for-wrapping)
uses last month's arriving grain vehicles and carries collected material in transit.
Dispatch, return haulage and processing share the same energy stock and monthly
work budget. Additional outbound energy is recorded explicitly as a requirement.

The [freight energy supply study](physical-circulation.md#energy-supply-for-grain-freight)
replays the revised collection timetable unchanged. Extraction and generation
draw on the same residual work pool. Equipment capacity ends at cohort expiry,
and both fuel and energy have one-month delivery delays. Two separate inventories
track extracted fuel and its finite deposit. The study includes a generation
outage and a second dispatch plan with monthly storage loss.

The [fuel storage comparison](physical-circulation.md#storing-fuel-and-renewing-power-modules)
connects each physical schedule to the account balances of the funded December
2031 checkpoint. The offline schedule uses the current operator and supplier
accounts, input measures and treasury share. It settles module purchases on
completion. Receipt dependencies are satisfied in the fully settled replay.
For the unfunded comparison only the first blocked payment is reported.

### Resident statements and assisted enrollment

The public example uses only a compiled contribution study. Profile choices identify fictional roles. The same GET route runs in preview and serve and takes no database connection or keys. It records no payments. The live observer form remains a separate aggregate view.

The local service supports registrar-assisted enrollment and a two-party change of jurisdiction. Both the browser and JSON API use the same database query to resolve a read key to one resident and the latest responsibility revision. Key replacement, revocation and expiry apply on each read. Migration 0019 adds separate personal and representative statement scopes. A daily statement reads needs, allocations, confirmed work and receipt evidence in one read-only snapshot. An operator records immutable work terms and successive hours confirmations with optimistic revision checks. Recording hours makes no ledger posting. Migration 0020 binds work reserves and payments to an assignment revision. The treasury’s spendable balance excludes active work holds. Hours corrections, reserves and payments serialize on the assignment row. The journal and the linked payment commit together, with database checks on both posting parties and the exact amount. The private statement reads the current paid and reserved amounts per assignment. Migration 0021 adds immutable offers, decisions and closures. A treasury lock serializes competing budgets. For an open or accepted offer, the treasury holds maximum agreed pay less all posted payments. Revision-level payables draw on this same amount. Acceptance uses a separately revocable personal credential. The assignment lock serializes the decision, hours confirmation, payment and closure. [Offer workflow](development.md#funding-a-work-offer). See [portable resident standing](development.md#portable-resident-standing).

Real identity proofing, assisted access for people without documents, cross-border duplicate resolution and the authority to settle disputes remain open. [NIST federation guidelines](https://pages.nist.gov/800-63-4/sp800-63c.html)

Plan for replacement of credential algorithms and keys, including a staged transition to audited quantum-resistant protocols. Identity proofing, access authorization and the accuracy of delivery records each require independent checks. [NIST post-quantum cryptography project](https://csrc.nist.gov/projects/post-quantum-cryptography)

### Dated work calendars

Migration 0022 adds immutable resource-day availability and one optional schedule per funded offer. PostgreSQL locks the required resource-day rows in a stable order and validates half-open shifts against the declared window and previous bookings. The new assignment terms, treasury hold and calendar booking commit together. The work decision is the lifecycle record for all three. Decline and withdrawal free the slot, while acceptance and closure preserve the booked interval. The service issues no measure for a calendar entry. An offer without schedule data follows the existing payment-only workflow. [API and limitations](development.md#booking-a-specialist-and-equipment).

Migration 0023 records each proposed change and its decision as immutable events. The current schedule follows the latest accepted generation. While a proposal is pending, calendar checks cover both the current and alternative slot and exclude the same assignment from conflicts with itself. All changes and hours confirmations serialize on the assignment row. An unanswered alternative expires on the first hours confirmation. Resolving a proposal selects among existing holds without creating a ledger entry. [API and lifecycle](development.md#changing-an-accepted-shift).

Migration 0024 records equipment outage intervals and their restoration reasons as append-only rows. Reporting and checking a shift lock the same equipment-day row. A concurrent booking either appears in the report receipt or encounters the open outage. New offers, proposed replacements and acceptance of either recheck the selected equipment. Existing commitments and pay stay in place for review. A resident statement reads the intervals for both candidate shifts in its consistent snapshot. Restoring one report leaves overlapping reports active. [Operator API](development.md#reporting-an-equipment-outage).

Migration 0025 records the proposed UTC date on each new shift change. Earlier proposals fall back to the immutable original service date. The assignment lock serializes proposals, resident decisions and hours confirmations. Calendar locks and outage checks use the destination resource-day. Effective work terms select the latest accepted booking for accruals and earnings; the source terms, journal and funding reference retain their identities. Previous dates show where accepted work moved, and daily living allocations retain their own dates. [Cross-date example](development.md#moving-work-to-another-date).


### Operator calendar

The loopback service reads the operator calendar from one PostgreSQL statement. It pages declared resource-days before collecting their intervals, with stable ordering by date, kind, label and resource ID. Scheduled work follows the same decision predicate as the booking guard. Pending changes hold the proposed interval alongside the agreed interval until resolved. Accepted shifts remain historical commitments after closure. The free intervals are gaps in the union of held time and open equipment outages inside each declared window. An undeclared day supplies no evidence of availability. Each form submission reads a fresh snapshot. Booking still checks availability under the resource locks.

The form accepts the installation operator token in a POST body and never returns it in the page. The administrator preview renders the same template from a fixed example behind its existing demo session.

The live shift finder reads one accepted, unstarted assignment and one target day in a single snapshot. It intersects the specialist and selected machine windows, subtracts other assignment holds and open outages, and retains integer-hour starts that fit the original duration. The current assignment may overlap its own replacement. The finder excludes a proposal identical to the current booking. The operator chooses equipment suitable for the task. On confirmation the HTML form calls the same transactional command as the JSON API, with the observed proposal generation and a per-form idempotency key. The resident uses the existing decision workflow.

The operator's pending queue joins the active proposal view to the effective agreed schedule and resource label in one snapshot per page. It orders proposals across dates by proposed day, start hour and assignment ID. Resident decisions and the first recorded hours remove the corresponding item from the queue. Withdrawal calls the shared shift command with the exact assignment and generation. The deterministic withdrawal key makes a retry safe even after a newer proposal for the same assignment. The assignment lock serializes withdrawal with the resident decision and the hours confirmation.
