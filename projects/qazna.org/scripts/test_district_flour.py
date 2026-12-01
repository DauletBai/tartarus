"""Quarterly reports, reversible timing bounds, and single-use evidence for flour."""

import copy
import json
import unittest

from district_flour import FIXTURE, study


def complete_case():
    data = json.loads(FIXTURE.read_text())
    data.update({
        "year_to_date": [{"period_end": "2023-01-03", "cumulative_kg": 60}],
        "elevator_dispatches": [{"id": "A/1", "elevator": "A", "mill": "B",
                                 "date": "2022-12-29", "wheat_kg": 100}],
        "mill_batches": [{"id": "B/batch2", "mill": "B", "date": "2022-12-31",
                         "dispatch_id": "A/1", "intake": {"id": "B/intake", "date": "2022-12-30",
                         "wheat_kg": 93}, "processed_wheat_kg": 90, "flour_kg": 65,
                         "byproduct_kg": 24, "loss_kg": 1, "product": data["product"]}],
        "flour_dispatches": [{"id": "B/3", "batch_id": "B/batch2", "date": "2023-01-01",
                              "receiver": "Bakery A", "district": data["district"],
                              "operator": data["operator"], "flour_kg": 64}],
        "district_receipts": [{"id": "bakery/4", "flour_dispatch_id": "B/3", "receiver": "Bakery A",
                               "date": "2023-01-02", "flour_kg": 10},
                              {"id": "bakery/5", "flour_dispatch_id": "B/3", "receiver": "Bakery A",
                               "date": "2023-01-03", "flour_kg": 50}],
        "opening_flour_kg": 20, "daily_orders_kg": [20, 20, 20],
    })
    return data


class DistrictFlour(unittest.TestCase):
    def test_reports_reconcile_without_counting_cumulative_totals_twice(self):
        result = study(json.loads(FIXTURE.read_text()))
        self.assertEqual([r["received_kg"] for r in result["periods"]], [60000, 75000, 75000, 120000])
        self.assertEqual(result["earlier_reconciled_kg"], 263000)
        self.assertEqual(result["awaiting_lot_records_kg"], 330000)
        self.assertEqual(result["minimum_opening_kg_bounds"], [36821, 119095])
        self.assertIsNone(result["unserved_order_kg"])

    def test_linked_batch_preserves_unserved_day_and_partial_receipts(self):
        data = complete_case()
        r = study(data)
        self.assertEqual(r["matched_chain_kg"], 60)
        self.assertEqual(r["minimum_opening_kg_bounds"], [30, 30])
        self.assertEqual(r["first_unserved_order_date"], "2023-01-02")
        self.assertEqual((r["unserved_order_kg"], r["calculated_closing_stock_kg"]), (10, 30))
        data["counted_closing_flour_kg"] = 28
        self.assertEqual(study(data)["counted_minus_calculated_closing_kg"], -2)
        data["district_receipts"].pop()
        r = study(data)
        self.assertEqual(r["minimum_opening_kg_bounds"], [0, 30])
        self.assertEqual(r["awaiting_lot_records_kg"], 50)
        self.assertIsNone(r["calculated_closing_stock_kg"])
        self.assertIsNone(r["counted_minus_calculated_closing_kg"])

    def test_timing_bounds_are_attainable_and_cover_every_schedule(self):
        data = complete_case()
        data["year_to_date"][0]["cumulative_kg"] = 7
        data["district_receipts"] = []
        data["daily_orders_kg"] = [3, 2, 2]
        bounds = study(data)["minimum_opening_kg_bounds"]
        minima = []
        for first in range(8):
            for second in range(8 - first):
                deliveries = [first, second, 7 - first - second]
                for opening in range(8):
                    stock = opening
                    for amount, order in zip(deliveries, data["daily_orders_kg"], strict=True):
                        stock += amount - order
                        if stock < 0:
                            break
                    else:
                        minima.append(opening)
                        break
        self.assertEqual(bounds, [min(minima), max(minima)])
        self.assertEqual(bounds, [0, 5])

    def test_refuses_unmatched_and_double_counted_records(self):
        for table, key, value in [
            ("mill_batches", "loss_kg", 2), ("mill_batches", "dispatch_id", "different"),
            ("mill_batches", "product", "bran"), ("flour_dispatches", "operator", "other"),
            ("flour_dispatches", "flour_kg", 66), ("district_receipts", "date", "2022-12-30"),
            ("district_receipts", "id", "A/1"), ("district_receipts", "receiver", "Other bakery"),
            ("district_receipts", "flour_kg", 16), ("year_to_date", "cumulative_kg", 59),
        ]:
            with self.subTest(table=table, key=key):
                data = complete_case()
                data[table][0][key] = value
                with self.assertRaises(ValueError):
                    study(data)
        data = complete_case()
        other = copy.deepcopy(data["mill_batches"][0])
        other["id"], other["intake"]["id"] = "B/second", "B/intake2"
        data["mill_batches"].append(other)
        with self.assertRaisesRegex(ValueError, "reused"):
            study(data)


if __name__ == "__main__":
    unittest.main()
