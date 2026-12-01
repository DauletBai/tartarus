# Where could ten billion people get their food?

At recent regional yields, the world can have enough cropland on paper while several large populations cannot grow their whole basket locally. A second constraint appears even when trade is open. Groundnuts, tree nuts and pulses need enough productive hectares in the places where they can grow. More grain elsewhere cannot supply these particular foods.

Qazna calculates both 2026 demand and demand at the UN population projection's ten-billion crossing. The [food and land accounts](../research/world-food.json) cover 237 countries and territories and 22 UN geographic subregions. A separate [production allocation](../research/world-crop-plan.json) gives quantities by crop for each subregion when regions can share food. Kazakhstan appears once in each calculation. [Population method](geographic-baseline.md#from-the-world-to-a-district) · [UN World Population Prospects](https://population.un.org/wpp/) · [UN region definitions](https://unstats.un.org/unsd/methodology/m49/overview/)

## From people to food

The reference menu uses EAT–Lancet 2025 figure 1 for approximately 2,400 kcal/day in adults. The study scales the basket in four age groups, 0–4, 5–9, 10–14 and 15+, by 0.55, 0.75, 0.90 and 1.00. These are planning sensitivities. Five-year UN age bands are aggregated and interpolated at the same dates as the population projection, then reconciled to each area's integer headcount. The 2026 country sum differs by one resident from the independently rounded UN world row. The future country sum equals ten billion. [Commission reference pattern](https://eatforum.org/wp-content/uploads/2026/04/EL_Summary-Report_2025_v1.pdf)

