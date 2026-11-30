"""Solve or independently verify regional crop and forage allocations for ten billion residents."""

import argparse
import json
import math
from collections import defaultdict

from world_food import HANDLING_RETENTION, OUTPUT, ROOT, supply_chain

CASES = {
    "twice_recent_area": (2, 1.0, 0.0),
    "five_times_recent_area": (5, 1.0, 0.0),
    "five_times_area_lower_yield": (5, 0.8, 0.0),
    "five_times_area_local_grain": (5, 1.0, 0.5),
    "five_times_area_local_grain_lower_yield": (5, 0.8, 0.5),
}
FILE = ROOT / "research/world-crop-plan.json"
TOL = 1e-7


def grain_limits(region, food, rows, output):
    """Return annual direct food need and the stand-alone local ceiling in edible Mt."""
    need = food["regions_pooled"][region]["10bn"]["annual_edible_t"]["grains"] / 1e6
    key = region + "/grains"
    if key not in output:
        return need, None
    area = min(rows["land/" + region][1], rows["expansion/" + key][1])
    return need, area * output[key][1] * HANDLING_RETENTION


def constraints(expansion, yield_factor, floor_share, food, observations):
    # x in million harvested hectares; demands and production in million tonnes.
    # All rows are upper bounds. The final variable z is a guaranteed share, in [0,1].
    required = defaultdict(float)
    local = {}
    for region, row in food["regions_pooled"].items():
        edible, forage, _ = supply_chain(row["10bn"]["annual_edible_t"])
        local[region] = {**edible, "forage": forage}
        for group, tonnes in local[region].items():
            required[group] += tonnes / 1e6
    rows = {"full_coverage": ({"z": 1.0}, 1.0)}
    output = {}
    for region in sorted(food["regions_pooled"]):
        obs = observations[region]
        area_vars = {}
        for group, crops in OUTPUT.items():
            area = primary = 0.0
            for crop, conversion in crops.items():
                history = obs.get("harvest_ha_t", {}).get(crop, {})
                # Only complete three-year component histories support expansion here.
                if len(history) == 3:
                    area += sum(ha for ha, _ in history.values()) / 3
                    primary += sum(t for _, t in history.values()) * conversion / 3
            if area and primary:
                key = region + "/" + group
                output[key] = (group, primary / area * yield_factor)
                area_vars[key] = 1.0
                rows["expansion/" + key] = ({key: 1.0}, expansion * area / 1e6)
        rows["land/" + region] = (area_vars, 0.90 * obs["land_ha"]["cropland"] / 1e6)
        key = region + "/forage"
        output[key] = ("forage", 2.0 * yield_factor)
        rows["grass/" + region] = ({key: 1.0}, 0.90 * obs["land_ha"]["pasture"] / 1e6)
    if floor_share:
        for region in local:
            need, ceiling = grain_limits(region, food, rows, output)
            if ceiling is not None and need > 0:
                key = region + "/grains"
                # Fractions of direct food need; feed cannot enlarge the policy target.
                rows["food_grain_floor/" + region] = (
                    {key: -output[key][1] * HANDLING_RETENTION / need},
                    -min(floor_share, ceiling / need),
                )
    for group, need in required.items():
        coverage = {key: rate / need for key, (g, rate) in output.items() if g == group}
        rows["cover/" + group] = (
            {"z": 1.0, **{k: -v for k, v in coverage.items()}},
            0.0,
        )
        rows["limit/" + group] = (coverage, 1.0)
    return rows, output, required, local


def dot(weights, values):
    return sum(w * values.get(k, 0.0) for k, w in weights.items())


def solve(rows, output, required, local):
    from scipy.optimize import linprog

    variables = [*sorted(output), "z"]
    index = {v: i for i, v in enumerate(variables)}
    matrix = []
    bounds = []
    for weights, b in rows.values():
        row = [0.0] * len(variables)
        for k, w in weights.items():
            row[index[k]] = w
        matrix.append(row)
        bounds.append(b)
    objective = [0.0] * (len(variables) - 1) + [-1.0]
    first = linprog(objective, A_ub=matrix, b_ub=bounds, method="highs")
    if not first.success:
        raise RuntimeError(first.message)
    # With the guaranteed coverage fixed, fill the other categories as far as possible.
    objective = [-output[k][1] / required[output[k][0]] for k in variables[:-1]] + [0.0]
    fixed = [(0, None)] * (len(variables) - 1) + [(first.x[-1], first.x[-1])]
    second = linprog(objective, A_ub=matrix, b_ub=bounds, bounds=fixed, method="highs")
    if not second.success:
        raise RuntimeError(second.message)
    # At the same global coverage, prefer using output where the need arises.
    # Each extra variable is a locally consumed fraction of global group demand.
    n = len(output)
    third_matrix = [r + [0.0] * n for r in matrix]
    third_bounds = list(bounds)
    third_matrix.append(objective + [0.0] * n)
    third_bounds.append(second.fun + 1e-10)
    local_bounds = []
    for i, key in enumerate(variables[:-1]):
        region, group = key.split("/")
        coeff = [0.0] * (len(variables) + n)
        coeff[i] = -output[key][1] / required[group]
        coeff[len(variables) + i] = 1.0
        third_matrix.append(coeff)
        third_bounds.append(0.0)
        local_bounds.append((0, local[region][group] / (1e6 * required[group])))
    third = linprog(
        [0.0] * len(variables) + [-1.0] * n,
        A_ub=third_matrix,
        b_ub=third_bounds,
        bounds=fixed + local_bounds,
        method="highs",
    )
    if not third.success:
        raise RuntimeError(third.message)
    return {
        "million_ha_and_coverage": {
            k: float(v)
            for k, v in zip(variables, third.x[: len(variables)], strict=True)
            if v
        },
        "max_min_dual": {
            k: float(-v)
            for k, v in zip(rows, first.ineqlin.marginals, strict=True)
            if v
        },
    }


