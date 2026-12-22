use crate::{
    Block, Chart, ChartBlock, ChartMark, ChartPanel, ChartSeries, ChartTone, Document, Field,
    NoticeTone, Table, Unit, render,
};

fn sample_document() -> Document {
    Document {
        schema: "quantrule.run-report-document/v1".to_owned(),
        title: "Run report".to_owned(),
        subtitle: Some("Published numbers only.".to_owned()),
        fields: vec![
            Field {
                label: "Run".to_owned(),
                value: "run-fixture".to_owned(),
            },
            Field {
                label: "Status".to_owned(),
                value: "succeeded".to_owned(),
            },
            Field {
                label: "Canonical digest".to_owned(),
                value: "a".repeat(64),
            },
        ],
        blocks: vec![
            Block::Notice {
                tone: NoticeTone::Info,
                text: "Presentation copy of the published record.".to_owned(),
            },
            Block::Section("Portfolio metrics".to_owned()),
            Block::Table(Table {
                title: Some("Published metrics".to_owned()),
                columns: vec!["Metric".to_owned(), "Value".to_owned(), "Note".to_owned()],
                rows: vec![
                    vec![
                        "Final equity".to_owned(),
                        crate::format::currency(10_200.0),
                        "Published".to_owned(),
                    ],
                    vec![
                        "Win rate".to_owned(),
                        crate::format::optional_percent(Some(0.5)),
                        "Closed trades only".to_owned(),
                    ],
                    vec![
                        "Profit factor".to_owned(),
                        crate::format::optional_number(None),
                        "No published value".to_owned(),
                    ],
                ],
                align_right: vec![false, true, false],
                widths: vec![0.35, 0.2, 0.45],
            }),
            Block::Chart(ChartBlock {
                title: "Equity curve".to_owned(),
                note: Some("Equal-weight published marks.".to_owned()),
                chart: Some(Chart {
                    panels: vec![ChartPanel {
                        title: "Equity".to_owned(),
                        unit: Unit::Currency,
                        series: vec![
                            ChartSeries {
                                label: "Equity".to_owned(),
                                values: vec![Some(10_000.0), Some(10_080.0), None, Some(10_200.0)],
                                tone: ChartTone::Ink,
                                dashed: false,
                            },
                            ChartSeries {
                                label: "Reference".to_owned(),
                                values: vec![
                                    Some(10_000.0),
                                    Some(10_000.0),
                                    Some(10_000.0),
                                    Some(10_000.0),
                                ],
                                tone: ChartTone::Muted,
                                dashed: true,
                            },
                        ],
                        levels: vec![10_100.0],
                        marks: vec![ChartMark {
                            index: 1,
                            label: "entry good long".to_owned(),
                        }],
                    }],
                }),
                unavailable: None,
            }),
            Block::Chart(ChartBlock {
                title: "Unavailable chart".to_owned(),
                note: None,
                chart: None,
                unavailable: Some("no published series".to_owned()),
            }),
            Block::KeyValues {
                title: Some("Provenance".to_owned()),
                rows: vec![Field {
                    label: "Config".to_owned(),
                    value: "strategy = trend".to_owned(),
                }],
            },
            Block::PageBreak,
            Block::Section("Long text".to_owned()),
            Block::Paragraph(
                "A long paragraph wraps deterministically at the page content width and keeps the \
                 exact published words without rewriting numbers."
                    .to_owned(),
            ),
        ],
        footer: "QuantRule — presentation copy, not evidence.".to_owned(),
    }
}

fn fixture_path() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/sample.pdf")
}

#[test]
fn the_sample_document_matches_the_golden_pdf() {
    let bytes = render(&sample_document()).expect("render");
    assert!(bytes.starts_with(b"%PDF-"));
    assert!(bytes.len() > 1_000);
    let path = fixture_path();
    if std::env::var_os("QUANTRULE_REGENERATE_FIXTURES").is_some() {
        std::fs::create_dir_all(path.parent().expect("parent")).expect("fixture dir");
        std::fs::write(&path, &bytes).expect("write fixture");
    }
    let expected = std::fs::read(&path).expect("golden PDF fixture");
    assert_eq!(bytes, expected);
}

#[test]
fn rendering_is_deterministic_across_threads() {
    let document = sample_document();
    let first = render(&document).expect("render");
    let second = render(&document).expect("render");
    assert_eq!(first, second);
    let handle = std::thread::spawn(move || render(&document).expect("render"));
    let third = handle.join().expect("thread");
    assert_eq!(first, third);
}

#[test]
fn a_changed_value_changes_the_pdf() {
    let original = render(&sample_document()).expect("render");
    let mut changed = sample_document();
    if let Some(Block::Paragraph(text)) = changed
        .blocks
        .iter_mut()
        .find(|block| matches!(block, Block::Paragraph(_)))
    {
        text.push('!');
    }
    let other = render(&changed).expect("render");
    assert_ne!(original, other);
}

#[test]
fn an_empty_document_still_renders_one_page() {
    let document = Document {
        schema: "quantrule.test/v1".to_owned(),
        title: "Empty".to_owned(),
        subtitle: None,
        fields: Vec::new(),
        blocks: Vec::new(),
        footer: "footer".to_owned(),
    };
    let bytes = render(&document).expect("render");
    assert!(bytes.starts_with(b"%PDF-"));
    // One page tree node with a page object.
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/Type/Pages"));
}

#[test]
fn long_tokens_and_empty_lines_wrap_without_panicking() {
    let document = Document {
        schema: "quantrule.test/v1".to_owned(),
        title: "Wrapping".to_owned(),
        subtitle: None,
        fields: Vec::new(),
        blocks: vec![Block::Paragraph(format!("start\n\n{}", "x".repeat(600)))],
        footer: "footer".to_owned(),
    };
    let first = render(&document).expect("render");
    let second = render(&document).expect("render");
    assert_eq!(first, second);
}

#[test]
fn formatters_use_explicit_dashes_for_absent_values() {
    assert_eq!(crate::format::optional_percent(None), "—");
    assert_eq!(crate::format::optional_number(None), "—");
    assert_eq!(crate::format::optional_currency(None), "—");
    assert_eq!(crate::format::currency(1234567.891), "1,234,567.89");
}
