//! The research-plane simulation review PDF document.
//!
//! The document presents the published review and the recorded run context.
//! It prominently states that the research plane is never evidence and never
//! invents a run id or a canonical digest.

use std::sync::Arc;

use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::HeaderMap;
use axum::http::header::{
    CONTENT_DISPOSITION, CONTENT_LENGTH, CONTENT_TYPE, HeaderName, HeaderValue,
};
use axum::response::Response;
use quantrule_api::{
    Digest, ErrorCode, MarkAction, MarkQuality, SIMULATION_REVIEW_DOCUMENT_SCHEMA, Side,
    SimulationReview, SimulationReviewPair, SimulationStatus,
};
use quantrule_document as doc;
use quantrule_document::{Block, Document, Field, NoticeTone, Table};

use crate::records::{DecisionKind, RunRecord};
use crate::routes::{ApiFailure, failure, load_run, request_profile};
use crate::state::SimulationState;

use super::review::load_review;

const FILENAME: &str = "simulation-review.pdf";
const FOOTER: &str = "QuantRule — research plane, presentation copy, never evidence.";
const SCHEMA_HEADER: &str = "x-quantrule-document-schema";
const RENDERER_HEADER: &str = "x-quantrule-renderer-version";
const SHA256_HEADER: &str = "x-quantrule-document-sha256";

/// Read one simulation run's review as a PDF document.
pub(crate) async fn get_review_pdf(
    State(state): State<Arc<SimulationState>>,
    headers: HeaderMap,
    Path(sim_id): Path<String>,
) -> Result<Response, ApiFailure> {
    let profile = request_profile(&headers)?;
    let run = load_run(&state, &profile, &sim_id).await?;
    let review = load_review(&state, &profile, &sim_id).await?;
    let document = review_document(&run, &review);
    pdf_response(document)
}

fn pdf_response(document: Document) -> Result<Response, ApiFailure> {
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
        HeaderValue::from_str(&format!("attachment; filename=\"{FILENAME}\""))
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(
        HeaderName::from_static(SCHEMA_HEADER),
        HeaderValue::from_str(&schema)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(
        HeaderName::from_static(RENDERER_HEADER),
        HeaderValue::from_static(doc::PDF_RENDERER_VERSION),
    );
    headers.insert(
        HeaderName::from_static(SHA256_HEADER),
        HeaderValue::from_str(&digest)
            .map_err(|error| failure(ErrorCode::Internal, error.to_string()))?,
    );
    headers.insert(CONTENT_LENGTH, HeaderValue::from(bytes.len()));
    Ok(response)
}

fn field(label: &str, value: String) -> Field {
    Field {
        label: label.to_owned(),
        value,
    }
}

fn status_word(status: SimulationStatus) -> &'static str {
    match status {
        SimulationStatus::Draft => "draft",
        SimulationStatus::Marking => "marking",
        SimulationStatus::Reviewed => "reviewed",
        SimulationStatus::Checked => "checked",
        SimulationStatus::Decided => "decided",
    }
}

fn action_word(action: MarkAction) -> &'static str {
    match action {
        MarkAction::Entry => "entry",
        MarkAction::Exit => "exit",
    }
}

fn side_word(side: Side) -> &'static str {
    match side {
        Side::Long => "long",
        Side::Short => "short",
    }
}

fn quality_word(quality: MarkQuality) -> &'static str {
    match quality {
        MarkQuality::Good => "good",
        MarkQuality::Bad => "bad",
        MarkQuality::Neutral => "neutral",
    }
}

fn decision_word(decision: DecisionKind) -> &'static str {
    match decision {
        DecisionKind::Test => "test",
        DecisionKind::Refine => "refine",
        DecisionKind::Stop => "stop",
    }
}

