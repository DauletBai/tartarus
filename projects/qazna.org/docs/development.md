# Developing and verifying Qazna

The [geography study](geographic-baseline.md#reproduce-and-extend) has an offline Rust replay and a separate source refresh. The full check runner tests territorial totals, harvest rounding, missing observations and stock continuity in both grain accounts. It also replays the bilateral shipment with duplicated, conflicting, early and oversized receipts, insufficient capacity and a missing approval. It compares the regenerated report byte for byte. It also checks competition for shared terminal capacity, regional food totals, partial crop observations, seasonal water and the stored land-allocation certificate. The verifier checks the regional food-grain floor separately from feed. The Kazakhstan calendar tests the minimum opening stock to the kilogram and records the first day of unmet need. Run `python3 scripts/grain_calendar.py --write` to rebuild its report after changing inputs. Re-solving with SciPy is optional. [World food reproduction](world-food.md#reproduction)

The working directory inside Tartarus is `projects/qazna.org/`. Maintain project files in English. Runtime names and descriptions may still contain supported Unicode; this is not an English-only user-data policy.

For the [Kazaly district calculation](world-food.md#what-reached-kazaly-district), run `python3 scripts/district_flour.py` to verify the published result. Run `python3 scripts/district_flour.py --input PATH` to evaluate a completed worksheet. The fixture and `complete_case()` in `scripts/test_district_flour.py` give the fields and units. Use unique source-qualified document IDs. This version models one milling batch per elevator dispatch and allows multiple releases per batch and multiple receipts per release. Give calendar dates in ISO format and masses in integer kilograms. List zero orders explicitly for days with no orders. Leave missing evidence empty or null. The example assumes opening stock is available and daily orders are served from the same channel with unused stock carried forward and missed demand recorded. Other withdrawals, mixed milling lots and disputed documents require reconciliation before using the result.

## Automated checks

Requirements: Rust with rustfmt and Clippy, Python 3.11+ and PostgreSQL 16+ binaries. No Python packages are required for the check runner. Fetch Rust dependencies once:

```sh
cd projects/qazna.org
cargo fetch --locked
PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py
```

The script checks formatting, dependency license inventory, Clippy with warnings denied, unit tests, integration tests and the real HTTP binary across restarts. PostgreSQL runs in a temporary cluster with a private Unix socket and no TCP listener. It is stopped and deleted afterward. Existing user databases are never used.

Ordinary `cargo test` does not run the ignored PostgreSQL tests. The full script invokes them with `--ignored --test-threads=4`. A manual run must set `QAZNA_TEST_DATABASE_URL` to a disposable database in which tests may create schemas. Scenarios run four at a time; requests inside concurrency tests remain concurrent.

Verified on 3 November 2026 with Rust 1.97.0 and PostgreSQL 16.10: 3 Rust unit tests, 11 offline Python safety tests and 81 PostgreSQL integration tests. Coverage includes allocation/reservation races, rollback injection, upgrades from 0.1/0.2/0.3/0.4/0.5/0.6/0.7, needs independent of balances, hierarchy scope, durable shortages, shared production capacity, cross-period stock races, exact overflow assessment, production completion, losses, terminal races, provenance chains, immutable norm revisions and proposals with shared resource/capacity budgets, immutable drafts, stale-plan rejection, complete batch rollback and competing draft/direct actions, transactional event delivery, lease fencing, stopped workers and independent AI evidence validation. The HTTP smoke scenario checks persistent holds, cancellation, completion and provenance draft application and queued coordination across three restarts. At that milestone, backup restoration was still pending; see the current verification record below.

The national grain check regenerates the historical benchmark and the profile-based candidate and compares both with their published files. The [calculation notes and reproduction command](organism.md#national-grain-reconciliation) identify the common demographic baseline. The same executable checks that all three yield cases produce identical hub withdrawals before running regional deliveries. The field-rotation example test covers route-specific trip rounding, late recovery and an outage in the final month.

## Manual startup

Create a separate `qazna_demo` database and configure its connection URL. Migrations are a separate command; the server does not automatically migrate on every start.

```sh
export DATABASE_URL='postgresql://USER:PASSWORD@127.0.0.1:5432/qazna_demo'
cargo run --locked -- migrate
psql "$DATABASE_URL" -v ON_ERROR_STOP=1 -f fixtures/demo.sql
export QAZNA_OPERATOR_TOKEN="$(python3 -c 'import secrets; print(secrets.token_hex(32))')"
cargo run --locked -- serve
```

Replace the URL placeholders with credentials for your separate demo database. The default binding is `127.0.0.1:8080`; `QAZNA_BIND` can select another loopback address. The client shell needs the token; never commit it.

The fixture only runs in an empty database whose name ends in `_demo`. It creates technical issuer account `...0001` with balance -1000, treasury `...0002` with 1000 and resident `...0003` with zero. This is synthetic initial state, not an issuance operation based on verified growth.

## Core HTTP routes

| Method and path | Purpose |
| --- | --- |
| `GET /health/live` | Process liveness |
| `GET /health/ready` | Database and current coordination schema availability |
| `POST /v1/accounts` | Create an empty treasury, resident or producer account with an explicit UUID |
| `GET /v1/accounts/{id}` | Read type, balance and holds |
| `POST /v1/transfers` | Transfer with required Idempotency-Key |

All `/v1/*` routes require `Authorization: Bearer ...`. This is local operator access, not user-specific authorization. Treasury and issuer are singletons; the API cannot create or transfer with an issuer account.

```sh
curl --fail-with-body http://127.0.0.1:8080/v1/transfers \
  -H "Authorization: Bearer $QAZNA_OPERATOR_TOKEN" \
  -H 'Content-Type: application/json' \
  -H 'Idempotency-Key: example-payment-1' \
  -d '{"from":"00000000-0000-0000-0000-000000000002","to":"00000000-0000-0000-0000-000000000003","amount":"100"}'
```

The treasury then holds 900 and the resident 100. Identical retries return the same transaction_id without a second debit, including after restart. Amount `"101"` with the same key returns 409. Insufficient available funds also return 409 (`insufficient_funds`); unavailable storage returns 503. Command keys are global to the ledger.

Local commits and IDE tracking are described in the [Git workflow](git-workflow.md).

Further contracts: [provisioning](provisioning.md), [needs](needs.md), [production planning](production.md), [completion and provenance](completion.md), [norms and advisory planning](norms-and-planning.md), [reviewed drafts and application](drafts.md), [coordination and AI tests](coordination.md). A lightweight live/offline exercise report is available; a product web UI, public issuance API and optimizer integration remain future work. See [architecture](architecture.md) for deployment boundaries.

## Optional model tests and local disk use

`scripts/test_ai_review.py` is offline and runs in CI. Live subscription tests are separate opt-in invocations of `scripts/ai_review.py`; credentials and outputs stay outside version control. The HTTP smoke scenario exports a synthetic calculation to ignored `target/last-smoke-calculation.json` for such a test.

When disk space is constrained, remove only regenerable project build caches and run checks with `CARGO_INCREMENTAL=0`. The growing PostgreSQL suite creates isolated schemas in its disposable cluster; it needs sufficient free disk space and reports storage errors instead of silently skipping scenarios.

## Operational exercises

The required check runner also executes two accelerated synthetic actor scenarios (seeds 7 and 19). For a wall-clock run, dashboard and persistent local report, follow [synthetic exercises](exercises.md). The observer/reviewer credentials and aggregate status contract are described in [coordination](coordination.md).

The final exercise drain allows 90 seconds: a terminated worker may leave a valid 30-second lease, followed by recalculation and queued work. A timeout reports the last queue snapshot. This does not shorten production leases or relax the zero-pending/queued/running/failed completion requirements.

Version 0.10 adds the [attestation protocol](evidence.md) and a real HTTP strict-evidence exercise to the required check runner. The v0.9 counts above describe the prior milestone.

## Verification record — 7 November 2026, physical coupling

The full disposable-PostgreSQL check passed: 3 Rust library tests, 28 mathematical
tests, 4 no-AI example tests, 11 Python advisory-safety tests and 91 PostgreSQL
integration tests. The runner also regenerated the horizon, circulation and coupled
reports byte-for-byte; exercised HTTP restart/provenance, strict attestations,
restricted runtime privileges and backup restoration of 36 tables; and completed
the 60-period shortage and 35-period closed-circulation trials plus actor seeds
7 and 19. Known physical-evidence gaps in actor trials remain documented.

A final reporting-only addition exposes discarded quantities; the coupled report
was regenerated and compared again, and Clippy passed for all targets. These
synthetic checks establish the stated program invariants, not observed national
productivity, long-term economic stability or readiness for public deployment.

## Verification record — 7 November 2026, exact plan improvement

The mathematical target now has **34 passing tests**, including six trimming
checks: fixed deliveries and indivisible batches; delayed shared capabilities and
retirement; refreshed cached capacity after downstream work reduction; terminal
reserves and malformed requests; 32 exhaustive-oracle scenarios with recycling and
overflow; and a counterexample separating coordinate irreducibility from global
optimality. The added cache-regression test and all-target Clippy were rerun after
the full check had begun; no production code changed during that addition.

The full disposable-PostgreSQL runner passed. It regenerated all three maintained
research reports byte-for-byte, including the five paired 1,825-period comparisons;
passed 91 PostgreSQL tests, HTTP restart/provenance, both strict-evidence checks,
runtime privileges and backup restoration of 36 tables. Its 60-period shortage
trial made 4,548 HTTP requests with one restart; the 35-period closed trial made
3,901 with two restarts. Both passed; actor seeds 7/19 completed with their existing
physical-evidence limitation still reported. No model calls or real participants
were used. The original seed scenario values were also checked unchanged after
refactoring payment generation, and the documentation's 20 physical table values
were compared to the generated report.

## Verification record — 7 November 2026, causal reserve routing

The mathematical target has **38 passing tests**. Four new pipeline checks cover
merged delayed arrivals and exactly-once release; changed and historical retries;
multiplication/addition/date overflow with unchanged state; and 24 independently
replayed commitment-list scenarios, each running 90 periods with changing route
starts and lead times. All-target Clippy passed. The 10 previous physical/cash
outcome sets remain unchanged: deliveries, shortages, disposal, annual stocks,
original process starts and opening measure. Matrix dimensions and zero activity
slots expand for the two reserve routes.

The maintained schema-3 report includes four recovery comparisons and executable
prefix-equality assertions before different future conditions are observed. The
full stock/capacity replay and exact payment verifier cover each new trace. A
fixed-route Farkas bound is now explicitly labelled with the no-reserve-dispatch
condition; it is not misapplied to the expanded routing policy.

The renamed two-tone SVG and generated favicons were visually inspected in Chrome
on light/dark backgrounds, with animated flow and 16/32/64-pixel icon previews.

The full disposable-PostgreSQL runner passed: 38 mathematical, 91 PostgreSQL,
3 library, 4 no-AI example and 11 advisory-safety tests; exact regeneration of all
maintained research reports; HTTP restart/provenance; strict evidence at both
privilege levels; and backup/restore of 36 tables. The 60-period shortfall exercise
passed 4,548 HTTP requests with one restart; the 35-period closed exercise passed
3,901 with two restarts. Actor seeds 7 and 19 completed, with their existing
physical-evidence gap still explicit. No real participants or model calls were used.


## Verification record — 7 November 2026, common scenario opening

The mathematical target has **42 passing tests**. Four added checks cover a
counterexample to taking only the largest scenario total; exhaustive opening-vector
enumeration for 16 small three-scenario families with an independent transfer
simulator, prefix witnesses and scenario-order invariance; malformed families and
large exact integer results; and failure of the funding guarantee when a scheduled
payment edge is unavailable. All-target Clippy passed.

The schema-4 study supplies one opening vector to six scenario replays with an
identical initial physical/recipe/norm basis. Each positive opening coordinate is
reduced by one to exercise its attaining witness. Three added power/compound traces
pass the independent physical and payment checks; future-observation physical
prefix comparisons extend to the compound recovery dates. Every previously
published case, improved case, comparison and recovery result is unchanged.

The author's updated red values (`#ff0815`, `#cd0011`) were retained exactly;
PNG/ICO/static SVG assets were regenerated and the woven 512-pixel result visually
inspected. The base remains `#ff000d` at 30% opacity. SVG palette matching and PNG
chunk checks passed; no animation geometry or timing was changed.

The required full disposable-PostgreSQL runner passed: 42 mathematical, 91 database,
3 library, 4 no-AI example and 11 advisory-safety tests; byte-for-byte regeneration
of all maintained calculation reports; HTTP restart/provenance, strict evidence
under both privilege configurations, and backup/restore of 36 tables. The 60-period
shortfall trial made 4,548 requests with one restart (55.255 seconds), and the
35-period closed trial made 3,901 with two restarts (46.151 seconds). Both passed.
Actor seeds 7/19 completed with their existing physical-evidence limitation still
reported. No real participants, real money or model calls were used.

## Joint policy verification — 7 November 2026

The schema-5 coupled report evaluates eight precommitted feedback policies over
six 1,825-period paths. Each of the 48 cases undergoes exact matrix feasibility,
independent stock/capability replay, complete physical-payment-link verification,
common-funding cash replay and terminal-floor checks. All 2,596,456 movements settle
with no later issuance; every resident daily provision flow retains its existing
zero-closing-balance rule. Forty equal-observation prefix comparisons pass.

For the combined 30-period power outage, the sparse dual certificate proves zero
housing-service delivery in periods 392–421. Deleting a required multiplier or
relaxing the energy-storage premise causes the exact-zero certificate check to
fail. The minimax coverage result attains this physical lower bound; monetary and
food-only optimality are not claimed. All previous numerical cases, trimmed cases,
comparisons, recovery and common-funding results were checked unchanged, apart
from the added certificate field.

The coupled regeneration step now uses `cargo run --locked --release --example
coupled_study`. This avoids the high debug-mode cost of the expanded exact report;
Rust assertions and certificate checks remain active. CI compares the entire
regenerated report byte for byte. No dependency, database migration, runtime API,
monetary authority or brand asset was changed by this stage.

The complete required runner passed: 42 mathematics, 91 PostgreSQL, 3 library,
4 no-AI example and 11 advisory-safety tests; Clippy/format/license checks; all
three maintained reports regenerated byte-identically; HTTP restart/provenance,
two strict-evidence privilege configurations and 36-table backup/restore. The
60-period shortfall trial passed 4,548 requests and one restart in 56.068 seconds;
the 35-period closed trial passed 3,901 requests and two restarts in 48.685 seconds.
Actor seeds 7/19 completed, retaining the documented physical-evidence limitation.
The disposable PostgreSQL cluster was stopped and removed by the runner. No real
participants, real money or AI-model calls were involved. The preceding GitHub
commit `60c05fa` also passed CI; this entry does not assume a result for a future run.


## Constructed reserve verification — 7 November 2026

Six new mathematical tests cover exhaustive physical storage allocations, delayed
storage completion, malformed/self-supporting/duplicate constraints, exact loss
bounds including maximum integers, rejected delivery of lost stock, and minimum
reserve sizing against exhaustive forward simulation. There are now 48 mathematical
tests. The state-dependent fuel-loss recurrence is also replayed independently of
the compiled matrix in every coupled trace.

Schema 6 adds 35 five-year reserve/recovery traces and 25 equal-observation prefix
checks. Acceptance assertions require ordinary provision, zero fuel overflow and
terminal floors for the four storage-aware designs; successful prepared 30-period/
repeated scenarios and the 60-period design's 60-period interruption; and visible
failure before construction or beyond endurance. The deliberately uncapped refill
variant must still fail normal provision and exhaust the finite fuel deposit.
All 1,862,357 scheduled movements in the new traces settle using five common opening
vectors, with no later issuance. This financial result includes scenarios retaining
physical shortages and is not a claim of universal provision.

Seventy-one historical report records were compared with the preceding commit:
original unmet quantities, waste, activity totals, terminal balances, provision/
capital measure, first-shortage periods and circulation outcomes are unchanged
when inactive extension columns are removed. Matrix dimensions necessarily grow
to include the constructed assets and their constraints. Existing reserve-free
optimality certificates also include the disabled backup-generator capacity rows.
The historical report files are updated in place; no parallel publication tree or
new dependency is introduced. The preceding commit `07ac64b` passed GitHub CI.

The final required full runner passed: 48 mathematics, 91 PostgreSQL, 3 library,
4 no-AI example and 11 advisory-safety tests; format/Clippy/license checks;
byte-identical regeneration of all three maintained reports; HTTP restart/
provenance; both strict-evidence privilege configurations; and 36-table backup/
restore. The 60-period shortfall exercise passed 4,548 requests and one restart in
55.766 seconds; the 35-period closed exercise passed 3,901 requests and two restarts
in 46.767 seconds. Actor seeds 7/19 completed with the existing physical-evidence
limitation still reported. The runner stopped and removed its disposable cluster;
no real participants, real money, existing databases or model calls were used.

## Food/standby lifecycle verification — 7 November 2026

`lifecycle` adds seven mathematical tests: split/late shipments; FEFO against an
independent individual-unit oracle (324 input combinations); atomic malformed/
overflow commands and identity reuse; exhaustive partial damage; paused service
with insufficient labour/spares; 60 periodic maintenance designs checked against
closed-form capacity/work counts over 500 periods each; and malformed/overflow
maintenance input. It is offline only and introduces no migration or runtime route.

The maintained coupled report is schema 7. Its new isolated lifecycle section
covers 32 five-year paths (58,400 periods), with physical conservation every day
and 28 equal-observation prefix comparisons. All previous report sections were
compared structurally with commit `71deac0` and are unchanged except the schema
number and clarification of scope. Initial pipeline deficits are preserved in
all 32 total shortage counts. Food expiry, finite spares, correlated failure and
fuel exhaustion remain visible counterexamples. The new receipt valuation is not
an additional monetary-schedule proof.

The complete required runner passed: 55 mathematics, 91 PostgreSQL, 3 library,
4 no-AI example and 11 advisory-safety tests; formatting/Clippy/license checks;
byte-identical regeneration of the three maintained reports; HTTP restart and
provenance checks; both strict-evidence privilege configurations; and 36-table
backup/restore. The 60-period shortfall trial made 4,548 requests with one restart
in 56.496 seconds. The 35-period closed trial made 3,901 requests with two restarts
in 46.798 seconds. Actor seeds 7/19 completed while retaining the known physical
evidence gap. The disposable PostgreSQL cluster was stopped and removed. No
existing database, real participants, real money or model calls were used. The
preceding commit `71deac0` passed GitHub CI; this record does not presume the result
of a later CI run.

## Integrated lifecycle and circulation — 7 November 2026

The schema-8 coupled report adds seven 1,825-period scenarios and a fixed-buffer
counterexample. The full graph now has 19 resource dimensions and 18 processes.
Dated food follows transport, expiry and damage; generator construction and service
share material, energy and work constraints with other production. All 436,726
monetary movements across the seven candidate scenarios settle using one opening
vector without later issuance. This includes two scenarios with physical shortages.
Ordinary operation, supply interruption and transport damage have no modelled food
shortfall under the three-day buffer candidate; food expiry remains substantial.
Maintenance work is front-loaded at service start, and no global age-aware
optimality or national calibration is claimed.

Two additional mathematical tests check 7,168 age-qualified FEFO combinations
against an individual-unit oracle and atomic overflow/ineligible selection. Six
coupled-example tests cover original expiry in transport, cooking versus transit,
nonduplicated damage/expiry, partial repair, fabricated service completion and
undated arrivals. Historical quantities and circulation outcomes were checked
against the preceding report with inactive extension dimensions removed.

The full required runner passed: 57 mathematics, 91 PostgreSQL, 6 coupled-example,
3 library, 4 no-AI example and 11 advisory-safety tests; formatting, Clippy and
licence checks; byte-identical regeneration of all three maintained reports; HTTP
restart/provenance, both strict-evidence configurations and 36-table backup/restore.
The 60-period shortfall exercise passed 4,548 requests and one restart in 55.779
seconds; the 35-period closed exercise passed 3,901 requests and two restarts in
46.469 seconds. Actor seeds 7/19 completed with the existing physical-evidence
limitation still reported. The runner stopped and removed its disposable cluster.
No existing database, real participant, real money or model call was used. These
are local results; a subsequent GitHub CI run is a separate check.


## Preserved-food reserves and restart — 7 November 2026

The maintained report is schema 9 with 21 resource dimensions and 20 processes.
Nine raw-reserve comparisons, eleven target preserved-food paths and one
nominal-reserve counterexample add 38,325 simulated periods. The target consumes
packaging material and additional process energy, builds both food stores and
carries sealed-product deadlines unchanged through transport. Its initial product
endowment is explicitly pre-preserved. The former fresh-food scenarios remain
comparators. All 1,245 checked legacy numerical fields remain unchanged, apart
from inactive appended dimensions; no historical failure was deleted.

The target ordinary scenario has zero food expiry and zero unmet food. Prepared
60-day harvest loss and 30-day correlated power loss also have zero unmet food;
early/longer failures and disabled storage retain deficits. The four-day restart
allowance is tested against a nominal-only counterexample, not claimed as a
global optimum. Source-qualified storage evidence and the required real-product
specification fields are included; no generic shelf-life certification is made.
Across the eleven target paths, 762,673 movements settle under one opening vector
with no later issuance. The nine intermediate paths settle 597,298 movements
under their own common vector. Physical shortage remains independent of settlement.

Three additional coupled-example tests cover future-position exclusion of late
or expired arrivals, preserved deadlines at 2/10/30-year abstract durations with
damage conservation, and fail-closed expiry overflow. Scenario assertions enforce
ordinary/prepared coverage, construction presence, disabled-store failure and
nominal-reserve shortfall. Fixed-size process traversal and uniqueness checks
prevent newly added processes from being silently omitted.

The complete required local runner passed: 57 mathematics, 91 PostgreSQL, nine
coupled-example, three library, four no-AI example and 11 advisory-safety tests;
formatting, Clippy and licence checks; byte-identical regeneration of all three
maintained reports; HTTP restart/provenance, both strict-evidence configurations
and 36-table backup/restore. The 60-period shortfall exercise passed 4,548 requests
and one restart in 55.318 seconds; the 35-period closed exercise passed 3,901
requests and two restarts in 46.183 seconds. Actor seeds 7/19 completed with the
existing physical-evidence limitation. The disposable PostgreSQL cluster was
stopped and removed. The initial sandbox-only attempt could not create PostgreSQL
shared memory; the full runner was subsequently rerun successfully with permission.
No existing database, real participants, real money or model calls were used.


## Daily maintenance-work verification — 7 November 2026

The schema-10 report adds five 1,825-day two-phase service paths and three
front-loaded counterfactuals. First-phase work in progress and actual second-day
work share the full graph's resources and qualified capacity. All 337,663 target
money movements settle under one finite-family opening vector; physical deficits
remain reported. Independent queue/certificate replay supplements aggregate
matrix checks. Comparison with schema 9 checked 330,569 historical numerical
leaves without a change, excluding intentional matrix dimensions/version and
newly appended inactive dimensions.

Five new example tests include 729 exhaustive six-day capacity patterns compared
with individually tracked generators, indefinite pause, premature second phase,
forged first-phase completion and double-start rejection. The complete required
local runner passed 57 mathematics, 91 PostgreSQL, 14 coupled-example, three
library, four no-AI example and 11 advisory-safety tests; formatting/Clippy/licence
checks; byte-identical regeneration of all three maintained reports; HTTP restart
and provenance; both strict-evidence privilege configurations; and 36-table
backup/restore. The 60-period shortfall exercise passed 4,548 requests and one
restart in 55.776 seconds. The 35-period closed exercise passed 3,901 requests and
two restarts in 46.924 seconds. Actor seeds 7/19 completed with the known physical
evidence gap still reported. The temporary PostgreSQL cluster was stopped and
removed. No existing database, real participant, real money or model call was used.

PR #2's preceding commit `d16b0a8` passed both GitHub CI runs and merged as
`0ab50cb`. The tests above describe this next stage locally; its remote CI status
must be checked independently after publication.

## Nutrient needs and household-order verification — 7 November 2026

The final nutrition/order implementation passed the complete required local
runner (`PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py`).
Results: 57 mathematical, 17 nutrition/order, 91 PostgreSQL, 16 coupled-example,
three library, four no-AI example and 11 advisory-safety tests. Formatting,
all-target Clippy and dependency-licence checks passed. All three maintained
reports regenerated byte-for-byte. Previous coupled-report sections remained
identical; only schema version 11 and the nutrition/order annex were added.

The nutrient tests include an independent integer oracle over 1,600 cases matched
to both direct assessment and compiled linear rows, sub-quantum boundary checks,
unknown-versus-zero composition, retention gaps, RE/RAE separation, overbooking,
order partition invariance, minimal gross-yield rounding and checked overflow.
A group surplus cannot compensate for another group's shortfall. Empty orders
retain the population needs vector and cannot silently create prepared meals.
Two scenario tests check the 24-menu feasible subset, incomplete full profiles,
100-million population coverage and separate home/kitchen/delivery capacities.
The checksum-pinned USDA extract independently reproduced byte-for-byte.

HTTP restart/provenance, six strict-evidence cases under both privilege
configurations, and 36-table backup/restore passed. The 60-period circulation
exercise made 4,548 requests with one restart in 56.065 seconds; the closed
35-period exercise made 3,901 requests with two restarts in 46.784 seconds.
Actor seeds 7 and 19 completed with their known physical-evidence gap still
reported. The disposable PostgreSQL cluster was stopped and removed. No existing
user database, real participant, monetary transaction or AI model was used.

This is computational evidence for explicit coefficients and scope, not clinical
validation of diets or empirical validation of national agricultural production.
Remote CI for this branch must be inspected separately from these local results.

## Seasonal food verification — 11 November 2026

The schema-12 annex keeps all 16 earlier coupled-report sections identical and
adds six 60-month cereal/feed scenarios. Each has 1,440 variables and 2,625 rows,
checked both by the exact matrix and a separate chronological event replay.
The report is regenerated in place; no dated result copies are published.

Twelve seasonal tests include a 2,048-case independent scalar oracle, future
harvest rejection, shared food/feed land, peak-month water, protected seed/reserve,
non-objective needs, invalid calendars/dimensions and extreme arithmetic overflow.
The nutrition suite now has 18 tests, including sequential retention bounds,
outward rounding against an unrounded oracle and unknown storage propagation.
Two new example tests verify reserve depletion/replenishment and the raw-mass
basis of the preparation estimates. The selected 78 USDA source rows reproduce
byte-for-byte from the checksum-pinned CSV. The ordinary full checks require
neither that download nor any network nutrient API.

Reproduce the small annex separately from the full maintained report:

```sh
cargo run --locked --release --example coupled_study -- --seasonal-only /tmp/qazna-seasonal.json
```

This is a calculation of conditional feasibility, not evidence of available
national land, actual dietary safety, causal crop prediction or production
readiness. The complete regression outcome is recorded below.

The required full runner passed on 11 November 2026: 57 mathematics, 18 nutrition,
12 seasonal, 91 PostgreSQL, 18 coupled-example, three library, four no-AI and
11 Python advisory tests. Formatting, all-target Clippy, licence checks and
byte-identical regeneration of all three maintained reports passed. HTTP restart,
strict-evidence checks under both privilege configurations and 36-table recovery
passed. Both circulation exercises and actor seeds 7/19 completed, preserving
the known physical-evidence limitation. The disposable PostgreSQL cluster was
stopped and removed. No existing database, real money or model calls were used.
Local results do not stand in for remote CI; inspect the published PR separately.

## Seasonal automation integration — 11 November 2026

The automation annex is part of the existing coupled example and mandatory
runner. It adds no network model calls, dependencies, migrations or API actions.
Reproduce only this annex with:

```sh
cargo run --locked --release --example coupled_study -- --automation-only /tmp/qazna-automation.json
```

The seasonal suite now has 14 tests. New checks compare shared-capacity limits
against direct opening-stock arithmetic, reject malformed/duplicate capacity
rules and retain mandatory delivery of non-objective needs. Four new example
tests require equal provision across deployment rates, labour/energy tradeoffs,
no automation before qualification, no double-booking of shared robots/crews,
unchanged actions before a common outage, replenished terminal pipeline stocks
and rejection of extra delivery or expiry renewal. The eleven report candidates
include six rejected resource/fallback cases, with shelf-life sensitivity.
Quantities displayed for rejected candidates are proposed plans, not completed
provision. Exact validation does not establish the empirical scenario coefficients.

The report is written by the Rust example, including its original JSON numeric
formatting. The runner verifies all maintained reports byte-for-byte. Do not
rewrite the full report with a different JSON serializer: equal numeric content
can have a different byte representation. Use the normal reproduction command.

Full local runner passed on 11 November 2026: **209 Rust tests** (3 library,
57 mathematics, 18 nutrition, 14 seasonal, 4 no-AI, 22 coupled example and
91 PostgreSQL) and **11 Python advisory tests**. Format, all-target Clippy,
licences and byte-identical reproduction of all three maintained reports passed.
All 17 preceding top-level report sections remain semantically unchanged.
HTTP three-restart checks, both strict-evidence configurations and 36-table
backup/restore passed. Circulation completed 4,548 requests in 55.931 seconds
with one restart; closed circulation completed 3,901 in 46.730 seconds with two
restarts. Actor seeds 7/19 completed with the pre-existing physical-evidence
limitation retained. The disposable cluster stopped and was removed. No existing
database or live funds were used. Remote CI must be checked on the published head.

## Upstream production and retirement verification

The mandatory runner includes `tests/capital.rs`. Six tests cover timely versus
late replacement, original and new cohort expiry, omission/invention of disposal,
shared warehouse capacity, malformed life definitions, unsupported asset supply
and arithmetic overflow. A separate unit-cohort oracle enumerates **192** small
build/lifetime/initial-age schedules and compares both the matrix and replay.
Three coupled-example tests verify the ten upstream candidates, unchanged human
needs, zero carried electricity stock, deposit depletion, fixed-point generation
rounding and replenishment of the original extracted-fuel buffer.

```sh
cargo run --locked --release --example coupled_study -- --upstream-only /tmp/qazna-upstream.json
```

Generation follows known demand within the declared synthetic recipe; neither the
candidate constructor nor its successful checks establish an empirical national
energy system or a global optimum. Failed-plan quantities remain proposed traces.

Full local runner passed on 11 November 2026: **218 Rust tests** (3 library,
57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 4 no-AI, 25 coupled example
and 91 PostgreSQL) and **11 Python advisory tests**. Format, all-target Clippy,
licences and byte-identical reproduction of all three maintained reports passed.
All 18 preceding top-level report sections remain semantically unchanged.
HTTP three-restart checks, both strict-evidence configurations and 36-table
backup/restore passed. Circulation completed 4,548 requests in 56.040 seconds
with one restart; closed circulation completed 3,901 in 47.024 seconds with two
restarts. These are local exercise timings, not production throughput estimates.
Actor seeds 7/19 completed with the pre-existing physical-evidence limitation
retained. The disposable cluster stopped and was removed. No existing database,
live funds or network model calls were used. Remote CI must be checked on the
published head.

## Rolling and material verification

The mandatory runner now includes `tests/rolling.rs`: ten tests exercise every
boundary, old/new cohort dates, open work, repeated checkpoints, extension and
closed-terminal failure, changed historical stocks/recipes/capacities, a physically
valid but unauthorized prefix rewrite, future supply changes, invalid checkpoints,
missing provenance, constituent overflow and unrecorded losses. A direct oracle
checks mass in flight for **160** start/delay schedules, independently of the
auditor's completion-event queue.

Three coupled-example tests check the same 60-month upstream graph at eight
boundaries, committed power construction, original cohort age, future disruption,
explicit mass/energy tradeoffs and recovery failures. All earlier report sections
must remain unchanged. Reproduce this annex alone with:

```sh
cargo run --locked --release --example coupled_study -- --rolling-only /tmp/qazna-rolling.json
```

The ordinary matrix accepting an invented recovery recipe while the material
validator rejects it is intentional fault coverage: recipe feasibility and physical
conservation are distinct claims. Synthetic metadata does not imply external
calibration. Checkpoint verification is not attestation of real execution.

Full local runner passed on 11 November 2026: **231 Rust tests** (3 library,
57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 10 rolling/material,
4 no-AI, 28 coupled example and 91 PostgreSQL) and **11 Python advisory tests**.
Format, all-target Clippy, licences and byte-identical reproduction of all three
maintained reports passed. All 19 preceding top-level report sections remain
semantically unchanged. HTTP three-restart checks, both strict-evidence modes
and 36-table backup/restore passed. Circulation completed 4,548 requests in 56.706
seconds with one restart; closed circulation completed 3,901 in 47.028 seconds
with two restarts. These are local exercises, not production throughput forecasts.
Actor seeds 7/19 retained the known physical-evidence gap. The disposable database
stopped and was removed; no live funds, existing database or model calls were used.
Remote checks must be verified on the published commit.

## Dated-state checkpoint verification

The mandatory runner includes `tests/dated.rs`. Tests cover 30-boundary continuation,
multileg FEFO/origin preservation, future output released exactly once, atomic
failure including revision overflow, stale/foreign/altered snapshots, structural
forgeries even against matching bytes, size/schema limits and an intermediate
arrival that cannot survive the next leg. A direct unit-lot oracle checks **192**
expiry/start schedules through serialization at every period.

A coupled-example test restores all **60** boundaries of the upstream food plan,
retaining both pending harvest and transport, and compares final state and canonical
bytes with uninterrupted replay. The original aggregate FEFO checks remain intact.

```sh
cargo run --locked --release --example coupled_study -- --dated-only /tmp/qazna-dated.json
```

Trusted bytes/current revision are test fixture inputs; these tests do not establish
identity authenticity, food safety or a durable trusted checkpoint store.

Full local runner passed on 11 November 2026: **241 Rust tests** (3 library,
57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 10 rolling/material,
9 dated-state, 4 no-AI, 29 coupled example and 91 PostgreSQL), plus **11 Python
advisory tests**. Formatting, all-target Clippy, licences and byte-identical
regeneration of the three maintained reports passed. All 20 preceding top-level
coupled-report sections remain semantically unchanged. The maximum dated snapshot
in this aggregate fixture was 5,454 bytes with 24 origins; this is not a national
storage estimate. HTTP restarts, both strict-evidence modes and 36-table
backup/restore passed. Circulation completed 4,548 requests in 56.302 seconds with
one restart; closed circulation completed 3,901 in 47.032 seconds with two
restarts. Actor seeds 7/19 retained their known physical-evidence limitation.
The disposable cluster stopped and was removed. No existing database, live funds
or model calls were used. Remote CI is verified on the published head separately.


## Persistent scenario workflow

All routes below use the operator credential. Observer/reviewer/AI credentials do
not gain access. Mutation requests require a global `Idempotency-Key`.

| Route | Meaning |
| --- | --- |
| `POST /v1/scenarios/dated` | Create an immutable definition and empty generation zero |
| `GET /v1/scenarios/dated/{id}` | Read current approved state |
| `GET /v1/scenarios/dated/{id}/versions/{generation}` | Read an accepted historical generation |
| `POST /v1/scenarios/dated/{id}/drafts` | Replay proposed commands against `expected_generation`; save pending candidate |
| `GET /v1/scenario-drafts/{id}` | Inspect exact commands, candidate, status and decision basis |
| `POST /v1/scenario-drafts/{id}/resolve` | Explicitly apply or discard a committed candidate |

Example definition (use your own UUID and synthetic scope):

```json
{"id":"00000000-0000-0000-0000-000000000101","format_version":1,"unit":"grain_kg","resources":["store","kitchen"],"basis":"Synthetic research case"}
```

Example first proposal:

```json
{"id":"00000000-0000-0000-0000-000000000102","expected_generation":0,"commands":[{"kind":"advance","period":0},{"kind":"introduce","id":1,"resource":0,"quantity":10,"available":0,"expires":4,"basis":"Synthetic opening lot"}],"basis":"Opening scenario for review"}
```

Inspect the saved draft before a separate operator request with
`{"apply":true,"basis":"Reviewed synthetic changes"}`. `apply:false` discards it.
A 409 `scenario_stale` requires a fresh proposal and review; do not retry it with a
new base without recalculation. Replay with the same idempotency key returns the
original response (including an older generation); GET current state separately.
No file upload is needed. The dated API keeps its 16 KiB request limit, permits
1–64 commands and caps internally generated checkpoints at 256 KiB. Unknown fields,
including a caller-supplied `checkpoint`, are rejected. Migration 0013 introduced this service; the current binary also requires 0014. Reapply runtime grants after schema
migration as described by `fixtures/runtime_permissions.sql`.

`tests/cases/scenarios.rs` covers competing approvals, concurrent idempotent retries,
failed batch/commit rollback, stale discard, preserved scope and origin age,
immutable history, same-transaction/SAVEPOINT/forged-XID bypasses, restored historical-XID collisions,
oversized checkpoints,
invalid definitions, raw snapshot injection and AI/observer denial. A structurally
conserved forged candidate must still fail exact command replay. The real binary
exercise `scripts/scenario_exercise.py` preserves pending and approved bytes across
two process restarts; the backup test restores populated tables and continues a
pending proposal under the restricted runtime role, retaining original transit,
expiry and future-harvest state.

Previous dated-state stage: local verification passed on 11 November 2026 with **252 Rust tests** (3 library,
57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 10 rolling/material,
9 dated-state, 4 no-AI, 29 coupled-example and **102 PostgreSQL** tests), plus
**11 Python** advisory tests. All-target Clippy, formatting and the dependency
license inventory passed. All three published mathematical reports reproduced
byte-for-byte; no research result file or dependency changed.

The live checks passed: three existing service restarts; two new scenario process
restarts; both strict-evidence exercises; logical backup/restore of **39 tables**
with populated scenario history and nine runtime privilege denials; continuation
of restored pending state under that runtime role; 4,548 circulation requests
(56.271 s, one restart); 3,901 closed-circulation requests (46.741 s, two restarts);
and actor exercises with seeds 7 and 19. These are synthetic measured exercises,
not production throughput or physical-attestation guarantees. The previously
reported physical-evidence gap in the actor exercises remains visible.


## Physical model version workflow (migration 0014)

Apply migrations and runtime grants before starting the new binary; readiness probes
`coupled_scenario_outcomes` after migration 0015. The operator-only physical routes mirror dated scenarios:

| Method | Route | Purpose |
| --- | --- | --- |
| POST | `/v1/scenarios/models` | Immutable resource/unit/time definition and optional dated mappings |
| GET | `/v1/scenarios/models/{id}` | Approved head (generation 0 has no model yet) |
| GET | `/v1/scenarios/models/{id}/versions/{generation}` | Exact historical version |
| POST | `/v1/scenarios/models/{id}/drafts` | Full structured input, plan, boundary, basis and expected generations |
| GET | `/v1/model-drafts/{id}` | Candidate and decision state |
| POST | `/v1/model-drafts/{id}/resolve` | Separate `{apply, basis}` operator decision |

All POSTs require an `Idempotency-Key`. The complete synthetic model input is
[`fixtures/model-scenario.json`](../fixtures/model-scenario.json); it uses artificial
units and coefficients, not engineering or nutritional norms. The restart exercise
shows definition, proposal and approval requests. Do not resubmit server-generated
checkpoint strings as authoritative input. Ordinary requests remain 16 KiB; only the
model proposal endpoint admits up to 1 MiB. 503 `scenario_busy` means retry later;
409 `scenario_stale` means recompute against current approved versions and review anew.
Identical idempotent retries return the original saved response, not necessarily the
current head. Discarding stale proposals leaves the head unchanged.

`tests/cases/model_scenarios.rs` covers immutable scopes, competing approvals,
rollback at deferred commit, idempotency, committed-prefix and promoted-prefix rewrites,
asset rejuvenation, bad dimensions/constituents, dated version races, unit/time
mismatch, scoped HTTP limits and observer/reviewer denial. Library checks cover initial
boundary zero, exact constituent totals above u64, identity corruption and saturated
calculation admission. `scripts/scenario_exercise.py` now saves accepted and pending
physical plans before backup, checks process restart and continues after restoration
under the restricted runtime role. This preserves pending starts, original cohort
expiry and selected dated references; no physical observation is thereby certified.

Physical-model stage verification, 11 November 2026: **263 Rust tests** passed
(7 library, 57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 10 rolling/material,
9 dated, 4 no-AI, 29 coupled-example and **109 PostgreSQL**), plus **11 Python** tests.
Formatting, all-target Clippy and the unchanged dependency license inventory passed;
Tokio's existing `sync` capability is now explicitly enabled without new packages.
All three published mathematical reports reproduced byte-for-byte.

The real-binary exercises preserved accepted and pending physical models across a
process restart and a logical backup/restore of **42 tables**. Twelve runtime privilege
denials passed; restored state continued under that role with original work/cohort
history and checked dated anchors. Existing HTTP restart and strict-evidence checks
passed. Circulation completed 4,548 requests in 56.370 s with one restart; closed
circulation completed 3,901 requests in 46.493 s with two restarts. Actor exercises
7 and 19 completed and still expose the known physical-evidence gap. These are
synthetic local runs, not national throughput, deployment or economic-validity claims.


## Coupled scenario workflow (migration 0015)

Apply the new migration and reapply `fixtures/runtime_permissions.sql` before
starting the binary. Operator-only routes are:

| Method | Route | Purpose |
| --- | --- | --- |
| POST | `/v1/scenarios/coupled` | Immutable policy, basis and physical scenario ID |
| GET | `/v1/scenarios/coupled/{id}` | Approved head; generation zero has no calculation |
| GET | `/v1/scenarios/coupled/{id}/versions/{generation}` | Historical exact version |
| POST | `/v1/scenarios/coupled/{id}/drafts` | Expected coupled/model generations, unavailable indices and basis |
| GET | `/v1/coupled-drafts/{id}` | Derived evidence and review state |
| POST | `/v1/coupled-drafts/{id}/resolve` | Separate `{apply, basis}` operator decision |

Every POST requires an `Idempotency-Key`. Use the synthetic physical fixture and
[`circulation-policy.json`](../fixtures/circulation-policy.json); the executable
HTTP example is `scripts/scenario_exercise.py`. `model_generation` must reference
the current approved model with current dated anchors. Staleness requires a new
proposal and review, not changing a saved candidate. Policy amounts are canonical
integer strings; clients must not round monetary evidence through JavaScript Number.
A successful approval can deliberately retain an underfunded/interrupted research
scenario; inspect `all_scheduled_payments_settled`, `failed`, `opening_deficits` and
`resident_zero_each_period` rather than equating HTTP success with economic success.

Library tests independently mutate goods links/events, test all 84 single-event
outages, exact minimum opening necessity/sufficiency, internal use, canonical values,
frozen failures and balances exceeding u64. PostgreSQL tests cover concurrent
approvals, stale physical/dated versions, deferred-commit rollback, idempotency,
unchanged live balances, immutable/FK/XID gates, role denial and request injection.
The real HTTP restart/restore exercise preserves both approved and pending coupled
versions, applies a retained interruption after restore, then advances against new
physical and dated generations without rewriting earlier evidence.


Coupled-stage local verification, 11 November 2026: **280 Rust tests** passed
(17 library, 57 mathematics, 18 nutrition, 14 seasonal, 6 capital, 10 rolling/material,
9 dated, 4 no-AI, 29 coupled-example and **116 PostgreSQL**), plus **11 Python**
advisory tests. Formatting, all-target Clippy and the unchanged license inventory
passed. All three published mathematical reports reproduced byte-for-byte. The
independent event reconciler was additionally tightened to reject jointly corrupted
flow/payment recipients and amounts, with the full library and Clippy checks repeated;
subsequent PostgreSQL/HTTP execution used that updated code.

Real-binary restart and logical backup/restore passed for **45 populated tables**
with **15 runtime privilege denials**. Accepted and pending coupled scenarios survived,
a retained monetary failure could be reviewed after restore, and circulation then
advanced against new physical/dated generations while preserving historical evidence.
Existing HTTP restart and both strict-evidence checks passed. Circulation completed
4,548 requests in 56.856 seconds (one restart); closed circulation completed 3,901
requests in 47.384 seconds (two restarts). Actor seeds 7 and 19 completed; the known
physical-evidence gap remains. These are synthetic local checks; remote CI is reported
separately in the pull request, and no production performance or economic validity
is inferred from these counts.

## Reproduce the extended five-year scenario

The checked-in `fixtures/extended-scenario.json` is generated in Rust:

```sh
cargo run --locked --release --example extended_scenario -- /tmp/qazna-extended.json
cmp /tmp/qazna-extended.json fixtures/extended-scenario.json
```

Run from the project root. The generator reads the maintained coupled report;
`check.py` first reproduces all three original reports byte-for-byte, then regenerates
and compares the new fixture. No report history, dependencies or released migration
bytes change. The fixture contains the physical definition/input, immutable
circulation policy and exact food/material/money references. Quantities are synthetic;
its terminal funding distribution and surplus disposal are explicit limitations.

Library tests reconcile all 60 food-stock boundaries, missing/duplicated/forged
routes, short life, external food, material-growth forgery, exact circulation and
unavailable recovery/energy. PostgreSQL cases additionally verify rejected retries,
unchanged live balances, immutable ages/units and transport failure. The real HTTP
exercise approves this model, derives its payments, persists a pending boundary-30
continuation, restarts and restores the database, then approves/recomputes without
changing earlier food origins, mass or monetary events. Existing role, concurrency,
idempotency, rollback and custody tests remain part of the full suite.

Extended-stage local verification, 11 November 2026: full `scripts/check.py`
passed with **289 Rust tests** (24 library, 57 mathematics, 18 nutrition, 14 seasonal,
6 capital, 10 rolling/material, 9 dated, 4 no-AI, 29 coupled-example and **118
PostgreSQL**) and **11 Python** advisory tests. Rustfmt, all-target Clippy and
license inventory passed. The three existing reports and the new fixture reproduced
byte-for-byte. No dependency or migration was changed.

Real process restart and logical backup/restore passed for **45 populated tables**
with **15 runtime privilege denials**, including the extended model's pending
continuation and unchanged food/material/payment evidence. HTTP restart and both
six-case strict-evidence exercises passed. Circulation completed 4,548 requests in
56.955 seconds with one restart; closed circulation completed 3,901 requests in
47.480 seconds with two restarts. Actor seeds 7 and 19 completed; the known physical
custody/evidence gap remains. These local synthetic runs do not prove production
throughput, empirical coefficients or national economic feasibility. Remote CI is
reported separately in the pull request.


## Population registry reproduction and verification

From the project root:

```sh
cargo run --locked --release --example population_study -- /tmp/qazna-population-input.json /tmp/qazna-population-results.json
cmp /tmp/qazna-population-input.json fixtures/population-study.json
cmp /tmp/qazna-population-results.json research/population-results.json
cargo test --locked --test population
```

The full check runner reproduces both new files after verifying the unchanged
previous reports and extended fixture. Population tests cover independent balance
identities across all variants, calendar days, age-profile crossings, open-ended
age retention, carried mortality fractions, deterministic largest-remainder counts
and 320 exhaustive small mortality cases. They reject invalid dates, units, unknown
references, bad intervals, malformed dimensions, fractional people, excess departures,
missing/overlapping groups, duplicate mappings and hidden unknown requirements.

The same command reproduces all 18 supply comparisons under
`fixed_flow_supply_bounds`. A dynamic program enumerates allowed closing stocks
independently and checks the minimum arrivals at every prefix of 128 short
scenarios. A separate test uses a two-period production delay and a large late
capacity to check the all-schedules bound and its disappearance after adequate
opening supply.

The prospective upstream audit records unmet needs; full model approval rejects
that candidate. A separate synthetic finite-stock water-component fixture verifies
the successful runtime path without claiming a replenishing production chain.
PostgreSQL tests reject removing/replacing source assumptions, changing future
physical needs with otherwise balanced quantities, and unknown demographic inputs.
The rejected retry leaves history and idempotency intact. Real HTTP process restart
and logical backup/restore preserve sources, cohorts, unknowns and a pending next
boundary. All personal balances remain unchanged.

Population-stage local verification, 12 November 2026: full `scripts/check.py`
passed with **310 Rust tests**, including **19 population tests** and **120
PostgreSQL tests**, plus **11 Python** advisory tests. Rustfmt, all-target Clippy
and the license inventory passed. All previous reports and the extended fixture
remained byte-identical; both new population artifacts reproduced byte-for-byte.
No dependency or migration changed.

Logical backup/restore verified **45 populated tables** and **15 runtime privilege
denials**, preserving the population fixture and its pending continuation. HTTP
restart and both six-case strict-evidence exercises passed. Circulation completed
4,548 requests in 56.922 seconds with one restart; closed circulation completed
3,901 requests in 47.301 seconds with two restarts. Actor seeds 7 and 19 completed;
the known physical custody/evidence gap remains. These local synthetic exercises
are not a national demographic forecast or production throughput claim. Remote
CI results are recorded separately in the pull request.


## Regional profile reproduction

```sh
cargo run --locked --release --example need_profile_study -- /tmp/qazna-need-profiles.json
cmp /tmp/qazna-need-profiles.json research/need-profile-results.json
cargo test --locked --test need_profiles
```

The full checker reproduces the new report in addition to every preceding report.
Twelve profile tests cover exact exposure conservation, joint pregnancy/support
workload, missing/duplicated dimensions, unknown norms, zero exposure, invalid
source metadata, full norm replacement, aggregation before rounding, JSON field
rejection and local shortage with an unchanged national total. A 32-case exposure
redistribution check verifies unchanged equal-norm demand and the exact care delta.

The PostgreSQL test rejects a locally deficient candidate without consuming its
retry key, then approves the corrected candidate and rejects changes to frozen
profiles/source versions. Historical versions and balances remain unchanged.
Real HTTP restart and logical database restore also preserve the new profile
checkpoint and pending boundary continuation alongside earlier scenarios.

Profile-stage local verification, 12 November 2026: full `scripts/check.py` passed
with **323 Rust tests** (including **12 profile** and **121 PostgreSQL** tests) and
**11 Python** tests. Rustfmt, all-target Clippy, licence inventory and byte-for-byte
reproduction of all old and new reports passed. Backup/restore covered **45 tables**
and **15 privilege denials**, including the regional profile continuation.
Circulation completed 4,548 requests in 33.013 seconds with one restart; closed
circulation completed 3,901 requests in 27.216 seconds with two restarts. Both
strict-evidence exercises and actor seeds 7/19 passed. No dependency, database
migration or monetary authority changed. Remote CI is recorded in the PR.

## Service capacity reproduction — 12 November 2026

```sh
cargo run --locked --release --example service_study -- /tmp/qazna-services.json
cmp /tmp/qazna-services.json research/service-results.json
cargo test --locked --test services
```

Twelve service tests cover all-month independent capacity totals, ongoing mentor
loads, delayed completions, regional outage, retired cohorts, exact rational
rounding, omitted energy with otherwise balanced physical stock, unserved demand,
duplicate assets, cross-region use, incomplete rules, unknown coefficients and
invalid calendars/units/JSON. The PostgreSQL case rejects an outage without
consuming its retry key, then approves the corrected candidate; removing or
rewriting accepted service assumptions preserves history and balances.

Full local `scripts/check.py` passed with **336 Rust tests**, including **12 service**
and **122 PostgreSQL** tests, plus **11 Python** tests. Rustfmt, all-target Clippy,
licence inventory and byte reproduction of all reports passed. The one-unit
unserved-demand test was strengthened to require a successful independent audit
before checking its exact shortage; all 12 service tests and Clippy passed again.

Logical backup/restore verified **45 populated tables** and **15 privilege denials**,
including accepted and pending service versions and their continued review.
HTTP restart and both six-case strict-evidence exercises passed. Circulation ran
4,548 requests in 33.073 seconds with one restart; closed circulation ran 3,901
requests in 27.141 seconds with two restarts. Actor seeds 7 and 19 completed.
These timings describe local exercises, not a production capacity guarantee.
No dependency, migration or monetary authority changed. Remote CI is recorded
separately in the pull request.

## Service feedback verification — 12 November 2026

The existing `service_study` command now reproduces report schema 2, including
baseline, declared absence, bounded search, approved repair, preserved boundary
and unrecoverable attempts. All prior report sections remain intact.

The service suite now has **22 tests**. New coverage includes independent stock
deltas, earliest feasible repair, a ten-level availability grid checked against
separate integer workforce inequalities, explicit recovery, append-only revisions,
missing/forged change evidence, initial-history injection, frozen physical rows,
ongoing work and bounded invalid indexes/windows. It also verifies failure without
lowering needs or modifying caller inputs.

The new PostgreSQL test rejects the original overloaded schedule without consuming
its retry key, accepts a verified repair, races two competing approvals and verifies
one winner, then rejects a historical source rewrite. Historical generations and
live balances are unchanged. A separate HTTP fixture preserves accepted baseline
and pending repair through restart and logical restore, approves it after recovery,
and advances the boundary with the original revision and commitments intact.

Full local `scripts/check.py` passed: **347 Rust tests**, including **22 service**
and **123 PostgreSQL** tests, plus **11 Python** tests. Formatting, all-target Clippy,
license inventory and byte-for-byte regeneration of all published reports passed.
Logical restore verified **45 populated tables** and **15 privilege denials**.
Both strict-evidence exercises and actor seeds 7/19 completed. Circulation handled
4,548 requests in 33.063 seconds with one restart; closed circulation handled 3,901
in 27.421 seconds with two restarts. These are local exercise timings.
No dependencies, migrations or monetary authority changed. Remote push/PR checks
are recorded separately in GitHub.

## Durable incidents and circulation verification — 12 November 2026

Service report schema 3 adds fixed-policy baseline/repaired circulation and a
blocked-payment case while preserving all earlier service sections. The independent
service test replays each transfer with integer balances and verifies the precise
164,690 energy and 411,725 material payments move from period 4 to 6. The same
opening vector funds both schedules; no live ledger posting occurs.

Five new PostgreSQL cases cover durable infeasible declarations; concurrent retry
and conflicting payloads; invalid old/new values, ordering, duplicates and bounds;
stale bases; scoped pagination; pending/stale/failed/unmatched plan links; competing
link decisions; cross-model references; raw SQL history mutation; and HTTP body,
query and role limits. The journal is populated before logical backup, including
both open and plan-linked records. After restore, those records and idempotent
responses remain unchanged, and a new recovery declaration plus separately reviewed
physical/circulation versions can be recorded under the restricted runtime role.

The service remains a bounded research workflow. A source reference is not an
independently authenticated observation, and `plan_linked` is not observed recovery.
No participant identity, live execution or incident correction workflow is added.

Full local `scripts/check.py` passed: **353 Rust tests**, including **23 service**
and **128 PostgreSQL** tests, plus **11 Python** tests. Rustfmt, all-target Clippy,
license inventory and byte-for-byte report reproduction passed. The additional
competing-link test was included in the PostgreSQL run; all-target Clippy was also
rerun after adding it. Logical restore verified **47 tables** in the populated database and
**21 privilege denials**, including new writes under the restored runtime role.
Both strict-evidence exercises and actor seeds 7/19 completed. Circulation handled
4,548 HTTP requests in 57.214 seconds with one restart; closed circulation handled
3,901 in 47.155 seconds with two restarts. These are local timings, not a production
capacity guarantee. Migration 0016 is additive; released migrations and dependency
versions are unchanged. Remote push/PR checks are recorded separately in GitHub.


## Incident combinations and correction — 13 November 2026

Migration 0017 and two operator POST routes add exact many-to-one combinations,
explicit replacement and withdrawal. Source reports, old idempotent responses and
historical physical/monetary plan links remain intact. Correction does not undo an
approved physical intervention. All numerical proposal/review gates remain in Rust.

Three additional service tests cover canonical order-independent union, duplicate
cell deduplication, conflicting values, bounds and the extended-absence failure.
The schema-4 report retains every previous result unchanged. Its new compound case
exhausts nine permitted training dates; the start-at-8 candidate lacks 16,683,092
northern care minutes in period 14. No monetary continuation is fabricated.

Eight PostgreSQL cases cover the combined reviewed-plan path; explicit correction
of contradictory evidence; competing combinations; correction of linked sources;
partial SQL transaction rollback, reverse edges, late ancestry additions and
history mutation; operator-only HTTP/unknown fields; mixed scopes and stale bases;
and withdrawal racing combination. Positive union/correction tests exposed a JSON
operator-precedence error in the initial migration draft; parenthesized operands
fix it. No released migration was changed.

The backup fixture now contains six declarations, one plan link and three source
dispositions. Restart and logical restoration retain the exact records and retries.
After restore, the combined recovery report is reviewed and linked, and a further
withdrawal preserves the original historical plan under the runtime role.

Full local `scripts/check.py` passed on 13 November 2026: **364 Rust tests**
(including **26 service** and **136 PostgreSQL** tests), **11 Python tests**,
Rustfmt, all-target Clippy, dependency licences and byte-for-byte report reproduction.
Logical recovery verified **48 tables** and **24 privilege denials**, with new
review/link/correction writes under the restored runtime role. Both strict-evidence
runs and actor seeds 7/19 completed. Circulation processed 4,548 HTTP requests in
57.862 seconds with one restart; closed circulation processed 3,901 in 46.987 seconds
with two restarts. These local timings do not establish production capacity.
Released migrations, dependencies, real balances and issuance authority are unchanged.
Remote push/PR checks are recorded separately on GitHub.

## Joint repair and protected reserves — 13 November 2026

`defer_batches` applies original-source activity/stock deltas simultaneously;
`defer_batch` delegates to it. The joint helper considers up to four windows of
24 dates and at most 256 full continuation previews. Results distinguish success,
exhausted windows and exhausted evaluation budget. No prefix, provision norm,
physical endowment or monetary policy is relaxed.

Optional reserve floors use the service pool's unit and period calendar. The
verifier rejects unknown/duplicate pools, missing source/basis, bad dimensions
and reserve deficits even when present service demand is covered. Continuations
cannot remove, reduce or re-attribute approved floors. Empty fields preserve old
serialized checkpoints. The existing runtime review path persists both floors and
free-capacity evidence without migration or privilege changes.

Nine added service tests cover joint recovery that single moves cannot achieve;
budget versus exhaustive failure; malformed windows and bounds; overlapping
source/target moves and order independence; exact reserve-boundary acceptance;
invalid identities/calendars/provenance; reserve-history tampering; regional
non-substitution; and two courses competing for the same protected mentor pool.
A PostgreSQL case exercises failed proposal/retry, concurrent approval, immutable
history and unchanged live balances for the joint candidate. HTTP restart/restore
now preserves an additional approved baseline and pending joint draft, then
approves and continues it under the restored runtime role.

The existing report is schema 5: two training batches move from period 4 to 6,
found on attempt 21 of 81; four reserve calendars produce 240 balances. All older
report sections compare equal to the preceding commit. The paired circulation
trace retains its 56-event prefix and common opening measure of 8,536,101,076
units across 400 events, with a deliberately blocked-payment counterexample.
The reserve envelope is derived before approval for this enforcement experiment;
real emergency adequacy is not inferred from its positive margin.

Full `PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py` passed
on 13 November 2026: **374 Rust tests** (including **35 service** and **137
PostgreSQL** tests), **11 Python tests**, Rustfmt, all-target Clippy, dependency
licences and byte-identical maintained report regeneration. The sandbox initially
blocked PostgreSQL shared memory; the completed run used an isolated temporary
cluster with the required host permission. No existing database was used.

Recovery verified **48 tables**, **24 runtime privilege denials**, the pending
joint repair and unchanged reserve calendars; approval and further continuation
succeeded after restore. Both strict-evidence runs and actor seeds 7/19 completed.
The 60-period circulation run handled 4,548 HTTP requests in 57.413 seconds with
one restart; the closed run handled 3,901 in 47.494 seconds with two restarts.
These are local regression measurements, not production throughput guarantees.


## Emergency reserves and recovery — 18 November 2026

Implemented bounded `ReserveRelease`/`ReserveDraw` records and separate recovery
evidence. Continuation preserves prior floors/history; only a new availability
revision may introduce a new release. Runtime authenticates the open incident at
proposal and approval under the model lock. No schema migration, dependencies or
live monetary authority changed. The conceptual foundation is documented in
[organism](organism.md#conceptual-foundation-and-testable-claims).

The maintained service report is schema 6. Its emergency section holds two regions,
four pools, eight authorized draw cells in periods 4–5 and four full-floor recovery
checks at period 6. Care, population, work and physical quantities are unchanged;
the exact monetary schedule is checked under one fixed policy. Every preceding
report section compares equal to the prior commit. This is an enforcement case,
not measured reserve adequacy: a reported recovery of availability is assumed,
not produced by this module or authenticated by a sensor.

Tests cover exact thresholds, malformed and excessive draws, immutable history,
service failure, missed recovery, chained-deadline evasion, initial history
injection, foreign/missing/mismatched/withdrawn incident anchors, idempotency,
concurrent withdrawal/approval and continuation after later correction. HTTP
restart and backup restore include an approved baseline and pending emergency
candidate; its approval rechecks the restored incident and recovery evidence.

To exercise this path, use `research/service-results.json` → `emergency`:

1. Create a model using `runtime_fixture.definition` with a new model UUID; propose
   and approve `emergency.baseline_input` at generation 0.
2. Declare `repair.input.services.revisions[0]` through the model's `/incidents`
   route at generation 1. Use the returned incident UUID in the new release;
   assign a new release UUID for this experiment.
3. Propose `emergency.repair.input` at generation 1 through the existing model
   drafts route. Inspect original/effective reserve requirements and all recovery
   rows, then resolve the draft explicitly.
4. If the incident was withdrawn meanwhile, approval must fail and the draft stays
   pending. After successful application, later continuation preserves the release
   and original floor rather than sending a second authorization for the same cells.

The script-driven HTTP restore test performs these steps without new infrastructure
or AI credentials. The recorded plan is not a command to deliver real care.

Verification completed on **18 November 2026** with the full
`PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py` command:
**384 Rust tests** (including **41 service** and **141 PostgreSQL** tests),
**11 Python tests**, Rustfmt, all-target Clippy, dependency licences and
byte-identical maintained report regeneration passed. The disposable PostgreSQL
cluster stopped cleanly after successful completion.

Logical restore verified **48 tables** and **24 runtime privilege denials**;
the pending emergency release survived restart/restore, was revalidated against
its incident and approved, and retained its complete service history on further
continuation. Both strict-evidence exercises and actor seeds 7/19 completed.
The circulation exercise handled 4,548 HTTP requests in 57.736 seconds with one
restart; the closed exercise handled 3,901 in 47.523 seconds with two restarts.
These local regression timings are not production throughput measurements.

## Repeated-cycle verification — 18 November 2026

Run `cargo test --locked --lib recurrence` and regenerate the existing fixture:

```sh
cargo run --locked --release --example extended_scenario -- fixtures/extended-scenario.json
PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py
```

The seven added tests cover finite endowment exhaustion versus independent resets,
original equipment expiry, food ageing across boundaries, 16 independent event
replays, 64-cycle exact renewal with a transfer-by-transfer independent balance
oracle, retained-surplus depletion, altered evidence rejection and bounded input.
The maintained report adds 60/120/180-month physical checks and three-cycle
monetary cases. Verification completed 18 November 2026: 391 Rust tests (including 141 PostgreSQL),
11 Python tests, formatting, all-target Clippy and dependency licences passed. All
published reports regenerated byte-for-byte; the pre-existing extended fixture
sections also compare equal to the preceding commit. The sandbox denied PostgreSQL
shared memory after the calculation phase passed; the unchanged database/HTTP
portion of `check.py` then completed outside that restriction in its disposable
cluster. HTTP smoke passed across three restarts; logical restore verified 48
tables. The 60-period circulation case completed 4,548 requests in 57.816 seconds
with one restart, and closed circulation completed 3,901 requests in 46.424 seconds
with two restarts. Actor exercise seeds 7 and 19 passed.

The extended fixture also regenerates two 72-month harvest scenarios. The check compares the complete result byte for byte, including terminal reserve floors, original-age retirements, negative controls for missed sowing and replacement, integer packaging bounds and replay of payments from existing balances.

The reviewed funding exercise binds a grant to two accepted versions, races
two approvals, retries the winning command, changes the physical head and
replays a later outage. HTTP restart and PostgreSQL dump/restore verify the
accepted version and the original idempotent response. The extended study
also compares grants and closing accounts with an independent suffix replay.

The extended scenario generator reads the population input fixture for its January targets. The byte-for-byte check includes pending December shipments, a one-kilogram dispatch shortfall and a fabricated closing stock that must both fail physical replay.
The five-sowing bound sums raw, preserved and delivered stocks per crop. The generator checks zero external food, restoration of opening stocks and the land assignment of every process with positive net food output.

Run `cargo test --locked --example field_rotation` for uneven field sizes and
crop-specific allocations. To regenerate the published 72-month study, run
`cargo run --locked --example field_rotation -- research/field-rotation.json`.
The full check regenerates it to a temporary path and compares every byte.
Moving one hectare onto a resting field or losing 20% of the required peak
water must fail both seasonal checks. Food age and terminal stocks are
independently replayed in each accepted case. The example also delays one
generator and one warehouse by a month in separate runs and checks the exact
capacity constraint and month for each failure. The generated report verifies
that the funded continuation settles every payment, preserves the account
history before March 2030 and keeps the original total measure.

The same field-rotation command regenerates `packaging_after_2031`. Each yield
is replayed independently and the three downstream results must agree before a
common report is written. The focused test covers sorting lot boundaries, zero
energy, insufficient factory slots and a missed collection month. Every monthly
row checks conservation including work still in progress and diagnostic extra supply.
The no-collection case also gives an independent check by simple subtraction
of cumulative monthly use from the actual opening stock.

The same generator writes `packaging_after_2031.grain_return_freight`. The
focused freight test dispatches a single grain lot followed by zero orders.
It checks arriving vehicles, the partially filled final return, a cancelled
return, processing dates and the missing energy when the opening stock is zero.

The November collection case now contains `revised_collection.energy_supply`.
Its no-production replay must reproduce every month's original shortfall.
The tests cover a fuel reserve that occupies all opening stock, both production
delays, whole-batch rounding, constrained storage and shared work. The report
also checks the closing fuel, energy and deposit balances with additional
production to cover monthly storage loss.

The same command also regenerates `energy_supply.storage_comparison` on the
revised route. All three yield histories independently produce the same physical
and monetary report. The energy-loss inverse is checked against integer
rounding boundaries. A small schedule tests the month between final generation
and delivery. Full-horizon and month-by-month settlement replays must produce
identical closing accounts.

## Reproducing the district food study

Run `cargo test --locked --example food_technologies` and
`cargo run --locked --example food_technologies -- /tmp/food-technologies.json`
from the project directory. Inputs live in `fixtures/food-technologies.json`.
The full check regenerates both district and field-rotation reports and compares
their bytes with the published results. The tests cover groundwater carry,
shared abstractions, conditional water reuse, independent power reserve and
seasonal stock recovery. [Study definition](physical-circulation.md#greenhouse-freshwater-and-coastal-production).
