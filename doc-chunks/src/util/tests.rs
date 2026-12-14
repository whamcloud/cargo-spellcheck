use super::*;
macro_rules! lcc {
    ($line:literal, $column:literal, $c:literal) => {
        (
            LineColumn {
                line: $line,
                column: $column,
            },
            $c,
        )
    };
}
#[test]
fn iter_chars() {
    const S: &str = r#"
abc
d
"#;
    const S2: &str = r#"c
d"#;
    const EXPECT: &[(LineColumn, char)] = &[
        lcc!(1, 0, '\n'),
        lcc!(2, 0, 'a'),
        lcc!(2, 1, 'b'),
        lcc!(2, 2, 'c'),
        lcc!(2, 3, '\n'),
        lcc!(3, 0, 'd'),
        lcc!(3, 1, '\n'),
    ];

    iter_with_line_column(S).zip(EXPECT.iter()).for_each(
        |((c, _byte_offset, _idx, lc), (expected_lc, expected_c))| {
            assert_eq!(lc, expected_lc.clone());
            assert_eq!(c, expected_c.clone());
        },
    );

    const SPAN: Span = Span {
        start: LineColumn { line: 2, column: 2 },
        end: LineColumn { line: 3, column: 0 },
    };

    assert_eq!(
        load_span_from(&mut S.as_bytes(), SPAN).expect("Must succeed"),
        S2.to_owned()
    );
}

#[test]
fn iter_span_doc_0_trivial() {
    const SOURCE: &str = r##"#[doc=r#"Zebra
Schlupfwespe,
Grünfink"#]"##;
    const S2: &str = r#"Zebra
Schlupfwespe,
Grünfink"#;

    const SPAN: Span = Span {
        start: LineColumn { line: 1, column: 9 }, // prefix is #[doc=r#"
        end: LineColumn { line: 3, column: 7 },   // suffix is pointeless
    };

    assert_eq!(
        load_span_from(&mut SOURCE.as_bytes(), SPAN).expect("Must succeed"),
        S2.to_owned()
    );
}

#[test]
fn iter_span_doc_1_trailing_newline() {
    const SOURCE: &str = r##"#[doc=r#"Zebra
Schlupfwespe,
"#]"##;
    const S2: &str = r#"Zebra
Schlupfwespe,
"#;

    const SPAN: Span = Span {
        start: LineColumn { line: 1, column: 9 }, // prefix is #[doc=r#"
        end: LineColumn {
            line: 2,
            column: 13,
        }, // suffix is pointeless
    };

    assert_eq!(
        load_span_from(&mut SOURCE.as_bytes(), SPAN).expect("Must succeed"),
        S2.to_owned()
    );
}

#[test]
fn sub_a() {
    const A: &str = "a🐲o🌡i🡴f🕧aodnferntkng";
    const A_EXPECTED: &str = "a🐲o";

    assert_eq!(sub_char_range(A, 0..3), A_EXPECTED);
    assert_eq!(sub_char_range(A, ..3), A_EXPECTED);
    assert_eq!(sub_chars(A, 0..3), A_EXPECTED.to_owned());
}

#[test]
fn sub_b() {
    const B: &str = "fff🦦🡴🕧";
    const B_EXPECTED: &str = "🦦🡴🕧";

    assert_eq!(sub_char_range(B, 3..=5), B_EXPECTED);
    assert_eq!(sub_char_range(B, 3..), B_EXPECTED);
}

#[test]
fn sub_c() {
    const B: &str = "fff🦦🡴🕧";
    const B_EXPECTED: &str = "";

    assert_eq!(sub_char_range(B, 10..), B_EXPECTED);
    assert_eq!(sub_char_range(B, 15..16), B_EXPECTED);
}

#[test]
fn range_bytes_to_chars() {
    // 4 3 4
    assert_eq!(byte_range_to_char_range("🕱™🐡", 4..7), Some(1..2));
    // 4 1 1 3 4
    assert_eq!(byte_range_to_char_range("🕱12™🐡", 6..13), Some(3..5));
    assert_eq!(byte_range_to_char_range("🕱12™🐡", 0..0), Some(0..0));
    assert_eq!(byte_range_to_char_range("🕱12™🐡", 25..26), None);
}

