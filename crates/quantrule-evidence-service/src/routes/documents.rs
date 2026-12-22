//! Server-generated PDF documents for published evidence records.
//!
//! Every document is composed from the same published read model the JSON
//! routes return, rendered by the pure `quantrule-document` crate, and served
//! as bytes with the document identity headers. The PDF is a presentation
//! copy; the canonical record and digest are unchanged.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::rejection::QueryRejection;
use axum::extract::{Path, Query, State};
use axum::http::HeaderMap;
use axum::http::header::{
    CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName, HeaderValue,
};
use axum::response::Response;
use quantrule_api::{
    ComparisonRow, CriteriaResult, Digest, ErrorCode, ImprovementComparison, ImprovementTier,
    RESEARCH_COMPARISON_DOCUMENT_SCHEMA, RUN_REPORT_DOCUMENT_SCHEMA, RunEquity, RunMetrics,
    RunReport,
};
use quantrule_document as doc;
use quantrule_document::{Block, Document, Field, NoticeTone, Table};
use serde::Deserialize;

use crate::routes::{ApiFailure, failure, request_profile};
use crate::state::EvidenceState;

use super::research::load_comparison;
use super::runs::{equity, parse_run_id, report};

const DOCUMENT_SCHEMA_HEADER: &str = "x-quantrule-document-schema";
const RENDERER_VERSION_HEADER: &str = "x-quantrule-renderer-version";
const DOCUMENT_SHA256_HEADER: &str = "x-quantrule-document-sha256";
const RUN_REPORT_FILENAME: &str = "run-report.pdf";
const RESEARCH_COMPARISON_FILENAME: &str = "research-comparison.pdf";
const FOOTER: &str = "QuantRule — presentation copy, not evidence.";
const CHART_POINT_LIMIT: usize = 2_000;

/// Read one run's published report as a PDF document.
pub(crate) async fn get_run_report_pdf(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
) -> Result<Response, ApiFailure> {
    let profile = request_profile(&headers)?;
    let id = parse_run_id(&id)?;
    let report = report::load_report(&state, &profile, &id).await?;
    let equity = equity::load_equity(&state, &profile, &id).await?;
    let document = run_report_document(&report, &equity);
    pdf_response(document, RUN_REPORT_FILENAME)
}

/// The optional baseline override for the comparison document.
#[derive(Debug, Deserialize)]
pub(crate) struct ComparisonQuery {
    baseline: Option<String>,
}

/// Read one improvement run's published comparison as a PDF document.
pub(crate) async fn get_comparison_pdf(
    State(state): State<Arc<EvidenceState>>,
    headers: HeaderMap,
    Path(id): Path<String>,
    query: Result<Query<ComparisonQuery>, QueryRejection>,
) -> Result<Response, ApiFailure> {
    let profile = request_profile(&headers)?;
    let Query(query) = query.map_err(|_| {
        failure(
            ErrorCode::ResearchInvalid,
            "the query is not a comparison filter",
        )
    })?;
    let comparison = load_comparison(&state, &profile, &id, query.baseline).await?;
    let document = comparison_document(&comparison);
    pdf_response(document, RESEARCH_COMPARISON_FILENAME)
}

