use super::SelfModConfig;

pub fn validate(selfmod: &SelfModConfig) -> anyhow::Result<()> {
    if !(1..=5).contains(&selfmod.candidate_count) {
        return Err(anyhow::anyhow!(
            "Config error: selfmod.candidate_count must be between 1 and 5"
        ));
    }
    if !(0.0..=2.0).contains(&selfmod.candidate_temperature_step) {
        return Err(anyhow::anyhow!(
            "Config error: selfmod.candidate_temperature_step must be between 0.0 and 2.0"
        ));
    }
    let selection = selfmod.candidate_selection.to_ascii_lowercase();
    if !matches!(
        selection.as_str(),
        "first_passing" | "min_diff_passing" | "min_diff"
    ) {
        return Err(anyhow::anyhow!(
            "Config error: selfmod.candidate_selection must be one of first_passing, min_diff_passing, min_diff"
        ));
    }
    Ok(())
}