def verify(rows, output, required, local, observations, witness):
    x, y = witness["million_ha_and_coverage"], witness["max_min_dual"]
    if x.keys() - (output.keys() | {"z"}) or y.keys() - rows.keys():
        raise ValueError("unknown allocation or certificate row")
    if any(not math.isfinite(v) or v < -TOL for v in [*x.values(), *y.values()]):
        raise ValueError("invalid hectares or dual price")
    prices = defaultdict(float)
    upper = 0.0
    for name, (coeff, bound) in rows.items():
        if dot(coeff, x) > bound + TOL:
            raise ValueError("resource or coverage violation: " + name)
        price = y.get(name, 0.0)
        upper += price * bound
        for k, v in coeff.items():
            prices[k] += v * price
    for k in [*output, "z"]:
        if prices[k] + TOL < float(k == "z"):
            raise ValueError("invalid upper bound: " + k)
    if abs(upper - x["z"]) > TOL:
        raise ValueError("allocation and upper bound differ")
    totals = defaultdict(float)
    regions = defaultdict(dict)
    for k, (group, rate) in output.items():
        region = k.split("/")[0]
        tonnes = x.get(k, 0.0) * rate * 1e6
        regions[region][group] = round(tonnes, 2)
        totals[group] += tonnes
    gross = defaultdict(dict)
    balances = {}
    for region, needs in local.items():
        balances[region] = {
            g: round(regions[region].get(g, 0) - v, 2) for g, v in needs.items()
        }
        for group, crops in OUTPUT.items():
            history = observations[region].get("harvest_ha_t", {})
            weights = {
                c: sum(t for _, t in history[c].values())
                for c in crops
                if len(history.get(c, {})) == 3
            }
            denom = sum(w * crops[c] for c, w in weights.items())
            if denom:
                for c, w in weights.items():
                    gross[region][c] = round(
                        regions[region].get(group, 0) * w / denom, 2
                    )
    return {
        "regional_gross_crop_t": dict(gross),
        "regional_output_minus_need_t": balances,
        "guaranteed_share": round(x["z"], 8),
        "verified_upper_bound": round(upper, 8),
        "coverage_by_group": {
            g: round(totals[g] / (n * 1e6), 8) for g, n in sorted(required.items())
        },
        "regional_output_t_after_conversion_before_handling": dict(regions),
    }


def grain_exposure(food, rows, output, witness, floor_share):
    """Annual grain earmarked for people first, before any local use for feed."""
    regions = {}
    total_gap = 0.0
    for region in sorted(food["regions_pooled"]):
        need, ceiling = grain_limits(region, food, rows, output)
        key = region + "/grains"
        produced = witness["million_ha_and_coverage"].get(key, 0) * output.get(key, ("grains", 0))[1]
        available = min(need, produced * HANDLING_RETENTION)
        gap = max(0.0, need - available) * 1e6
        total_gap += gap
        regions[region] = {
            "annual_direct_need_edible_t": round(need * 1e6, 2),
            "locally_available_for_people_edible_t": round(available * 1e6, 2),
            "minimum_inbound_edible_t": round(gap, 2),
            "requested_local_floor_edible_t": round(floor_share * need * 1e6, 2),
            "standalone_local_ceiling_edible_t": None if ceiling is None else round(ceiling * 1e6, 2),
        }
    return {"regions": regions, "minimum_inbound_edible_t": round(total_gap, 2)}


def run(regenerate):
    food = json.loads((ROOT / "research/world-food.json").read_text())
    obs = json.loads((ROOT / "fixtures/world-food.json").read_text())[
        "regional_observations"
    ]
    results = {} if regenerate else json.loads(FILE.read_text())
    if not regenerate and results.keys() != CASES.keys():
        raise ValueError("unexpected scenario set")
    for name, (expansion, factor, floor_share) in CASES.items():
        rows, output, required, local = constraints(expansion, factor, floor_share, food, obs)
        witness = (
            solve(rows, output, required, local)
            if regenerate
            else results[name]["witness"]
        )
        summary = verify(rows, output, required, local, obs, witness)
        summary["direct_grain"] = grain_exposure(food, rows, output, witness, floor_share)
        if not regenerate and results[name]["summary"] != summary:
            raise ValueError(
                "published production differs from verified solution: " + name
            )
        results[name] = {"witness": witness, "summary": summary}
    if regenerate:
        FILE.write_text(
            json.dumps(results, indent=2, sort_keys=True, allow_nan=False) + "\n"
        )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--solve", action="store_true")
    run(parser.parse_args().solve)