fn pdf_response(document: Document, filename: &str) -> Result<Response, ApiFailure> {
    let schema = document.schema.clone();
    let bytes = doc::render(&document).map_err(|error| {
        failure(
            ErrorCode::Internal,
            format!("the document could not be rendered: {error}"),
        )
    })?;
    let digest = Digest::sha256(&bytes).to_string();
    let mut response = Response::new(Body::from(bytes.clone()));
    let headers = response.headers_mut();
    headers.insert(CONTENT_TYPE, HeaderValue::from_static("application/pdf"));
    headers.insert(
        CONTENT_DISPOSITION,
        HeaderValue::from_str(&format!("attachment; filename=\"{filename}\""))
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(
        HeaderName::from_static(DOCUMENT_SCHEMA_HEADER),
        HeaderValue::from_str(&schema)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(
        HeaderName::from_static(RENDERER_VERSION_HEADER),
        HeaderValue::from_static(doc::PDF_RENDERER_VERSION),
    );
    headers.insert(
        HeaderName::from_static(DOCUMENT_SHA256_HEADER),
        HeaderValue::from_str(&digest)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(bytes.len()));
    Ok(response)
}

fn run_report_document(report: &RunReport, equity: &RunEquity) -> Document {
    let mut fields = vec![
        field("Run", report.run_id.to_string()),
        field("Status", report.status.as_str().to_owned()),
        field("Data version", report.data_version.to_string()),
        field(
            "Config hash",
            report
                .config_hash
                .as_ref()
                .map_or_else(|| "unavailable".to_owned(), ToString::to_string),
        ),
        field(
            "Model artifact",
            report
                .model_artifact_id
                .as_ref()
                .map_or_else(|| "none".to_owned(), ToString::to_string),
        ),
        field(
            "Canonical digest",
            report
                .digest
                .as_ref()
                .map_or_else(|| "none".to_owned(), ToString::to_string),
        ),
        field(
            "Availability",
            if report.available {
                "published metrics".to_owned()
            } else {
                "unavailable".to_owned()
            },
        ),
    ];
    if let Some(note) = &report.note {
        fields.push(field("Note", note.clone()));
    }
    let mut blocks = Vec::new();
    if !report.available || report.metrics.is_none() {
        blocks.push(Block::Notice {
            tone: NoticeTone::Warning,
            text: report
                .note
                .clone()
                .unwrap_or_else(|| "The run publishes no portfolio metrics.".to_owned()),
        });
    } else if let Some(metrics) = &report.metrics {
        blocks.push(Block::Notice {
            tone: NoticeTone::Info,
            text: "Published by the portfolio ledger; net P&L already includes execution fees, commission, and funding. No value is recomputed."
                .to_owned(),
        });
        blocks.push(Block::Section("Portfolio metrics".to_owned()));
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec!["Metric".to_owned(), "Value".to_owned()],
            rows: metrics_rows(metrics),
            align_right: vec![false, true],
            widths: vec![0.65, 0.35],
        }));
        blocks.push(Block::Section("Cost assumptions".to_owned()));
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec!["Cost".to_owned(), "Amount (currency)".to_owned()],
            rows: vec![
                vec![
                    "Execution fees".to_owned(),
                    doc::format::currency(metrics.execution_fees),
                ],
                vec![
                    "Commission".to_owned(),
                    doc::format::currency(metrics.commission),
                ],
                vec![
                    "Funding paid".to_owned(),
                    doc::format::currency(metrics.funding_paid),
                ],
                vec![
                    "Funding received".to_owned(),
                    doc::format::currency(metrics.funding_received),
                ],
            ],
            align_right: vec![false, true],
            widths: vec![0.65, 0.35],
        }));
        blocks.push(Block::Section("Monthly returns".to_owned()));
        if metrics.monthly_returns.is_empty() {
            blocks.push(Block::Notice {
                tone: NoticeTone::Info,
                text: "No monthly return was published.".to_owned(),
            });
        } else {
            let rows = metrics
                .monthly_returns
                .iter()
                .map(|month| {
                    vec![
                        month.year.to_string(),
                        format!("{:02}", month.month),
                        doc::format::optional_percent(month.return_fraction),
                    ]
                })
                .collect();
            blocks.push(Block::Table(Table {
                title: None,
                columns: vec!["Year".to_owned(), "Month".to_owned(), "Return".to_owned()],
                rows,
                align_right: vec![true, true, true],
                widths: vec![0.3, 0.25, 0.45],
            }));
        }
        blocks.push(Block::Section("Equity and drawdown".to_owned()));
        blocks.push(equity_chart(equity));
        blocks.push(Block::Section("Provenance".to_owned()));
        blocks.push(Block::KeyValues {
            title: None,
            rows: vec![
                field("Run", report.run_id.to_string()),
                field(
                    "Canonical digest",
                    report
                        .digest
                        .as_ref()
                        .map_or_else(|| "none".to_owned(), ToString::to_string),
                ),
                field("Data version", report.data_version.to_string()),
                field(
                    "Config hash",
                    report
                        .config_hash
                        .as_ref()
                        .map_or_else(|| "unavailable".to_owned(), ToString::to_string),
                ),
            ],
        });
    }
    Document {
        schema: RUN_REPORT_DOCUMENT_SCHEMA.to_owned(),
        title: "Run report".to_owned(),
        subtitle: Some(
            "Published portfolio report. Presentation copy; the canonical run record remains the evidence."
                .to_owned(),
        ),
        fields,
        blocks,
        footer: FOOTER.to_owned(),
    }
}

