//! Profile rendering.

use std::io::{self, Write};

use quantrule_api::ProfileSummary;

/// Render the profile table.
pub(crate) fn profiles(
    writer: &mut dyn Write,
    profiles: &[ProfileSummary],
    active: &str,
) -> io::Result<()> {
    let mut rows = profiles.to_vec();
    rows.sort_by(|left, right| left.profile_id.cmp(&right.profile_id));
    writeln!(writer, "active: {active}")?;
    writeln!(writer, "profiles: {}", rows.len())?;
    for profile in rows {
        writeln!(
            writer,
            "{} name={} datasets={} runs={} simulations={}",
            profile.profile_id, profile.name, profile.datasets, profile.runs, profile.simulations
        )?;
    }
    Ok(())
}

/// Render one profile summary.
pub(crate) fn profile(writer: &mut dyn Write, profile: &ProfileSummary) -> io::Result<()> {
    writeln!(writer, "profile_id: {}", profile.profile_id)?;
    writeln!(writer, "name: {}", profile.name)?;
    writeln!(writer, "datasets: {}", profile.datasets)?;
    writeln!(writer, "runs: {}", profile.runs)?;
    writeln!(writer, "simulations: {}", profile.simulations)
}
/// Render the active profile after `profile use`.
pub(crate) fn active_profile(writer: &mut dyn Write, profile: &str) -> io::Result<()> {
    writeln!(writer, "active: {profile}")
}

/// Render the signed-in user and research profiles as one card.
pub(crate) fn whoami(
    writer: &mut dyn Write,
    email: &str,
    user_id: &str,
    active: &str,
    profiles: &[quantrule_api::AuthProfile],
    color: bool,
) -> io::Result<()> {
    let paint = super::layout::Painter::new(color);
    paint.breadcrumb(writer, &["QUANTRULE", "PROFILE", "USER"])?;
    paint.status(writer, "SIGNED IN", email, super::layout::Role::Positive)?;
    paint.field(writer, "USER", user_id)?;
    paint.field(writer, "ACTIVE PROFILE", active)?;
    paint.heading(writer, "RESEARCH PROFILES")?;
    let mut rows = profiles.to_vec();
    rows.sort_by(|left, right| left.profile_id.cmp(&right.profile_id));
    for profile in rows {
        let marker = if profile.profile_id.to_string() == active {
            "●"
        } else {
            "·"
        };
        writeln!(
            writer,
            "  {} {:<20} {}",
            marker, profile.profile_id, profile.name
        )?;
    }
    paint.heading(writer, "NEXT")?;
    writeln!(writer, "  quantrule profile use <profile_id>")?;
    writeln!(writer, "  quantrule account show")?;
    writeln!(writer, "  quantrule auth session list")?;
    paint.footer(writer, "HELP", "help user")
}