fn review_document(run: &RunRecord, review: &SimulationReview) -> Document {
    let windows = u64::try_from(run.windows().len()).unwrap_or(u64::MAX);
    let mut fields = vec![
        field("Simulation", run.sim_id.clone()),
        field("Status", status_word(run.status).to_owned()),
        field("Premise", run.premise.clone()),
        field("Bundle", run.bundle.to_string()),
        field(
            "Inputs",
            if run.inputs.trim().is_empty() {
                "unspecified".to_owned()
            } else {
                run.inputs.clone()
            },
        ),
        field("Inputs digest", run.inputs_digest.to_string()),
        field("Seed", run.seed.to_string()),
        field("Criteria", run.criteria.clone()),
        field("Partition", run.partition.clone()),
        field("Data version", run.data_version.clone()),
        field("Model version", run.model_version.clone()),
        field("Registry version", run.registry_version.clone()),
        field(
            "Timeframe (s)",
            run.selection.as_ref().map_or_else(
                || "not published".to_owned(),
                |selection| selection.timeframe_secs.to_string(),
            ),
        ),
        field("Windows", windows.to_string()),
        field("Marked windows", run.marked_windows.to_string()),
        field("Human marks", run.human_marks.to_string()),
        field("Oracle marks", run.oracle_marks.to_string()),
        field("Created (UTC)", run.created_at.clone()),
    ];
    if let Some(decision) = &run.decision {
        fields.push(field(
            "Decision",
            format!("{} — {}", decision_word(decision.decision), decision.note),
        ));
        fields.push(field("Decided (UTC)", decision.decided_at_utc.clone()));
    }
    let agreed = review.matched.iter().filter(|pair| pair.agree).count();
    let disagreed = review.matched.len().saturating_sub(agreed);
    let mut blocks = vec![
        Block::Notice {
            tone: NoticeTone::Warning,
            text: "Research plane — never evidence. A simulation has no run id, no canonical digest, and no queue message; it never feeds a strategy or a run artifact."
                .to_owned(),
        },
        Block::Section("Review totals".to_owned()),
        Block::Notice {
            tone: NoticeTone::Info,
            text: "Counts present the recorded human and oracle marks at their published anchors. No model reading or edge claim is made.".to_owned(),
        },
        Block::Table(Table {
            title: None,
            columns: vec!["Measure".to_owned(), "Count".to_owned()],
            rows: vec![
                vec!["Matched pairs".to_owned(), review.matched.len().to_string()],
                vec!["Agreed".to_owned(), agreed.to_string()],
                vec!["Disagreed".to_owned(), disagreed.to_string()],
                vec!["Human only".to_owned(), review.human_only.len().to_string()],
                vec!["Oracle only".to_owned(), review.oracle_only.len().to_string()],
            ],
            align_right: vec![false, true],
            widths: vec![0.65, 0.35],
        }),
    ];

    blocks.push(Block::Section("Quality matrix".to_owned()));
    let qualities = [MarkQuality::Good, MarkQuality::Bad, MarkQuality::Neutral];
    let matrix_rows = qualities
        .iter()
        .map(|human| {
            let mut row = vec![quality_word(*human).to_owned()];
            for oracle in qualities {
                let count = review
                    .cells
                    .iter()
                    .find(|cell| cell.human == *human && cell.oracle == oracle)
                    .map_or(0, |cell| cell.pairs.len());
                row.push(count.to_string());
            }
            row
        })
        .collect();
    blocks.push(Block::Table(Table {
        title: None,
        columns: vec![
            "Human \\ Oracle".to_owned(),
            "Good".to_owned(),
            "Bad".to_owned(),
            "Neutral".to_owned(),
        ],
        rows: matrix_rows,
        align_right: vec![false, true, true, true],
        widths: vec![0.4, 0.2, 0.2, 0.2],
    }));

    blocks.push(Block::Section("Per-window review".to_owned()));
    if review.windows.is_empty() {
        blocks.push(Block::Notice {
            tone: NoticeTone::Info,
            text: "No review windows were published.".to_owned(),
        });
    } else {
        let rows = review
            .windows
            .iter()
            .map(|window| {
                vec![
                    window.chart.to_string(),
                    window.human.to_string(),
                    window.oracle.to_string(),
                    window.matched.to_string(),
                    window.agreed.to_string(),
                    window.disagreed.to_string(),
                    window.human_only.to_string(),
                    window.oracle_only.to_string(),
                ]
            })
            .collect();
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec![
                "Window".to_owned(),
                "Human".to_owned(),
                "Oracle".to_owned(),
                "Matched".to_owned(),
                "Agreed".to_owned(),
                "Disagreed".to_owned(),
                "Human only".to_owned(),
                "Oracle only".to_owned(),
            ],
            rows,
            align_right: vec![true; 8],
            widths: vec![0.16, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12, 0.12],
        }));
        let matched: Vec<Option<f64>> = review
            .windows
            .iter()
            .map(|window| Some(window.matched as f64))
            .collect();
        let agreed_series: Vec<Option<f64>> = review
            .windows
            .iter()
            .map(|window| Some(window.agreed as f64))
            .collect();
        let disagreed_series: Vec<Option<f64>> = review
            .windows
            .iter()
            .map(|window| Some(window.disagreed as f64))
            .collect();
        blocks.push(Block::Chart(doc::ChartBlock {
            title: "Per-window pair counts".to_owned(),
            note: Some(
                "Published review counts by window; the window axis is the zero-based window index."
                    .to_owned(),
            ),
            chart: Some(doc::Chart {
                panels: vec![doc::ChartPanel {
                    title: "Pairs per window".to_owned(),
                    unit: doc::Unit::Number,
                    series: vec![
                        doc::ChartSeries {
                            label: "Matched".to_owned(),
                            values: matched,
                            tone: doc::ChartTone::Ink,
                            dashed: false,
                        },
                        doc::ChartSeries {
                            label: "Agreed".to_owned(),
                            values: agreed_series,
                            tone: doc::ChartTone::Positive,
                            dashed: false,
                        },
                        doc::ChartSeries {
                            label: "Disagreed".to_owned(),
                            values: disagreed_series,
                            tone: doc::ChartTone::Negative,
                            dashed: true,
                        },
                    ],
                    levels: Vec::new(),
                    marks: Vec::new(),
                }],
            }),
            unavailable: None,
        }));
    }

    blocks.push(Block::Section("Matched pairs".to_owned()));
    if review.matched.is_empty() {
        blocks.push(Block::Notice {
            tone: NoticeTone::Info,
            text: "No human and oracle marks share an anchor.".to_owned(),
        });
    } else {
        blocks.push(Block::Table(Table {
            title: None,
            columns: vec![
                "Window".to_owned(),
                "Bar".to_owned(),
                "Action".to_owned(),
                "Side".to_owned(),
                "Human".to_owned(),
                "Oracle".to_owned(),
                "Agree".to_owned(),
                "Human note".to_owned(),
                "Oracle note".to_owned(),
            ],
            rows: review.matched.iter().map(pair_row).collect(),
            align_right: vec![true, true, false, false, false, false, false, false, false],
            widths: vec![0.1, 0.08, 0.1, 0.08, 0.1, 0.1, 0.09, 0.175, 0.175],
        }));
    }

    blocks.push(Block::Section("Unmatched marks".to_owned()));
    blocks.push(Block::Table(Table {
        title: Some("Human marks with no oracle anchor".to_owned()),
        columns: vec![
            "Window".to_owned(),
            "Bar".to_owned(),
            "Action".to_owned(),
            "Side".to_owned(),
            "Quality".to_owned(),
            "Note".to_owned(),
        ],
        rows: review
            .human_only
            .iter()
            .map(|mark| {
                vec![
                    mark.chart.to_string(),
                    mark.bar.to_string(),
                    action_word(mark.action).to_owned(),
                    side_word(mark.side).to_owned(),
                    quality_word(mark.quality).to_owned(),
                    if mark.note.is_empty() {
                        "—".to_owned()
                    } else {
                        mark.note.clone()
                    },
                ]
            })
            .collect(),
        align_right: vec![true, true, false, false, false, false],
        widths: vec![0.1, 0.1, 0.13, 0.13, 0.14, 0.4],
    }));
    blocks.push(Block::Table(Table {
        title: Some("Oracle marks with no human anchor".to_owned()),
        columns: vec![
            "Window".to_owned(),
            "Bar".to_owned(),
            "Action".to_owned(),
            "Side".to_owned(),
            "Quality".to_owned(),
            "Note".to_owned(),
        ],
        rows: review
            .oracle_only
            .iter()
            .map(|mark| {
                vec![
                    mark.chart.to_string(),
                    mark.bar.to_string(),
                    action_word(mark.action).to_owned(),
                    side_word(mark.side).to_owned(),
                    quality_word(mark.quality).to_owned(),
                    if mark.note.is_empty() {
                        "—".to_owned()
                    } else {
                        mark.note.clone()
                    },
                ]
            })
            .collect(),
        align_right: vec![true, true, false, false, false, false],
        widths: vec![0.1, 0.1, 0.13, 0.13, 0.14, 0.4],
    }));

    blocks.push(Block::Section("Bounds".to_owned()));
    blocks.push(Block::Notice {
        tone: NoticeTone::Warning,
        text: "A simulation records an inputs digest only. It has no run id and no canonical digest, and this document is a presentation copy of the research plane, never evidence."
            .to_owned(),
    });

    Document {
        schema: SIMULATION_REVIEW_DOCUMENT_SCHEMA.to_owned(),
        title: "Simulation review".to_owned(),
        subtitle: Some(
            "Research plane — never evidence. Hindsight review of recorded human and oracle marks."
                .to_owned(),
        ),
        fields,
        blocks,
        footer: FOOTER.to_owned(),
    }
}

