//! Show population planning references at a completed age in months.
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::BTreeMap;

#[derive(Deserialize)]
struct Catalog {
    version: String,
    scope: String,
    sources: BTreeMap<String, Value>,
    rules: Vec<Rule>,
}

#[derive(Deserialize, serde::Serialize)]
struct Rule {
    metric: String,
    unit: String,
    source: String,
    interpretation: String,
    from_month: u16,
    until_month: u16,
    value: Value,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<_> = std::env::args().skip(1).collect();
    let [arg] = args.as_slice() else {
        return Err("usage: child_reference AGE_IN_COMPLETED_MONTHS (0..215)".into());
    };
    let months: u16 = arg.parse()?;
    if months >= 216 {
        return Err("the child reference covers ages below 18 years".into());
    }
    let catalog: Catalog = serde_json::from_str(include_str!("../research/child-reference.json"))?;
    let mut sources = BTreeMap::new();
    let mut selected = Vec::new();
    for rule in &catalog.rules {
        if (rule.from_month..rule.until_month).contains(&months) {
            sources.insert(
                &rule.source,
                catalog.sources.get(&rule.source).ok_or("missing source")?,
            );
            selected.push(rule);
        }
    }
    println!(
        "{}",
        serde_json::to_string_pretty(&json!({
            "catalog":catalog.version, "age_months":months,"scope":catalog.scope,
            "rules":selected,"sources":sources
        }))?
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn each_selected_metric_has_one_rule_and_a_source_at_every_age() {
        let catalog: Catalog =
            serde_json::from_str(include_str!("../research/child-reference.json")).unwrap();
        for rule in &catalog.rules {
            assert!(rule.from_month < rule.until_month && rule.until_month <= 216);
            assert!(catalog.sources.contains_key(&rule.source));
        }
        for month in 0..216 {
            let mut metrics = BTreeSet::new();
            for rule in catalog
                .rules
                .iter()
                .filter(|r| (r.from_month..r.until_month).contains(&month))
            {
                assert!(
                    metrics.insert(&rule.metric),
                    "duplicate {} at {month} months",
                    rule.metric
                );
            }
            assert!(metrics.iter().any(|metric| metric.as_str() == "vitamin_D"));
        }
    }
}
