//! Dated country indicators shown in the local administrator workspace.
use serde::Deserialize;
use std::{collections::BTreeMap, sync::OnceLock};

#[derive(Deserialize)]
struct Geography {
    kazakhstan: Country,
}
#[derive(Deserialize)]
pub(super) struct Country {
    pub national: Indicators,
    pub regions: BTreeMap<String, Region>,
    pub grain_accounts: BTreeMap<String, Accounts>,
}

#[derive(Deserialize)]
pub(super) struct Indicators {
    pub people_2026_01_01: u64,
    pub people_2026_10_01: u64,
    pub urban_people_2026_10_01: u64,
    pub rural_people_2026_10_01: u64,
    pub natural_increase_jan_sep_2026: u64,
    pub net_migration_jan_sep_2026: u64,
    pub grain_sown_ha_2024: u64,
    pub grain_pulses_t_2024: u64,
    pub vegetables_t_2024: u64,
    pub potatoes_t_2024: u64,
    pub carcass_meat_t_2024: u64,
    pub milk_t_2024: u64,
    pub eggs_count_2024: u64,
    pub portland_cement_excl_white_t_2024: u64,
    pub pumps_produced_2024: u64,
    pub electricity_kwh_2024: u64,
    pub installed_mw_2026_01_01: u64,
    pub available_mw_2026_01_01: u64,
    pub copper_mined_t_2025_estimate: u64,
    pub iron_usable_ore_mined_t_2025_estimate: u64,
    pub chromite_mined_t_2025_estimate: u64,
}
#[derive(Deserialize)]
pub(super) struct Region {
    pub people_2026_10_01: u64,
    pub urban_people_2026_10_01: u64,
    pub grain_pulses_t_2024: Option<u64>,
    pub milk_t_2024: Option<u64>,
    pub electricity_kwh_2024: Option<u64>,
}
#[derive(Deserialize)]
pub(super) struct Accounts {
    pub grain: Grain,
}
#[derive(Deserialize)]
pub(super) struct Grain {
    pub production_t: u64,
    pub imports_t: u64,
    pub exports_t: u64,
    pub closing_t: u64,
}
#[derive(Deserialize)]
pub(super) struct Ages {
    pub source: String,
    pub bands: Vec<Band>,
}
#[derive(Deserialize)]
pub(super) struct Band {
    pub age: String,
    pub women: u64,
    pub men: u64,
}

#[derive(Deserialize)]
pub(super) struct Source {
    pub url: String,
}
#[derive(Deserialize)]
struct Social {
    ages: Ages,
    services: Vec<ServiceGroup>,
}
#[derive(Deserialize)]
pub(super) struct ServiceGroup {
    pub period: String,
    pub source: String,
    pub publication: String,
    pub indicators: Vec<ServiceIndicator>,
}
#[derive(Deserialize)]
pub(super) struct ServiceIndicator {
    pub label: String,
    pub amount: String,
}
pub(super) struct Overview {
    pub services: Vec<ServiceGroup>,
    pub country: Country,
    pub ages: Ages,
    pub sources: BTreeMap<String, Source>,
    pub max_band: u64,
    pub max_harvest: u64,
}
pub(super) fn overview() -> &'static Overview {
    static DATA: OnceLock<Overview> = OnceLock::new();
    DATA.get_or_init(|| {
        let country = serde_json::from_str::<Geography>(include_str!(
            "../../fixtures/geography-baseline.json"
        ))
        .expect("geography baseline")
        .kazakhstan;
        let Social { ages, services }: Social = serde_json::from_str(include_str!(
            "../../fixtures/kazakhstan-social-statistics.json"
        ))
        .expect("BNS age bands");
        let sources = serde_json::from_str(include_str!("../../fixtures/geography-sources.json"))
            .expect("geography source register");
        let max_band = ages
            .bands
            .iter()
            .map(|b| b.women.max(b.men))
            .max()
            .expect("age bands");
        let max_harvest = country
            .grain_accounts
            .values()
            .map(|y| y.grain.production_t)
            .max()
            .expect("annual grain balances");
        Overview {
            country,
            ages,
            sources,
            services,
            max_band,
            max_harvest,
        }
    })
}

impl Overview {
    pub fn number(&self, value: &u64) -> String {
        let digits = value.to_string();
        let mut out = String::with_capacity(digits.len() + 3);
        for (i, c) in digits.char_indices() {
            if i > 0 && (digits.len() - i).is_multiple_of(3) {
                out.push(',');
            }
            out.push(c);
        }
        out
    }
    pub fn optional(&self, value: &Option<u64>) -> String {
        value.map_or_else(|| "—".into(), |v| self.number(&v))
    }
    pub fn bar(&self, value: &u64, max: &u64) -> f64 {
        100.0 * *value as f64 / *max as f64
    }
    pub fn food(&self) -> [(&'static str, u64, &'static str); 6] {
        let n = &self.country.national;
        [
            ("Grain and pulses", n.grain_pulses_t_2024, "t"),
            ("Milk", n.milk_t_2024, "t"),
            ("Vegetables", n.vegetables_t_2024, "t"),
            ("Potatoes", n.potatoes_t_2024, "t"),
            ("Carcass meat", n.carcass_meat_t_2024, "t"),
            ("Eggs", n.eggs_count_2024, "eggs"),
        ]
    }
    pub fn industry(&self) -> [(&'static str, u64, &'static str, u16); 6] {
        let n = &self.country.national;
        [
            ("Electricity", n.electricity_kwh_2024, "kWh", 2024),
            (
                "Portland cement¹",
                n.portland_cement_excl_white_t_2024,
                "t",
                2024,
            ),
            ("Pumps", n.pumps_produced_2024, "items", 2024),
            (
                "Iron ore, usable",
                n.iron_usable_ore_mined_t_2025_estimate,
                "t",
                2025,
            ),
            (
                "Chromite mined",
                n.chromite_mined_t_2025_estimate,
                "t",
                2025,
            ),
            ("Copper mined", n.copper_mined_t_2025_estimate, "t", 2025),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn age_and_region_totals_reconcile_with_their_reporting_dates() {
        let data = overview();
        let n = &data.country.national;
        let ages = &data.ages.bands;
        assert_eq!(ages.len(), 18);
        assert_eq!(ages.iter().map(|b| b.women).sum::<u64>(), 10_479_139);
        assert_eq!(ages.iter().map(|b| b.men).sum::<u64>(), 10_020_683);
        assert_eq!(
            ages.iter().map(|b| b.women + b.men).sum::<u64>(),
            n.people_2026_01_01
        );
        let regions = &data.country.regions;
        assert_eq!(regions.len(), 20);
        assert_eq!(
            regions.values().map(|r| r.people_2026_10_01).sum::<u64>(),
            n.people_2026_10_01
        );
        assert_eq!(
            n.rural_people_2026_10_01 + n.urban_people_2026_10_01,
            n.people_2026_10_01
        );
        assert_eq!(
            data.optional(&regions["mangystau"].grain_pulses_t_2024),
            "—"
        );
        assert_eq!(data.optional(&Some(0)), "0");
    }
}
