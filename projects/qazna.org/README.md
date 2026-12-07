<p align="center">
  <picture>
    <source media="(prefers-reduced-motion: reduce)" srcset="assets/brand/readme-pulse-still.svg">
    <img src="assets/brand/readme-pulse.svg" width="100%" alt="Qazna shanyrak with a red heartbeat travelling from left to right">
  </picture>
</p>
<h1 align="center">Qazna</h1>

**[Start here: Declaration of Equal Measure](../../book/declaration/declaration-en.md) · [Русский](../../book/declaration/README.md)** — human rights, the common treasury and the principle that tenge measures the value of goods and services and cannot itself be traded.

<p align="center"><strong>Human needs · Shared capabilities · Continuous circulation</strong></p>
<p align="center">
  <a href="Cargo.toml"><img src="assets/brand/badges/version.svg" alt="Crate version 0.11.0"></a>
  <a href="docs/completion-roadmap.md"><img src="assets/brand/badges/stage.svg" alt="Research prototype"></a>
  <a href="LICENSE"><img src="assets/brand/badges/license.svg" alt="Code license AGPL-3.0-or-later"></a>
</p>
## National scope

Qazna models a state that provides for its whole population through one public treasury. Basic provision follows need throughout life; accepted work can earn a supplement. In the proposed system taxes, interest, refinancing, deposits, credit, shares and bills of exchange play no role in domestic circulation. A comparison with existing institutions can test a claim about access. Adopting the proposed system would require a public decision at state level.