#[test]
fn range_bytes_to_chars_many() {
    // 4 3 4
    assert_eq!(
        byte_range_to_char_range_many("🕱™🐡", &[4..7, 7..11]),
        vec![1..2, 2..3]
    );
    assert_eq!(
        byte_range_to_char_range_many("🕱™🐡", &[0..0, 4..11]),
        vec![0..0, 1..3]
    );
}

/// The char-walk extraction `load_span_from` used before `SourceIndex`.
fn load_span_reference(s: &str, span: Span) -> String {
    iter_with_line_column(s)
        .skip_while(|(_c, _byte_offset, _idx, cursor)| {
            cursor.line < span.start.line
                || (cursor.line == span.start.line && cursor.column < span.start.column)
        })
        .take_while(|(_c, _byte_offset, _idx, cursor)| {
            cursor.line < span.end.line
                || (cursor.line == span.end.line && cursor.column <= span.end.column)
        })
        .map(|(c, _byte_offset, _idx, _cursor)| c)
        .collect()
}

const SOURCE_INDEX_SAMPLES: &[&str] = &[
    "",
    "a",
    "abc\n",
    "abc\ndef",
    "\n\n\n",
    "/// 🕱™🐡 doc\n///\n/// Füße\nfn x() {}\n",
    "line one\r\nline two\r\n\r\nlast",
    "ä\nöü\n\nß🐡x\n",
];

#[test]
fn source_index_matches_reference_extraction() {
    for source in SOURCE_INDEX_SAMPLES {
        let index = SourceIndex::new(source);
        let lines = source.split('\n').count() + 2;
        let max_col = source
            .split('\n')
            .map(|l| l.chars().count())
            .max()
            .unwrap_or(0)
            + 2;
        for start_line in 1..=lines {
            for start_col in 0..=max_col {
                for end_line in start_line..=lines {
                    for end_col in 0..=max_col {
                        if end_line == start_line && end_col < start_col {
                            continue;
                        }
                        let span = Span {
                            start: LineColumn {
                                line: start_line,
                                column: start_col,
                            },
                            end: LineColumn {
                                line: end_line,
                                column: end_col,
                            },
                        };
                        let expected = load_span_reference(source, span);
                        assert_eq!(
                            index.load_span(span).unwrap(),
                            expected,
                            "{span:?} in {source:?}"
                        );
                        assert_eq!(
                            load_span_from(source.as_bytes(), span).unwrap(),
                            expected,
                            "{span:?} in {source:?}"
                        );
                    }
                }
            }
        }
    }
}

#[test]
fn source_index_lines_match_std() {
    for source in SOURCE_INDEX_SAMPLES {
        let index = SourceIndex::new(source);
        let lines = source.split('\n').count() + 2;
        for line in 0..=lines {
            let nth = line.checked_sub(1);
            assert_eq!(
                index.line_inclusive(line),
                nth.and_then(|nth| source.split_inclusive('\n').nth(nth)),
                "line {line} in {source:?}"
            );
            assert_eq!(
                index.line(line),
                nth.and_then(|nth| source.lines().nth(nth)),
                "line {line} in {source:?}"
            );
        }
    }
}

#[test]
fn source_index_rejects_impossible_spans() {
    let index = SourceIndex::new("abc\ndef\n");
    let lc = |line, column| LineColumn { line, column };
    for span in [
        Span {
            start: lc(0, 0),
            end: lc(1, 0),
        },
        Span {
            start: lc(2, 0),
            end: lc(1, 0),
        },
        Span {
            start: lc(1, 2),
            end: lc(1, 1),
        },
    ] {
        assert!(index.load_span(span).is_err(), "{span:?}");
        assert!(
            load_span_from("abc\ndef\n".as_bytes(), span).is_err(),
            "{span:?}"
        );
    }
}
