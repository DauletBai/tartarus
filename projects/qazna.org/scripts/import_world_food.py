"""Extract the world food snapshot from cached official releases. See docs/world-food.md."""

import argparse
import csv
import gzip
import hashlib
import io
import json
import re
from collections import defaultdict
from decimal import Decimal
from pathlib import Path
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
FAO = "https://bulks-faostat.fao.org/production/"
URLS = {
    "qcl": FAO + "Production_Crops_Livestock_E_All_Data_(Normalized).zip",
    "rl": FAO + "Inputs_LandUse_E_All_Data_(Normalized).zip",
    "fbs": FAO + "FoodBalanceSheets_E_All_Data_(Normalized).zip",
    "cohorts": "https://population.un.org/wpp/assets/Excel%20Files/1_Indicator%20(Standard)/CSV_FILES/WPP2024_PopulationByAge5GroupSex_Medium.csv.gz",
    "m49": "https://unstats.un.org/unsd/methodology/m49/overview/",
}
CROPS = {
    "1717": "grains",
    "1726": "pulses",
    "1720": "roots",
    "1735": "vegetables",
    "1738": "fruit",
    "1729": "tree_nuts",
    "242": "peanuts",
    "267": "sunflower",
    "270": "rapeseed",
    "236": "soybeans",
    "254": "oil_palm",
    "1723": "sugar_crops",
}
LAND = {"6620": "cropland", "6655": "pasture", "6690": "equipped_irrigation"}
SUPPLY = {
    "664": "kcal_person_day",
    "674": "protein_g_person_day",
    "684": "fat_g_person_day",
}


def fao(path, years):
    with ZipFile(path) as z:
        (member,) = (n for n in z.namelist() if "All_Data" in n and n.endswith(".csv"))
        with z.open(member) as stream:
            for r in csv.DictReader(io.TextIOWrapper(stream, encoding="utf-8-sig")):
                if (
                    r["Year"] in years
                    and r["Value"]
                    and r["Area Code (M49)"].lstrip("'").isdigit()
                ):
                    yield r


SITES = {
    "kostanay": (63.6, 53.2),
    "kano": (8.5, 12),
    "sorriso": (-55.7, -12.5),
    "ludhiana": (75.85, 30.9),
    "almeria": (-2.46, 36.84),
    "cantho": (105.78, 10.03),
    "waikato": (175.28, -37.79),
    "ames": (-93.62, 42.03),
}
FOOD_BALANCE = {
    "2948": "milk_excluding_butter",
    "2949": "eggs",
    "2734": "poultry",
    "2960": "aquatic_animals",
    "2731": "bovine_meat",
    "2732": "mutton_goat",
    "2733": "pigmeat",
}


def climate_sites(path):
    sites = {}
    months = [
        "JAN",
        "FEB",
        "MAR",
        "APR",
        "MAY",
        "JUN",
        "JUL",
        "AUG",
        "SEP",
        "OCT",
        "NOV",
        "DEC",
    ]
    for name, (lon, lat) in SITES.items():
        data = json.loads(path(name).read_text())
        params = data["properties"]["parameter"]
        assert data["geometry"]["coordinates"][:2] == [lon, lat]
        assert (
            data["parameters"]["T2M"]["units"] == "C"
            and data["parameters"]["PRECTOTCORR"]["units"] == "mm/day"
        )
        rain = [params["PRECTOTCORR"][m] for m in months]
        temp = [params["T2M"][m] for m in months]
        assert min(rain) >= 0 and min(temp) > -100
        sites[name] = {
            "long_lat": [lon, lat],
            "temperature_c": temp,
            "rain_mm_day": rain,
            "source": f"https://power.larc.nasa.gov/api/temporal/climatology/point?parameters=T2M,PRECTOTCORR&community=AG&longitude={lon}&latitude={lat}&format=JSON&start=2001&end=2020",
        }
    return sites