fn pair_row(pair: &SimulationReviewPair) -> Vec<String> {
    vec![
        pair.chart.to_string(),
        pair.bar.to_string(),
        action_word(pair.action).to_owned(),
        side_word(pair.side).to_owned(),
        quality_word(pair.human.quality).to_owned(),
        quality_word(pair.oracle.quality).to_owned(),
        if pair.agree { "yes" } else { "no" }.to_owned(),
        if pair.human.note.is_empty() {
            "—".to_owned()
        } else {
            pair.human.note.clone()
        },
        if pair.oracle.note.is_empty() {
            "—".to_owned()
        } else {
            pair.oracle.note.clone()
        },
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use quantrule_api::{SimulationId, SimulationReviewWindow};

    fn run() -> RunRecord {
        RunRecord {
            sim_id: "sim-review-fixture".to_owned(),
            premise: "Higher lows into a confirmed level".to_owned(),
            bundle: Digest::sha256(b"bundle"),
            inputs: "EMA stack".to_owned(),
            inputs_digest: Digest::sha256(b"inputs"),
            seed: 7,
            criteria: "min_events=30".to_owned(),
            data_version: "2024".to_owned(),
            model_version: "model:fixture@2026-12-22".to_owned(),
            registry_version: "registry/v1".to_owned(),
            partition: "simulation".to_owned(),
            window_spec: quantrule_simulation::WindowSpec {
                event_codes: vec![1],
                window_bars: 60,
                candidate_zone: (0, 10),
                max_windows: 10,
                min_windows: 2,
                seed: 7,
                overlap_bars: 0,
                from_ts: None,
                to_ts: None,
            },
            oracle_spec: quantrule_simulation::OracleSpec {
                horizon_bars: 20,
                target_atr: 2.0,
                stop_atr: 1.0,
                bad_stop_atr: 1.5,
                bad_target_atr: 0.5,
                entry_offset_max: 0,
            },
            check_config: quantrule_simulation::CheckConfig {
                run_id: "sim-review-fixture".to_owned(),
                event_code: 1,
                from: 0,
                to: 0,
                from_text: "2024-01-01".to_owned(),
                to_text: "2024-12-31".to_owned(),
                horizon_bars: 20,
                confirmation_bars: 0,
                cost_bps: 6.0,
                control: quantrule_simulation::check::Control::Event,
                sides: std::collections::BTreeMap::new(),
            },
            selection: None,
            status: SimulationStatus::Reviewed,
            check_result: None,
            decision: None,
            created_at: "2026-12-22T00:00:00Z".to_owned(),
            human_marks: 0,
            oracle_marks: 0,
            marked_windows: 0,
        }
    }

    #[tokio::test]
    async fn the_simulation_pdf_response_sets_identity_headers_and_boundary() {
        let review = SimulationReview {
            sim_id: SimulationId("sim-review-fixture".to_owned()),
            cells: Vec::new(),
            matched: Vec::new(),
            agreed: Vec::new(),
            disagreed: Vec::new(),
            human_only: Vec::new(),
            oracle_only: Vec::new(),
            windows: Vec::new(),
        };
        let response = pdf_response(review_document(&run(), &review)).expect("response");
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
            Some("attachment; filename=\"simulation-review.pdf\"")
        );
        assert_eq!(
            headers.get(SCHEMA_HEADER).and_then(|v| v.to_str().ok()),
            Some(SIMULATION_REVIEW_DOCUMENT_SCHEMA)
        );
        assert_eq!(
            headers.get(RENDERER_HEADER).and_then(|v| v.to_str().ok()),
            Some(doc::PDF_RENDERER_VERSION)
        );
        let expected_sha = headers
            .get(SHA256_HEADER)
            .and_then(|v| v.to_str().ok())
            .expect("sha header")
            .to_owned();
        let body = axum::body::to_bytes(response.into_body(), 8 * 1024 * 1024)
            .await
            .expect("body");
        assert_eq!(Digest::sha256(&body).to_string(), expected_sha);
        assert!(body.starts_with(b"%PDF-"));
    }

    fn review_reference() -> SimulationReview {
        SimulationReview {
            sim_id: SimulationId("sim-review-fixture".to_owned()),
            cells: Vec::new(),
            matched: Vec::new(),
            agreed: Vec::new(),
            disagreed: Vec::new(),
            human_only: Vec::new(),
            oracle_only: Vec::new(),
            windows: vec![
                SimulationReviewWindow {
                    chart: 0,
                    human: 3,
                    oracle: 3,
                    matched: 2,
                    agreed: 1,
                    disagreed: 1,
                    human_only: 1,
                    oracle_only: 1,
                },
                SimulationReviewWindow {
                    chart: 1,
                    human: 4,
                    oracle: 3,
                    matched: 3,
                    agreed: 2,
                    disagreed: 1,
                    human_only: 1,
                    oracle_only: 0,
                },
                SimulationReviewWindow {
                    chart: 2,
                    human: 2,
                    oracle: 2,
                    matched: 2,
                    agreed: 2,
                    disagreed: 0,
                    human_only: 0,
                    oracle_only: 0,
                },
            ],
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

    #[test]
    fn the_simulation_review_reference_page_plan_and_tagged_pdf_match_the_golden_snapshot() {
        let document = review_document(&run(), &review_reference());
        let plan = doc::plan_snapshot(&document).expect("page plan");
        assert!(plan.contains("page 1"));
        assert_page_plan_fixture("simulation-review.pageplan.txt", &plan);
        let bytes = doc::render(&document).expect("render");
        let text = String::from_utf8_lossy(&bytes);
        assert!(text.contains("/StructTreeRoot"), "missing structure tree");
        assert!(text.contains("/Lang(en)"), "missing document language");
        let again = doc::render(&document).expect("render");
        assert_eq!(bytes, again);
        if let Some(directory) = std::env::var_os("QUANTRULE_RASTER_DIR") {
            let directory = std::path::PathBuf::from(directory);
            std::fs::create_dir_all(&directory).expect("raster source directory");
            std::fs::write(directory.join("simulation-review.pdf"), &bytes)
                .expect("write raster source PDF");
        }
    }

    #[test]
    fn the_simulation_document_states_the_research_plane_boundary() {
        let review = SimulationReview {
            sim_id: SimulationId("sim-review-fixture".to_owned()),
            cells: Vec::new(),
            matched: Vec::new(),
            agreed: Vec::new(),
            disagreed: Vec::new(),
            human_only: Vec::new(),
            oracle_only: Vec::new(),
            windows: Vec::new(),
        };
        let document = review_document(&run(), &review);
        assert!(document.blocks.iter().any(|block| matches!(
            block,
            Block::Notice { text, .. } if text.contains("Research plane — never evidence.")
        )));
        assert!(document.fields.iter().all(|field| field.label != "Run id"));
        assert!(
            document
                .fields
                .iter()
                .all(|field| field.label != "Canonical digest")
        );
        let first = doc::render(&document).expect("render");
        let second = doc::render(&document).expect("render");
        assert_eq!(first, second);
        assert!(first.starts_with(b"%PDF-"));
    }
}
