# Qazna changelog

## Pending queue outage filter — 5 December 2026

- Filter pending shifts across all dates by active equipment outages. Both agreed and proposed shifts count.
- Adopt the updated portal background, compact header and panel shadows.

## Equipment review and heartbeat — 4 December 2026

- See active equipment outage times and reasons beside the agreed and proposed shifts in the operator queue.
- The landing page and README share a taller, rounded heartbeat with an equal-length fading trail.

## Pending shift review — 4 December 2026

- Review the current and proposed UTC shifts, equipment and reason across all dates in the operator calendar. The administrator preview includes a read-only example.
- Withdraw an unanswered proposal while preserving the agreed booking and work-pay reserve. A resident decision and an operator withdrawal can resolve each generation only once.

## Preparing shift proposals in the work calendar — 4 December 2026

- Select an accepted specialist shift, a UTC date and an optional replacement machine. The planner lists starts that fit the full shift within both resource windows.
- Send the reason and chosen time to the resident's statement. Submission checks current bookings and outages again and reuses the funded assignment.
- Run the two-role browser exercise with `python3 scripts/work_offer_demo.py --serve --plan-shift`.

## Operator work calendar — 4 December 2026

- Compare specialist and equipment windows across seven UTC dates in the live portal and the administrator preview.
- See proposed shifts alongside agreed shifts, open equipment outages and the free intervals between them. The calendar reads a single snapshot when the operator submits the form.

## Resident-approved moves across UTC dates — 4 December 2026

- Compare both dates on either daily statement before deciding. Each date holds its own specialist and machine slots until consent.
- Confirm hours and see earnings on the agreed work date. Preserve the original living allocation and a single treasury pay reserve.
- Try the next-day browser scenario with `python3 scripts/work_offer_demo.py --serve --next-day`.

## Equipment outages — 4 December 2026

- Record a machine inspection or failure against its declared working day. The operator receives affected assignment references and can inspect report and restoration history.
- Show the outage window beside the current or proposed shift. Block overlapping bookings and new acceptance until the machine returns to service. Preserve the worker's right to decide and the existing pay reserve.
- Align single-select, date, password and number fields with adjacent action buttons at a shared minimum height of 3 rem. Inset dropdown arrows and retain the author's updates to field shapes, focus, backgrounds and shadows.

## Resident-approved shift changes — 4 December 2026

- Compare a replacement shift with the current booking and choose a time and machine with a personal decision key. The treasury holds pay once throughout.
- Preserve proposed, accepted, declined and withdrawn generations across restart. Recording hours ends an unanswered proposal.
- Keep the portal emblem background and button hover styles selected by the author.

## Dated work shifts — 4 December 2026

- Book a specialist and optional individual machine in the same transaction as the offer budget. Detect overlapping shifts and preserve completed work in the calendar.
- Show provision, earnings and posted work pay together with a responsive work calendar and delivery panels in the resident statement.

## Work offers backed before acceptance — 4 December 2026

