//! Typed strategy (`quantrule.strategy/v11`) parser.

use quantrule_api::{Identity, IdentityKind};
use quantrule_backtest::strategy::{
    ClaimCompositeConfig, ClaimCondition, ClaimMeta, Comparison, MeasurementCondition, StateField,
    TypedEventCondition,
};
use serde_json::{Map, Value};

use super::super::error::ConfigError;
use super::super::read::{self, ROOT};
use super::conditions::{integer_i8, integer_u8, integer_u16, optional_u64};
use super::{
    StrategyConfig, StrategyEngine, parse_context_timeframes, parse_risk, parse_timeframe,
};

pub(super) fn parse_v2(
    file: &str,
    object: &Map<String, Value>,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
    selection: Option<&[String]>,
    model_baselines: Vec<(String, String)>,
    claim_compositions: Vec<(String, String)>,
) -> Result<StrategyConfig, ConfigError> {
    let mut allowed = vec![
        "schema",
        "id",
        "engine",
        "execution_timeframe",
        "context_timeframes",
        "event_window_bars",
        "time_stop_bars",
        "giveback_atr",
        "giveback_arm_atr",
        "require_contiguous",
        "risk",
        "entry",
        "exit",
    ];
    if selection.is_some() {
        allowed.push("models");
        allowed.push("model_baselines");
        allowed.push("claim_compositions");
    } else if object.contains_key("models") || object.contains_key("model_baselines") {
        return Err(ConfigError::unsupported(
            file,
            "$.models",
            "absent in quantrule.strategy/v11; use quantrule.strategy/v12",
            "present",
        ));
    }
    if object.contains_key("research_probe") || object.contains_key("probe") {
        return Err(ConfigError::unsupported(
            file,
            ROOT,
            "a production strategy without a research probe (research-probe-not-strategy)",
            "probe",
        ));
    }
    read::check_fields(file, ROOT, object, &allowed)?;
    if read::string(file, "$.engine", read::field(file, ROOT, object, "engine")?)?
        != "event_composite"
    {
        return Err(ConfigError::unsupported(
            file,
            "$.engine",
            "event_composite for quantrule.strategy/v11",
            "another engine",
        ));
    }
    let id = object
        .get("id")
        .map(|value| read::non_empty_string(file, "$.id", value).map(str::to_owned))
        .transpose()?;
    if let Some(id) = &id {
        let parsed = Identity::parse(id).map_err(|error| {
            ConfigError::range(file, "$.id", &format!("strategy:{}", error.reason()), id)
        })?;
        if parsed.kind() != IdentityKind::Strategy {
            return Err(ConfigError::range(
                file,
                "$.id",
                "strategy:<line>@<YYYY-MM-DD>",
                id,
            ));
        }
    }
    let execution_timeframe = parse_timeframe(
        file,
        "$.execution_timeframe",
        read::field(file, ROOT, object, "execution_timeframe")?,
    )?;
    let context_timeframes =
        parse_context_timeframes(file, "$.context_timeframes", object, execution_timeframe)?;
    let risk = parse_risk(file, "$.risk", read::field(file, ROOT, object, "risk")?)?;
    let require_contiguous = object
        .get("require_contiguous")
        .map(|value| read::boolean(file, "$.require_contiguous", value))
        .transpose()?
        .unwrap_or(true);
    let event_window_bars = optional_u64(file, ROOT, object, "event_window_bars", 1)?;
    let event_window_bars = usize::try_from(event_window_bars).map_err(|_| {
        ConfigError::range(
            file,
            "$.event_window_bars",
            "a representable bar count",
            &event_window_bars.to_string(),
        )
    })?;
    let time_stop_bars = optional_u64(file, ROOT, object, "time_stop_bars", 0)?;
    let entry = parse_v2_conditions(
        file,
        "$.entry",
        read::field(file, ROOT, object, "entry")?,
        lookup,
        selection,
    )?;
    let exit = match object.get("exit") {
        Some(value) => parse_v2_conditions(file, "$.exit", value, lookup, selection)?,
        None => Vec::new(),
    };
    let mut config = ClaimCompositeConfig::new_with_lookup(
        event_window_bars,
        time_stop_bars,
        &entry,
        &exit,
        lookup,
    )
    .map_err(|error| {
        ConfigError::range(file, ROOT, "a valid typed strategy", &error.to_string())
    })?;
    if let Some(value) = object.get("giveback_atr") {
        let giveback_atr = read::number(file, "$.giveback_atr", value)?;
        let arm = match object.get("giveback_arm_atr") {
            Some(value) => read::number(file, "$.giveback_arm_atr", value)?,
            None => 0.0,
        };
        config = config
            .with_giveback_atr(giveback_atr, arm)
            .map_err(|error| {
                ConfigError::range(
                    file,
                    "$.giveback_atr",
                    "a valid giveback exit",
                    &error.to_string(),
                )
            })?;
    }
    let strategy = StrategyConfig::from_parts(
        id,
        execution_timeframe,
        context_timeframes,
        StrategyEngine::ClaimComposite(Box::new(config)),
        risk,
        require_contiguous,
    );
    let Some(selection) = selection else {
        return Ok(strategy);
    };
    let strategy = strategy.with_model_selection(selection.to_vec());
    let referenced = strategy.referenced_claims();
    for claim in &referenced {
        if !selection
            .iter()
            .any(|selected| selected == claim.model_version)
        {
            return Err(ConfigError::range(
                file,
                "$.models",
                "a selected model identity equal to the claim model_version (claim-model-not-selected)",
                claim.model_version,
            ));
        }
        if !model_baselines
            .iter()
            .any(|(model, _)| model == claim.model_version)
        {
            return Err(ConfigError::range(
                file,
                "$.model_baselines",
                "an exact baseline for every referenced claim model (model-baseline-missing)",
                claim.model_version,
            ));
        }
    }
    validate_compositions(file, &referenced, &claim_compositions)?;
    Ok(strategy.with_model_governance(model_baselines, claim_compositions))
}