The community appoints coordinators through open competition to carry out its decisions. From the day a woman registers her pregnancy, the treasury credits her personal account with additional provision for the developing child. Her own full provision continues. From birth the child has an individual entitlement. The mother receives and accounts for those funds until the effective date of majority. From that date the person receives them directly. The project follows each person through the last day of life. [Child provision standards and age bands](docs/child-provision.md) explain how food, clothing and services change as children grow. [Run the maternal funding workflow](docs/development.md#maternal-funding). A coordinator has no authority to grant or withdraw that guarantee. In the [lifetime provision and public office study](docs/organism.md#lifetime-provision-and-public-office), see how a child’s needs change at birth and how provision continues for every resident, including a coordinator who loses office. [Run the example](docs/development.md#lifetime-provision-and-public-office).

A person who accepts the [common rules of participation](docs/organism.md#equal-standing-and-continuity-qazna-standing-v1) has equal standing regardless of religion, skin colour, language or country of residence. The Rust prototype records assisted enrollment, personal and delegated access to a private statement of standing, and a handover between participating jurisdictions. The original jurisdiction remains responsible until the destination confirms the move. The same resident account carries the person's existing provision and earnings. [Try the local workflow](docs/development.md#portable-resident-standing).

Kazakhstan's next research question is how a modest shift towards agriculture would affect household nutrition, farm earnings, water, soil and industrial capacity. The [five-year comparison](docs/completion-roadmap.md#five-year-allocation-20272031) follows the same harvest and capital resources under two allocations. At the assumed power limit, a fifth year of equipment spending adds no usable food during the study horizon.

The [five-year national calculation](docs/organism.md#national-grain-reconciliation) starts with 100 million people. It follows regional needs through national production, settlement and delivery to two regional depots. Cancelling one southern trip leaves 6,312 kg of oats at the hub past the January 2028 deadline. The February schedule clears the backlog. [Regional delivery calculation](docs/organism.md#regional-grain-receipts). Sector studies supply components for this calculation. A common plan for all sectors and a defensible rule for measuring growth remain open.

The [Kazakhstan demonstrator and ten-billion-person world scenario](docs/geographic-baseline.md) use official population, climate, crop, industrial and resource data. Follow the calculation from 237 countries and areas to Kazakhstan's 228 districts and city administrations, bound local grain shortfalls when harvest figures are rounded or missing, compare harvests with weather and test how far a simple forecast misses observed production. [Calculated results](research/geography-results.json). The national grain and processed-product accounts now test how much could be offered to another participant after recorded uses and a protected reserve. The [Kazakhstan–China wheat trial](docs/geographic-baseline.md#one-bilateral-wheat-shipment) reconciles partial receipts and a repeated confirmation after a connection interruption. The [world food study](docs/world-food.md) sizes food demand and land in 237 places, tests shared production across 22 subregions and identifies where crop expansion or seasonal water constrains provision. [International treasury proposal](docs/organism.md#a-common-treasury-for-participating-states).

A world harvest that covers annual needs can still leave people without grain before the next delivery. The [regional comparison](docs/world-food.md#how-much-food-grain-must-cross-a-region-boundary) tests how much each region can grow for its residents. The [Kazakhstan calendar](docs/world-food.md#how-much-grain-must-be-ready-before-kazakhstans-next-harvest) shows the stock needed to bridge a 30-day delay.

The [Kazaly district example](docs/world-food.md#what-reached-kazaly-district) follows 330 tonnes of flour through the published quarterly accounts. A bakery needs flour on the day it bakes. The example shows how much the opening stock depends on the delivery dates and which records would let a district check daily service.

## Why build an economy around circulation?

Qazna starts from a principle of justice: a person's ability to live and develop should survive a loss of employment, illness and old age. In *Tartar and I*, Daulet Baimurza asks what happens when machines can produce more with fewer hours of paid work. A society may gain productive capacity while the people whose work made that gain possible lose access to its benefits. Who has a claim on what society can now produce?

The author uses **chrematistics** for an arrangement in which accumulating money becomes an end in itself. A lender’s claim can grow through accrued interest even when the capacity to house, teach or care for people stands still. Qazna explores a different organising principle, **Тең (equal measure)**. Natural resources and the productive capabilities built across generations are a common inheritance. Everyone has equal standing; how much support a person needs changes over a lifetime. People retain the freedom to choose their work, pursue their talents and challenge a decision about their needs.

Consider a household that loses its income while the shops still have food. The book asks what responsibility society bears when deprivation drives someone to steal, and who bears the harm when desperation turns to violence. In the author's view, democratic institutions lose their purpose when people have a vote but little say over the conditions of their livelihood. Qazna gives this criticism a practical test. Can people take part in setting the rules, keep access to essentials when paid work disappears, and receive additional compensation for work they undertake?

### What circulation contributes to the design

In an animal's body, blood supplies tissues throughout life. A working muscle can require more oxygen now; another organ still needs its supply at rest. The engineering insight is the combination of a common circulation, local signals and reserves that can bridge interruptions. The decision to care for each person on equal terms is a human ethical choice. A community must also decide who sets the norms and how those decisions can be appealed.

In the proposed economy **Tenge** is a common unit of account. One public treasury allocates measure according to need. Existing units circulate from households through services, production, materials and equipment, funding the next cycle. After enterprises meet their intermediate obligations, the common share replenishes the treasury. There is no interest on possession, interest-bearing loan or deposit yield in this circuit. The author reserves additional issuance for independently verified growth of real capacity. The study below runs entirely on existing units. [Principles, governance and evidence](docs/organism.md).

```mermaid
flowchart TD
    people["People express needs and choices throughout life"] --> plan["Plan provision, reserves and renewal"]
    capacity["Available people, energy, infrastructure and natural resources"] --> plan
    plan --> treasury["The common treasury allocates existing measure"]
    treasury --> households["Households"]
    households --> production["Services and production"]
    production --> inputs["Materials, equipment and upkeep"]
    production --> share["Common share of productive output"]
    inputs --> share
    share --> treasury
    production --> results["Provision received, delays and unmet needs"]
    results --> plan
```

### Two questions the calculations can already answer

**Who keeps access when paid hours fall?** In a one-day comparison, three groups require 4,000, 3,000 and 3,000 units. If the third group loses half its paid hours and income falls proportionally, its uncovered need is 1,500 units. Replacing half the lost income reduces the gap to 750. Full replacement or a need-based entitlement covers the full 3,000. All comparisons hold aggregate means and available output fixed. The calculation identifies the distribution rule that matters; the prevalence of hour losses and the protection already provided require local evidence.

**How much measure must be in circulation?** In a five-year schedule, daily provision grows from 10,000 to 12,000 units. The common treasury channels **20,075,000 units** to need groups over the period. The same units pass through production repeatedly. The minimum opening stock depends on when they become available again.

| Settlement delay | Minimum opening treasury | Extra timing reserve |
| --- | ---: | ---: |
| Same day | 12,000 | 0 |
| 1 day | 24,000 | 12,000 |
| 2 days | 36,000 | 24,000 |
| 5 days | 72,000 | 60,000 |

These bounds keep every scheduled transfer on time. They measure accounting liquidity. Energy, care capacity, workforce, equipment and ecological renewal each have their own physical constraints. Fairness ultimately requires looking at what reaches people, including those with the least access. [Equations, assumptions and reproduction](docs/organism.md#five-year-circulation-and-access) · [Machine-readable results](research/circulation-model.json) · [Physical studies](docs/physical-circulation.md).

The [five-year care study](docs/organism.md#when-automation-a-staffing-outage-and-slow-circulation-coincide) follows five demographic groups in two regions. It shows how the same national total can conceal different access for people who lose paid hours.

## What is ready for independent examination?

Qazna is a research prototype with a Rust calculation engine and a PostgreSQL ledger. An independent team can replay the schedules, reduce a reserve by one unit and locate the first missed transfer. An independent research group can reproduce the national calculation, then test each binding assumption using documented population, resource and settlement data. Human review governs consequential decisions. Running the calculations requires no AI subscription. [Research roadmap](docs/completion-roadmap.md#strategic-priorities) · [Component comparison protocol](docs/pilot-charter.md#comparison-and-decision).

## Book and implementation

The Russian-language essay *Tartar and I* explores world civilization through language, history, ethics and economics. Chapter 26 introduces the economic model. The book and project are available for independent examination. [Read the book online](https://dauletbai.github.io/tartarus/) · [Print PDF](https://media.githubusercontent.com/media/DauletBai/tartarus/main/book/Tartar_i_Ya_print_6x9.pdf).

## Open the treasury interface

Run `cargo run --locked -- preview` from this directory and open the local address printed in the terminal (normally <http://127.0.0.1:8080/>). Choose **Sign in** and paste the 36-character code printed on its own line in the terminal. Include the hyphens. The dashboard opens with Kazakhstan’s population pyramid, regional production tables, five annual grain balances and public-service indicators. Each section gives its reporting period and source. The separate four-resident simulation compares basic provision and work pay across seven scenarios. Open a resident to inspect the amounts, compare the two household statements, replay a circulation cycle, or explore the Kazakhstan food study. Open **Work calendar** to compare free hours, held shifts and equipment outages across days. In the live calendar, select an accepted specialist shift to find a common start and propose it to the resident. Choose **Review pending shift changes** to compare both schedules across all dates or withdraw a proposal before the resident decides. Try both roles with `python3 scripts/work_offer_demo.py --serve --plan-shift` after building the service. [Operator calendar and local exercise](docs/development.md#operator-work-calendar). The preview reads published study data and runs without PostgreSQL. The password changes each time the preview starts. Signing out ends the session.

Open **See a sample resident statement** from the entry page to compare four fictional profiles across seven scenarios. In the specialist scenario the operator receives 100 units of full personal provision plus 150 earned units. The 300-unit equipment and materials budget is counted separately. A resident without a work assignment keeps the same claim to basic provision. The example reads a [reproducible calculation](scripts/contribution_study.py) without collecting personal data.

The [two-family trial](docs/development.md#two-family-statement-trial) opens a private example statement with a key issued separately to each fictional family. Every member has a needs-based entitlement for daily living, learning, culture and creative activity throughout life, including periods without employment. Confirmed hours earn a separate supplement at the accepted rate for the occupation and qualification in the local labour market. In the trial, correcting a senior engineer's hours from six to eight changes the supplement from 24 to 32 units while the engineer's 110 units of universal provision stay intact.

### Which key opens which page?

| Run mode | Choose at sign-in | What you can see |
| --- | --- | --- |
| `preview` | Demo administrator code printed at startup | National indicators and fictional resident, household and circulation scenarios |
| `serve` | **View your membership record**, then the personal or representative key issued by the registrar | One resident’s responsible jurisdiction, assignment revision and accepted rules |
| `serve` | **View your daily statement**, a date and a separately issued statement key | Assessed needs, posted allocations, earned, reserved and paid work amounts, and jointly acknowledged deliveries for one resident |
| `serve` with `QAZNA_OBSERVER_TOKEN` | Observer key | An aggregate treasury snapshot |
| Household trial | Family trial key | That fictional family’s provision and work statement |

A daily statement keeps quantities in their original units. Correcting four work hours to six at 25 units per hour raises earnings from 100 to 150. If the first 100 units of pay have already reached the resident, the treasury reserves and pays the remaining 50. With a separate basic allocation of 100, the resident has received 250 in total. [Funding and payment](docs/development.md#paying-confirmed-work). [Statement setup and example](docs/development.md#private-daily-statement).

To try a funded job offer, run `cargo build --locked` and `python3 scripts/work_offer_demo.py --serve` with PostgreSQL 16 available. The terminal prints a local statement address and two temporary keys. The daily statement groups provision, earnings and payments in a summary above two columns. The work card shows the shift on a 24-hour UTC timeline, the booked equipment and the protected pay. The service exercises a six-hour pump inspection with one technician and one shared test bench. [Instructions and accounting example](docs/development.md#funding-a-work-offer).

To see how an equipment failure affects an accepted shift, run the following from this directory. Install Rust and PostgreSQL 16 first. Set `PG_BIN` to the directory containing `pg_ctl` and `initdb` if yours differs from the Homebrew path shown here.

```sh
export PG_BIN=/opt/homebrew/opt/postgresql@16/bin
cargo build --locked
python3 scripts/work_offer_demo.py --serve --reschedule
```

Open the address printed after **Open** and enter the printed date and statement key. The technician's current bench needs inspection from 09:00 to 11:00 UTC. Compare the current shift with the replacement on a reserve bench. Enter the separate work decision key to choose a shift. Press Enter in the terminal to simulate release after inspection and payment. The treasury holds 150 units once across both options. To repeat the scenario automatically, use `python3 scripts/work_offer_demo.py --check`. [Outage reporting and recovery](docs/development.md#reporting-an-equipment-outage).

To compare the same job on two different days, run `python3 scripts/work_offer_demo.py --serve --next-day`. The resident can review the offer from either day's statement. Accepting moves the calendar booking and the work payment to the agreed work date. Daily living provision stays on its original date. [Try a next-day shift](docs/development.md#moving-work-to-another-date).

The shanyrak and the **Sign in** link open the same page. Its heartbeat follows the system’s reduced-motion setting. Each private service read requires its key again. [Interface scope and next steps](docs/completion-roadmap.md#treasury-interface).

## Run the checks

<p align="center">
  <img src="assets/brand/badges/rust.svg" alt="Rust minimum supported version 1.88">
  <img src="assets/brand/badges/edition.svg" alt="Rust edition 2024">
  <img src="assets/brand/badges/tokio.svg" alt="Tokio locked dependency">
  <img src="assets/brand/badges/axum.svg" alt="Axum locked dependency">
</p>
<p align="center">
  <img src="assets/brand/badges/sqlx.svg" alt="SQLx locked dependency">
  <img src="assets/brand/badges/postgresql.svg" alt="PostgreSQL 16 tested">
  <img src="assets/brand/badges/python.svg" alt="Python 3.11 or later for tooling">
</p>

Requirements: Rust (tested with 1.97.0), Python 3.11+ and PostgreSQL 16+. From the repository root:

```sh
cd projects/qazna.org
cargo fetch --locked
PG_BIN=/opt/homebrew/opt/postgresql@16/bin python3 scripts/check.py
```

On Linux, set `PG_BIN` to the installed PostgreSQL directory, for example `/usr/lib/postgresql/16/bin`. Checks create a private, socket-only temporary cluster and stop and delete it afterward. Existing databases are not used.

## Documentation

The [settlement walkthrough](docs/two-meals.md) provides a technical example of stock attestation, budget limits and receipt confirmation.

- [Current priorities and deferred sector studies](docs/completion-roadmap.md#strategic-priorities) · [Historical component study](docs/pilot-charter.md)
- [Physical chains and monetary circulation](docs/physical-circulation.md) · [Published calculations](research/) · [Mathematics and computing costs](docs/computation-and-ai-costs.md)
- [Needs and planning norms](docs/norms-and-planning.md) · [Provisioning](docs/provisioning.md) · [Production](docs/production.md) · [Reviewed decisions](docs/drafts.md)
- [AI and economic research](docs/ai-economic-research.md) · [Optional AI and its limits](docs/ai-safety.md) · [Architecture review](docs/architecture-review.md)
- [Operational exercises](docs/exercises.md) · [Access and recovery](docs/recovery-and-access.md) · [Continuous integration](https://github.com/DauletBai/tartarus/actions/workflows/qazna.yml)
- [Changelog](CHANGELOG.md) · [Contributing](CONTRIBUTING.md) · [Security](SECURITY.md) · [Brand assets](assets/brand/README.md)

## Licensing

The software is [AGPL-3.0-or-later](LICENSE), and Qazna documentation is [CC BY-SA 4.0](LICENSE-DOCS). The book and third-party materials have separate terms. [Scope](NOTICE) · [Dependency inventory](THIRD_PARTY_LICENSES.json).