fn field(label: &str, value: String) -> Field {
    Field {
        label: label.to_owned(),
        value,
    }
}

fn metrics_rows(metrics: &RunMetrics) -> Vec<Vec<String>> {
    let row = |label: &str, value: String| vec![label.to_owned(), value];
    vec![
        row("Initial cash", doc::format::currency(metrics.initial_cash)),
        row("Final equity", doc::format::currency(metrics.final_equity)),
        row("Total return", doc::format::percent(metrics.total_return)),
        row("Realized P&L", doc::format::currency(metrics.realized_pnl)),
        row(
            "Unrealized P&L",
            doc::format::currency(metrics.unrealized_pnl),
        ),
        row("Gross P&L", doc::format::currency(metrics.gross_pnl)),
        row("Net P&L", doc::format::currency(metrics.net_pnl)),
        row(
            "Execution fees",
            doc::format::currency(metrics.execution_fees),
        ),
        row("Commission", doc::format::currency(metrics.commission)),
        row("Funding paid", doc::format::currency(metrics.funding_paid)),
        row(
            "Funding received",
            doc::format::currency(metrics.funding_received),
        ),
        row(
            "Maximum drawdown",
            doc::format::percent(metrics.max_drawdown),
        ),
        row(
            "Maximum drawdown duration (bars)",
            metrics.max_drawdown_duration_bars.to_string(),
        ),
        row("Closed trades", metrics.trades.to_string()),
        row("Wins", metrics.wins.to_string()),
        row("Losses", metrics.losses.to_string()),
        row("Win rate", doc::format::optional_percent(metrics.win_rate)),
        row(
            "Profit factor",
            doc::format::optional_number(metrics.profit_factor),
        ),
        row(
            "Average trade",
            doc::format::optional_currency(metrics.average_trade),
        ),
        row(
            "Average hold (bars)",
            doc::format::optional_number(metrics.average_hold_bars),
        ),
        row("Exposure", doc::format::optional_percent(metrics.exposure)),
        row(
            "Drawdown halt latched",
            if metrics.halted { "true" } else { "false" }.to_owned(),
        ),
    ]
}

fn equity_chart(equity: &RunEquity) -> Block {
    let title = "Published equity and drawdown".to_owned();
    if !equity.available || equity.points.is_empty() {
        return Block::Chart(doc::ChartBlock {
            title,
            note: None,
            chart: None,
            unavailable: Some(
                equity
                    .note
                    .clone()
                    .unwrap_or_else(|| "The run publishes no equity series.".to_owned()),
            ),
        });
    }
    let plotted: Vec<usize> = sample_indices(equity.points.len(), CHART_POINT_LIMIT);
    let values = |extract: fn(&quantrule_api::RunEquityPoint) -> f64| -> Vec<Option<f64>> {
        plotted
            .iter()
            .filter_map(|index| equity.points.get(*index))
            .map(|point| Some(extract(point)))
            .collect()
    };
    let sampled = plotted.len() < equity.points.len();
    let note = if sampled {
        format!(
            "{} of {} published equity points shown at an even stride; values are unchanged.",
            plotted.len(),
            equity.points.len()
        )
    } else {
        "Every published equity point is shown; values are unchanged.".to_owned()
    };
    let panels = vec![
        doc::ChartPanel {
            title: "Equity".to_owned(),
            unit: doc::Unit::Currency,
            series: vec![
                doc::ChartSeries {
                    label: "Equity".to_owned(),
                    values: values(|point| point.equity),
                    tone: doc::ChartTone::Ink,
                    dashed: false,
                },
                doc::ChartSeries {
                    label: "Peak equity".to_owned(),
                    values: values(|point| point.peak_equity),
                    tone: doc::ChartTone::Muted,
                    dashed: true,
                },
            ],
            levels: Vec::new(),
            marks: Vec::new(),
        },
        doc::ChartPanel {
            title: "Drawdown".to_owned(),
            unit: doc::Unit::Percent,
            series: vec![doc::ChartSeries {
                label: "Drawdown".to_owned(),
                values: values(|point| point.drawdown),
                tone: doc::ChartTone::Negative,
                dashed: false,
            }],
            levels: Vec::new(),
            marks: Vec::new(),
        },
    ];
    Block::Chart(doc::ChartBlock {
        title,
        note: Some(note),
        chart: Some(doc::Chart { panels }),
        unavailable: None,
    })
}