fn validate_compositions(
    file: &str,
    claims: &[&'static ClaimMeta],
    declared: &[(String, String)],
) -> Result<(), ConfigError> {
    for (index, left) in claims.iter().enumerate() {
        for right in claims.iter().skip(index + 1) {
            if left.claim_id == right.claim_id {
                continue;
            }
            let requires =
                quantrule_backtest::strategy::registry::claims_require_composition_evidence(
                    left.claim_id,
                    right.claim_id,
                );
            if !requires {
                continue;
            }
            let pair = if left.claim_id < right.claim_id {
                (left.claim_id.to_owned(), right.claim_id.to_owned())
            } else {
                (right.claim_id.to_owned(), left.claim_id.to_owned())
            };
            if !declared.contains(&pair) {
                return Err(ConfigError::range(
                    file,
                    "$.claim_compositions",
                    "a pre-registered composition pair for related/overlapping claims (claim-composition-policy)",
                    &format!("{}+{}", pair.0, pair.1),
                ));
            }
        }
    }
    Ok(())
}

fn parse_v2_conditions(
    file: &str,
    path: &str,
    value: &Value,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
    selection: Option<&[String]>,
) -> Result<Vec<ClaimCondition>, ConfigError> {
    let values = read::array(file, path, value)?;
    let mut conditions = Vec::with_capacity(values.len());
    for (index, value) in values.iter().enumerate() {
        conditions.push(parse_v2_condition(
            file,
            &read::index(path, index),
            value,
            lookup,
            selection,
        )?);
    }
    Ok(conditions)
}

fn parse_v2_claim(
    file: &str,
    path: &str,
    object: &Map<String, Value>,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
    selection: Option<&[String]>,
) -> Result<&'static ClaimMeta, ConfigError> {
    let claim_id = read::string(
        file,
        &format!("{path}.claim_id"),
        read::field(file, path, object, "claim_id")?,
    )?;
    let Some(claim) = lookup(claim_id) else {
        return Err(ConfigError::range(
            file,
            &format!("{path}.claim_id"),
            "a registered claim (unregistered-claim)",
            claim_id,
        ));
    };
    match claim.trust_grade {
        Some("C") => {
            return Err(ConfigError::range(
                file,
                &format!("{path}.claim_id"),
                "an accepted A/B claim (diagnostic-only)",
                claim_id,
            ));
        }
        Some("D") => {
            return Err(ConfigError::range(
                file,
                &format!("{path}.claim_id"),
                "an accepted A/B claim (grade-d)",
                claim_id,
            ));
        }
        _ => {}
    }
    if !claim.eligible {
        return Err(ConfigError::range(
            file,
            &format!("{path}.claim_id"),
            "an accepted A/B passing claim (ineligible-claim)",
            &format!(
                "{claim_id} acceptance={} grade={} predictive={}",
                claim.acceptance_status,
                claim.trust_grade.unwrap_or("none"),
                claim.predictive_status
            ),
        ));
    }
    if let Some(selection) = selection {
        let matched = selection.iter().any(|selected| {
            let Ok(identity) = Identity::parse(selected) else {
                return false;
            };
            identity.kind() == IdentityKind::Model
                && identity.line() == claim.owner_model
                && selected == claim.model_version
        });
        if !matched {
            return Err(ConfigError::range(
                file,
                &format!("{path}.claim_id"),
                "a claim whose owner model and model identity are selected (claim-model-not-selected)",
                &format!(
                    "{claim_id} owner={} model={}",
                    claim.owner_model, claim.model_version
                ),
            ));
        }
    }
    Ok(claim)
}

