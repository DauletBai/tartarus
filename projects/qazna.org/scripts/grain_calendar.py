"""Three-year Kazakhstan direct-food grain balance, in integer edible kilograms."""

import json
from datetime import date
from decimal import Decimal

from world_food import ROOT

# Two cumulative national field reports. Dates locate model releases, kilograms
# in a warehouse would need separate receipts. The October total is the window end.
CHECKPOINTS = (
    ("2024-09-12", 8_000_000, "https://www.gov.kz/memleket/entities/moa/press/news/details/845230?lang=ru"),
    ("2024-10-24", 26_500_000, "https://www.gov.kz/org/vko-glubokoe/press/news/details/870847?lang=ru"),
)
FILE = ROOT / "research/kazakhstan-grain-calendar.json"


def daily_balance(annual_need, delays, harvest_percent):
    """Use equal 365-day years and cumulative rounding to conserve every kg."""
    flows = []
    for delay, percent in zip(delays, harvest_percent, strict=True):
        if delay < 0 or not 0 <= percent <= 100 or annual_need <= 0:
            raise ValueError("invalid grain calendar")
        harvested = annual_need * percent // 100
        receipts = [0] * 365
        prior = 0
        for stamp, cumulative_t, _ in CHECKPOINTS:
            observed = date.fromisoformat(stamp)
            day = (observed.replace(year=2025) - date(2025, 1, 1)).days + delay
            if day >= 365:
                raise ValueError("release falls outside the model year")
            cumulative_kg = harvested * cumulative_t // CHECKPOINTS[-1][1]
            receipts[day] += cumulative_kg - prior
            prior = cumulative_kg
        for day, receipt in enumerate(receipts):
            need = annual_need * (day + 1) // 365 - annual_need * day // 365
            flows.append((receipt, need))
    return flows


def minimum_opening(flows):
    balance = low = 0
    for supply, need in flows:
        balance += supply - need
        low = min(low, balance)
    return -low


def replay(flows, opening):
    stock = opening
    missing = 0
    first_missed = None
    closing = []
    for day, (supply, need) in enumerate(flows, 1):
        available = stock + supply
        shortage = max(0, need - available)
        if shortage and first_missed is None:
            first_missed = {"year": (day - 1) // 365 + 1, "day_of_year": (day - 1) % 365 + 1}
        missing += shortage
        stock = available - (need - shortage)
        if day % 365 == 0:
            closing.append(stock)
    return {"unserved_kg": missing, "first_unserved_day": first_missed, "year_end_stock_kg": closing}


def report():
    food = json.loads((ROOT / "research/world-food.json").read_text(), parse_float=Decimal)
    country = food["countries"]["KAZ"]["10bn"]
    annual = int(country["annual_edible_t"]["grains"] * 1000)
    base = minimum_opening(daily_balance(annual, [0], [100]))
    cases = {}
    for name, delays, percentages in (
        ("on_time", [0, 0, 0], [100, 100, 100]),
        ("second_year_late", [0, 30, 0], [100, 100, 100]),
        ("second_year_late_and_short", [0, 30, 0], [100, 80, 100]),
        ("repeated_short_harvest", [0, 0, 0], [100, 80, 80]),
    ):
        flows = daily_balance(annual, delays, percentages)
        needed = minimum_opening(flows)
        cases[name] = {
            "delay_days": delays, "harvest_percent": percentages,
            "minimum_opening_kg": needed,
            "with_minimum_opening": replay(flows, needed),
            "with_normal_opening": replay(flows, base),
        }
    return {
        "population": country["population"], "annual_direct_need_edible_kg": annual,
        "checkpoints_date_cumulative_field_t_source": CHECKPOINTS, "cases": cases,
    }


if __name__ == "__main__":
    import argparse

    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--write", action="store_true")
    content = json.dumps(report(), indent=2, sort_keys=True) + "\n"
    if parser.parse_args().write:
        FILE.write_text(content)
    elif FILE.read_text() != content:
        raise SystemExit("published Kazakhstan grain calendar differs")
