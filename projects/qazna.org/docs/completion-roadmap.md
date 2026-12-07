# Completion roadmap and feasibility boundaries

### Continuous provision and accountable execution

Implemented the [dated replay](development.md#lifetime-provision-and-public-office) for registration, birth, the last living day, selection of an executor and expiry after monthly or quarterly review. It calculates entitlements and role status. Prenatal registrations now persist in PostgreSQL. Registration initiates a treasury transfer to the mother's account. A repeatable daily run settles outstanding prenatal days across registered episodes. Birth registration establishes a child's own entitlement. Daily settlement credits the mother throughout minority and the person directly from the verified date of majority. A private statement separates the mother's receipts for each child. Childhood assessments now take effect by date. The [child reference catalogue](child-provision.md) covers physical needs and local service calendars. Next connect locally approved quantities and unit valuations to the assessed amount, and extend dated assessments to prenatal and postpartum needs. Then authenticate civil events, resolve retrospective corrections, and authorize guardian access separately from entitlement. Reconcile each day's eligible people and fulfilled needs against an independent register; recover missed days after restart and resolve physical shortfalls without cancelling outstanding entitlements. Verify backups through restoration. For live public mandates, establish eligibility and published qualification criteria, verifiable ballots, independent assessment, review of disputes, succession and enforceable service permissions. Keep identifiable pregnancy and family data private.

### Kazakhstan's strategic decision

The first question for Kazakhstan is whether shifting part of its additional productive capacity towards food improves the lives of households while preserving water, soil and the activities displaced by that choice. Chapter 26 of the [book](https://dauletbai.github.io/tartarus/) sets out the author's case. The October 2026 [presidential address](https://akorda.kz/ru/poslanie-prezidenta-kasym-zhomarta-tokaeva-narodu-kazahstana-aktualnye-zadachi-kazahstana-v-novom-istoricheskom-cikle-2894356) already prioritises incomes and agriculture. The comparison concerns how those objectives are pursued and assessed.

| Compare over five years | Evidence and decision criterion |
| --- | --- |
| Existing development trajectory and a modest shift of additional capacity towards agriculture | Use the same population, starting stocks, labour, equipment, basin water and available energy in both plans. Record the industrial production forgone and land rehabilitation obligations. Show each proposed shift separately so the result does not assume an optimal national percentage. |
| Households and workers | Report the share of people whose full food needs can be met, including the lowest income fifth and rural households. In the current system measure affordability after essential expenses. In Qazna measure the physical provision each household can obtain. Use the same food basket and time period. Report seasonal work and real farm earnings separately. |
| Northern rain-fed cropland, southern irrigated basins and western pasture | Compare crop rotations and drought yields in the north, water withdrawals and soil salinity in the south, and dry-year carrying capacity in the west. Site processing against seasonal output, energy, logistics and demand. Publish missing basin or district inputs. |
| A dry year and a weak export market | Show which households lose access, what happens to farm income and which soil or water thresholds are breached. A gain dependent on unsustainable withdrawals or uncosted depletion does not establish a durable advantage. |

#### Five-year allocation, 2027–2031

The [calculation](../scripts/kazakhstan_strategy.py) and [annual results](../research/kazakhstan-strategy.json) compare continuing the 2025 fixed-capital allocation with redirecting 1% of mining capital spending into food handling each year. Amounts are held in 2025 tenge. BNS reports 23.493 trillion KZT of total fixed capital investment, including 3.349 trillion in mining and 1.154 trillion in agriculture, forestry and fishing. These figures include private spending. The exercise holds total investment fixed and counts food handling separately because storage and processing can fall outside agriculture. It assumes that the redirected projects can be deferred. It leaves their lost output and rehabilitation liabilities unpriced. [BNS annual fixed capital table](https://stat.gov.kz/ru/industries/businessstatistics/stat-invest/publications/506328/)

Both plans start with the recorded 2024 national harvest of 3,570,100 t of vegetables and 2,634,600 t of potatoes, unchanged growing area and the same yield path. No extra irrigation water, harvest or opening food stock is credited. The [geographic fixture](../fixtures/geography-baseline.json) also gives 20,633,529 residents on 1 October 2026, including 7,379,371 rural residents. The study keeps this population fixed to isolate the allocation effect.

One annual tranche (33.488 billion KZT) is assumed to equip sites covering ten percentage points of reference harvest, commissioned in the same year with no retirement over five years. Both crops retain the existing model's 85% edible fraction. Treated produce retains 95% instead of 90% of that edible quantity. Treatment consumes 40 kWh, two worker-hours and 0.2 m³ of handling water per raw tonne. The same spare annual resources in both plans could treat 40%, 45% and 50% of the reference harvest respectively. These are design assumptions, not surveyed efficiencies or headroom. Work is divided between crops in proportion to their harvest. The continuation case keeps its recorded industry allocation and the original handling practices. Grain, meat and other food are unchanged in this calculation.

| Year | Additional capital, billion KZT | Equipped share | Treated, million raw t | Additional edible food, thousand t |
| --- | ---: | ---: | ---: | ---: |
| 2027 | 33.49 | 10% | 0.620 | 26.37 |
| 2028 | 33.49 | 20% | 1.241 | 52.74 |
| 2029 | 33.49 | 30% | 1.861 | 79.11 |
| 2030 | 33.49 | 40% | 2.482 | 105.48 |
| 2031 | 33.49 | 50% | 2.482 | 105.48 |

Delivered edible gain before retail = treated raw tonnes × 0.85 × (0.95 − 0.90). Physical access still depends on delivery after handling. A 20% harvest loss in year three cuts the five-year gain from 369,180 t to 353,358 t. Halving spare power in all years cuts it to 237,330 t. Stopping construction after year four leaves the original 369,180 t gain intact and releases 33.49 billion KZT for the original industrial uses. This last comparison concerns the five-year window only. Assets may continue to work after 2031.

Capital spent per additional edible kilogram is 454 KZT in the first plan and 363 KZT with the last tranche omitted. If the sale value of all recovered output falls by 20%, the corresponding normal values required to cover capital alone within five years rise to 567 and 454 KZT/kg. These thresholds exclude operating expenses, the value of displaced industrial output and residual equipment value. Compare locally measured incremental receipts with labour, energy, water and maintenance costs before estimating farm earnings. The model does not assign all proceeds from handling to growers.

The bottom two income deciles together received 9.42% of consumption income in 2025 (BNS table 2.60). If the additional food were physically distributed in proportion to population, it would amount to 17.9 kg per resident **over five years**, including 73,836 t for the lowest fifth and 132,033 t for rural residents. The two groups overlap. This allocation is a benchmark, not observed uptake or a count of well-fed households. Estimating coverage of a complete diet needs regional food prices, essential non-food outlays, initial consumption by group and delivery losses. Comparing occupied sites also needs labour, basin water, soil condition and displaced industrial production on the same geography. [BNS income distribution, table 2.60](https://stat.gov.kz/upload/iblock/550/a2ymijzzymcwo0pxwkudo6trawiowutb/%D0%A1-05-%D0%93%20%28%D1%80%D1%83%D1%81%29%20.pdf)

Run `python3 scripts/kazakhstan_strategy.py` from the project to verify all published years and the zero-gain, constrained-power and idle-capacity cases.

### Food provision priorities

1. Use the [geographic baseline](geographic-baseline.md) and [world food and land study](world-food.md) for population, initial agricultural constraints and harvest variability. The existing regional grain calculations cover normal and adverse harvests.
2. Assemble comparable national household, land, water and industrial baselines for the strategic comparison. Disclose where district or household observations are unavailable. Publish the range supported by the data.
3. Keep the [Kazaly flour programme](world-food.md#what-reached-kazaly-district) as a worked example. If a field partner offers linked producer and receiver records, those can test daily continuity. Extend the same check to alternative routes if dated capacity and common-terminal records become available.

## National implementation order

1. **Align the population and production calendar.** The [national grain replay](organism.md#national-grain-reconciliation) now carries local needs into five years of food targets and verifies physical flows and settlement. The [regional depot replay](organism.md#regional-grain-receipts) accounts for arrivals, missed deadlines and carried lots. Next, constrain the required regional departures by available vehicles, drivers, energy and competing services on the same calendar.
2. **Close competing uses.** Put food, water, care, education and their shared energy, labour and equipment on one dated balance. Reconcile opening stock, sustained output, reserves, imports and terminal obligations. Preserve unknown norms and missed deadlines by population group.
3. **Measure real growth.** Compare two feasible national plans on the same population, time, units and resource boundary. Count usable final provision once; show lost capacity, displaced production and reserve depletion separately. Specify how changes across different goods would be evaluated before proposing any conversion to tenge.
4. **Seek independent reproduction.** Publish assumptions, competing plans, failure cases and settlement histories. Researchers can contribute local observations. Consequential adoption would require a separate state-level public decision and governance arrangements.

The engineering packages below support these gates. The national research sequence takes priority over a local product rollout.

## Delivery sequence after the contribution study (27 November 2026)

| Package | Verified starting point | Next deliverable and acceptance gate |
| --- | --- | --- |
| 1. Reviewed versions | Rust and PostgreSQL persist versioned scenarios, review decisions and immutable history. | Reuse generation checks and request replay for contribution terms. Link every offer to its approved schedule version. |
| 2. Physical provision and circulation | The extended 60-month candidate and service studies track physical constraints and monetary balances. | Bind dated work and award commitments to the relevant lots, workforce, region and treasury. An extra award cannot consume protected provision. |
| 3. Population and norms | Age cohorts, regional person-days and versioned parameters feed care and education studies. | Calibrate with a partner and document missing observations. Define accessible criteria for work and school awards, appeals and participation without a score. |
| 4. Replanning and commitments | Incident revisions, coordinated repairs and limited reserve releases exist. The contribution study now checks overlapping fixed payments across periods. | Funded offers now support resident decisions, withdrawal, partial settlement and closure. Scheduled offers now check dated specialist and equipment availability, protect the shift through settlement and report the limiting resource. Replacement shifts now require a fresh resident decision and preserve the original pay reserve. Reported equipment outages now block overlapping bookings and flag affected commitments. Cross-date changes check both resource calendars and attribute confirmed work to its agreed date. Operators can now compare declared capacity, current and proposed shifts, open outages and free intervals across seven UTC dates. The live operator calendar now finds whole-shift openings for an accepted assignment and submits a selected interval for resident review. An all-date queue compares agreed and proposed shifts and lets operators withdraw an unanswered generation. The next calendar workflow is to identify proposals affected by a newly reported equipment outage directly in this queue. |
| 5. User workflows | The preview displays national indicators, household examples and individual provision and work-pay scenarios. The service exposes private standing and dated statements under separate mandates. Residents can see assessed quantities, allocations, confirmed earnings and receipt evidence. | Residents can now trace a funded offer to confirmed hours and posted pay. Design a correction and appeal workflow with reviewed decisions and preserved history. |
| 6. Release and external comparison | Disposable PostgreSQL, restart/restore exercises and HTTP replay already run. | Measure concurrent holds and mixed-role traffic against explicit latency and throughput targets; rehearse restore and reconcile obligations. Compare results with a partner on shared inputs. |

The public example already distinguishes protected provision, pending work pay and awards. The private statement shows actual allocations, confirmed hours, funded holds and posted work payments. Packages 4 and 5 now protect the maximum quoted pay before acceptance. The next capacity check should preserve this guarantee and keep discretionary awards separately identifiable. Give the reviewer a trace from a refused offer to its dated constraint. Use keyboard navigation, plain-language reasons and scoped sample records. Before enabling changes, test participant isolation, accessible appeals, duplicate submission and operator approval. Public access to live resident records requires a separate deployment and privacy review.

#### Treasury interface

The local entry and research pages now use [Axum](https://docs.rs/axum/) and [Askama](https://askama.rs/en/stable/). Templates compile into the Rust binary. The red shanyrak links to access, with a text alternative, visible keyboard focus and a heartbeat trace that sweeps left to right on the same 1.83-second cycle. The author-approved Adam artwork supplies the translucent red shanyrak and travelling pulse; stationary side lines and the surrounding ring are absent. Both animations respect the system reduced-motion preference. The pulse has no connection to ledger health. Every navigation, form and comparison works without client-side scripts. The public preview runs without a ledger. On the local service, a separately configured observer key authorizes one read-only aggregate snapshot. Operator, reviewer and attestor credentials are outside this form. The live observer service and household trial retain their single-request access checks. The separate loopback preview supports a demo administrator with a generated launch password and a one-hour, revocable browser session. Its national overview uses the geography baseline and BNS tables on age, health and education. The separate simulation reads the published resident scenarios and circulation replay. It also displays the two fictional opening household statements and the food study.

The public study now follows the five-year handling gain through a selectable 0%, 10% or 25% delivery loss. In the reference harvest, 369,179.65 t at the storage exit becomes 332,261.685 t at 10% loss, or about 16.10 kg per resident over five years under equal sharing. Production scenarios and loss assumptions are independent. The comparison counts edible mass and cannot establish actual deliveries or affordability. Each selection reads the same published calculation that the offline checks reproduce.

The public resident statement at `/resident-example` implements the read-only contribution demonstration with four fictional profiles. Seven cases distinguish reserved work, settled payments, discretionary awards, and physical or treasury shortfalls. The calculation covers a single period with two shifts considered together. An allocation establishes a modeled entitlement. Evidence of physical receipt is a separate milestone.

Public pages link directly to the study, sample, or sign-in from the entry page. The observer snapshot and private household statement display the top navigation after a successful key check. The sticky header keeps links in one row on desktop. On mobile the menu button opens a right-hand drawer.

The [two-family statement trial](development.md#two-family-statement-trial) verifies household-scoped reads, replacement of a lost key without losing entitlements, and append-only revision of confirmed hours through restart. Each person's living and creative-development entitlement is independent of employment. Work uses accepted local terms by occupation and qualification. This trial covers two fictional families in a separate database and does not register people. The [membership API](development.md#portable-resident-standing) now exercises individual and delegated reads of standing, assisted key replacement and portable responsibility. On the local service, residents and representatives can read their current membership record in a browser with the same key checks as the API. The [daily statement](development.md#private-daily-statement) has separate, revocable authority for a resident and a representative. Confirmed earnings can now be [reserved and paid](development.md#paying-confirmed-work) from existing treasury funds. Overpayments after a correction remain visible for review. A resident can now accept or decline a [funded offer](development.md#funding-a-work-offer). The [scheduled offer](development.md#booking-a-specialist-and-equipment) now books the specialist and optional equipment together with pay. The [change workflow](development.md#changing-an-accepted-shift) lets the resident compare bookings, keep the current shift or accept new hours and equipment. The [equipment outage register](development.md#reporting-an-equipment-outage) flags affected shifts and supports restoration after inspection. The [cross-date workflow](development.md#moving-work-to-another-date) retains the original living provision and reserves pay once. Each shift currently fits within one UTC day. Independent identity proofing, correction and appeal remain open. Translate the layouts before resident usability trials.

## Strategic priorities

The strategic question is whether common productive capacity can sustain dignified provision throughout life as paid work changes. The decision rule, the circulation of existing measure and the renewal of real resources must be examined together.

| Stage | Decision | Evidence |
| --- | --- | --- |
| 1. Equal standing | How does provision change when paid hours fall while needs persist? | Compare the purchasing gap by group under different levels of income replacement and an entitlement based on need. The first calculation holds output and total means fixed. |
| 2. Continuous circulation | How much opening measure keeps a growing five-year circuit functioning with delayed settlement? | Exact opening bounds, dated replay and a one-unit-short counterexample for each of four settlement delays. |
| 3. Continuity in the physical economy | Can the same groups actually receive provision on time and can depleted capacity be restored? | Bind the access and delay cases to the existing physical capacity and demographic schedules. Record shortfalls by group and period, reserve recovery and delayed provision separately. |
| 4. Independent comparison | Does the proposed rule improve outcomes under local conditions? | Compare a partner's existing provision, benefits and administrative effort with the new rules on common inputs. Publish assumptions and conditions under which existing practice performs as well or better. |

[Calculations for stages 1 and 2](organism.md#five-year-circulation-and-access) · [Existing physical studies for stage 3](physical-circulation.md) · [Evaluation terms for stage 4](pilot-charter.md#comparison-and-decision).

The [joint care study](organism.md#when-automation-a-staffing-outage-and-slow-circulation-coincide) completes a first 60-month test of stage 3. Remaining work is to model the resources and time required for recovery and compare ways of protecting continuity during the outage.

**Sector work resumes when it can change a named decision.** Fuel tank sizing, storage leakage, generator availability, local crop yields and delivery coefficients belong with a partner's observations. Preserve the existing demonstration cases and regression tests. A new hypothetical coefficient alone supplies no reason to extend them. [Partner brief](pilot-charter.md#first-engagement).

## Completion scope and remaining work — 12 November 2026

The selected extended integration now joins 31 resources, 44 processes and 60
monthly periods with original food ages, finite capital, packaging recovery and
exact circulation. Reviewed runtime versions, restart/restore and invalid-capacity
cases cover this bounded candidate. This closes package 2's selected integration
gate; it does not establish an efficient or indefinitely self-renewing economy.
Two explicit findings move into package 4: surplus packaging disposal and terminal
concentration of the fixed schedule's working measure in the common treasury.
No reset, hidden issuance or automatic redistribution resolves them. Four packages
remain. Approved research versions still do not change actual inventory or money.

Package 3 now has a bounded Rust registry and monthly age-cohort projection:
source/version/unit/interval checks, three illustrative demographic variants,
unknown need propagation and immutable runtime demand binding. The full upstream
candidate rejects the increased projected demand rather than hiding unmet need.
A separate finite-stock water-component fixture exercises accepted review and
restart/restore. Regional person-day partitions and joint pregnancy/care profiles now bind to
physical needs, with local-shortage rejection. A separate 60-month service graph now connects care and education to shared
workforce, rooms, equipment, training and construction with exact operating inputs.
Lifecycle transitions, sex-specific fertility, full upstream integration, regional
routes, source calibration and engineering inputs remain open;
package 3 is not complete.
Controlled future availability revisions and bounded unstarted-batch repair now
preserve accepted history, ongoing training and human needs. Package 4 has this
first reviewed repair path, including failed recovery. Incident declarations now
persist independently of repair; matching approved service and settled circulation
versions can be linked without claiming observed recovery. Compatible declarations
can now be combined with preserved lineage; correction and withdrawal retain all
history. The extended-absence case exhausts nine single-batch dates and exposes a
future care gap. This closes the bounded incident-combination/correction gate.
Coordinated repair now searches up to four unstarted batches with fixed staff and
equipment reserve floors. A two-region case succeeds only when both courses move;
physical/monetary prefixes remain fixed and reviewed versions survive restoration.
This closes the bounded multi-batch/protected-headroom gate. Emergency releases
now attach exact pool/period draws and recovery deadlines to open incidents, with
operator approval and unchanged need. Four reserve pools cover a two-period
shortfall without changing work or physical flows; full headroom is restored at
the declared deadline. Real service shortages and missed recovery still fail.

The repeated-cycle diagnostic gate now carries stocks and account balances without
reset. The 60-month candidate passes but direct extension fails at month 60 on
energy. Without explicit renewal its second monetary cycle also stalls; treasury
renewal from existing measure sustains the ordered monetary pattern for three
cycles, while leaving the physical failure visible. Partial-share concentration
remains a separate failing test. See physical-circulation.md for exact results.

The first prospective extension now covers 63 months. A revision at absolute
month 57 schedules fuel extraction and generation before food dispatch across the
boundary. The physical and payment histories before 57 and the original reserves
required at month 59 pass continuation checks. Eight treasury transfers cover the
revised payment suffix from existing balances. This experiment consumes carried
food reserves; it does not yet renew them for a second agricultural cycle.
See the [extension results](physical-circulation.md#three-additional-months--19-november-2026).

The full sixth year now passes with a newly sown harvest, nine terminal food
reserve floors, replacement of all retiring equipment cohorts and fully funded
payments under two packaging policies. It is a separate prospective plan from
the same five-year parent. Another year of the same packaging use exceeds the
remaining material even with immediate, unlimited processing capacity.
See the [harvest comparison](physical-circulation.md#sixth-year-harvest-and-reserve-renewal).

The operator can now propose and separately approve treasury allocations tied
to a physical generation and a circulation generation. The approved scenario
retains allocations across continuations. Offline reference calculations for
63 and 72 months independently verify every transfer and final balance.
The live ledger stays separate. See [reviewed funding](architecture.md#reviewed-treasury-funding).

### Engineering evidence supporting the demonstrator

The versioned plan, exact circulation and historical replay are working for the
selected cases. The production plan and the population projection still make
different assumptions about what people need. Closing the original payment
schedule cannot resolve this mismatch. The [supply deadline study](physical-circulation.md#population-demand-and-supply-deadlines)
now quantifies it for two commodities over 60 months, including a shortfall that
persists even if all production starts are rescheduled within the existing graph.

1. Establish common demand, calendar, physical units and opening conditions.
   The [January predecessor-year case](physical-circulation.md#january-provision-from-the-previous-harvest)
   traces both deliveries back to sowing and preserves the failed original case.
   The crop study now verifies the full five demand years after the opening boundary.
2. Recalculate the whole production plan against that same demand, keeping
   finite inputs, reserves and shared capacities. With the original feed target and
   restored stocks, the five existing sowings fall at least 4,186,128 hectare-seasons
   short. The [field rotation study](physical-circulation.md#five-years-of-deliveries-under-field-rotation)
   now gives three grain plans under changed land, yield and monthly irrigation.
   The [upstream check](physical-circulation.md#shared-inputs-for-the-six-grain-seasons)
   carries ore, wrapping and power inputs across the predecessor boundary. Equipment
   replacement and built storage miss dated deadlines on the original schedule.
   The [joint construction and payment replay](physical-circulation.md#scheduling-construction-and-payments-together)
   closes both gaps for the three grain yields through December 2031. The [packaging continuation](physical-circulation.md#packaging-after-december-2031)
   carries those materials and equipment lives into 2032–2037, quantifies the
   first shortfall and tests dated collection. The [grain return-freight study](physical-circulation.md#grain-deliveries-and-return-freight-for-wrapping)
   now allocates whole trips, work and energy on the collection calendar.
   The [freight energy replay](physical-circulation.md#energy-supply-for-grain-freight)
   supplies that timetable with finite fuel and expiring equipment, including a
   storage-loss sensitivity. The [fuel storage comparison](physical-circulation.md#storing-fuel-and-renewing-power-modules)
   now schedules replacement generators and verifies the dated service payments
   from carried account balances for both strategies. Tank capacity, losses and replacement-unit availability await local operating data.
   The separate
   [district portfolio](physical-circulation.md#greenhouse-freshwater-and-coastal-production)
   quantifies alternative food and water routes. Integration needs a shared energy,
   feed, freight and nutrient-demand allocation.
3. Use that scenario for operator review, revision, recovery and a reproducible
   release. Regional calibration and additional sectors extend the scope of
   the result. Reopen reusable packaging when addressing its measured gap is
   necessary for the chosen horizon. The seventh-year counterexample remains.

The effort range below remains a planning estimate, not a new deadline.

The target for this estimate is **research demonstrator v1**: a reproducible,
bounded five-year scenario with linked provisioning, physical capabilities and
accounting; selected food chains and demographic profiles; explicit inputs and
uncertainties; a small operator-facing service; and documented failure cases.
The 100-million population is an aggregate demand scenario, not evidence of
100 million concurrent users. This target is not a complete representation of all
national sectors or a production monetary system.

| Remaining package | Acceptance gate | Estimated focused engineering days |
| --- | --- | ---: |
| 1. Persistent physical scenario foundation — implemented | Dated and capital/seasonal inputs, reviewed versions, pinned selected stocks and restart/restore; monetary association continues in package 2 | — |
| 2. Join extended physical and monetary plans — implemented for selected candidate | 60-month runtime fixture, origin-preserving food, upstream production, finite capital/recovery and exact payments; independent balances and rejection of infeasible capacity changes. Efficiency, deficit quantification and repeatable policy continue in package 4 | — |
| 3. Input and population registry — bounded foundation implemented | Exact monthly cohorts, registry metadata, unknown needs and reviewed binding implemented. Regional/life-stage needs, shared service capacity and local-shortage gates implemented. Remaining: source calibration, lifecycle transitions, regional routes and engineering coefficients | 6–10 |
| 4. Close the rolling feedback experiment — bounded service repair implemented | Exact revisions, single/joint-batch repair, protected service reserves, durable incident lineage and matching reviewed circulation implemented; emergency release/recovery is implemented; sixth-year provision and reviewed treasury renewal are implemented; seventh-year packaging supply remains open. Decisions use observed state, retain commitments, replan after declared outages/demand changes, report shortages without inventing goods, and pass sensitivity/adversarial cases; optional solver outputs independently verified | 4–7 |
| 5. Expose the demonstrator's workflows | Small operator/reviewer interface, synthetic participant scope, intelligible reasons, correction/dispute examples, approval and audit history, accessible navigation; no claim of production identity/enrollment | 7–12 |
| 6. Freeze and reproduce a release | Clean deployment, recorded workload envelope, sustained/restart/restore and fault exercises, dependency/privilege review, versioned evidence and known limitations, release guide and runnable demonstration | 4–6 |

**Total planning range: 21–35 focused engineering days**, approximately **5–7
working weeks** for one continuously available full-time implementer at five days
per week. The calculation-focused packages 3–4 total **10–17 engineering days**;
packages 5 and 6 add **11–18 days** for the service and release. This is a rough
human-equivalent effort estimate, not a promise of autonomous agent work or a
calendar completion date. Decisions, missing source data, failed acceptance tests,
review findings and interruptions can extend elapsed time. Re-estimate after each
merged package instead of adding indefinitely to the scope.

Assumptions: existing Rust/PostgreSQL architecture retained; no model training,
new distributed platform, nationwide integration, production participant identity
or full sector census in v1. Independent external reviews, empirical food/industrial
measurements and institutional approval are outside these effort totals.

For an **all-sector national model**, there is no defensible completion date yet:
health, education, housing, regional transport and other production chains still
need agreed scope, usable data, validated coefficients and independent review.
A **voluntary shadow pilot** additionally needs an operator, participants,
measurement procedures, privacy/security safeguards and operational support.
Its calendar cannot be derived from the code alone. Deployment to a state or to
billions of users is not the next six-week deliverable.

Evidence used in this estimate: `src/api.rs` and current 16 KiB body limit;
`src/draft_service.rs` and existing atomic operator application;
`src/rolling.rs` (offline fixed-prefix models); `src/dated.rs` and
`src/scenario_service.rs` (persistent dated-state command replay);
`migrations/0013_dated_scenarios.sql`, `0014_model_scenarios.sql` and
`0015_coupled_scenarios.sql`; `src/coupled.rs` and `src/coupled_service.rs`;
`docs/development.md` (actual tests); and the absence of a participant product UI.
Existing backup, privilege and draft tests cover the new dated-state boundary;
the selected extended coupled integration is tested; empirical-evidence gates remain open.

## Earlier implementation order and bounded results

Already implemented: exact accounting and physical/payment checks; a 1,825-period
coupled synthetic model with 22 dimensions and 21 processes; fixed-delivery plan
trimming; causal reserve-route feedback with delayed commitments; and independent
checks of idempotency, feasibility and accounting conservation; and a common
opening balance certificate across six disruption schedules; and constructed fuel
reserves with losses, restart protection and refill across seven scenarios; and
an isolated dated-food/transport/maintenance submodel with 32 five-year runs; and
seven complete lifecycle/circulation scenarios with a fixed-buffer counterexample;
and a target preserved-food design with constructed storage and restart allowance;
and two-phase daily maintenance with independent paused-work checks;
and an offline nutrient/order annex with pinned food-composition data, per-profile
constraints, bounded menu search and mode-specific service requirements.
Seasonal crops, automation, upstream production, finite-life capital, rolling
commitments and constituent conservation have since been implemented as bounded
offline annexes (merged PRs #5–#8). The current dated-state stage preserves original
food origins, expiry, pending harvest and movements across checkpoint restoration.
Current validation is recorded in [development](development.md); published CI
results are distinct from local checks. The runtime API now exposes reviewed
dated, capital/seasonal and derived circulation
versions; the selected extended integration now has a reproducible runtime fixture.
These results cover the declared synthetic model, not national deployment.

The author's current priority is independent calculation and testing before
external approaches. No partner, investment or paid model call is a prerequisite
for the following sequence. The table distinguishes completed bounded experiments from remaining work.

| Order | Work package | Why it is still needed | Completion evidence |
| --- | --- | --- | --- |
| 1 — bounded experiment implemented | Common opening measure across six disruption schedules | Same initial money/assets now tested; physical reserves are fixed rather than optimized; uncertainty beyond the declared family remains open | Exact worst-prefix witnesses, independent replay of every scenario, one-unit-less necessity checks and equal-observation physical prefixes; see the common-funding results |
| 2 — bounded experiment implemented | Joint planning of reserves, routes, replacement and training | Eight feedback policies × six paths now compared with equal initial assets and exact terminal/cash checks; general design optimization remains open | Zero transport-only food deficit with additional produced equipment; minimax shortage reaches a verified energy-outage lower bound; see joint-planning evidence |
| 3 — integrated lifecycle experiment implemented | Energy continuity, expiry, transport loss, maintenance and changing demand | Constructed reserves and integrated dated-food/transit/service traces with monetary replay are tested; preserved-food source profiles, nutrient/last-mile calibration, specialist capacity calibration and runtime integration remain open | Explicit dated lots/loss events; no expired or destroyed output delivered; partial failures, recalls, disrupted routes and revised needs with no rewriting of past provision |
| 4 — nutrition/order submodel implemented | Cohorts, additional services and evidence-backed coefficients | Two synthetic adult profiles and explicit preparation/delivery choice now work offline; seasonal cereal/feed and a bounded automation/distribution graph now work; retained nutrients, national demography, regional calibration, health and education remain incomplete | Versioned input registry with units, region, year, source and uncertainty; age/cohort transitions, voluntary qualification pathways and service capacity; distinguish synthetic and calibrated runs |
| 5 | Reviewed integration into the live Rust service | Reviewed runtime versions and the selected extended fixture now exist; broader calibration remains | Versioned scenario snapshots and drafts; stale-state rejection, atomic application, restart/retry and independent replay; no solver or AI authority to post or issue measure |
| 6 | Participant-facing demonstrator and operational completion | Machine credentials are not resident identity; disputes, corrections and UI are incomplete | Scoped resident/organization access, evidence custody and dispute resolution, compensating events, accessible role-specific UI, overload and disaster-recovery tests; independent review before any consequential pilot |

### Implemented bounded calculation: common opening measure

For a declared finite scenario set Ω and fixed scenario schedules, let
`C[a,ω,t]` be cumulative net inflow at account a through event t. A common opening
vector sufficient for all those schedules is:

```text
E[a] = max(0, max over ω in Ω and event prefixes t of -C[a,ω,t])
```

This is the componentwise minimum for those fixed schedules with no extra
rebalancing or later issuance. It is not a global monetary optimum or a guarantee
for events outside Ω. Verify it against an independent replay and small exhaustive
cases. Changing routing or payment order changes the schedules and requires new
bounds. Causal decisions must remain equal while observations are equal; choosing
an action from a scenario's hidden future is forbidden.

The maintained report now compares service coverage, opening measure, fixed reserve
quantities and disposal using the **same** initial funding and asset basis. It
includes simultaneous power/transport/capacity failures and delayed recovery.
See [common-funding evidence](physical-circulation.md#common-opening-measure-across-bounded-disruption-scenarios). If full provision is physically impossible,
report the deficit and the governing constraints. A subsequent optimizer may then
trade among declared service/reserve objectives without changing human rights or
inventing inputs. Calibration and the runtime safety gates remain necessary.

## Earlier assessment and milestone record

Initial assessment: 4 November 2026. Baseline: `3f4a028` (v0.10.0).
This is a source/documentation review, not an independent security audit or a new economic validation. The baseline passed 86 PostgreSQL, 3 Rust and 11 Python tests, HTTP restart checks, five strict-evidence cases and two accelerated actor exercises. Those results cover specified synthetic cases only.

## What completion means

There is no credible single percentage for a completed national monetary system. Use separate deliverables with explicit acceptance gates:

1. A reproducible research demonstrator: implemented mechanisms, assumptions, failure cases and limitations can be inspected and repeated.
2. A bounded voluntary pilot: a named operator, participants, resource category, governance rules, safeguards, support and exit procedure are in place. Prefer shadow accounting before any authority over real provision.
3. An operated service: measured reliability, recovery, security, accessibility, maintenance and accountable institutional ownership.
4. A wider economic proposal: independently evaluated rules, transition costs, institutions and evidence from pilots. Software readiness cannot establish public consent or predict adoption.

The present implementation is a research core. It is not yet a complete self-service product or an approved monetary regime. Ongoing maintenance and incident response remain necessary after any release.

## Implemented foundation

Rust/Tokio/Axum and PostgreSQL/SQLx implement exact accounting, atomic reservations, needs, recipes and capacity, completion and losses, provenance, reviewed drafts, durable coordination and aggregate observation. The operator retains execution authority; model commentary cannot apply actions. Strict evidence mode separates inspector, custodian and recipient credentials and blocks unattested or disputed resources. The book and code now cross-reference each other; the Russian HTML reading edition is public.

## Initial blocking work and acceptance evidence

This baseline checklist is retained for traceability. The v0.11 and research
updates below record partial closures; the current work order above governs
implementation.

| Priority | Work | Current gap | Acceptance evidence |
| --- | --- | --- | --- |
| P0 | Pilot charter and participant rights | Scope, governance and accountability are not an operational agreement | Written scope, voluntary entry/exit, support, appeal, stop criteria and named decision owners; no deprivation for refusing a model recommendation |
| P0 | Basic provision and accounting policy | Need registration is independent of money, but `reserve_in` in `src/provisioning_service.rs` requires sufficient available measure | Approved, versioned rules for allocations, treasury replenishment/circulation and shortages; test a person with zero balance and available food, a depleted treasury, and insufficient physical food without silently issuing money |
| P0 | Fair allocation and norm governance | `src/planning_service.rs` follows caller-listed order; no adopted social priority rule | Explicit urgency, minimum coverage, waiting-time and exception policies; explain every denial; test order manipulation and chronic exclusion under scarcity |
| P0 | Identity, ownership and key lifecycle | Broad operator token, locally configured attestors, no real-world independence proof | Resident/organization scope checks, appropriate authentication, enrollment review, revocation and rotation; cross-account denial, compromised key and colluding enrollment scenarios |
| P0 | Evidence custody and disputes | Digests do not authenticate documents; disputes block but have no resolution path | Retained source evidence, measurement/provenance checks, independent review, deadlines and auditable resolution; test false output, coercion, duplicate claims, lost evidence and malicious dispute blocking |
| P0 | Corrections and recovery of business mistakes | Append-only records lack a complete compensating workflow | Linked correction events for wrong needs, receipts, assignments and amounts; prevent duplicate compensation, preserve originals, and distinguish accounting reversal from physically returning goods |
| P0 | Runtime privileges and privacy | DB owner can bypass constraints; participant access/retention rules incomplete | Separate migrator/runtime/audit privileges, data minimization, protected transport and secrets, restricted evidence access; demonstrate runtime cannot alter schema/history and logs do not expose secrets or private needs |
| P0 | Backup and outage continuity | Process restart is tested; disaster recovery is not | Restore into an isolated environment, reconcile histories and physical holds, exercise database loss and network outage; choose and measure RPO/RTO, plus an offline continuity/reconciliation procedure |
| P0 | Small usable interface | Local entry, public study and observer snapshot exist; resident and reviewer workflows remain open | Resident needs/receipt/dispute, operator draft review, inspector evidence and auditor views; accessible language-aware flows, understandable reasons and assisted access without a smartphone |
| P1 | Physical resource lifecycle | No complete transport, expiry, quality, recall or return model | Lot location/custody and timing, partial deliveries, expiry/quarantine, quality and units; exercises for spoiled food, delayed transport, rejected receipt and recalls |
| P1 | Production realism | Immutable recipes and daily capacity do not model all real constraints | Maintenance, downtime, staffing, energy/waste, replacement inputs and multi-stage dependencies; conservation and feasibility checks on observed pilot processes |
| P1 | Planning quality | Bounded greedy proposals, no recursive/global optimizer | Versioned deterministic inputs and constraints; compare baseline with optional HiGHS solver; independently validate feasibility, explain infeasibility, bound runtime and preserve safe manual operation |
| P1 | Operational limits and observability | No demonstrated external workload envelope or complete incident process | Per-scope quotas, admission limits, queue budgets/coalescing, external alerts, runbooks and support ownership; overload, slow DB, storage exhaustion and sustained concurrency tests against declared targets |
| P1 | AI evaluation and service model | A few synthetic live reviews are not a measured reliability claim | Versioned labelled evaluations for unsupported claims, missed shortages, injection and latency; model/config provenance, cost limits, privacy review and deterministic fallback; retain operator approval |
| P1 | Release and independent review | CI and license inventory exist; release/maintenance process incomplete | Reproducible deployment instructions, migration rehearsal, dependency/security review, release provenance, incident channel, independent security/economic review and closure of critical findings |
| P2 | Multi-site scale and federation | No measured nationwide workload or cross-region consistency | Adopt only after pilot evidence; test partition behavior, cross-domain reservations and duplicate prevention, regional recovery and realistic operating costs |

P0 means required before assigning the system consequential authority over real participants or assets. P1 work is scoped to the pilot: perishable goods need expiry controls before that pilot, not afterwards. P2 is not a prerequisite for a small shadow experiment.

## Decisions that must not be silently encoded

- What the accounting unit represents and why a given resource requires a given measure.
- Who approves norms, changes them, audits that authority and hears appeals.
- Whether and how basic provision is funded when the resident or treasury lacks measure. Current demo issuance is a fixture, not policy.
- How measure circulates from providers through the treasury, how capacity growth and depreciation are verified, and whether any issuance/redemption is permitted.
- How scarce physical resources are prioritized without inventing resources through accounting.
- Who can stop a participant, unit or system; how essential provision continues during a dispute or outage.
- What is necessary to know about a person, what must remain private, and how corrections coexist with retained transaction history.

These require accountable human decisions and appropriate independent review. An optimizer cannot choose a definition of justice from physics, and a language model must not infer authority from its confidence.

## Historical shadow-exercise sequence

1. Agree on a narrow shadow-pilot charter and resolve the basic-provision/treasury gap in executable examples. Define acceptance and stop rules before adding functionality.
2. Implement identity and scoped access, independent enrollment, revocation, evidence custody and dispute/correction events as one coherent trust boundary.
3. Separate database privileges; rehearse backup restoration and offline reconciliation; expose the flows through a small accessible interface.
4. Model the selected resource's actual lifecycle and run mixed cooperative/adversarial exercises. Include honest mistakes, inaccessible recipients, staff absence, collusion, operator abuse and shortages, not only malicious outsiders.
5. Run the voluntary shadow pilot with independently checked measurements. Compare delivered coverage, waiting time, waste, administrative effort, exclusion/errors, appeals, recovery and cost against an agreed baseline. Specify thresholds, observation period and review method before evaluating results.
6. Decide whether to continue, revise or stop. Add optimization, broader categories or multiple sites only where measured constraints justify them.

Keep the existing modular Rust application and PostgreSQL. Identity and interfaces do not require replacing the core. Do not add Kafka, Temporal, extra databases or autonomous AI agents solely to match an organism metaphor; introduce infrastructure only against a measured requirement. The book's infrastructure table describes candidates, not the current deployment.

The eOtinish review date of 16 November 2026 is an administrative milestone, not evidence of acceptance or a production-readiness deadline. A credible demonstrator, limitations register and pilot protocol are better deliverables than an unsupported claim of completion. No calendar estimate is reliable until pilot scope, staffing and decision owners are agreed.

## Human behavior and the book

The author's latest reflection questions near-term social adoption and frames the work as a contribution to future generations. This is a motivation and governance concern, not an empirical forecast that adoption is impossible for a century. Technical feasibility, institutional acceptance and personal meaning should be discussed separately.

A viable pilot must not require every person to become morally perfect. Design for mixed motives, errors, disagreement and abuse, including misconduct by administrators and inspectors. Safeguards should constrain actions rather than score a person's moral worth. Basic provision must not depend on agreeing with the author, accepting a spiritual account, or being designated enlightened.

The organism analogy is useful for feedback, redundancy and repair, but social participants retain autonomy, consent and equal standing. Neither a single operator nor an AI brain should become an unaccountable source of truth. Refusal to join a pilot is not evidence of immorality.

A meaningful outcome can be a reproducible example that helps a willing community and records where it fails. This does not promise universal adoption and does not require declaring other people incapable of change. The book can preserve the author's personal convictions while clearly separating them from historical evidence and testable economic claims.

## Review anchors

- [Architecture](architecture.md), [organism principles](organism.md), [organism audit](organism-audit.md).
- [Norms and planning](norms-and-planning.md), [evidence](evidence.md), [AI safety](ai-safety.md), [security reporting](../SECURITY.md).
- `src/provisioning_service.rs`: resource availability and accounting gate.
- `src/api.rs` / `src/main.rs`: machine credentials, local service boundary and worker operation.
- `src/coordination_service.rs`: lease/retry behavior; `scripts/exercise.py`: synthetic recovery checks.

This roadmap does not change the book, economic policy, execution permissions or runtime behavior.

## Implementation update: v0.11

[Recovery and access](recovery-and-access.md) implements principal revocation, scoped evidence reads, runtime privilege separation and a logical restore rehearsal. [The shadow charter](pilot-charter.md) records the author-delegated scope and modelling choice. These are partial closures of the corresponding rows, not completion of OIDC, disputes, corrections, production backup operations or a real pilot. The remaining roadmap stays open.

## Research update: 6 November 2026

The [architecture/test review](architecture-review.md) updates implementation
evidence and test gaps. The [AI economic research brief](ai-economic-research.md)
maps four organizations' research to Qazna work packages E1–E6: reproducible
scenarios, independent multi-period circulation, policy comparisons, replaceable
AI advisers, minimized outcome measurement and participant-safe operation.
These are research/engineering requirements, not implemented features or grants.
Prioritize E1/E2 and the participant safeguards before claiming economic effects;
use E3/E4 to separate policy improvements from model assistance. All adopted
legacy runtime mechanisms must be reimplemented in Rust. Corporate research
funding is an optional route, not a dependency for the deterministic core.

## Independent computational work — 6 November 2026

Proceed without external applications, investment or a model provider. Completion
of this stage means an executable, reproducible specification with checked proofs,
negative cases and explicit scope; it does not mean that mathematical testing can
establish real-world social adoption or erase missing inputs.

Implemented in this block: exact primal/dual and infeasibility certificates,
time-expanded resource matrices, delayed production, fixed-cycle liquidity
bounds, two integer distribution references and continuous strict-evidence HTTP
trials. See [mathematical verification](computation-and-ai-costs.md#exact-mathematical-verification-and-five-year-resource-study).
The experimental algorithms are not connected to ledger authority.

Remaining computational acceptance gates:

1. Specify a complete, repeatable circulation schedule with economically justified
   edges and funding continuity. Verify every account prefix, growth/change in
   capacity and disconnected-region scenario; do not add a disguised fee or tax.
2. Extend the model beyond fixed-population synthetic boundary supplies: cohort
   transitions, independently sourced assumptions, staffing/education pipelines,
   upstream inputs, transport times, infrastructure replacement and expiry.
3. Add a multi-period optimizer with independently checked feasibility/certificates,
   or a feasible bound and honest gap where exact optimality cannot be certified.
   Full basic provision, choice and worst-group outcomes need separate objectives.
4. Compare scarcity policies including temporal exclusion and indivisible resources;
   do not adopt either rounding algorithm merely because it has one good property.
5. Close existing software P0 gaps (identity, corrections/disputes and interfaces)
   before consequential use. Test them against independent oracles and adversarial
   combinations, then measure resource limits under increasing actual load.
6. Produce a repeatable completion dossier that distinguishes theorem, code test,
   synthetic model and empirical input. External model review can then challenge
   the results without being necessary for their reproduction.

The current 1,825-period example has 100-million-person-sized aggregate numbers,
not 100 million simulated actors. Its baseline certificate concerns total meals
under declared constraints; it is not a proof of the whole proposed economy.

## Independent computational work — 7 November 2026

Gate 1 now has an explicit **candidate** for a complete toy circulation: common
productive units account for intermediate obligations and the population's
unconditional provision entitlement. One treasury disburses daily needs; residents
spend the day's provision and end each modelled period at zero. Public timing
reserves, not personal saving balances, cover delayed receipts. This assumption is
not a tax added to private income and is not enacted as an autonomous API policy.

Implemented exact finite-schedule prefix bounds, rejection without changing funds,
1,825-period same-day/delayed/growing cases, an intraday rescheduling comparison,
disconnected complete regions and
upstream-link failure traces. Tests include wrong individual entitlements despite
aggregate balance. See [the model and its proofs](computation-and-ai-costs.md#closed-circulation-candidate--7-november-2026).
The real API exercise uses existing operator-authorized transfer and provisioning
endpoints; it checks restart and retry behavior with synthetic evidence.

Gate 1 remains partial: the toy equipment boundary omits real replacement inputs;
common entitlements, additional contribution rewards, changing choice and external
trade need explicit complete constraints. A missed transfer trace is not a recovery
planner. Continue by coupling the circulation identity to the physical time-expanded
matrix and cohort/staffing/construction pipelines (gate 2), then optimizing and
checking multi-objective plans (gate 3). Do not confuse an accounting identity with
calibrated welfare, legitimacy or a complete five-year national plan.


## Coupled physical and monetary phase — 7 November 2026

Gate 2 now has a bounded, reproducible coupled example: finite deposits, energy,
metal/equipment, two transport legs, food, construction and training. Shared stock
capacity rows prevent equipment/qualified-hour double booking and premature use.
Explicit withdrawals remove capacity before activities. Complete, unique payment
links bind accounting to inputs, delivered goods and completed public capital.

Five 1,825-period scenarios pass exact physical and financial checks. Baseline
provision is complete for its two declared final services; outage and delayed
replacement/training cases retain unmet needs. A transport-window certificate
establishes a strictly positive minimum shortage. See [full scope and results](physical-circulation.md).

This partially closes the physical-coupling gate; it does not supply calibrated
national sector data, demographic cohorts, full upstream closure, spoilage,
individual choice or a global optimizer. Next work should add data/units provenance
and rolling multi-objective optimization of waste, service gaps and working funds.
No new runtime monetary authority or ownership policy is enabled.

## Exact plan improvement — 7 November 2026

Gate 3 now has an integer coordinate-improvement procedure, independent whole-matrix
verification and an exhaustive small-case oracle. Five five-year paired scenarios
preserve every seed delivery and terminal stock floor, with fewer power/fuel starts
and newly calculated monetary traces. A separate counterexample proves that local
irreducibility must not be advertised as global optimality.

This partially advances gate 3. It does not close the calibration or causal-planning
gates: trimmed traces use full-horizon hindsight; seed shortages are unchanged.
Next implement coupled/block moves or an independently verified solver candidate,
then causal rolling windows with committed work, expiry and safety-reserve policies.
Real sector coefficients need the input evidence listed in the
[calibration gate](physical-circulation.md#units-and-calibration-gate).


### Causal recovery milestone — 7 November 2026

Implemented an offline committed-output pipeline and a daily reserve-route policy.
The synthetic 30-period primary-transport interruption has zero missed meals with
declared slower reserve capacity; the 90-period stress retains a measured shortage.
Same-observation trace prefixes are equal despite different future recovery dates.
All traces retain exact physical/cash verification. This completes a bounded causal
recovery experiment, not a national planner. Next: joint reserve/route scheduling,
expiry and in-transit losses, uncertain demand, explicit priorities and a single
opening cash envelope valid across the declared disruption set.


## Joint planning milestone — 7 November 2026

The [joint-planning calculation](physical-circulation.md#joint-reserve-replacement-and-training-policies)
adds 48 exact five-year physical/cash traces, 40 same-observation prefix checks,
common terminal reserve floors and a sparse dual energy-outage certificate with
negative premise checks. Equipment plus food buffers reduces worst missed meals
from 5,089,395,840 to 2,760,000,000. Equipment policies eliminate the 90-period
transport-only food shortage. Four policies reach the fixed model's minimax
coverage lower bound; physical energy shortages remain. Earlier training alone has
no measured benefit in this bounded family. This advances gates 2/3 without claiming
complete national optimization or runtime integration.

Next: model the resource costs, delays and losses of energy continuity, then dated
inventory, transport failures and maintenance. Preserve service-level deficits,
causality, independent physical checks and recalculated monetary schedules.


## Constructed reserve milestone — 7 November 2026

The [reserve/recovery experiment](physical-circulation.md#constructed-reserve-and-recovery-experiment)
adds 35 exact five-year traces, 25 causal prefix checks and a retained failed refill
policy. A storage-aware 30-period reserve covers the prepared 30-period/repeated
failure family; a 60-period reserve also covers a 60-period supply interruption.
Early and overlong interruptions still cause explicit shortages. Six new mathematical
tests cover constructed storage timing, exhaustive allocation, loss conservation,
malformed constraints and minimal reserve sizing. Next implement dated food lots,
expiry, in-transit loss and maintenance/correlated failure; then broaden/calibrate
needs and integrate reviewed drafts. No runtime economic authority was added.

## Food and standby lifecycle milestone — 7 November 2026

The [lifecycle submodel](physical-circulation.md#dated-food-transport-loss-and-standby-maintenance)
checks 32 five-year paths, expiry in storage/transit, FEFO receipts, shared
maintenance labour, finite spares/fuel and correlated failures. Seven new tests
include independent individual-unit and periodic-service oracles. No-spare,
late-arrival and repeated-outage counterexamples remain published. The next gate
is to integrate these transitions into the full coupled matrix and monetary
replay, then compare adaptive age-aware production with the fixed-supply case.
Live lot expiry, quality/recall and reviewed runtime application remain pending.

## Integrated lifecycle gate — 7 November 2026

The full graph now includes dated food, transport damage and constructed-generator
maintenance. Metal/energy/service-capacity use and exact payments belong to the
same calculation; the static food-target failure is retained. See the
[integrated comparison](physical-circulation.md#integrating-lifecycle-constraints-with-the-complete-graph).
The common funding envelope is conditional on these scenarios. The next gate is
independently validated age-aware optimisation, per-day maintenance labour and
calibration; live authority remains unchanged.


### Preserved-food reserve gate — 7 November 2026

The target has no fresh perishable stock. Schema 9 contains nine raw-reserve
comparators, eleven preserved-food scenarios and the counterexample that sizes
reserve without restart. Source-qualified storage evidence and mandatory product
profile fields are included. The tested four-day restart allowance closes food
shortage in the prepared 30-day correlated outage, without hiding housing shortage.
Longer/early failures and missing storage remain counterexamples. Next add typed
nutrient and rehydration/access constraints with sourced coefficients, storage
operating/quality costs, then reviewed persistence in the runtime. Do not promote
an abstract staple or 730-day test parameter to a complete national food standard.


### Daily maintenance-work gate — 7 November 2026

Schema 10 represents two separate workdays in the full graph; unfinished service
pauses under unavailable second-phase technical capacity. Five five-year target
paths and three old-model counterfactuals retain physical shortages while all
payments for actual goods settle. The new 729-pattern individual-unit oracle and
queue replay prevent elapsed time from standing in for performed work. See
[daily maintenance](physical-circulation.md#daily-maintenance-work-and-unavailable-technical-teams).
Next: typed food/nutrient, rehydration and access constraints with a versioned
coefficient registry, then cohorts and health/education services. Real trade
specializations and general multi-day construction/training work remain open.


Acceptance criteria set before the nutrient/order block (partial closure below):

1. Version every food/profile coefficient with its physical unit, source, date,
   uncertainty and synthetic/calibrated status. Missing nutrient data must not be
   silently replaced by zero or treated as evidence of a complete diet.
2. Model potable water, preparation energy, handling and last-mile capacity in
   the same dated resource balance as food; a warehouse receipt alone is not
   confirmed personal provision.
3. Separate cohort needs and voluntary food choices. Test equal food masses with
   different nutrient content, inaccessible stores, water/energy interruption,
   and an adequate total that conceals an underserved group.
4. Use independent feasibility checks and keep residual deficits visible. Do not
   introduce clinical advice, automatic entitlement restrictions or new monetary
   issuance through the offline calculation.


### Nutrient/order gate — 7 November 2026

Schema 11 adds exact per-profile checks, complete-data LP compilation, a pinned
USDA composition extract, explicit preparation/delivery orders and agricultural
requirements. Twenty-four candidate menus are checked independently; four-service
mode scenarios expose kitchen/delivery gaps without duplicating food. Unknown
retention/composition prevents a full-diet certificate. Existing monetary/lifecycle
traces retain their original units and results.

Next priorities are validated retained-nutrient recipes and preserved-stock
profiles; children, pregnancy, lactation and other demographic needs; seasonal
feed/crop/land and water capacity; then mapping these requirements into the dated
runtime resource graph. Current order snapshots are offline and synthetic, not
an operational resident-order system or an adopted national food standard.

### Seasonal cereal/feed gate — 11 November 2026

Schema 12 adds a 60-month crop/seed/land/irrigation subchain derived from the
100-million order snapshot, with mandatory full needs and next-cycle reserve
floors. A separate event replay checks the exact matrix. Six scenarios distinguish
current provision, depleted reserve, feasible replenishment and capacity failures.
A pinned USDA rice-preparation extract and sequential retention helper keep
unmeasured storage unknown. The specific cereal/feed and preparation arithmetic
gate is closed; a complete national food model is **not** closed.

Next: regional/agronomic calibration and wider demographic profiles; integrate
preserved dated lots, nutrients and processing/transport/energy/work requirements
with the seasonal matrix; extend other food sectors, animal rations and resource
cycles. The current synthetic crop area is not measured available land, and
retention estimates are not batch food-safety evidence. Reviewed live draft
integration follows those evidence gates; no automatic authority is introduced.


### Automation and downstream seasonal supply — 11 November 2026

Implemented a 60-month, 17-resource, 29-process graph joining the existing
crop/seed/land/water model to processing, delivery, robot-cell installation,
qualification and shared work. Eleven fixed-candidate comparisons distinguish
feasible adoption/fallback paths from resource failures. Three independent checks
cover matrix feasibility, chronological capability use and unchanged-expiry FEFO.
Human needs do not depend on retained employment. Source-reviewed automation
context is separate from synthetic scenario coefficients.

Next: calibrate typed crop/product preservation and conversion losses; connect
external energy/material/robot-kit/training-place boundaries to upstream capacity,
constructed storage and age-qualified replacement. Then persist reviewed scenario
snapshots/drafts in the Rust service with stale-state and operator-approval gates.
Do not jump from synthetic labour savings to a national fiscal or employment claim.

### Upstream production and finite-capital gate — 11 November 2026

Schema 14 implements one 27-resource/42-process graph linking the previous rapid
food-automation path to extraction, generation, refining, packaging/upkeep,
robot-kit manufacture, training intake and infrastructure construction. Assets
retire by cohort; shared storage expires with its buildings. Ten candidates retain
two feasible schedules and eight failures. Demand-matched generation can satisfy
the same needs using a smaller fuel deposit that fails the fixed schedule.

Next: typed physical coefficients, material conversion losses/residues, resource
recycling and a rolling horizon with committed work carried across boundaries.
Add upstream transport and measured energy/warehouse constraints; then persistent
scenario snapshots and operator-reviewed draft integration. Financial schedules
for the expanded graph require a separate exact circulation mapping. No national
calibration, complete circular economy or live authority is implied by this gate.

### Rolling commitments and material gate — 11 November 2026

Schema 15 retains absolute history across replanning: eight checkpoints of the
60-month upstream graph preserve pending construction, crop-stage commitments,
stocks and cohort expiry. Small-fixture horizon extension/repeated checkpoints
are verified; retroactive edits and lifetime resets are rejected. A separate typed
material chain accounts for primary losses, residue recovery and remaining waste,
including the energy/capacity costs and exact mass in flight.

Next: preserve original dated food lots in compact rolling state; version and
persist reviewed scenario evidence with stale-state protection. Add measured
multi-constituent recipes, retired-asset disassembly, waste handling and upstream
logistics. The current full-prefix method requires unchanged physical schemas and
is a bounded offline verifier, not an operational national planning controller.

### Dated checkpoint gate — 11 November 2026

Schema 16 adds identity-preserving food-state checkpoints. All 60 end-period
boundaries of the existing upstream food graph restore and continue to the same
final state. Original expiry, pending harvest, movements, consumed seeds, actual
withdrawals, damage and expiry counters remain distinct. Origin tombstones prevent
ID reuse; revisions and a separately trusted reference reject stale/altered data.

The trusted reference is an offline caller precondition, not a newly implemented
security service. Package 1 has since implemented persistent versioned scenario
state and
reviewed application; package 2 remains partially complete. Unit-level purity, food
safety, original observation truth,
recipe migration, quarantine/recall and institutional approval remain open.