def make(cache):
    def path(key):
        return Path(str(cache) + key)

    areas = json.loads((ROOT / "fixtures/geography-baseline.json").read_text())[
        "world"
    ]["areas"]
    iso = {x["un_location_id"]: x["iso3"] for x in areas}
    regions = {}
    for row in re.findall(r"<tr[^>]*>(.*?)</tr>", path("m49").read_text(), re.DOTALL):
        cells = [s.strip() for s in re.findall(r"<td[^>]*>(.*?)</td>", row, re.DOTALL)]
        if len(cells) >= 12 and cells[1] == "World" and cells[9].isdigit():
            regions[cells[11]] = cells[7] or cells[5]
    # Separate WPP statistical areas outside the standalone M49 table.
    regions.update(TWN="Eastern Asia", XKX="Southern Europe")
    countries = {key: {"region": regions[key]} for key in iso.values()}
    # Keep official regional aggregates apart from country rows. Sum neither hierarchy twice.
    region_names = {entry["region"] for entry in countries.values()} | {"World"}
    regional = {name: {} for name in region_names}
    records = {**countries, **regional}

    def geo_key(row):
        if int(row["Area Code"]) >= 5000:
            return row["Area"] if row["Area"] in region_names else None
        return iso.get(int(row["Area Code (M49)"].strip("'")))

    # Pair area and production in the same country, crop and year. Missing is unknown.
    harvest = defaultdict(dict)
    for row in fao(path("qcl"), {"2022", "2023", "2024"}):
        key = geo_key(row)
        crop = CROPS.get(row["Item Code"])
        field = {"5312": "ha", "5510": "t"}.get(row["Element Code"])
        if key and crop and field:
            assert row["Unit"] == field
            harvest[key, crop, row["Year"]][field] = float(row["Value"])
    for (key, crop, year), pair in sorted(harvest.items()):
        if set(pair) == {"ha", "t"} and pair["ha"] > 0:
            records[key].setdefault("harvest_ha_t", {}).setdefault(crop, {})[year] = [
                pair["ha"],
                pair["t"],
            ]
    for row in fao(path("rl"), {"2023"}):
        key = geo_key(row)
        field = LAND.get(row["Item Code"])
        if key and field and row["Element Code"] == "5110":
            assert row["Unit"] == "1000 ha"
            records[key].setdefault("land_ha", {})[field] = float(
                Decimal(row["Value"]) * 1000
            )
    for row in fao(path("fbs"), {"2023"}):
        key = geo_key(row)
        field = SUPPLY.get(row["Element Code"])
        if key and field and row["Item Code"] == "2901":
            records[key].setdefault("available_supply_2023", {})[field] = float(
                row["Value"]
            )
        item = FOOD_BALANCE.get(row["Item Code"])
        if key and item and row["Element Code"] == "5511":
            assert row["Unit"] == "1000 t"
            records[key].setdefault("primary_production_t_2023", {})[item] = float(
                Decimal(row["Value"]) * 1000
            )
    with gzip.open(path("cohorts"), "rt", encoding="utf-8-sig") as stream:
        for row in csv.DictReader(stream):
            if (
                row["Time"] not in {"2026", "2060", "2061"}
                or row["LocTypeName"] != "Country/Area"
                or row["Variant"] != "Medium"
            ):
                continue
            entry = (
                countries[iso[int(row["LocID"])]]
                .setdefault("age_counts", {})
                .setdefault(row["Time"], [0] * 4)
            )
            group = min(int(row["AgeGrpStart"]) // 5, 3)
            entry[group] += int(Decimal(row["PopTotal"]) * 1000)
    assert len(countries) == 237 and all(
        len(c["age_counts"]) == 3 for c in countries.values()
    )
    return {
        "sources": {
            k: {"url": url, "sha256": hashlib.sha256(path(k).read_bytes()).hexdigest()}
            for k, url in URLS.items()
        },
        "countries": countries,
        "regional_observations": regional,
        "climate_sites": climate_sites(path),
    }


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument(
        "cache_prefix", help="Path prefix before qcl, rl, fbs, cohorts and m49"
    )
    args = parser.parse_args()
    snapshot = make(args.cache_prefix)
    (ROOT / "fixtures/world-food.json").write_text(
        json.dumps(snapshot, sort_keys=True, separators=(",", ":")) + "\n"
    )
