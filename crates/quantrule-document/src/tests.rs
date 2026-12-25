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
fn trailing_and_leading_page_breaks_do_not_add_header_only_pages() {
    let document = |blocks: Vec<Block>| Document {
        schema: "quantrule.run-report-document/v1".to_owned(),
        title: "Page break test".to_owned(),
        subtitle: None,
        fields: Vec::new(),
        blocks,
        footer: "footer".to_owned(),
    };
    let content = || Block::Paragraph("one paragraph".to_owned());
    let baseline = crate::layout::layout(&document(vec![content()])).expect("layout");
    let trailing =
        crate::layout::layout(&document(vec![content(), Block::PageBreak])).expect("layout");
    let leading =
        crate::layout::layout(&document(vec![Block::PageBreak, content()])).expect("layout");
    let consecutive = crate::layout::layout(&document(vec![
        content(),
        Block::PageBreak,
        Block::PageBreak,
        content(),
    ]))
    .expect("layout");
    let separated = crate::layout::layout(&document(vec![content(), Block::PageBreak, content()]))
        .expect("layout");
    assert_eq!(trailing.len(), baseline.len());
    assert_eq!(leading.len(), baseline.len());
    assert_eq!(consecutive.len(), separated.len());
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
fn the_pdf_carries_tagged_structure_and_language() {
    let bytes = render(&sample_document()).expect("render");
    let text = String::from_utf8_lossy(&bytes);
    assert!(text.contains("/StructTreeRoot"), "missing structure tree");
    assert!(text.contains("/MarkInfo"), "missing mark info");
    assert!(text.contains("/Lang(en)"), "missing document language");
    assert!(
        text.contains("/S /H1") || text.contains("/S/H1"),
        "missing heading tag"
    );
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

fn doc_with_blocks(blocks: Vec<Block>) -> Document {
    Document {
        schema: "quantrule.test/v1".to_owned(),
        title: "Layout test".to_owned(),
        subtitle: None,
        fields: Vec::new(),
        blocks,
        footer: "footer".to_owned(),
    }
}

fn one_panel_chart(title: &str) -> ChartBlock {
    ChartBlock {
        title: title.to_owned(),
        note: Some("A published series.".to_owned()),
        chart: Some(Chart {
            panels: vec![ChartPanel {
                title: "Series".to_owned(),
                unit: Unit::Number,
                series: vec![ChartSeries {
                    label: "Published".to_owned(),
                    values: vec![Some(1.0), Some(2.0), Some(3.0)],
                    tone: ChartTone::Ink,
                    dashed: false,
                }],
                levels: Vec::new(),
                marks: Vec::new(),
            }],
        }),
        unavailable: None,
    }
}

#[test]
fn block_spans_never_overlap_or_leave_the_content_area() {
    let pages = crate::layout::layout(&sample_document()).expect("layout");
    for page in &pages {
        let mut previous_bottom = crate::layout::CONTENT_TOP - 0.01;
        for span in &page.spans {
            assert!(
                span.top + 0.01 >= previous_bottom,
                "{} starts at {} before previous block ended at {}",
                span.kind,
                span.top,
                previous_bottom
            );
            assert!(
                span.bottom <= crate::layout::CONTENT_BOTTOM + 0.01,
                "{} ends at {} outside the content area",
                span.kind,
                span.bottom
            );
            previous_bottom = span.bottom;
        }
    }
}

#[test]
fn a_chart_reserves_its_full_height_before_following_content() {
    let pages = crate::layout::layout(&doc_with_blocks(vec![
        Block::Section("Equity".to_owned()),
        Block::Chart(one_panel_chart("Equity chart")),
        Block::Section("Provenance".to_owned()),
        Block::KeyValues {
            title: None,
            rows: vec![Field {
                label: "Run".to_owned(),
                value: "run-fixture".to_owned(),
            }],
        },
    ]))
    .expect("layout");
    let spans: Vec<_> = pages
        .iter()
        .flat_map(|page| page.spans.iter().copied())
        .collect();
    let chart = spans
        .iter()
        .find(|span| span.kind == "chart")
        .expect("chart span");
    let following = spans
        .iter()
        .find(|span| span.kind == "section" && span.top >= chart.top)
        .expect("following section span");
    assert!(
        chart.bottom - chart.top >= 150.0,
        "chart must reserve the panel height: {chart:?}"
    );
    assert!(
        following.top + 0.01 >= chart.bottom,
        "following section must start after the chart: {chart:?} {following:?}"
    );
}

#[test]
fn a_chart_moves_to_a_new_page_when_space_is_insufficient() {
    let mut blocks = Vec::new();
    for index in 0..36 {
        blocks.push(Block::Paragraph(format!(
            "Filler paragraph {index} with enough words to occupy a line and push the chart \
             toward the bottom of the page."
        )));
    }
    blocks.push(Block::Chart(one_panel_chart("Equity chart")));
    blocks.push(Block::Section("Provenance".to_owned()));
    let pages = crate::layout::layout(&doc_with_blocks(blocks)).expect("layout");
    let chart_page = pages
        .iter()
        .position(|page| page.spans.iter().any(|span| span.kind == "chart"))
        .expect("chart page");
    let chart = pages[chart_page]
        .spans
        .iter()
        .find(|span| span.kind == "chart")
        .expect("chart span");
    assert_eq!(chart_page, 1, "the chart must move to the next page");
    assert!((chart.top - crate::layout::CONTENT_TOP).abs() < 0.01);
    assert!(
        pages[chart_page]
            .spans
            .iter()
            .any(|span| span.kind == "section" && span.top >= chart.bottom - 0.01)
    );
}

#[test]
fn a_section_heading_stays_with_its_following_chart() {
    let mut blocks = Vec::new();
    for index in 0..12 {
        blocks.push(Block::Paragraph(format!(
            "Filler paragraph {index} starts a page section and occupies a line of the layout."
        )));
    }
    blocks.push(Block::Section("Equity and drawdown".to_owned()));
    blocks.push(Block::Chart(one_panel_chart("Equity chart")));
    let pages = crate::layout::layout(&doc_with_blocks(blocks)).expect("layout");
    for page in &pages {
        let section = page
            .spans
            .iter()
            .find(|span| span.kind == "section")
            .copied();
        if let Some(section) = section {
            let chart = page
                .spans
                .iter()
                .find(|span| span.kind == "chart")
                .copied()
                .expect("the section heading must share a page with the chart");
            assert!((section.bottom - chart.top).abs() < 0.01);
        }
    }
}

#[test]
fn a_table_repeats_its_header_on_every_page() {
    let rows = (0..70)
        .map(|index| {
            vec![
                format!("metric_{index}"),
                format!("{}", index * 3),
                "published value".to_owned(),
            ]
        })
        .collect();
    let pages = crate::layout::layout(&doc_with_blocks(vec![Block::Table(Table {
        title: Some("Metrics".to_owned()),
        columns: vec!["Metric".to_owned(), "Value".to_owned(), "Note".to_owned()],
        rows,
        align_right: vec![false, true, false],
        widths: vec![0.35, 0.2, 0.45],
    })]))
    .expect("layout");
    let table_pages: Vec<_> = pages
        .iter()
        .filter(|page| page.spans.iter().any(|span| span.kind == "table"))
        .collect();
    assert!(table_pages.len() > 1, "the table must span pages");
    for page in table_pages {
        let texts: Vec<_> = page
            .ops
            .iter()
            .filter_map(|op| match op {
                crate::layout::DrawOp::Text { text, .. } => Some(text.as_str()),
                _ => None,
            })
            .collect();
        let header = texts
            .iter()
            .position(|text| *text == "Metric")
            .expect("table header on every table page");
        assert!(
            texts
                .iter()
                .skip(header + 1)
                .any(|text| text.starts_with("metric_")),
            "header must be followed by at least one row on this page"
        );
    }
}

#[test]
fn chart_legends_wrap_and_increase_reserved_height() {
    let panel = ChartPanel {
        title: "Many series".to_owned(),
        unit: Unit::Number,
        series: (0..8)
            .map(|index| ChartSeries {
                label: format!("A long published series label number {index}"),
                values: vec![Some(1.0), Some(2.0)],
                tone: ChartTone::Ink,
                dashed: false,
            })
            .collect(),
        levels: Vec::new(),
        marks: Vec::new(),
    };
    let pages = crate::layout::layout(&doc_with_blocks(vec![Block::Chart(ChartBlock {
        title: "Many series".to_owned(),
        note: None,
        chart: Some(Chart {
            panels: vec![panel],
        }),
        unavailable: None,
    })]))
    .expect("layout");
    let chart = pages[0]
        .spans
        .iter()
        .find(|span| span.kind == "chart")
        .copied()
        .expect("chart span");
    assert!(
        chart.bottom - chart.top > 170.0,
        "wrapped legend rows must reserve more than one base row"
    );
}

#[test]
fn formatters_use_explicit_dashes_for_absent_values() {
    assert_eq!(crate::format::optional_percent(None), "—");
    assert_eq!(crate::format::optional_number(None), "—");
    assert_eq!(crate::format::optional_currency(None), "—");
    assert_eq!(crate::format::currency(1234567.891), "1,234,567.89");
}
