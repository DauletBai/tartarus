"""Offline food and harvested-area screening. Run from any directory."""

import argparse
import json
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# EAT–Lancet 2025 figure 1. Sugar is optional and excluded from this production basket.
GRAMS = {
    "grains": 210,
    "roots": 50,
    "vegetables": 300,
    "fruit": 200,
    "nuts": 50,
    "pulses": 75,
    "milk": 250,
    "poultry": 30,
    "red_meat": 15,
    "aquatic": 30,
    "eggs": 15,
    "unsaturated_oil": 40,
    "tropical_oil": 6,
    "animal_fat": 5,
    "added_sugar": 0,
}
# Edible or extracted commodity tonnes per primary harvested tonne, before handling loss.
# Mixtures use the locally observed mix of harvested areas. Oil sources can substitute.
OUTPUT = {
    "grains": {"grains": 0.78},
    "roots": {"roots": 0.85},
    "vegetables": {"vegetables": 0.85},
    "fruit": {"fruit": 0.80},
    "pulses": {"pulses": 0.95},
    "nuts": {"tree_nuts": 0.48, "peanuts": 0.68},
    "oil": {"sunflower": 0.40, "rapeseed": 0.40, "soybeans": 0.18, "oil_palm": 0.20},
}
HANDLING_RETENTION = 0.90
DAYS = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31]


def apportion(weights, total):
    denom = sum(weights)
    divs = [divmod(w * total, denom) for w in weights]
    counts = [q for q, _ in divs]
    for i in sorted(range(len(weights)), key=lambda i: (-divs[i][1], i))[
        : total - sum(counts)
    ]:
        counts[i] += 1
    return counts


def demand(counts):
    # Age-scaled sensitivity case in adult reference equivalents; no clinical inference.
    hundredths = sum(p * w for p, w in zip(counts, [55, 75, 90, 100], strict=True))
    return {g: hundredths * grams * 365 / 100_000_000 for g, grams in GRAMS.items()}


def supply_chain(d):
    # 90% retention after processing. Primary animal quantities include handling.
    milk = (d["milk"] + 25 * d["animal_fat"]) / 0.90
    poultry, red, fish, eggs = [
        d[g] / (0.90 * r)
        for g, r in [
            ("poultry", 0.65),
            ("red_meat", 0.65),
            ("aquatic", 0.50),
            ("eggs", 0.88),
        ]
    ]
    # Fish is farmed in this scenario, other feeds expressed in dry grain equivalents.
    concentrate = 0.30 * milk + 1.8 * poultry + 3 * red + 1.2 * fish + 2 * eggs
    forage = 0.75 * milk + 7 * red
    edible = {
        g: d[g] / HANDLING_RETENTION
        for g in ["grains", "pulses", "roots", "vegetables", "fruit", "nuts"]
    }
    edible["oil"] = (d["unsaturated_oil"] + d["tropical_oil"]) / 0.90
    # Convert feed to the same output basis as the whole-grain stream.
    edible["grains"] += concentrate * OUTPUT["grains"]["grains"]
    return (
        edible,
        forage,
        {
            "milk_equivalent": milk,
            "poultry_live": poultry,
            "red_meat_live": red,
            "aquatic_live": fish,
            "eggs_in_shell": eggs,
            "grain_equivalent_feed": concentrate,
        },
    )


def land_model(countries, d):
    edible, forage, upstream = supply_chain(d)
    ha_by_group, gross, missing = {}, {}, []
    scale_from_2024 = {}
    for group, sources in OUTPUT.items():
        tonnes, hectares = 0.0, 0.0
        mass = defaultdict(float)
        observed_2024 = 0.0
        for c in countries:
            for crop, conversion in sources.items():
                for year, (area, output) in (
                    c.get("harvest_ha_t", {}).get(crop, {}).items()
                ):
                    if year == "2024":
                        observed_2024 += output * conversion
                    tonnes += output * conversion
                    hectares += area
                    mass[crop] += output
        scale_from_2024[group] = (
            round(edible[group] / observed_2024, 4) if observed_2024 else None
        )
        if not tonnes or not hectares:
            missing.append(group)
            continue
        ha_by_group[group] = edible[group] * hectares / tonnes
        for crop, production in mass.items():
            gross[crop] = round(edible[group] * production / tonnes, 2)
    # One harvest per physical hectare-year, including permanent crops.
    required = sum(ha_by_group.values())
    land = {}
    for name in ("cropland", "pasture", "equipped_irrigation"):
        vals = [c["land_ha"][name] for c in countries if name in c.get("land_ha", {})]
        land[name] = {
            "ha": round(sum(vals), 2) if vals else None,
            "reporting": len(vals),
        }

    def margin(field, hectares):
        row = land[field]
        return (
            round(row["ha"] - hectares, 2)
            if row["reporting"] == len(countries)
            else None
        )

    return {
        "land_2023": land,
        "missing_yield_groups": missing,
        "required_over_reported_2024_crop_mix": scale_from_2024,
        "crop_group_harvest_ha": rounded(ha_by_group),
        "gross_crop_t": gross,
        "primary_animal_and_feed_t": rounded(upstream),
        "cropland_required_ha": None if missing else round(required, 2),
        "cropland_margin_ha": None if missing else margin("cropland", required),
        "cropland_margin_at_20pct_yield_loss_ha": None
        if missing
        else margin("cropland", required / 0.8),
        "pasture_required_ha_at_2t_usable_dm_per_ha": round(forage / 2, 2),
        "pasture_margin_ha": margin("pasture", forage / 2),
    }