- Reserve the full quoted pay when publishing a dated offer. The resident can inspect the terms and accept or decline with a separate personal decision key.
- Pay confirmed hours from the original reserve and release the unused share at closure. The [interactive exercise](docs/development.md#funding-a-work-offer) follows the same browser forms and ledger routes as the service.

## Funded work payments — 4 December 2026

- Reserve existing treasury funds for a confirmed assignment revision and post its unpaid earnings to the resident in one balanced transaction. Daily statements show earned, paid and reserved amounts separately.
- An hours correction releases a superseded unpaid hold. A downward correction after payment flags the excess for review. Basic provision stays intact.

## Private daily statements — 4 December 2026

- Add separate resident and expiring representative access to daily statements. Show registered needs, posted allocations, confirmed work earnings and delivery evidence for the selected date.
- Record work hours at an agreed rate and preserve revision history. A corrected accrual leaves the resident’s basic provision and cash balance intact.

## Treasury interfaces and portable standing — 4 December 2026

- Residents and representatives can open their current membership record in the database-backed service. It shows the jurisdiction that has accepted responsibility and the revision of that assignment.
- The local administrator preview includes national demographic, production and service indicators alongside the circulation and household exercises. The sticky navigation opens from the right on small screens.
- Assisted enrollment, key replacement and jurisdiction handover are documented in the [development guide](docs/development.md#portable-resident-standing).

## National provision and grain settlement — 27 November 2026

- Reconcile 60 monthly rice and oats targets against regional population profiles and replay three harvest yields with dated reserves, equipment and treasury funding. Preserve the earlier national-only benchmark for comparison.
- Set the state-wide simulation as the implementation priority and retain the local evaluation protocol as a component study.

## Fuel storage, generator renewal and freight payments — 21 November 2026

- Compare early generation with fuel storage and later commissioning. Publish
  physical balances, dated service payments, the first missed payment and the
  treasury transfers required to settle both schedules.

## Energy supply for freight — 21 November 2026

- Supply the six-year grain transport and wrapping timetable from finite fuel.
  Compare the latest feasible start, a generator outage, a delay and energy
  storage losses with and without additional production.

## Grain return freight — 20 November 2026

- Couple collection to arriving grain trucks and carry used wrapping to the sorter.
  Compare route compatibility, a missed collection month and the resulting dated
  energy requirement.

## Packaging stock and collection after 2031 — 20 November 2026

- Carry the three grain cases into a common packaging balance through 2037.
  Quantify reserve depletion, material yield, collection deadlines and the effect
  of a smaller collection route under the actual factory retirement dates.

## Grain deliveries, asset replacement and treasury circulation — 20 November 2026

- Schedule construction against dated capacity and storage requirements across six grain seasons. Replay the same physical schedule and account balances through the first blocked payment and a funded continuation.
- Preserve both failure cases. Delaying one generator or warehouse module by one month misses a physical deadline. The original cash distribution misses a payment in March 2030.

## Food production routes and local water — 19 November 2026

- Compare greenhouse, freshwater recirculation, treated water reuse, flow-through fish farming and coastal shellfish supply over 60 months. Model well and basin limits, backup power and advance orders through seasonal closures.
- Carry finite packaging inputs through six crop seasons and identify dated equipment and grain-storage shortfalls.

## Five-year field rotation — 19 November 2026

- Replay grain demand across six sowings with phased fixed fields, monthly irrigation, seed and dated delivery. Compare three yields and quantify the gap at original capacity.

## January provision from the preceding harvest — 19 November 2026

- Verify sowing, preservation, transport and January receipts against central population demand for two food components; replay the revised monetary schedule with its existing opening balances.

## Population demand and supply deadlines — 19 November 2026

- Quantify additional physical arrivals under fixed production and check for deadlines that remain impossible under any admissible production timing. Compare 18 commodity and demand combinations over the five-year plan.

## Reviewed treasury funding — 19 November 2026

- Persist operator-reviewed allocations in coupled versions, recheck both heads before approval and retain the exact funded history through retry and recovery.

## Sixth-year harvest and renewal — 19 November 2026

- Verify annual food flows, terminal reserves, capital replacement and explicit treasury funding across 72 months. Compare two packaging policies and bound their remaining physical capacity.

## Cross-boundary production — 19 November 2026

- Verify three additional months of food provision and replay the revised payments from carried balances with eight explicit treasury transfers.

## Repeated-cycle continuity — 18 November 2026

- Carry stocks, original asset ages and monetary balances across repeated cycles; never restore initial endowments at a boundary.
- Re-derive monetary evidence, record explicit treasury-funded renewal and reject unfunded continuation without issuance.
- Retain full-graph energy startup failure and partial-share treasury depletion as counterexamples.
- Add seven independent/adversarial tests and recurrence results to the existing extended fixture; no runtime policy, migration or dependency change.

## Incident-bound emergency reserves — 18 November 2026

- Add bounded immutable reserve-release records with exact per-pool/period draws and full-floor recovery deadlines.
- Authenticate new releases against current open incidents at both proposal and approval; serialize withdrawal races.
- Preserve service needs, fixed original floors, commitments and monetary policy; reject real shortages and chained-deadline evasion.
- Extend the maintained report to schema 6 with eight draw cells, four recovery checks and unchanged 400-event circulation.
- Add arithmetic, history, cross-model, retry/concurrency and HTTP restore coverage without a schema or dependency change.
- Explain the book’s conceptual role and the independently reproducible criteria for evaluating the model.

## Joint service repair and protected reserves — 13 November 2026

- Coordinate up to four unstarted batches using original quantities and simultaneous stock/activity deltas.
- Bound search windows and evaluated schedules; distinguish exhaustive failure from budget exhaustion.
- Enforce attributed per-pool staff/equipment reserve floors in physical evidence and reviewed history.
- Extend the existing service report to schema 5 with two-region recovery, 240 reserve balances and unchanged-measure circulation.
- Verify shared-pool competition, overlapping source/target moves, malformed windows, reserve tampering, concurrent approval and populated restart/restore.
- Preserve all previous report sections, dependencies, migrations and operator/monetary authority.

## Incident combinations and corrections — 13 November 2026

- Add migration 0017 and operator commands for exact multi-source combinations, replacement and withdrawal.
- Retain original declarations and reviewed plan links; reject conflicting cells, mixed scopes/generations, cycles and partial or late unions.
- Extend the service report to schema 4 with nine failed repair dates and an explicit future care-capacity gap.
- Exercise concurrent commands, role boundaries, idempotency and populated lineage restoration; no dependency or monetary-authority changes.

## Durable service incidents and circulation — 12 November 2026

- Add migration 0016 and bounded operator API for append-only incident declarations, including unrepairable outages.
- Link only matching current approved physical and fully settled monetary scenarios; retain open and plan-linked states without claiming observed recovery.
- Revalidate accepted physical revision history correctly during coupled calculation; derive service-repair payments under one fixed opening policy.
- Exercise adversarial declarations, concurrent retries, stale/failed/unmatched plan links, SQL immutability, role limits and populated journal restoration.
- Extend the existing service report to schema 3 without changing dependencies, live balances or issuance authority.

## Controlled service feedback — 12 November 2026

- Permit exact, append-only future availability revisions while freezing past availability, needs, norms and pool identity.
- Add bounded offline deferral of one unstarted development batch, with independent physical and service validation for every candidate.
- Extend the existing service report with temporary-absence recovery, preserved commitments and unrecoverable failure.
- Test exact stock deltas, ten availability levels, history forgery, retries, competing reviews and restoration of pending repairs.
- Keep operator review and monetary authority unchanged; no dependency or migration changes.

## Care and education capabilities — 12 November 2026

- Bind non-storable services to regional workforce, rooms, equipment and ongoing development/training loads.
- Reconcile operating inputs with physical balances; reject regional gaps, retired capacity and double booking.
- Add a reproducible 60-month service graph and a workforce-outage counterexample.
- Preserve reviewed service assumptions and evidence through PostgreSQL history, restarts and logical restoration.
- Extend adversarial arithmetic tests and byte-for-byte report reproduction without migration or dependency changes.

## Regional and life-stage needs — 12 November 2026

- Added disjoint person-day profiles, full norm inheritance/replacement, joint pregnancy/support states and regional demand totals.
- Reconciled local provision to physical deliveries and blocked approvals hiding regional shortages behind national totals.
- Preserved input provenance and unknown norms; centralized input assumptions and removed repeated qualifiers from the overview.
- Added reproducible profile calculations, adversarial matrix/rounding tests and runtime history/recovery checks.

## Unreleased

- Add a bounded Rust population registry with explicit provenance, units, rational intervals, source-attribution mode and unknown coefficients.
- Project monthly age cohorts, births, deaths and migration with exact conservation, Gregorian month lengths, carried mortality fractions and deterministic apportionment; retain the oldest open age bin.
- Derive profile-specific needs before aggregation and preserve missing evidence. Bind selected needs to reviewed physical plans without changing entitlement or monetary authority.
- Publish three illustrative 100-million-person variants, a full-needs upstream rejection and a separately accepted finite-stock runtime fixture. Source attribution is not empirical verification.
- Freeze population assumptions across model history and extend regression, PostgreSQL, byte-reproduction and restart/restore checks; no migration or dependency changes.

- Join a reproducible 60-month, 31-resource, 44-process upstream scenario to exact circulation, packaging recovery and original food-age verification.
- Derive food identities from checked crop/processing routes; freeze those assumptions across history and reject expiry resets, unmapped inputs and incompatible units.
- Preserve old checkpoint serialization when optional food evidence is absent; add pure offline previews without changing runtime approval authority or migrations.
- Publish exact minimum opening measure and explicit non-repeatability/surplus-disposal findings; no hidden issuance or claim of an efficient national plan.
- Extend PostgreSQL, restart/restore and reproducibility checks to the integrated scenario and its pending continuation.

- Add migration 0015 for immutable circulation policies, physical-generation references, derived payment drafts and separately reviewed outcomes.
- Reconcile every valued input, final provision and completed capital quantity; retain internal uses without fictitious transfers. Derive common circulation only after the associated goods payment settles.
- Check exact opening-measure bounds, per-period conservation and independent money replay; expose accounting failures without issuing measure or altering physical needs.
- Reject stale physical/dated heads, rewritten committed payment prefixes, injected schedules and non-operator decisions; preserve idempotency and atomic rollback.
- Extend logical backup/restore and process restart coverage to pending coupled scenarios and continued approval against updated physical anchors.

- Add migration 0014 and operator-reviewed full physical model/plan versions, with exact canonical checkpoints and preserved rolling commitments/cohort ages.
- Check matrix feasibility, independent physical replay and constituent conservation; pin optional dated versions and reject stale or inconsistent boundary stocks.
- Bound model request size and CPU admission; keep ordinary route limits and AI permissions unchanged.
- Extend restart/backup restoration to pending physical plans and continuation with original asset lifetimes; provide the physical foundation for separately reviewed monetary association.


- Add migration 0013 for immutable dated scenario definitions, candidate commands/checkpoints and reviewed outcomes.
- Add bounded operator-only scenario routes, trusted current generations, command replay before acceptance and stale/concurrent approval protection.
- Exercise atomic retries/rollback, raw-import rejection, immutable history, checkpoint limits and real restart/restore under runtime privileges; retain separate review across restored XID collisions and SAVEPOINT use.
- Keep research-state approval separate from real inventory, accounting and AI execution authority; dated persistence forms the first part of the physical scenario foundation.

- Add versioned, origin-preserving dated state with explicit pending harvest, movements and expiry/loss counters; reject stale or altered imports against a trusted reference.
- Verify all 60 upstream food checkpoints and retain all preceding report sections in schema 16.
- Add independent 192-schedule expiry checks and atomic failure/import tests.
- Reconcile completion scope with code and define six remaining demonstrator packages with conditional engineering-effort estimates.


- Preserve verified capital/seasonal prefixes on an absolute rolling timeline, including pending starts and original asset expiry.
- Validate declared constituent conservation across recipes, stocks, explicit residue/waste and work in progress.
- Add eight upstream continuation checkpoints and five typed material candidates to maintained report schema 15; preserve prior sections.
- Cover history rewrites, horizon extension, 160 independent mass-in-flight schedules and recovery energy/capacity failures.


- Add finite-life capital cohorts and shared constructed storage to the seasonal matrix and independent replay.
- Close selected upstream energy/material/kit/training supplies through finite-deposit production and replacement construction (schema 14).
- Retain ten fixed-candidate comparisons, demand-matched generation, deposit/capacity/storage gaps and all previous report sections.
- Add exhaustive cohort, retirement forgery, overflow and resource-balance tests. Runtime authority and dependencies remain unchanged.

- Couple seasonal grain/feed with processing, transport, shared installed/qualified capacity and dated inventory in schema 13.
- Compare manual, slow/reference/rapid automation and common control outage with unchanged provision; expose six resource/fallback counterexamples and shelf-life sensitivity.
- Add capability composition/replay, deployment delays, explicit energy/upkeep tradeoffs and regression tests. No runtime, monetary authority, dependency or migration changes.

- Add a 60-month seasonal cereal/feed subchain with shared land, seed inputs, crop calendars, stage irrigation, full needs and next-cycle stock floors (report schema 12).
- Check six harvest/replenishment/capacity candidates with exact matrices and independent chronological replay; preserve historical report sections.
- Add source-pinned USDA rice-preparation estimates and sequential retention bounds; unknown storage remains unknown.
- Add exhaustive/negative seasonal tests, source provenance and formulas. No live authority, endpoint or migration changes.

- Add exact nutrient-profile constraints, missing-data/retention gates and independent linear-matrix compilation.
- Add pinned USDA composition inputs, illustrative EFSA adult profiles, 24 candidate-menu checks and 100-million preparation/delivery scenarios in report schema 11.
- Derive agricultural ingredient/gross-output and upstream resource requirements from orders; preserve home cooking, independent delivery choice and explicit incomplete supply chains.
- Add adversarial nutrition/order tests and include them in mandatory CI. No runtime, ledger authority or migration changes.

- Split generator maintenance into two separately constrained workdays in the full offline graph; paused second-phase work remains auditable work in progress.
- Add five five-year correlated staffing/supply scenarios, three front-loaded counterfactuals, independent queue checks and a 729-pattern individual-generator oracle; retain shortages and fixed-schedule monetary limits.
- Update the maintained report to schema 10 (22 dimensions, 21 processes); no runtime authority or migration change.

- Make preserved sealed products the target food inventory; retain historical fresh-food cases for comparison.
- Add constructed grain/product stores, packaging-material and processing-energy consumption, future-valid stock positions and restart-aware reserve targets.
- Extend the maintained report to schema 9 with nine upstream-reserve comparisons, eleven preserved-food paths and a nominal-reserve counterexample; include source qualifications and a food-profile specification gate.
- Add tests of future stock positions, long package deadlines, expiry overflow and complete process traversal; keep live authority unchanged.


- Integrate dated food, transport damage and service of constructed generators into the full 19-resource/18-process graph and reconstructed monetary schedules.
- Compare a three-demand-day meal target with the retained static-buffer counterexample, common funding across seven five-year paths and equal-observation prefixes.
- Add an exact age-qualified FEFO primitive with independent unit-oracle/overflow tests and six graph-lifecycle tests, including fabricated service/food arrival rejection.

- Add exact offline dated-lot transitions with immutable expiry, FEFO, partial transport loss, late-arrival expiry and duplicate/invalid-command rejection.
- Add standby maintenance requiring finite spares and shared labour, including paused work and correlated external outages.
- Extend the maintained coupled report to schema 7 with 32 separate five-year lifecycle runs (58,400 periods), 28 causal-prefix checks and seven additional independent/negative tests; retain explicit integration boundaries and deficits.

- Add exact constructed-storage constraints and minimal reserve sizing with rounded physical losses and protected restart stock.
- Evaluate 35 coupled reserve/recovery traces with constructed generators, finite fuel, causal refill and complete physical/cash checks; preserve preconstruction and overlong-failure deficits.
- Prevent reserve overfilling before storage completion and prioritize current provision; retain the rejected overfilling policy as an executable counterexample.


- Evaluate eight precommitted reserve/equipment/training feedback policies over six disruption paths with identical initial physical resources and terminal reserve floors.
- Publish exact common funding, capital/provision trade-offs, a sparse dual energy-outage certificate and negative premise checks; attain the fixed model's minimax coverage bound without claiming full provision.
- Run coupled report regeneration in release mode to keep the expanded exact verification tractable; no live execution or monetary authority added.


- Add exact common opening balances for bounded scenario families with attaining-prefix witnesses and independent exhaustive tests.
- Replay six coupled scenarios with identical opening money and physical assets, including overlapping energy/transport/capacity stress and delayed recovery; retain physical shortages separately.
- Preserve the author's latest palette (`#ff0815`, `#cd0011`) in the animated source and regenerated PNG/ICO/static SVG assets.

- Preserve the author-adjusted red palette (`#ff1520`, `#bb0010`, base `#ff000d`) and regenerate the woven PNG/ICO and static SVG derivatives.
- Consolidate the current implementation order: common scenario funding/reserves, joint planning, lifecycle losses, calibrated cohorts, reviewed runtime integration and participant safeguards.

- Add causal delayed-output commitments with idempotent retries, overflow atomicity and independent commitment-list tests.
- Compare fixed and slower reserve transport routes under 30/90-period closures; verify equal decision prefixes before future conditions diverge.
- Scope the fixed-route shortage certificate explicitly; retain residual physical shortages and retrospective cash-bound limitations.
- Rename the canonical brand asset to `qazna.svg`; use bright central and dark outer channels, opposite animation directions and matching favicon derivatives; add alternating woven depth to PNG/ICO variants while preserving the accepted animated SVG.

- Add exact integer plan trimming with fixed deliveries, terminal reserves, cached shared-capability guards and independently verified passes.
- Compare five paired five-year physical/cash traces; rebuild payment links and opening funds after reducing excess production.
- Test against exhaustive coordinate replay and a counterexample to global-optimum claims; document synthetic units and calibration requirements.
- Couple finite raw materials, energy, equipment, logistics, construction and training through shared-capability constraints and explicit withdrawals.
- Verify complete, unique physical-payment links; reject double billing, premature capital payments and forged quantities/amounts.
- Add five exact 1,825-period coupled scenarios and a certified transport-shortage bound, retaining synthetic assumptions and discarded quantities.
- Add the author-provided pulsating shanyrak in red, central brand/favicon assets, reproducible standard-library raster derivatives and centered README stack badges from locked metadata.

- Add exact ordered-schedule liquidity checks, blocked-edge traces and a shared-entitlement circulation candidate with one treasury and zero daily resident closing balances.
- Verify 1,825-period circulation under fixed needs, settlement delay, quantity growth and regional/link disruption; retain limits on ownership assumptions and physical completeness.
- Extend the strict-evidence HTTP exercise with declared intermediate payments, common entitlements and restart during a partly completed cycle; regenerate maintained circulation calculations in CI.

- Add exact rational primal/dual and Farkas certificate checks, a sparse delayed-production horizon matrix, and fixed-schedule circulation liquidity bounds in Rust.
- Compare Hamilton quota and supply-monotone Jefferson allocation against exhaustive references; retain explicit counterexamples to their respective guarantees.
- Verify four synthetic 1,825-period resource scenarios and expose proven infeasibility under a long production outage.
- Add a strict-evidence multi-period HTTP drill with production, idempotent/concurrent retries, API restarts and independently reconciled finite treasury depletion; keep real-world policy authority unchanged.
- Prioritize independent computational completion before external outreach; publish reproducible results and outstanding readiness boundaries.

- Assess Kazakhstan research-pilot routes for Anthropic, Microsoft, Google, OpenAI, Meta and infrastructure programmes; record current intake constraints and a separately costed, illustrative six-month study with cash/in-kind boundaries.

- Add an offline Rust exact integer-optimization reference and editable AI/non-AI budget study, including staffing, storage retention, model review and technology sensitivity.
- Verify that recalculation and operator application complete without an AI review; add exhaustive small-space optimizer and independent cost-unit checks to the main verification harness.
- Prepare an English research brief and unsent inquiry for institutional AI-economy partners; distinguish present evidence, eligibility and pending work.

- Map Anthropic, OpenAI, Google and Microsoft economic research to testable Qazna contributions, an independent measurement protocol and Rust work packages; record closed/current calls and eligibility limits.
- Review architecture, all current test groups, legacy Qazna/Orda mechanisms, dependency advisories and international research fit.
- Add isolated curated mutation checks; identify an untested HTTP body boundary and cover rejection, exact-limit acceptance and idempotent retry.
- Check 512 seeded transfer requests against an independent integer reference model, including full account balances and journal counts.
- Refuse optimized Python in the main verification harness so scenario assertions cannot silently disappear.
- Record the Rust-only adoption rule for earlier runtime mechanisms; retain the existing calculation/authority separation.

## 0.11.0 — 4 November 2026

- Add append-only administrator principal revocation, serialized statement checks and scoped evidence reads.
- Add a non-owner runtime privilege template and actual HTTP checks under that role.
- Rehearse logical restoration of every public table; preserve evidence and immutable history.
- Move the transaction-dependent journal check to an insertion trigger so historical dumps restore correctly.
- Rebuild embedded migrations when migration files are added.
- Define a voluntary shadow food pilot and exercise finite treasury-funded basic provision without issuance.

## 0.10.0 — 4 November 2026

- Fix the synthetic exercise recovery deadline: allow lease expiry plus recalculation and queue draining, and include queue state on timeout.

- Add immutable principals and evidence statements, separately authenticated attestations and explicit permanent enforcement activation.
- Require two independent inspector accounts for lot use, including production inputs and newly produced output; reject self-attestation and incorrect quantities.
- Require actual custodian and recipient confirmation before operator settlement; preserve disputes and quarantine remaining stock.
- Enforce physical gates in PostgreSQL as well as the API, and report disabled enforcement and disputes in telemetry.
- Add five PostgreSQL scenarios and a strict evidence HTTP exercise; keep historical research mode explicit.
- Explain the relationship to the book and link the Russian HTML/PDF reading editions.

## 0.9.0 — 3 November 2026

- Reconcile active need-linked production commitments before proposing new cycles, without counting forecasts as receipt.
- Add migration 0009 and planner v2; retain historical proposals and require fresh review of pending v1 plans.
- Separate operator, aggregate observer and AI reviewer credentials; remove operator-token use from the review adapter.
- Add consistent invariant, dimensional needs and coordination queue telemetry with explicit physical evidence limitations.
- Add lightweight synthetic actors, concurrent abuse attempts, production loss and worker outage/recovery exercises, JSONL audit records and a live/offline HTML report.
- Document an organism responsibility audit, including the demonstrated gap between trusted declarations and physical truth.
- Extend required checks to 81 PostgreSQL cases, 11 offline AI tests and two accelerated HTTP exercise seeds.

## 0.8.0 — 2 November 2026

- Add transactional command events, immutable monitor scopes, durable calculation jobs and background/one-shot worker commands.
- Recover expired leases, bound retries and reject late results from stopped or superseded workers.
- Save exact planning results and pending drafts atomically; reuse unchanged proposals without automatic application.
- Add a ChatGPT-authenticated, one-shot Codex adapter for explicit synthetic tests, with no paid-API fallback or Qazna execution tools.
- Validate structured AI evidence against saved quantities and subjects independently in Rust; reject unsupported evidence and approval bypasses.
- Document the organism-inspired coordination layers, implemented security controls and unresolved deployment/model risks.
- Add ten PostgreSQL scenarios, ten offline Python adversarial tests and queued-work/review HTTP checks across restarts.

## 0.7.0 — 2 November 2026

- Persist server-generated planning drafts with immutable requests, proposals and explicit applied/discarded decisions.
- Revalidate reviewed results under ordered locks and apply all selected stock/production holds in one transaction.
- Keep accounting shortages, changed observations and absent actions distinct; failed applications leave the draft and key available for recovery.
- Preserve action links for later receipt, cancellation and production completion without counting forecasts as delivery.
- Add migration 0007 with complete-action and same-transaction attribution constraints; keep released migrations unchanged.
- Add thirteen PostgreSQL scenarios for concurrency, staleness, rollback, attribution, shared resources and upgrade from 0.6.
- Exercise draft persistence and atomic application through the HTTP binary across three restarts.

## 0.6.0 — 2 November 2026

- Add immutable needs norm revisions and atomic application with an auditable source link.
- Select read-only provisioning proposals from uncovered needs, listed stock and process candidates.
- Share simulated input/capacity budgets across needs; report residual quantities, forecast surplus and separate accounting gaps.
- Preserve caller-defined priority order without introducing a hidden allocation policy or treating expected output as stock.
- Add ten PostgreSQL scenarios, an upgrade from 0.5 and HTTP checks for norm persistence and advisory selection.
- Connect the active workspace to local Git history with a project-scoped sparse checkout and document the IDE/commit workflow.
- Add a scoped parent-manifest update script for local commits.

## 0.5.0 — 2 November 2026

- Complete a committed production plan atomically: consume reserved inputs and capacity, record losses and create usable output.
- Record zero-output cycles without creating empty stock; require an explicit basis for output shortfall.
- Trace output lots to immutable completion reports, recipes and input lots.
- Protect completion/cancellation races, repeated confirmations and rollback after partial writes.
- Upgrade active 0.4 plans while preserving previous migration files.
- Add nine PostgreSQL scenarios and extend HTTP verification across two process restarts.
- Translate all maintained Qazna documentation and contributor materials into English; establish English as the project contribution language.

## 0.4.0 — 2 November 2026

- Declare shared capacity per unit and period, with immutable recipes, inputs and expected outputs.
- Assess feasibility using consistent snapshots, exact shortage quantities and whole-batch limits.
- Reserve capacity and all input lots atomically; cancel to release both.
- Share stock between production and resident provisioning, including plans for different dates.
- Persist blocked observations and idempotent responses without money postings or future stock creation.
- Add an upgrade from 0.3, ten PostgreSQL scenarios and persistent production-plan HTTP checks.

## 0.3.0 — 2 November 2026

- Register needs independently of accounting balances and stock.
- Add provisioning unit hierarchies and provider account assignments.
- Reserve against needs while preserving blockage reasons and availability snapshots.
- Separate received, reserved, uncovered and unmet quantities.
- Aggregate unit/subtree coverage without mixing physical dimensions.
- Keep legacy reservations operational without retrospective attribution to needs.
- Extend concurrency, rollback, migration and restart verification.

## 0.2.0 — 2 November 2026

- Add allocations unique by resident, day and category with a required basis.
- Add resource lots with normative accounting measures and atomic stock/funds reservations.
- Confirm receipt or cancel, with repeat-processing and concurrency protection.
- Introduce a global command idempotency registry while preserving 0.1 transfer receipts.
- Upgrade the ledger without rewriting its history.
- Establish needs, provisioning and feedback as organism-inspired architectural principles.
- Prepare Tartarus publication, project licensing and automated checks.

## 0.1.0 — 2 November 2026

- Introduce the Rust core with Axum, SQLx and PostgreSQL.
- Implement double-entry history, exact amounts, atomic transfers and a local operator API.
- Verify concurrency, idempotency and persistence after restart.