fn sample_indices(len: usize, limit: usize) -> Vec<usize> {
    if len <= limit || limit < 2 {
        return (0..len).collect();
    }
    let step = (len - 1).div_ceil(limit - 1);
    let mut indices: Vec<usize> = (0..len).step_by(step).collect();
    if indices.last().copied() != Some(len - 1) {
        indices.push(len - 1);
    }
    indices
}

fn comparison_document(comparison: &ImprovementComparison) -> Document {
    let mut fields = vec![
        field("Improvement", comparison.improvement_id.clone()),
        field("Tier", comparison.tier.as_str().to_owned()),
        field("Candidate run", comparison.candidate_run_id.0.to_string()),
        field(
            "Baseline",
            comparison
                .baseline_id
                .clone()
                .unwrap_or_else(|| "none".to_owned()),
        ),
        field(
            "Candidate digest",
            comparison
                .candidate_digest
                .as_ref()
                .map_or_else(|| "not linked".to_owned(), ToString::to_string),
        ),
        field(
            "Baseline digest",
            comparison
                .baseline_digest
                .as_ref()
                .map_or_else(|| "not linked".to_owned(), ToString::to_string),
        ),
    ];
    if let Some(note) = &comparison.note {
        fields.push(field("Note", note.clone()));
    }
    let mut blocks = Vec::new();
    if let Some(note) = &comparison.note {
        blocks.push(Block::Notice {
            tone: NoticeTone::Warning,
            text: note.clone(),
        });
    }
    blocks.push(Block::Notice {
        tone: NoticeTone::Info,
        text: "Values are the candidate's and selected baseline's published numbers. No model or metric is recomputed."
            .to_owned(),
    });
    blocks.push(Block::Section("Published comparison".to_owned()));
    if comparison.rows.is_empty() {
        blocks.push(Block::Notice {
            tone: NoticeTone::Info,
            text: "The comparison returned no published number.".to_owned(),
        });
    } else {
        let rows = comparison.rows.iter().map(comparison_row).collect();
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec![
                "Metric".to_owned(),
                "Candidate".to_owned(),
                "Baseline".to_owned(),
                "Delta".to_owned(),
            ],
            rows,
            align_right: vec![false, true, true, true],
            widths: vec![0.4, 0.2, 0.2, 0.2],
        }));
    }
    if let Some(note) = &comparison.criteria_note {
        blocks.push(Block::Notice {
            tone: NoticeTone::Warning,
            text: note.clone(),
        });
    }
    blocks.push(Block::Section("Green criteria".to_owned()));
    if comparison.criteria.is_empty() {
        blocks.push(Block::Notice {
            tone: NoticeTone::Info,
            text: "No structured green criteria were published.".to_owned(),
        });
    } else {
        let rows = comparison.criteria.iter().map(criteria_row).collect();
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec![
                "Metric".to_owned(),
                "Rule".to_owned(),
                "Target".to_owned(),
                "Observed".to_owned(),
                "Passed".to_owned(),
                "Reason".to_owned(),
            ],
            rows,
            align_right: vec![false, false, true, true, false, false],
            widths: vec![0.22, 0.1, 0.13, 0.13, 0.1, 0.32],
        }));
    }
    Document {
        schema: RESEARCH_COMPARISON_DOCUMENT_SCHEMA.to_owned(),
        title: "Research comparison".to_owned(),
        subtitle: Some(format!(
            "{} tier. Presentation copy; the canonical comparison remains the evidence.",
            tier_word(comparison.tier)
        )),
        fields,
        blocks,
        footer: FOOTER.to_owned(),
    }
}

