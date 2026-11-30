"""Independent conservation, coverage, unit and failure checks for the food study."""

import copy
import json
import unittest

from grain_calendar import daily_balance, minimum_opening, replay
from world_crop_plan import CASES, FILE, constraints, verify
from world_food import GRAMS, ROOT, climate_test, demand, land_model, report


class FoodChecks(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.r = report()

    def test_population_and_food_close_through_both_geographic_levels(self):
        for year in ("2026", "10bn"):
            world = self.r["world_pooled"][year]
            for level in ("regions_pooled", "countries"):
                rows = [v[year] for v in self.r[level].values()]
                self.assertEqual(
                    sum(r["population"] for r in rows), world["population"]
                )
                for i in range(4):
                    self.assertEqual(
                        sum(r["age_groups"][i] for r in rows), world["age_groups"][i]
                    )
                for food in GRAMS:
                    subtotal = sum(r["annual_edible_t"][food] for r in rows)
                    self.assertAlmostEqual(
                        subtotal,
                        world["annual_edible_t"][food],
                        delta=(len(rows) + 1) * 0.005,
                    )
        self.assertEqual(len(self.r["regions_pooled"]), 22)
        self.assertEqual(len(self.r["countries"]), 237)
        self.assertEqual(self.r["world_pooled"]["10bn"]["population"], 10**10)
        self.assertEqual(demand([0, 0, 0, 1000])["vegetables"], 109.5)

    def test_area_units_and_missing_capacity(self):
        obs = {
            "land_ha": {"cropland": 100},
            "harvest_ha_t": {"vegetables": {"2024": [10, 200]}},
        }
        basket = {k: 0 for k in GRAMS}
        basket["vegetables"] = 153
        r = land_model([obs], basket)
        self.assertAlmostEqual(r["crop_group_harvest_ha"]["vegetables"], 10)
        self.assertEqual(r["gross_crop_t"]["vegetables"], 200)
        self.assertIsNone(r["cropland_margin_ha"])
        self.assertIsNone(r["pasture_margin_ha"])
        world = self.r["world_pooled"]["10bn"]["production"]
        self.assertGreater(
            world["primary_animal_and_feed_t"]["grain_equivalent_feed"], 0
        )
        self.assertAlmostEqual(
            world["cropland_margin_at_20pct_yield_loss_ha"],
            world["land_2023"]["cropland"]["ha"] - world["cropland_required_ha"] / 0.8,
            delta=0.02,
        )

    def test_modified_production_or_claimed_optimum_fails(self):
        obs = json.loads((ROOT / "fixtures/world-food.json").read_text())[
            "regional_observations"
        ]
        saved = json.loads(FILE.read_text())
        for case, assumptions in CASES.items():
            rows, output, required, local = constraints(*assumptions, self.r, obs)
            original = saved[case]["witness"]
            changed = copy.deepcopy(original)
            key = next(k for k in output if k.endswith("/grains"))
            changed["million_ha_and_coverage"][key] = 10000
            with self.assertRaises(ValueError):
                verify(rows, output, required, local, obs, changed)
            changed = copy.deepcopy(original)
            changed["max_min_dual"].clear()
            with self.assertRaises(ValueError):
                verify(rows, output, required, local, obs, changed)

    def test_global_coverage_can_hide_a_local_food_gap(self):
        obs = json.loads((ROOT / "fixtures/world-food.json").read_text())["regional_observations"]
        saved = json.loads(FILE.read_text())
        case = "five_times_area_local_grain"
        rows, output, required, local = constraints(*CASES[case], self.r, obs)
        old = saved["five_times_recent_area"]["witness"]
        with self.assertRaisesRegex(ValueError, "food_grain_floor"):
            verify(rows, output, required, local, obs, old)
        summary = saved[case]["summary"]["direct_grain"]
        regions = summary["regions"]
        self.assertIsNone(regions["Polynesia"]["standalone_local_ceiling_edible_t"])
        for row in regions.values():
            need = row["annual_direct_need_edible_t"]
            floor = row["requested_local_floor_edible_t"]
            self.assertAlmostEqual(floor, need / 2, delta=0.01)
            supply = row["locally_available_for_people_edible_t"]
            ceiling = row["standalone_local_ceiling_edible_t"]
            if ceiling is not None:
                self.assertGreaterEqual(supply + 0.02, min(ceiling, floor))
            self.assertAlmostEqual(need, supply + row["minimum_inbound_edible_t"], delta=0.02)
        self.assertAlmostEqual(summary["minimum_inbound_edible_t"],
                               sum(r["minimum_inbound_edible_t"] for r in regions.values()), delta=0.12)

    def test_calendar_conserves_kg_and_proves_reserve_threshold(self):
        annual = 1000003  # deliberately indivisible by 365 or the release weights
        flows = daily_balance(annual, [0, 30, 0], [100, 80, 100])
        received, demanded = map(sum, zip(*flows))
        self.assertEqual(received, annual * 2 + annual * 80 // 100)
        self.assertEqual(demanded, annual * 3)
        opening = minimum_opening(flows)
        covered = replay(flows, opening)
        self.assertEqual(covered["unserved_kg"], 0)
        self.assertEqual(covered["year_end_stock_kg"][-1], opening + received - demanded)
        missed = replay(flows, opening - 1)
        self.assertEqual(missed["unserved_kg"], 1)
        self.assertIsNotNone(missed["first_unserved_day"])
        self.assertEqual(replay([(0, 2), (5, 1)], 1)["unserved_kg"], 1)
        with self.assertRaises(ValueError):
            daily_balance(annual, [90], [100])

    def test_wet_month_cannot_pay_a_dry_month_or_erase_winter(self):
        wet = {"temperature_c": [0] * 12, "rain_mm_day": [100, 0, 100, 0] + [0] * 8}
        self.assertEqual(
            climate_test(wet)["supplemental_net_m3_per_ha"], (28 + 30) * 4 * 10
        )
        self.assertEqual(climate_test(wet)["months_mean_below_5c"], 12)
        self.assertEqual(len(self.r["climate_windows"]), 8)


if __name__ == "__main__":
    unittest.main()
