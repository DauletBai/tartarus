"""Compare two national capital allocations in constant 2025 tenge, offline."""

import argparse
import json
from decimal import Decimal
from fractions import Fraction
from pathlib import Path

from world_food import ROOT, OUTPUT, HANDLING_RETENTION

RESULT = ROOT / "research/kazakhstan-strategy.json"
# BNS annual fixed capital investment, thousand KZT; see completion-roadmap.md.
NATIONAL = 23_492_501_004_000
MINING = 3_348_817_995_000
AGRICULTURE = 1_153_598_515_000
CROPS = {"vegetables": "vegetables_t_2024", "roots": "potatoes_t_2024"}


def present(value):
    """Round only for display. All capacity calculations use exact ratios."""
    return round(float(value), 3)


def compare(observed, shift_pct, harvest_pct, handling_pct, power_pct=100, build_years=5):
    for pct in [shift_pct, handling_pct, power_pct, *harvest_pct]:
        if type(pct) is not int or not 0 <= pct <= 100:
            raise ValueError("expected an integer percentage in [0,100]")
    if not 0 <= build_years <= 5:
        raise ValueError("build period outside the study horizon")
    if len(harvest_pct) != 5:
        raise ValueError("a five-year sequence is required")
    current = Fraction(str(HANDLING_RETENTION))
    if Fraction(handling_pct, 100) < current:
        raise ValueError("upgraded retention below baseline")
    annual_shift = Fraction(MINING * shift_pct, 100)
    # At a 1% shift, the design target is to equip an additional tenth of the
    # reference harvest each year. No production benefit before commissioning.
    coverage = Fraction(0)
    reference = sum(observed[field] for field in CROPS.values())
    years = []
    total_gain = 0
    for offset, harvest in enumerate(harvest_pct):
        capital = min(annual_shift, (1 - coverage) * MINING / 10) if offset < build_years else Fraction(0)
        coverage += capital * 10 / MINING
        harvest_share = Fraction(harvest, 100)
        # Fixed spare electricity allocated to handling, independently of
        # procurement: 40 kWh per raw tonne and up to 40% baseline throughput.
        run_limit = reference * Fraction(2, 5) * Fraction(power_pct, 100)
        # Shared annual operating limits also allow 45% throughput at 2
        # worker-hours/t and 50% throughput at 0.2 m3/t. Yield stress
        # reduces harvest; it does not manufacture spare irrigation water.
        labour_limit = reference * Fraction(45, 100)
        water_limit = reference * Fraction(1, 2)
        treated = min(reference * harvest_share * coverage, run_limit, labour_limit, water_limit)
        crops = {}
        for crop, field in CROPS.items():
            edible = Fraction(str(OUTPUT[crop][crop]))
            raw = observed[field] * harvest_share
            treated_crop = treated * observed[field] / reference
            baseline = raw * edible * current
            gain = treated_crop * edible * (Fraction(handling_pct, 100) - current)
            total_gain += gain
            crops[crop] = dict(baseline_edible_t=present(baseline),
                               alternative_edible_t=present(baseline + gain),
                               additional_edible_t=present(gain))
        years.append(dict(year=2027 + offset, harvest_pct=harvest,
                          commissioned_pct=present(100 * coverage),
                          total_capital_kzt=NATIONAL, redirected_kzt=round(capital),
                          mining_kzt=round(MINING - capital),
                          agrofood_increment_kzt=round(capital),
                          operating_electricity_kwh=round(treated * 40),
                          handling_water_m3=present(treated / 5), worker_hours=present(treated * 2),
                          treated_raw_t=present(treated), crops=crops))
    cost = sum(y["redirected_kzt"] for y in years)
    return dict(years=years, five_year_redirected_kzt=cost,
                five_year_additional_edible_t=present(total_gain),
                five_year_capital_per_additional_kg_kzt=(
                    present(cost / (1000 * total_gain)) if total_gain else None),
                minimum_normal_value_per_kg_at_20pct_price_drop_kzt=(
                    present(cost / (800 * total_gain)) if total_gain else None))


def household_delivery(gain_t, population, loss_pct):
    """Five-year physical ceiling at equal shares, before household affordability."""
    if population <= 0 or gain_t < 0 or not 0 <= loss_pct <= 100:
        raise ValueError("invalid household delivery inputs")
    available = Fraction(str(gain_t))
    lost = available * loss_pct / 100
    delivered = available - lost
    assert delivered + lost == available
    return dict(loss_pct=loss_pct, delivered_t=present(delivered), lost_t=present(lost),
                kg_per_person=present(delivered * 1000 / population),
                lowest_fifth_t=present(delivered / 5))


def study():
    national = json.loads((ROOT / "fixtures/geography-baseline.json").read_text())["kazakhstan"]["national"]
    people = national["people_2026_10_01"]
    rural = national["rural_people_2026_10_01"]
    cases = {}
    for name, harvest, power in [
        ("normal", [100] * 5, 100), ("dry_year_three", [100, 100, 80, 100, 100], 100),
        ("half_spare_power", [100] * 5, 50),
    ]:
        cases[name] = compare(national, 1, harvest, 95, power)
    cases["stop_building_after_four_years"] = compare(national, 1, [100] * 5, 95, build_years=4)
    for case in cases.values():
        gain = case["five_year_additional_edible_t"]
        case["household_delivery"] = [household_delivery(gain, people, pct) for pct in (0, 10, 25)]
    assert household_delivery(100, 10_000, 100)["delivered_t"] == 0
    assert household_delivery(100, 10_000, 25)["kg_per_person"] == 7.5
    lean = cases["stop_building_after_four_years"]
    assert lean["five_year_additional_edible_t"] == cases["normal"]["five_year_additional_edible_t"]
    assert lean["five_year_redirected_kzt"] < cases["normal"]["five_year_redirected_kzt"]
    flat = compare(national, 0, [100] * 5, 95)
    assert flat["five_year_additional_edible_t"] == flat["five_year_redirected_kzt"] == 0
    assert compare(national, 1, [100] * 5, 90)["five_year_additional_edible_t"] == 0
    assert compare(national, 1, [100] * 5, 95, 0)["five_year_capital_per_additional_kg_kzt"] is None
    for case in cases.values():
        for y in case["years"]:
            assert y["mining_kzt"] + y["agrofood_increment_kzt"] == MINING
    assert cases["half_spare_power"]["five_year_additional_edible_t"] < cases["dry_year_three"]["five_year_additional_edible_t"] < cases["normal"]["five_year_additional_edible_t"]
    # Equal per-person sharing is an illustrative allocation, not an observed delivery.
    gain_kg = cases["normal"]["five_year_additional_edible_t"] * 1000
    # Distribution by income group cannot be inferred from sector output alone.
    low_share = Decimal("4.09") + Decimal("5.33")
    return dict(reference_capital_kzt=dict(total=NATIONAL, mining=MINING, agriculture_forestry_fishing=AGRICULTURE),
                reference_harvest_t={k: national[v] for k, v in CROPS.items()},
                population_2026_10_01=people, rural_population_2026_10_01=rural,
                lowest_fifth_share_of_consumption_income_pct=float(low_share),
                illustrative_equal_share_over_five_years=dict(kg_per_resident=round(gain_kg / people, 3),
                    rural_t=round(gain_kg * rural / people / 1000, 3),
                    bottom_fifth_t=round(gain_kg * 0.2 / 1000, 3)),
                cases=cases)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = json.dumps(study(), indent=2) + "\n"
    if args.output:
        args.output.write_text(report)
    elif RESULT.read_text() != report:
        raise SystemExit("Published national strategy results differ")