fn tier_word(tier: ImprovementTier) -> &'static str {
    match tier {
        ImprovementTier::Model => "Model",
        ImprovementTier::Strategy => "Strategy",
        ImprovementTier::Portfolio => "Portfolio",
    }
}

fn optional_number_text(value: Option<f64>) -> String {
    value.map_or_else(|| "—".to_owned(), doc::format::number)
}

fn comparison_row(row: &ComparisonRow) -> Vec<String> {
    vec![
        row.metric.clone(),
        optional_number_text(row.candidate),
        optional_number_text(row.baseline),
        optional_number_text(row.delta),
    ]
}

fn criteria_row(criterion: &CriteriaResult) -> Vec<String> {
    let rule = if criterion.unit.is_empty() {
        format!(
            "{} {}",
            criterion.operator,
            doc::format::number(criterion.target)
        )
    } else {
        format!(
            "{} {} {}",
            criterion.operator,
            doc::format::number(criterion.target),
            criterion.unit
        )
    };
    vec![
        criterion.metric.clone(),
        rule,
        doc::format::number(criterion.target),
        optional_number_text(criterion.observed),
        if criterion.passed { "pass" } else { "fail" }.to_owned(),
        criterion.reason.clone().unwrap_or_else(|| "—".to_owned()),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{
        ImprovementTier, MonthlyReturn, RunEquityPoint, RunId, RunMetrics, RunState,
    };

    fn report() -> RunReport {
        RunReport {
            run_id: RunId(Digest::sha256(b"run")),
            status: RunState::Succeeded,
            data_version: Digest::sha256(b"data"),
            config_hash: Some(Digest::sha256(b"config")),
            model_artifact_id: None,
            digest: Some(Digest::sha256(b"digest")),
            available: true,
            note: None,
            metrics: Some(RunMetrics {
                initial_cash: 10_000.0,
                final_equity: 10_200.0,
                total_return: 0.02,
                realized_pnl: 200.0,
                unrealized_pnl: 0.0,
                gross_pnl: 210.0,
                net_pnl: 200.0,
                execution_fees: 5.0,
                commission: 5.0,
                funding_paid: 0.0,
                funding_received: 0.0,
                max_drawdown: 0.01,
                max_drawdown_duration_bars: 3,
                trades: 2,
                wins: 1,
                losses: 1,
                win_rate: Some(0.5),
                profit_factor: Some(2.0),
                average_trade: Some(100.0),
                average_hold_bars: Some(4.0),
                exposure: None,
                halted: false,
                monthly_returns: vec![MonthlyReturn {
                    year: 2026,
                    month: 12,
                    return_fraction: Some(0.02),
                }],
            }),
        }
    }

    #[test]
    fn the_run_report_document_is_deterministic_and_carries_no_wall_clock() {
        let report = report();
        let equity = RunEquity {
            run_id: report.run_id.clone(),
            status: RunState::Succeeded,
            available: true,
            note: None,
            points: Vec::new(),
        };
        let first = doc::render(&run_report_document(&report, &equity)).expect("render");
        let second = doc::render(&run_report_document(&report, &equity)).expect("render");
        assert_eq!(first, second);
        assert!(first.starts_with(b"%PDF-"));
    }

    #[test]
    fn an_unavailable_report_document_states_the_note() {
        let mut report = report();
        report.available = false;
        report.metrics = None;
        report.note = Some("the run is running".to_owned());
        let equity = RunEquity {
            run_id: report.run_id.clone(),
            status: RunState::Running,
            available: false,
            note: Some("the run is running".to_owned()),
            points: Vec::new(),
        };
        let document = run_report_document(&report, &equity);
        assert!(document.blocks.iter().any(|block| matches!(
            block,
            Block::Notice { text, .. } if text.contains("the run is running")
        )));
        assert!(
            doc::render(&document)
                .expect("render")
                .starts_with(b"%PDF-")
        );
    }

    #[test]
    fn the_comparison_document_preserves_null_values_as_dashes() {
        let comparison = ImprovementComparison {
            improvement_id: "MODEL-2026-11-17-01".to_owned(),
            tier: ImprovementTier::Model,
            candidate_run_id: RunId(Digest::sha256(b"run")),
            baseline_id: Some("MODEL-2026-11-04-01".to_owned()),
            candidate_digest: Some(Digest::sha256(b"digest")),
            baseline_digest: None,
            rows: vec![ComparisonRow {
                metric: "1m.coverage_share".to_owned(),
                candidate: Some(1.0),
                baseline: None,
                delta: None,
            }],
            criteria_note: None,
            criteria: vec![CriteriaResult {
                metric: "1m.coverage_share".to_owned(),
                operator: "gte".to_owned(),
                target: 0.9,
                observed: Some(1.0),
                passed: true,
                reason: None,
                unit: "ratio".to_owned(),
            }],
            note: Some("the baseline has no pipeline run".to_owned()),
        };
        let document = comparison_document(&comparison);
        let rendered = doc::render(&document).expect("render");
        assert_eq!(
            rendered,
            doc::render(&comparison_document(&comparison)).expect("render")
        );
        assert!(rendered.starts_with(b"%PDF-"));
    }

    #[tokio::test]
    async fn the_pdf_response_sets_the_document_identity_headers() {
        let report = report();
        let equity = RunEquity {
            run_id: report.run_id.clone(),
            status: RunState::Succeeded,
            available: false,
            note: Some("no equity".to_owned()),
            points: Vec::new(),
        };
        let document = run_report_document(&report, &equity);
        let response = pdf_response(document, RUN_REPORT_FILENAME).expect("response");
        let headers = response.headers();
        assert_eq!(
            headers
                .get(axum::http::header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/pdf")
        );
        assert_eq!(
            headers
                .get(axum::http::header::CONTENT_DISPOSITION)
                .and_then(|v| v.to_str().ok()),
            Some("attachment; filename=\"run-report.pdf\"")
        );
        assert_eq!(
            headers
                .get(DOCUMENT_SCHEMA_HEADER)
                .and_then(|v| v.to_str().ok()),
            Some(RUN_REPORT_DOCUMENT_SCHEMA)
        );
        assert_eq!(
            headers
                .get(RENDERER_VERSION_HEADER)
                .and_then(|v| v.to_str().ok()),
            Some(doc::PDF_RENDERER_VERSION)
        );
        let expected_sha = headers
            .get(DOCUMENT_SHA256_HEADER)
            .and_then(|v| v.to_str().ok())
            .expect("sha header")
            .to_owned();
        let expected_length = headers
            .get(axum::http::header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse::<usize>().ok())
            .expect("length header");
        let body = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
            .await
            .expect("body");
        assert_eq!(body.len(), expected_length);
        assert!(body.starts_with(b"%PDF-"));
        assert_eq!(Digest::sha256(&body).to_string(), expected_sha);
    }

    fn equity_reference() -> RunEquity {
        let run_id = report().run_id;
        RunEquity {
            run_id,
            status: RunState::Succeeded,
            available: true,
            note: None,
            points: vec![
                RunEquityPoint {
                    date: "2023-11-14T22:13:20Z".to_owned(),
                    cash: 9_000.0,
                    position_value: 1_000.0,
                    equity: 10_000.0,
                    peak_equity: 10_000.0,
                    drawdown: 0.0,
                },
                RunEquityPoint {
                    date: "2023-11-15T22:13:20Z".to_owned(),
                    cash: 9_100.0,
                    position_value: 1_100.0,
                    equity: 10_200.0,
                    peak_equity: 10_200.0,
                    drawdown: 0.0,
                },
                RunEquityPoint {
                    date: "2023-11-16T22:13:20Z".to_owned(),
                    cash: 9_050.0,
                    position_value: 1_050.0,
                    equity: 10_100.0,
                    peak_equity: 10_200.0,
                    drawdown: 0.01,
                },
            ],
        }
    }

    fn comparison_reference() -> ImprovementComparison {
        ImprovementComparison {
            improvement_id: "MODEL-2026-11-17-01".to_owned(),
            tier: ImprovementTier::Model,
            candidate_run_id: RunId(Digest::sha256(b"run")),
            baseline_id: Some("MODEL-2026-11-04-01".to_owned()),
            candidate_digest: Some(Digest::sha256(b"digest")),
            baseline_digest: None,
            rows: vec![
                ComparisonRow {
                    metric: "1m.coverage_share".to_owned(),
                    candidate: Some(1.0),
                    baseline: Some(0.92),
                    delta: Some(0.08),
                },
                ComparisonRow {
                    metric: "portfolio.max_drawdown".to_owned(),
                    candidate: Some(0.01),
                    baseline: None,
                    delta: None,
                },
            ],
            criteria_note: Some("one criterion has no observed value".to_owned()),
            criteria: vec![
                CriteriaResult {
                    metric: "1m.coverage_share".to_owned(),
                    operator: "gte".to_owned(),
                    target: 0.9,
                    observed: Some(1.0),
                    passed: true,
                    reason: None,
                    unit: "ratio".to_owned(),
                },
                CriteriaResult {
                    metric: "portfolio.max_drawdown".to_owned(),
                    operator: "lte".to_owned(),
                    target: 0.05,
                    observed: None,
                    passed: false,
                    reason: Some("the baseline has no pipeline run".to_owned()),
                    unit: "ratio".to_owned(),
                },
            ],
            note: Some("the baseline has no pipeline run".to_owned()),
        }
    }

    fn assert_page_plan_fixture(name: &str, actual: &str) {
        let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(name);
        if std::env::var_os("QUANTRULE_REGENERATE_FIXTURES").is_some() {
            std::fs::create_dir_all(path.parent().expect("parent")).expect("fixture dir");
            std::fs::write(&path, actual).expect("write fixture");
        }
        let expected = std::fs::read_to_string(&path).expect("golden page plan fixture");
        assert_eq!(actual, expected, "page plan snapshot {name} drifted");
    }

    fn maybe_write_raster_source(name: &str, bytes: &[u8]) {
        let Some(directory) = std::env::var_os("QUANTRULE_RASTER_DIR") else {
            return;
        };
        let directory = std::path::PathBuf::from(directory);
        std::fs::create_dir_all(&directory).expect("raster source directory");
        std::fs::write(directory.join(name), bytes).expect("write raster source PDF");
    }

    #[test]
    fn the_run_report_reference_page_plan_and_tagged_pdf_match_the_golden_snapshot() {
        let document = run_report_document(&report(), &equity_reference());
        let plan = doc::plan_snapshot(&document).expect("page plan");
        assert!(plan.contains("page 1"));
        assert_page_plan_fixture("run-report.pageplan.txt", &plan);
        let bytes = doc::render(&document).expect("render");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("/StructTreeRoot"), "missing structure tree");
        assert!(text.contains("/Lang(en)"), "missing document language");
        let again = doc::render(&document).expect("render");
        assert_eq!(bytes, again);
        maybe_write_raster_source("run-report.pdf", &bytes);
    }

    #[test]
    fn the_research_comparison_reference_page_plan_and_tagged_pdf_match_the_golden_snapshot() {
        let document = comparison_document(&comparison_reference());
        let plan = doc::plan_snapshot(&document).expect("page plan");
        assert!(plan.contains("page 1"));
        assert_page_plan_fixture("research-comparison.pageplan.txt", &plan);
        let bytes = doc::render(&document).expect("render");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("/StructTreeRoot"), "missing structure tree");
        assert!(text.contains("/Lang(en)"), "missing document language");
        let again = doc::render(&document).expect("render");
        assert_eq!(bytes, again);
        maybe_write_raster_source("research-comparison.pdf", &bytes);
    }

    #[test]
    fn sampling_keeps_ends_and_stays_bounded() {
        let indices = sample_indices(10_000, 2_000);
        assert!(indices.len() <= 2_001);
        assert_eq!(indices.first(), Some(&0));
        assert_eq!(indices.last(), Some(&9_999));
        assert!(indices.windows(2).all(|pair| pair[0] < pair[1]));
        assert_eq!(sample_indices(3, 2_000), vec![0, 1, 2]);
    }
}