def rounded(row):
    return {k: round(v, 2) for k, v in row.items()}


def climate_test(site):
    # Common four-month warm-window comparison. No water carried between months.
    t, rain = site["temperature_c"], site["rain_mm_day"]
    start = max(range(12), key=lambda m: sum(t[(m + k) % 12] for k in range(4)))
    months = [(start + k) % 12 for k in range(4)]
    deficit = sum(max(0, 4 - 0.8 * rain[m]) * DAYS[m] for m in months)
    return {
        "first_month": start + 1,
        "four_month_rain_mm": round(sum(rain[m] * DAYS[m] for m in months), 1),
        "supplemental_net_m3_per_ha": round(deficit * 10),
        "months_mean_below_5c": sum(v < 5 for v in t),
    }


def aggregate(rows, population, observed=None):
    scenarios = {}
    for year in ("2026", "10bn"):
        counts = [sum(population[k][year][i] for k, _ in rows) for i in range(4)]
        food = demand(counts)
        # WHO fruit + vegetable guidance covers ages 2+. WPP groups straddle ages
        # 2 and 6, so bound the cohort total without assuming uniform birth years.
        a, b, c, d = counts
        lower_g_day = 250 * b + 400 * (c + d)
        upper_g_day = 250 * a + 350 * b + 400 * (c + d)
        scenarios[year] = {
            "who_fruit_vegetable_guideline_ages_2plus_t_year_bounds": [
                round(q * 365 / 1e6, 2) for q in (lower_g_day, upper_g_day)
            ],
            "population": sum(counts),
            "age_groups": counts,
            "annual_edible_t": rounded(food),
            "production": land_model(
                [observed] if observed is not None else [c for _, c in rows], food
            ),
        }
    return scenarios


def report():
    baseline = json.loads((ROOT / "fixtures/geography-baseline.json").read_text())[
        "world"
    ]
    geo = json.loads((ROOT / "research/geography-results.json").read_text())["world"]
    snapshot = json.loads((ROOT / "fixtures/world-food.json").read_text())
    countries = snapshot["countries"]
    ids = {r["iso3"]: r for r in baseline["areas"]}
    assert set(countries) == set(geo["scenario_people_by_iso3"]) == set(ids)
    lo, hi = geo["july_crossing_interval"]
    target = geo["target_people"]
    history = baseline["july_world_population"]
    w0, w1 = history[str(hi)] - target, target - history[str(lo)]
    population, regions = {}, defaultdict(list)
    for k, c in countries.items():
        age = c["age_counts"]
        weights = [
            a * w0 + b * w1 for a, b in zip(age[str(lo)], age[str(hi)], strict=True)
        ]
        population[k] = {
            "2026": apportion(age["2026"], ids[k]["july_population"]["2026"]),
            "10bn": apportion(weights, geo["scenario_people_by_iso3"][k]),
        }
        regions[c["region"]].append((k, c))
    return {
        "reference_g_per_adult_day": GRAMS,
        "countries": {k: aggregate([(k, c)], population) for k, c in countries.items()},
        "regions_pooled": {
            r: aggregate(rows, population, snapshot["regional_observations"][r])
            for r, rows in sorted(regions.items())
        },
        "world_pooled": aggregate(
            list(countries.items()),
            population,
            snapshot["regional_observations"]["World"],
        ),
        "climate_windows": {
            k: climate_test(s) for k, s in snapshot["climate_sites"].items()
        },
    }


if __name__ == "__main__":
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("output", type=Path)
    args = p.parse_args()
    args.output.write_text(
        json.dumps(report(), sort_keys=True, indent=2, allow_nan=False) + "\n"
    )