fn parse_v2_condition(
    file: &str,
    path: &str,
    value: &Value,
    lookup: &dyn Fn(&str) -> Option<&'static ClaimMeta>,
    selection: Option<&[String]>,
) -> Result<ClaimCondition, ConfigError> {
    let object = read::object(file, path, value)?;
    let kind = read::string(
        file,
        &format!("{path}.kind"),
        read::field(file, path, object, "kind")?,
    )?;
    match kind {
        "event" => {
            read::check_fields(
                file,
                path,
                object,
                &[
                    "kind",
                    "claim_id",
                    "timeframe",
                    "event_type",
                    "subtype",
                    "source",
                    "event_code",
                    "direction",
                    "contrarian",
                ],
            )?;
            let claim = parse_v2_claim(file, path, object, lookup, selection)?;
            if claim.kind != "event" {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.claim_id"),
                    "an event claim (claim-kind-mismatch)",
                    claim.claim_id,
                ));
            }
            let timeframe = parse_timeframe(
                file,
                &format!("{path}.timeframe"),
                read::field(file, path, object, "timeframe")?,
            )?;
            if !claim.timeframes.is_empty() && !claim.timeframes.contains(&timeframe.code()) {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.timeframe"),
                    "a timeframe declared by the claim (claim-timeframe-mismatch)",
                    timeframe.code(),
                ));
            }
            let event_type = integer_u8(
                file,
                &format!("{path}.event_type"),
                read::field(file, path, object, "event_type")?,
            )?;
            let subtype = integer_u8(
                file,
                &format!("{path}.subtype"),
                read::field(file, path, object, "subtype")?,
            )?;
            let source = integer_u16(
                file,
                &format!("{path}.source"),
                read::field(file, path, object, "source")?,
            )?;
            let event_code = object
                .get("event_code")
                .map(|value| integer_u16(file, &format!("{path}.event_code"), value))
                .transpose()?;
            let direction = integer_i8(
                file,
                &format!("{path}.direction"),
                read::field(file, path, object, "direction")?,
            )?;
            let contrarian = match object.get("contrarian") {
                Some(value) => read::boolean(file, &format!("{path}.contrarian"), value)?,
                None => false,
            };
            let identity = match event_code {
                Some(code) => quantrule_backtest::strategy::registry::lookup_key(
                    event_type, subtype, source, code,
                )
                .ok_or_else(|| {
                    ConfigError::range(
                        file,
                        &format!("{path}.event_code"),
                        "a registered event identity",
                        &code.to_string(),
                    )
                })?,
                None => {
                    let identities = quantrule_backtest::strategy::registry::identities(
                        event_type, subtype, source,
                    );
                    match identities.as_slice() {
                        [identity] => *identity,
                        [] => {
                            return Err(ConfigError::range(
                                file,
                                path,
                                "a registered event identity",
                                "unregistered",
                            ));
                        }
                        _ => {
                            return Err(ConfigError::range(
                                file,
                                &format!("{path}.event_code"),
                                "an event_code for an ambiguous triple",
                                "missing",
                            ));
                        }
                    }
                }
            };
            if identity.role == quantrule_backtest::strategy::EventRole::Diagnostic {
                return Err(ConfigError::range(
                    file,
                    path,
                    "a non-diagnostic event identity",
                    "diagnostic",
                ));
            }
            let subject =
                quantrule_backtest::strategy::registry::event_id(identity.event_code).unwrap_or("");
            if claim.subject != subject {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.claim_id"),
                    "a claim whose subject matches the event (claim-subject-mismatch)",
                    &format!("{} != {}", claim.subject, subject),
                ));
            }
            if claim.claim_type == "direction" {
                if identity.role != quantrule_backtest::strategy::EventRole::Signal {
                    return Err(ConfigError::range(
                        file,
                        &format!("{path}.claim_id"),
                        "a direction claim on a signal event (non-direction-side-selector)",
                        claim.claim_id,
                    ));
                }
            } else if direction != 0 || contrarian {
                return Err(ConfigError::range(
                    file,
                    path,
                    "a filter-only non-direction event (non-direction-side-selector)",
                    claim.claim_id,
                ));
            }
            Ok(ClaimCondition::Event(TypedEventCondition {
                claim_id: claim.claim_id,
                timeframe_secs: timeframe.seconds(),
                event_type,
                subtype,
                source,
                event_code: identity.event_code,
                direction,
                contrarian,
            }))
        }
        "measurement" => {
            read::check_fields(
                file,
                path,
                object,
                &["kind", "claim_id", "timeframe", "operator", "value"],
            )?;
            let claim = parse_v2_claim(file, path, object, lookup, selection)?;
            if claim.kind != "indicator" || claim.claim_type == "direction" {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.claim_id"),
                    "an accepted non-direction reading claim (claim-kind-mismatch)",
                    claim.claim_id,
                ));
            }
            if claim.source_column.is_none() {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.claim_id"),
                    "a claim with a registered source_column",
                    claim.claim_id,
                ));
            }
            let timeframe = parse_timeframe(
                file,
                &format!("{path}.timeframe"),
                read::field(file, path, object, "timeframe")?,
            )?;
            if !claim.timeframes.contains(&timeframe.code()) {
                return Err(ConfigError::range(
                    file,
                    &format!("{path}.timeframe"),
                    "a timeframe declared by the claim (claim-timeframe-mismatch)",
                    timeframe.code(),
                ));
            }
            let operator_code = read::string(
                file,
                &format!("{path}.operator"),
                read::field(file, path, object, "operator")?,
            )?;
            let operator = Comparison::from_code(operator_code).ok_or_else(|| {
                ConfigError::range(
                    file,
                    &format!("{path}.operator"),
                    "lt, lte, eq, gte, or gt (unknown-operator)",
                    operator_code,
                )
            })?;
            let threshold = read::number(
                file,
                &format!("{path}.value"),
                read::field(file, path, object, "value")?,
            )?;
            Ok(ClaimCondition::Measurement(MeasurementCondition {
                claim_id: claim.claim_id,
                timeframe_secs: timeframe.seconds(),
                operator,
                threshold,
            }))
        }
        "state" => {
            read::check_fields(file, path, object, &["kind", "timeframe", "field", "value"])?;
            let timeframe = parse_timeframe(
                file,
                &format!("{path}.timeframe"),
                read::field(file, path, object, "timeframe")?,
            )?;
            let field = read::string(
                file,
                &format!("{path}.field"),
                read::field(file, path, object, "field")?,
            )?;
            let field = StateField::from_code(field).ok_or_else(|| {
                ConfigError::range(
                    file,
                    &format!("{path}.field"),
                    "a registered state field",
                    field,
                )
            })?;
            let state_value = integer_i8(
                file,
                &format!("{path}.value"),
                read::field(file, path, object, "value")?,
            )?;
            Ok(ClaimCondition::State {
                timeframe_secs: timeframe.seconds(),
                field,
                value: state_value,
            })
        }
        other => Err(ConfigError::range(
            file,
            &format!("{path}.kind"),
            "event, measurement, or state",
            other,
        )),
    }
}
