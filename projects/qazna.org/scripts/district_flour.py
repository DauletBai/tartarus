"""Reconcile one district flour channel with cumulative reports and linked lot records."""

import argparse
import json
from datetime import date, timedelta
from pathlib import Path

from grain_calendar import minimum_opening
from world_food import ROOT

FIXTURE = ROOT / "fixtures/kazaly-flour.json"
RESULT = ROOT / "research/kazaly-flour.json"


def kg(value):
    if type(value) is not int or value < 0:
        raise ValueError("expected nonnegative whole kilograms")
    return value


def label(value):
    if not isinstance(value, str) or not value.strip():
        raise ValueError("expected a nonempty identifier")
    return value


def period_flows(data):
    first = start = date.fromisoformat(data["start"])
    if (first.month, first.day) != (1, 1):
        raise ValueError("year-to-date series must begin on January 1")
    periods = []
    last = 0
    for row in data["year_to_date"]:
        end = date.fromisoformat(row["period_end"])
        cumulative = kg(row["cumulative_kg"])
        if end < start or end.year != first.year or cumulative < last:
            raise ValueError("inconsistent cumulative series")
        periods.append((start, end, cumulative - last))
        start, last = end + timedelta(days=1), cumulative
    if not periods or not last:
        raise ValueError("positive reported volume is required for this timing study")
    return periods


def linked_receipts(data, periods):
    """One intake and milling batch per distinct elevator dispatch; partial flour receipts allowed."""
    seen = set()

    def document(row):
        key = label(row["id"])
        if key in seen:
            raise ValueError("duplicate document " + key)
        seen.add(key)
        return key

    dispatches = {}
    for row in data["elevator_dispatches"]:
        key = document(row)
        label(row["elevator"])
        dispatches[key] = (date.fromisoformat(row["date"]), label(row["mill"]), kg(row["wheat_kg"]))

    batches = {}
    milled_dispatches = set()
    for row in data["mill_batches"]:
        key = document(row)
        document(row["intake"])
        ref = row["dispatch_id"]
        if ref not in dispatches or ref in milled_dispatches:
            raise ValueError("unknown or reused wheat dispatch")
        milled_dispatches.add(ref)
        sent, mill, shipped = dispatches[ref]
        arrival = date.fromisoformat(row["intake"]["date"])
        processed = date.fromisoformat(row["date"])
        if row["mill"] != mill or not sent <= arrival <= processed:
            raise ValueError("intake or milling does not match dispatch")
        received = kg(row["intake"]["wheat_kg"])
        used = kg(row["processed_wheat_kg"])
        flour = kg(row["flour_kg"])
        if not used <= received <= shipped or used != flour + kg(row["byproduct_kg"]) + kg(row["loss_kg"]):
            raise ValueError("milling mass does not reconcile")
        batches[key] = [processed, flour, label(row["product"])]

    first, final = periods[0][0], periods[-1][1]
    daily = [0] * ((final - first).days + 1)
    matched = []
    shipments = {}
    for row in data["flour_dispatches"]:
        key = document(row)
        batch = batches.get(row["batch_id"])
        day = date.fromisoformat(row["date"])
        if batch is None or batch[2] != data["product"] or day < batch[0]:
            raise ValueError("unmatched product, batch or release date")
        if row["district"] != data["district"] or row["operator"] != data["operator"]:
            raise ValueError("release belongs to a different district or operator")
        weight = kg(row["flour_kg"])
        if weight > batch[1]:
            raise ValueError("release exceeds remaining batch flour")
        batch[1] -= weight
        shipments[key] = [day, label(row["receiver"]), weight]

    for row in data["district_receipts"]:
        key = document(row)
        shipment = shipments.get(row["flour_dispatch_id"])
        day = date.fromisoformat(row["date"])
        if shipment is None or row["receiver"] != shipment[1] or not max(first, shipment[0]) <= day <= final:
            raise ValueError("unmatched flour release, receiver or receipt date")
        weight = kg(row["flour_kg"])
        if weight > shipment[2]:
            raise ValueError("receipts exceed dispatched flour")
        shipment[2] -= weight
        daily[(day - first).days] += weight
        matched.append(key)
    for start, end, supplied in periods:
        if sum(daily[(start-first).days:(end-first).days+1]) > supplied:
            raise ValueError("lot receipts exceed the district period total")
    return daily, sorted(matched)


def study(data):
    periods = period_flows(data)
    first = periods[0][0]
    linked, ids = linked_receipts(data, periods)
    days, total = len(linked), sum(amount for _, _, amount in periods)
    # A level call for flour over the window, conserving the reported amount to the kg.
    reference = [total * (i+1) // days - total * i // days for i in range(days)]
    orders = data["daily_orders_kg"]
    if orders is not None:
        if len(orders) != days:
            raise ValueError("daily orders must cover every day in the window")
        orders = [kg(v) for v in orders]
    demand = reference if orders is None else orders
    early, late = linked.copy(), linked.copy()
    summary = []
    for (start, end, amount), row in zip(periods, data["year_to_date"], strict=True):
        a, b = (start-first).days, (end-first).days
        documented = sum(linked[a:b+1])
        early[a] += amount - documented
        late[b] += amount - documented
        summary.append({"from": str(start), "through": str(end), "received_kg": amount,
                        "lot_linked_kg": documented, "source": row.get("source", data["source"])})
    opening = data["opening_flour_kg"]
    if opening is not None:
        opening = kg(opening)
    closing = first_short = unserved = None
    if opening is not None and orders is not None and total == sum(linked):
        stock = opening
        unserved = 0
        for i, (supply, need) in enumerate(zip(linked, orders, strict=True)):
            if stock + supply < need and first_short is None:
                first_short = str(first + timedelta(days=i))
            unserved += max(0, need - stock - supply)
            stock = max(0, stock + supply - need)
        closing = stock
    counted = data.get("counted_closing_flour_kg")
    if counted is not None:
        counted = kg(counted)
    difference = None if counted is None or closing is None else counted - closing
    earlier = data.get("earlier_report")
    parts = None
    if earlier is not None:
        parts = sum(kg(v) for v in earlier["operator_kg"].values())
        if parts != kg(earlier["total_flour_kg"]):
            raise ValueError("earlier operator breakdown disagrees with period total")
    return {
        "district": data["district"], "product": data["product"], "operator": data["operator"],
        "source": data["source"], "earlier_period": earlier["period"] if earlier else None, "earlier_reconciled_kg": parts,
        "periods": summary, "reported_kg": total, "linked_receipt_ids": ids,
        "matched_chain_kg": sum(linked), "awaiting_lot_records_kg": total - sum(linked),
        "demand_basis": "daily orders" if orders is not None else "even call on reported flour",
        "minimum_opening_kg_bounds": [minimum_opening(zip(series, demand, strict=True))
                                      for series in (early, late)],
        "missing_for_daily_balance": [name for name, missing in (
            ("opening flour inventory", opening is None), ("dated flour orders", orders is None),
            ("dated receipts linked to elevator and mill", total != sum(linked))) if missing],
        "calculated_closing_stock_kg": closing, "first_unserved_order_date": first_short,
        "unserved_order_kg": unserved,
        "counted_minus_calculated_closing_kg": difference,
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--input", type=Path, default=FIXTURE)
    parser.add_argument("--output", type=Path, help="write the calculation to this file")
    args = parser.parse_args()
    result = json.dumps(study(json.loads(args.input.read_text())), indent=2) + "\n"
    if args.output:
        args.output.write_text(result)
    elif args.input != FIXTURE:
        print(result, end="")
    elif result != RESULT.read_text():
        raise SystemExit("published district flour calculation differs")