Annual edible tonnes equal daily reference grams × age-weighted people × 365 / 1,000,000. The study sets optional added sugar to zero. A separate WHO calculation bounds the fruit and vegetable guideline for people aged two and above without assigning exact birthdays inside five-year bands. It leaves infant feeding to a separate assessment. Local implementation would need food choices, pregnancy and lactation, activity, allergies, deficiencies, safe water and age-appropriate food composition. Protein quality, iron, iodine, calcium, B12 and other vitamins need checks after preparation; group tonnage alone cannot establish individual adequacy. The existing Rust nutrition module admits unknown composition and retention values. [WHO guidance](https://www.who.int/news/item/17-07-2023-who-updates-guidelines-on-fats-and-carbohydrates) · [Nutrition calculation](../src/nutrition.rs)

| Food for people | Reference g/day | 2026, million edible t/year | Ten billion, million edible t/year |
|---|---:|---:|---:|
| Added sugar | 0 | 0.0 | 0.0 |
| Animal fat | 5 | 14.2 | 17.3 |
| Aquatic | 30 | 85.1 | 103.9 |
| Eggs | 15 | 42.6 | 52.0 |
| Fruit | 200 | 567.6 | 692.9 |
| Grains | 210 | 596.0 | 727.6 |
| Milk | 250 | 709.5 | 866.2 |
| Nuts | 50 | 141.9 | 173.2 |
| Poultry | 30 | 85.1 | 103.9 |
| Pulses | 75 | 212.9 | 259.8 |
| Red meat | 15 | 42.6 | 52.0 |
| Roots | 50 | 141.9 | 173.2 |
| Tropical oil | 6 | 17.0 | 20.8 |
| Unsaturated oil | 40 | 113.5 | 138.6 |
| Vegetables | 300 | 851.4 | 1,039.4 |

The FAO 2023 world balance reports availability of 3,011 kcal, 92.0 g protein and 89.6 g fat per person per day. Country and region values and seven livestock/aquatic production series are retained in the [source snapshot](../fixtures/world-food.json). These averages include distribution differences and cannot tell which household obtained a meal. Fish live weight, edible fillet, carcass weight and milk equivalents have different denominators. [FAO food balance methodology](https://www.fao.org/4/X9892E/X9892e02.htm)

## Where the land goes

The local-production column answers what each area would need to grow if it supplied its own basket at its recent mix of yields. For each crop group, hectares equal required tonnes divided by the area's observed output of usable product per harvested hectare. For nuts and oils, the calculation preserves the observed local crop mix. Region and world calculations use FAO's own regional and world observations. This lets the regional screen include production in areas with incomplete country data. It also means that summing separately calculated national hectare requirements will generally differ from using pooled regional yields. [FAO production](https://www.fao.org/faostat/en/#data/QCL) · [FAO land use](https://www.fao.org/faostat/en/#data/RL)

The calculation retains 90% after handling. Primary-to-edible yields are 78% for grain, 95% for pulses, 85% for vegetables and roots, 80% for fruit, 48% for in-shell tree nuts and 68% for groundnuts. Oil extraction is 18% for soy, 20% for oil palm and 40% for sunflower and rapeseed. The oil land scenario allows substitution within the pooled vegetable oils. Forage is measured in dry matter. One physical hectare carries one annual harvested hectare; orchards count as cropland and pasture is separate.

For each tonne of edible poultry, blended red meat, aquatic food or eggs, divide by handling retention and respectively 0.65, 0.65, 0.50 or 0.88 to calculate primary output. The milk-equivalent calculation adds 25 kg of raw milk per kg of animal fat, with no credit for skim milk. For each kg of primary milk, poultry, red meat, aquatic food and eggs, the model assigns respectively 0.3, 1.8, 3, 1.2 and 2 kg of grain-equivalent concentrate. Milk and red meat also require respectively 0.75 and 7 kg of dry forage per kg. One pasture hectare supplies 2 tonnes of usable dry matter per year in the central scenario. These conversion rates are explicit engineering assumptions, including an all-farmed fish scenario. A dairy herd, a poultry house, a pig unit, grazing cattle, fed finfish and filter-feeding shellfish need different local rations and co-product accounts before implementation. [Calculation and coefficients](../scripts/world_food.py)

| Subregion | Residents, millions | Edible vegetables, Mt/year | Cropland needed, Mha | Cropland margin, Mha | Pasture margin, Mha |
|---|---:|---:|---:|---:|---:|
| Australia and New Zealand | 40.5 | 4.3 | 6.0 | 26.2 | 337.5 |
| Caribbean | 45.0 | 4.7 | 11.4 | -4.8 | 1.0 |
| Central America | 219.3 | 23.0 | 30.5 | 2.6 | 64.5 |
| Central Asia | 124.3 | 12.8 | 27.1 | 12.0 | 243.7 |
| Eastern Africa | 996.1 | 100.7 | 275.4 | -189.7 | 174.4 |
| Eastern Asia | 1,318.8 | 141.2 | 143.8 | -5.0 | 254.1 |
| Eastern Europe | 241.8 | 25.6 | 32.7 | 164.7 | 91.9 |
| Melanesia | 19.7 | 2.0 | 3.6 | -2.0 | -1.1 |
| Micronesia | 0.6 | 0.1 | — | — | -0.0 |
| Middle Africa | 502.2 | 50.1 | 173.3 | -133.1 | 78.8 |
| Northern Africa | 404.3 | 41.6 | 98.2 | -48.4 | 134.2 |
| Northern America | 436.6 | 45.9 | 42.5 | 150.5 | 247.9 |
| Northern Europe | 115.7 | 12.2 | 22.4 | -3.3 | 8.6 |
| Polynesia | 0.7 | 0.1 | — | — | -0.0 |
| South America | 462.4 | 48.7 | 64.0 | 80.1 | 358.5 |
| South-eastern Asia | 772.7 | 80.9 | 104.7 | 10.3 | -49.7 |
| Southern Africa | 97.0 | 10.0 | 15.8 | -1.5 | 142.5 |
| Southern Asia | 2,594.2 | 270.3 | 471.8 | -233.4 | -143.7 |
| Southern Europe | 125.2 | 13.3 | 22.7 | 13.5 | 10.4 |
| Western Africa | 836.7 | 84.6 | 266.7 | -145.6 | 107.0 |
| Western Asia | 453.8 | 47.0 | 73.3 | -28.1 | 189.2 |
| Western Europe | 192.2 | 20.3 | 21.2 | 12.5 | 2.1 |

Margins are millions of hectares relative to FAO land use in 2023. A negative number identifies a shortfall under local production. A positive number leaves a question about soil, seasonal water, other existing land uses and realistic expansion. An em dash means the yield evidence for the full crop basket is incomplete. No pasture is converted into cropland. The land figures in the table use the complete recorded area; the separate international allocation below additionally leaves 10% of each region's cropland and pasture unassigned.

At ten billion people, the pooled world screen requires 1,415.5 million cropped hectares versus 1,584.7 million recorded. At 20% lower yields that margin reverses to a shortfall of 184.7 million hectares. Of the 22 subregions, 11 have a cropland shortfall in the local-production case, nine a positive margin and two lack a complete yield comparison. At country/territory level the counts are 77, 44 and 116. A positive pooled margin includes the possibility of shifting output between locations.

## What changes if regions can supply one another?

Each subregion can assign hectares to seven crop groups and to forage. Let x be area in millions of hectares, y the usable output per hectare, D the global need for a group in millions of tonnes and z the common fraction covered. The linear programme maximizes z subject to Σ(y × x) ≥ z × D for every group, 0 ≤ z ≤ 1, and production at or below demand. Each region keeps 10% of both land classes outside the plan. Each crop group can expand to at most two or five times its mean harvested area in 2022–24. Within a group only crops with three paired observations enter. The climate stress case cuts every yield, including forage, by 20%. This is a sensitivity test of a simultaneous shock.

| Production scenario | Largest common share covered | What sets the limit |
|---|---:|---|
| Up to twice each group's recent hectares | 48.38% | Nuts reach 48.38%, pulses 63.23%; all other modelled groups reach 100% |
| Up to five times recent hectares | 100% | An allocation exists within the listed land constraints |
| Up to five times, yields down 20% | 96.75% | Nuts reach 96.75%; the other groups reach 100% |

These percentages describe the least-covered food group, not the share of people fed. The study then fills the remaining categories as far as possible and gives preference to producing food near the demand for it. The [allocation file](../research/world-crop-plan.json) reports gross primary crop tonnes and each region's usable output minus demand. A negative balance identifies a sourcing requirement. Positive balances do not authorize a shipment. The standard-library verifier checks each resource bound and independently computes the dual upper bound on z for the stored plan. [Solver and verifier](../scripts/world_crop_plan.py)

### How much each region would grow in one feasible allocation

Quantities are million tonnes of annual primary harvest in the five-times-area case, including grain assigned to feed. Values below 0.05 million tonnes round to 0.0. The full file also gives oil crops by species and the balances that would have to move between regions.

| Region | Grain | Pulses | Roots | Vegetables | Fruit | Tree nuts and groundnuts, in shell |
|---|---:|---:|---:|---:|---:|---:|
| Australia and New Zealand | 10.1 | 11.3 | 0.9 | 5.6 | 3.9 | 2.2 |
| Caribbean | 5.5 | 1.3 | 1.0 | 6.2 | 4.4 | 0.1 |
| Central America | 54.5 | 6.7 | 5.0 | 30.0 | 21.3 | 3.1 |
| Central Asia | 30.2 | 5.9 | 2.8 | 88.0 | 11.8 | 0.7 |
| Eastern Africa | 0.0 | 29.4 | 21.9 | 95.3 | 93.2 | 12.7 |
| Eastern Asia | 189.9 | 26.5 | 30.8 | 184.6 | 130.8 | 90.1 |
| Eastern Europe | 478.3 | 33.1 | 5.6 | 33.4 | 30.4 | 1.3 |
| Melanesia | 0.2 | 0.1 | 0.4 | 2.6 | 1.9 | 0.0 |
| Micronesia | 0.0 | 0.0 | 0.0 | 0.0 | 0.1 | 0.0 |
| Middle Africa | 0.0 | 4.8 | 10.9 | 30.5 | 46.4 | 13.4 |
| Northern Africa | 32.6 | 6.6 | 9.1 | 54.4 | 38.6 | 11.8 |
| Northern America | 795.5 | 13.4 | 10.0 | 60.0 | 42.5 | 29.9 |
| Northern Europe | 57.1 | 11.2 | 2.7 | 15.9 | 4.4 | 0.0 |
| Polynesia | 0.0 | 0.0 | 0.0 | 0.1 | 0.3 | 0.0 |
| South America | 427.5 | 14.2 | 10.6 | 63.7 | 45.1 | 14.3 |
| South-eastern Asia | 191.9 | 21.7 | 17.6 | 105.8 | 75.0 | 18.4 |
| Southern Africa | 29.5 | 0.7 | 2.2 | 13.1 | 9.3 | 0.5 |
| Southern Asia | 0.0 | 79.0 | 58.9 | 353.4 | 250.3 | 65.8 |
| Southern Europe | 66.9 | 4.8 | 2.9 | 17.4 | 12.3 | 5.7 |
| Western Africa | 0.0 | 16.0 | 18.4 | 110.6 | 78.4 | 24.3 |
| Western Asia | 46.5 | 8.5 | 10.2 | 61.4 | 43.5 | 11.2 |
| Western Europe | 48.1 | 8.6 | 4.4 | 26.5 | 18.8 | 0.3 |

In this solution Southern Asia grows 353.4 million tonnes of vegetables and almost no grain. Northern America grows 795.5 million tonnes of grain. The solver can make that choice because it charges no penalty for distance or dependence on one supplier. A country can reasonably require a minimum domestic grain harvest and a second supply route. Those requirements must be tested before treating the allocations as a planting programme.

The allocation allows exchange across all regions, with no freight cost, time, port constraints or sailing schedule. It also assumes that the livestock, aquaculture and processing capacity needed for the crop/feed plan can be built. Suitable soils, water by basin, spawning stock, orchard establishment time, cold chains, rotation, nonfood crops, protected land and access during disruptions can reduce feasible output. Ten percent unassigned land is a sensitivity parameter and cannot validate those constraints.

## How much food grain must cross a region boundary?

In the published fivefold expansion case the global basket closes, yet Southern Asia would have to source its entire direct grain ration elsewhere. We repeated the allocation with one change. Each subregion aims to grow at least half its residents’ direct grain need. The threshold is a policy choice for comparison. Grain for feed stays in the world demand calculation. All five cases retain the land reserve, yield assumptions for the case and the same sequence of optimisation objectives. [Allocations and verification certificates](../research/world-crop-plan.json)

For region r, let D be annual direct grain need in edible tonnes, Y converted output per hectare and H the smaller of its eligible cropland and the grain-area expansion limit. A qualifying observation gives a stand-alone ceiling C = 0.90 × Y × H. The new rule requires edible local production of at least min(0.50 × D, C). If no qualifying yield exists, the report leaves C unknown. Half the ration is feasible in 19 of 22 subregions. Even devoting all eligible grain hectares to it leaves Melanesia and Micronesia short. Polynesia lacks a qualifying grain yield. The two shortfalls and the missing observation remain visible for planning external supply.

| Yields and local policy | Common world basket coverage | Subregions producing at least half their direct grain | Direct food grain needed from other subregions, million edible t/year |
|---|---:|---:|---:|
| Recent yields, original allocation | 100% | 15 | 361.9 |
| Recent yields, half-ration policy | 100% | 19 | 186.9 |
| Yields down 20%, original allocation | 96.75% | 13 | 400.5 |
| Yields down 20%, half-ration policy | 94.89% | 19 | 252.1 |

For each published allocation the last column sums max(0, D − local edible grain). It gives people first claim on local grain and assumes no draw on stocks. It measures a physical sourcing requirement. Available export surpluses, routes and delivery times still need verification. Other equally optimal planting patterns can yield different totals. UN subregions pool multiple countries and can conceal national import dependence. In Southern Asia the normal-yield policy leaves 94.6 million edible tonnes to source each year, down from 189.2 million. The lower-yield comparison shows the trade-off with the rest of the basket.

## How much grain must be ready before Kazakhstan’s next harvest?

For the Kazakhstan demonstration, the 28,558,020 residents in the ten-billion scenario require 2.057 million tonnes of edible grain a year. Consider a national programme setting aside exactly that share in an ordinary year. Over three 365-day years it serves daily need from opening stock and two annual releases. The September 12 field report recorded 8 million tonnes threshed, and the October 24 report recorded 26.5 million. The calculation uses 8/26.5 and the remaining share as two release weights. Actual grain reached elevators throughout the season. The two dates approximate timing and provide no evidence of a particular depot’s usable stock. [September field and elevator report](https://www.gov.kz/memleket/entities/moa/press/news/details/845230?lang=ru) · [October harvest report](https://www.gov.kz/org/vko-glubokoe/press/news/details/870847?lang=ru)

| Three-year release pattern | Minimum opening stock on 1 January, million edible t | Unserved need with ordinary opening stock, million edible t |
|---|---:|---:|
| Ordinary timing and quantity every year | 1.431 | 0 |
| Second harvest released 30 days late | 1.600 | 0.169 |
| Second harvest 30 days late and 20% smaller | 1.842 | 0.411 |
| Second and third harvests 20% smaller, on time | 1.842 | 0.411 |

The minimum opening balance is the largest cumulative excess of need over releases on any day, floored at zero. Releases count before service that day. Unserved daily needs stay recorded even if a later harvest fills the store. Stocks carry across years. With two short harvests, the 1.842 million tonne opening balance serves everyone over the three years but ends at 1.020 million tonnes. Continued harvests below consumption would exhaust any finite buffer. These are edible-equivalent working stocks including the ordinary seasonal carry. Warehouse capacity in gross tonnes, storage losses, milling, other uses, internal transport and actual monthly releases must be reconciled before setting a state reserve. [Daily calculation](../scripts/grain_calendar.py) · [Balances and first missed day](../research/kazakhstan-grain-calendar.json)

## What reached Kazaly District?

Kazaly District in Kyzylorda Region reports how much first-grade wheat flour its social flour programme brought in and distributed. The quarterly reports identify the operator L. Myrzagulova and the agreement with the Baikonur stabilisation programme. The separate Kazakh-language year-end account identifies the same carrier serving bakeries and gives the year's total. We join the reports on that basis. The figures cover one programme. Commercial sales and households outside it would require other records. [Quarterly district reports](https://www.gov.kz/org/kyzylorda-kazaly/press/article/details/8855?lang=ru) · [Annual district report, food security section](https://www.gov.kz/org/kyzylorda-kazaly/press/article/details/8721?lang=kk)

| 2023 reporting period | Reported since January, t | Flour received during the quarter, t |
|---|---:|---:|
| January–March | 60 | 60 |
| April–June | 135 | 75 |
| July–September | 210 | 75 |
| October–December | 330 | 120 |

The May–December 2022 report offers a separate cross-check. It assigns 158 tonnes to RZA-Nan and 105 tonnes to L. Myrzagulova, which accounts for its 263 tonnes. The source also counts loaves and shops. Converting those figures to kilograms of flour would require loaf weight, recipe, dates and waste. [District report, 2022 food security section](https://www.gov.kz/org/kyzylorda-kazaly/press/article/details/8855?lang=ru)

**Could the programme have supplied flour every day?** Spread the 330,000 kg evenly across 365 days, rounding cumulative demand down to whole kilograms. This represents a call of about 904 kg/day on this programme. No daily bakery orders were published in the reports. If all four quarterly deliveries arrive on the first day of their respective quarters, the minimum opening stock is 36,821 kg. First-quarter receipts of 60 tonnes fall short of the first 90 days of this call. By the end of September the cumulative gap reaches 36,821 kg. If the same deliveries arrive on the last day of each quarter, the minimum opening stock rises to 119,095 kg. The two endpoints bound the minimum required under every intervening schedule, assuming receipts can serve orders the same day and there are no further losses or withdrawals. Dated receipts narrow the bounds by holding the documented kilograms on their actual dates. [District calculation and quantities awaiting evidence](../research/kazaly-flour.json)

**Which part can be traced to a mill?** The two reports establish programme totals. To match an individual consignment, Qazna follows the elevator dispatch to the mill weigh-in, a milling batch with measured flour, by-products and losses, the flour dispatch and the receiver’s dated acceptance. Identifiers link documents, quantities constrain each transfer, and two partial acceptances can share a dispatch. The published sources contain no complete set for a single lot. All 330 tonnes remain to be matched at that level. District opening flour inventory and daily bakery orders are also unknown. This leaves the first missed order and closing stock undetermined. A positive quantity matched by this calculation would describe the scope of supplied documents; independent authentication and physical stock reconciliation remain with the operator.

For a first field trial, use one operator and one reporting window. Obtain opening flour stock for that channel, the daily orders including zero-order days, and the numbered elevator, mill and bakery records. A supplied closing count is compared with the calculated stock. A discrepancy remains visible until losses, other uses and outstanding shipments are reconciled. The current calculation assumes a closed flour channel after district receipt. [Offline inputs](../fixtures/kazaly-flour.json) · [Working example of linked records and late receipt](../scripts/test_district_flour.py)

## Kazakhstan and seasonal water

At 28.56 million scenario residents, the local basket calls for 2.94 million tonnes of edible vegetables and 1.96 million tonnes of fruit a year. At the selected processing yields and local production mix it takes about 7.80 million cropped hectares, including feed, against 30.58 million recorded. The nut component alone needs about 418,000 harvested hectares and 350 times the country's reported 2024 output in edible-equivalent terms. That flags a poor basis for assuming domestic orchard expansion. Nut imports, a locally acceptable menu, irrigation, maturation time and a nutrient check would all affect the decision.

The climate comparison uses monthly NASA POWER 2001–20 temperature and corrected precipitation at eight named points. At each point take the four consecutive months with the highest summed mean temperature, assume crop demand of 4 mm/day and 80% effective rainfall. Sum positive monthly deficits and convert 1 mm over 1 ha to 10 m³. It is a common comparison with no soil carry-over; actual sowing can follow rains, and crop water demand changes with growth and weather. The calculation gives no authority to withdraw river water or pump an aquifer. [NASA POWER climatology API](https://power.larc.nasa.gov/docs/services/api/temporal/climatology/) · [FAO/IIASA agro-ecological suitability data](https://www.fao.org/land-water/resources/tools/databases/gaez/en)

| Sample site | Starting month (1–12) | Rain across four months, mm | Net supplemental water, m³/ha |
|---|---:|---:|---:|
| Almeria | 6 | 29.9 | 4,641 |
| Ames | 6 | 416.6 | 1,547 |
| Cantho | 3 | 428.6 | 2,013 |
| Kano | 4 | 281.0 | 2,632 |
| Kostanay | 5 | 169.6 | 3,563 |
| Ludhiana | 5 | 431.9 | 1,589 |
| Sorriso | 8 | 402.2 | 2,027 |
| Waikato | 12 | 314.3 | 2,326 |

## Choosing automation for a site

| Production setting | What can be automated | What the operator needs to measure before choosing it |
|---|---|---|
| Open fields and orchards | Soil-moisture sensing, weather stations, guided seeding and variable-rate irrigation; harvest machinery timed to maturity | Effective rainfall and soil storage through the crop cycle, compatible rotations, usable machine hours, harvest and cold-storage capacity |
| Protected cultivation | Greenhouse ventilation, shade, heating, fertigation and nutrient-solution recirculation | Marketable kg per m² by month, make-up water and salinity, heating and electricity, backup control, technician access |
| Livestock | Feed weighing and mixing, milk collection, activity and temperature alarms, barn ventilation | Feed dry matter and forage land, water, animal health and welfare, milk or meat yield, manure handling and relief staffing |
| Inland aquaculture | Timed feeding, monitoring dissolved oxygen, pumps and alarms in recirculating systems | Species, tank density, edible yield, feed conversion, permitted supply and discharge, backup oxygen and power during outages |
| Marine aquaculture | Site sensing and farm monitoring for shellfish or finfish, harvest scheduling and cold-chain monitoring | Water quality, ecological carrying capacity, storms, edible fraction, seasonal closures and refrigerated transport |

For a concrete comparison, the existing site model uses 20 litres of make-up water per kg of hydroponic lettuce versus 250 litres/kg for the field case. A tonne therefore represents 20 versus 250 m³. These lettuce coefficients are location-specific. The aquaculture example requires 2 tonnes live fish and 2.4 tonnes feed for 1 tonne of fillet. At 6 kWh per live kg this implies 12 MWh before cold storage. An eight-hour outage in the existing district test exposes 8 kWh of missing backup. Applying these coefficients to all vegetables or all fish would give misleading national totals. [Qazna technology study](../examples/food_technologies.rs) · [FAO agricultural automation](https://www.fao.org/4/cb9479en/online/sofa-2022/digital-automation-technologies-robotics.html) · [FAO water reuse in aquaculture](https://www.fao.org/4/x5744e/x5744e0g.htm)

## Reproduction

From the project directory, run the geography example, then the offline food calculation and the standard-library allocation checks.

```sh
cargo run --locked --example geography_study -- research/geography-results.json
python3 scripts/world_food.py research/world-food.json
python3 scripts/world_crop_plan.py
python3 scripts/grain_calendar.py
python3 scripts/district_flour.py
python3 scripts/test_district_flour.py
python3 scripts/test_world_food.py
```

To find a fresh allocation, run `python3 scripts/world_crop_plan.py --solve` with SciPy (tested with 1.18.1 and HiGHS). Equally good allocations can differ. The normal project checks verify the published allocation without SciPy or a network connection. To refresh observations, download the five URL entries in `fixtures/world-food.json` into files with a common prefix followed by each source key, and the eight site JSON responses with the same prefix followed by the site name. Run `python3 scripts/import_world_food.py PREFIX`. Bulk-file hashes identify the input edition and site records preserve query coordinates, period, and both monthly series.
