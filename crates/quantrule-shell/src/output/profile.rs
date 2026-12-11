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
    writeln!(writer, "PROFILES")?;
    writeln!(
        writer,
        "  {:<18} {:<24} {:>8} {:>6} {:>12}",
        "ID", "NAME", "DATASETS", "RUNS", "SIMULATIONS"
    )?;
    for profile in rows {
        let marker = if profile.profile_id.to_string() == active {
            "*"
        } else {
            " "
        };
        writeln!(
            writer,
            "{marker} {:<18} {:<24} {:>8} {:>6} {:>12}",
            profile.profile_id, profile.name, profile.datasets, profile.runs, profile.simulations
        )?;
    }
    writeln!(writer, "  active: {active}")?;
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

/// One signed-in identity card.
pub(crate) struct Whoami<'a> {
    /// The signed-in email.
    pub(crate) email: &'a str,
    /// The stable user id.
    pub(crate) user_id: &'a str,
    /// The deployment auth mode.
    pub(crate) mode: &'a str,
    /// The profile a client selects without a stored choice.
    pub(crate) default_profile: &'a str,
    /// The active research profile.
    pub(crate) active: &'a str,
    /// The profiles the user owns.
    pub(crate) profiles: &'a [quantrule_api::AuthProfile],
    /// Whether ANSI colour is requested.
    pub(crate) color: bool,
}

/// Render the signed-in user and research profiles as one card.
pub(crate) fn whoami(writer: &mut dyn Write, view: &Whoami<'_>) -> io::Result<()> {
    let Whoami {
        email,
        user_id,
        mode,
        default_profile,
        active,
        profiles,
        color,
    } = *view;
    let paint = super::layout::Painter::new(color);
    paint.breadcrumb(writer, &["QUANTRULE", "PROFILE", "USER"])?;
    paint.field(writer, "PROFILE", active)?;
    paint.field(writer, "MODE", mode)?;
    paint.status(writer, "SIGNED IN", email, super::layout::Role::Positive)?;
    paint.field(writer, "USER", user_id)?;
    paint.field(writer, "DEFAULT PROFILE", default_profile)?;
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
