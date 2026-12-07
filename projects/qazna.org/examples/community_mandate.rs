use qazna::community::{CommunityStudy, EXAMPLE};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = std::env::args().skip(1);
    let date = args
        .next()
        .ok_or("usage: community_mandate YYYY-MM-DD [study.json]")?;
    let input = args.next().map(std::fs::read_to_string).transpose()?;
    if args.next().is_some() {
        return Err("unexpected argument".into());
    }
    let study: CommunityStudy = serde_json::from_str(input.as_deref().unwrap_or(EXAMPLE))?;
    println!("{}", serde_json::to_string_pretty(&study.on(&date)?)?);
    Ok(())
}
