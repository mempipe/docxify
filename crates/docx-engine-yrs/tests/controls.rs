#[path = "../../docx-engine/tests/common/mod.rs"]
mod common;
use common::*;
use docx_engine::{Command, Document, NodeId, NodeKind, Point};
use docx_engine_yrs::Replica;

/// A rich-text control showing its placeholder, between two paragraphs, as
/// Word writes one: the placeholder's runs take the `PlaceholderText` style,
/// and the control's own run properties are in `w:sdtPr`.
const PLACEHOLDER: &str = r#"<w:p><w:r><w:t>Before</w:t></w:r></w:p><w:sdt><w:sdtPr><w:rPr><w:lang w:val="da-DK"/></w:rPr><w:alias w:val="Product"/><w:id w:val="7"/><w:placeholder><w:docPart w:val="DEFAULTPLACEHOLDER"/></w:placeholder><w:showingPlcHdr/></w:sdtPr><w:sdtContent><w:p><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/><w:lang w:val="da-DK"/></w:rPr><w:t>Click here</w:t></w:r></w:p></w:sdtContent></w:sdt><w:p><w:r><w:t>After</w:t></w:r></w:p>"#;

fn sync(a: &mut Replica, b: &mut Replica) {
    let ua = a.update_since(&b.state_vector()).unwrap();
    let ub = b.update_since(&a.state_vector()).unwrap();
    a.apply_update(&ub).unwrap();
    b.apply_update(&ua).unwrap();
    assert_eq!(a.export().unwrap(), b.export().unwrap());
    assert_valid("merged", &a.export().unwrap());
}

fn control(doc: &Document, alias: &str) -> NodeId {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .find(|id| matches!(&doc.node(*id).unwrap().kind, NodeKind::ContentControl { alias: Some(a), .. } if a == alias))
        .unwrap()
}

/// The control's XML as exported, from `<w:sdt>` to `</w:sdt>`.
fn exported_control(bytes: &[u8]) -> String {
    let xml = part(bytes, "word/document.xml");
    let start = xml.find("<w:sdt>").unwrap();
    let end = xml[start..].find("</w:sdt>").unwrap() + start + 8;
    xml[start..end].to_string()
}

fn inside(doc: &Document, alias: &str) -> NodeId {
    let control = control(doc, alias);
    doc.descendants(control)
        .into_iter()
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Paragraph(_)))
        .unwrap()
}

#[test]
fn typing_replaces_a_shown_placeholder_with_the_controls_own_formatting() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let original = a.export().unwrap();
    let p = inside(a.view().unwrap(), "Product");
    a.apply(&Command::InsertText {
        at: Point::End { end: p },
        text: "Hello".into(),
    })
    .unwrap();
    let out = a.export().unwrap();
    assert_valid("typed", &out);
    let sdt = exported_control(&out);
    assert!(!sdt.contains("Click here"), "{sdt}");
    assert!(!sdt.contains("showingPlcHdr"), "{sdt}");
    assert!(!sdt.contains("PlaceholderText"), "{sdt}");
    assert!(
        sdt.contains(r#"<w:r><w:rPr><w:lang w:val="da-DK"/></w:rPr><w:t xml:space="preserve">Hello</w:t></w:r>"#),
        "{sdt}"
    );
    a.undo().unwrap();
    assert!(
        a.export().unwrap() == original,
        "undo did not restore the placeholder"
    );
}

#[test]
fn first_keystrokes_typed_at_once_are_both_kept() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    for (replica, text) in [(&mut a, "Ada"), (&mut b, "Grace")] {
        let p = inside(replica.view().unwrap(), "Product");
        replica
            .apply(&Command::InsertText {
                at: Point::End { end: p },
                text: text.into(),
            })
            .unwrap();
    }
    sync(&mut a, &mut b);
    let sdt = exported_control(&a.export().unwrap());
    assert!(
        !sdt.contains("Click here") && !sdt.contains("showingPlcHdr"),
        "{sdt}"
    );
    assert!(sdt.contains("Ada") && sdt.contains("Grace"), "{sdt}");
}

#[test]
fn a_fill_and_typing_at_once_are_merged_like_two_edits() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let p = inside(a.view().unwrap(), "Product");
    a.apply(&Command::InsertText {
        at: Point::End { end: p },
        text: "Typed".into(),
    })
    .unwrap();
    sync(&mut a, &mut b);
    let control = control(b.view().unwrap(), "Product");
    b.apply(&Command::FillContentControl {
        control,
        fill: docx_engine::Fill::Text("Filled\nSecond line".into()),
    })
    .unwrap();
    let p = inside(a.view().unwrap(), "Product");
    a.apply(&Command::InsertText {
        at: Point::End { end: p },
        text: " more".into(),
    })
    .unwrap();
    sync(&mut a, &mut b);
    let sdt = exported_control(&a.export().unwrap());
    assert!(
        sdt.contains("Filled") && sdt.contains("Second line") && sdt.contains(" more"),
        "{sdt}"
    );
    assert!(!sdt.contains("Typed"), "{sdt}");
}

/// A four-column table whose second cell in its first row is wrapped in a
/// rich-text control showing its placeholder, as in PowerTools'
/// `CellLevelContentControl.docx`.
const WRAPPED_CELL: &str = r#"<w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/></w:tblPr><w:tblGrid><w:gridCol w:w="2337"/><w:gridCol w:w="2337"/><w:gridCol w:w="2338"/><w:gridCol w:w="2338"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="2337" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>One</w:t></w:r></w:p></w:tc><w:sdt><w:sdtPr><w:rPr><w:lang w:val="da-DK"/></w:rPr><w:alias w:val="Product"/><w:id w:val="-1565562492"/><w:placeholder><w:docPart w:val="CDE7B64C7BB446AE905B622B0A882EB6"/></w:placeholder><w:showingPlcHdr/></w:sdtPr><w:sdtEndPr/><w:sdtContent><w:tc><w:tcPr><w:tcW w:w="2337" w:type="dxa"/></w:tcPr><w:p><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/><w:lang w:val="da-DK"/></w:rPr><w:t>Produktnavn.</w:t></w:r></w:p></w:tc></w:sdtContent></w:sdt><w:tc><w:tcPr><w:tcW w:w="2338" w:type="dxa"/></w:tcPr><w:p/></w:tc><w:tc><w:tcPr><w:tcW w:w="2338" w:type="dxa"/></w:tcPr><w:p/></w:tc></w:tr></w:tbl><w:p/>"#;

#[test]
fn a_cell_wrapped_in_a_control_is_a_cell_people_type_in() {
    let bytes = with_body(WRAPPED_CELL);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let original = a.export().unwrap();
    let doc = a.view().unwrap();
    let control = control(doc, "Product");
    let cell = doc.node(control).unwrap().children[0];
    assert!(matches!(doc.node(cell).unwrap().kind, NodeKind::Cell(_)));
    let inspection = serde_json::to_value(doc.inspect()).unwrap();
    let table = &inspection["stories"][0]["children"][0];
    let row = &table["children"][0];
    let wrapped = &row["children"][1]["children"][0];
    assert_eq!(wrapped["type"], "cell", "{row}");
    let column =
        |cell: &serde_json::Value| table["cells"][cell["id"].as_str().unwrap()]["column"].clone();
    assert_eq!(column(wrapped), 1, "{table}");
    assert_eq!(column(&row["children"][2]), 2, "{table}");

    let p = inside(a.view().unwrap(), "Product");
    a.apply(&Command::InsertText {
        at: Point::End { end: p },
        text: "Hello".into(),
    })
    .unwrap();
    let out = a.export().unwrap();
    assert_valid("typed in a wrapped cell", &out);
    let sdt = exported_control(&out);
    assert!(
        !sdt.contains("Produktnavn") && !sdt.contains("showingPlcHdr"),
        "{sdt}"
    );
    assert!(
        sdt.contains("<w:tc><w:tcPr>") && sdt.contains(">Hello</w:t>"),
        "{sdt}"
    );
    a.undo().unwrap();
    assert!(
        a.export().unwrap() == original,
        "undo did not restore the placeholder"
    );
}

/// A paragraph holding a plain-text control that shows its placeholder, between
/// two runs of text.
const INLINE: &str = r#"<w:p><w:r><w:t xml:space="preserve">Name: </w:t></w:r><w:sdt><w:sdtPr><w:rPr><w:b/></w:rPr><w:alias w:val="Name"/><w:id w:val="9"/><w:placeholder><w:docPart w:val="DefaultPlaceholder_-1854013440"/></w:placeholder><w:showingPlcHdr/><w:text/></w:sdtPr><w:sdtContent><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Type here</w:t></w:r></w:sdtContent></w:sdt><w:r><w:t xml:space="preserve"> today.</w:t></w:r></w:p>"#;

fn paragraph(doc: &Document) -> NodeId {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Paragraph(_)))
        .unwrap()
}

/// The text node inside a control.
fn text_in(doc: &Document, alias: &str) -> NodeId {
    doc.descendants(control(doc, alias))
        .into_iter()
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Text { .. }))
        .unwrap()
}

/// Types at the end of a control's content: after an inline control's
/// text, or at the end of the paragraph a block control holds.
fn type_in(replica: &mut Replica, alias: &str, text: &str) {
    let doc = replica.view().unwrap();
    let control = control(doc, alias);
    let block = doc.node(doc.node(control).unwrap().parent.unwrap());
    let at = match block.unwrap().kind {
        NodeKind::Paragraph(_) => Point::After { after: control },
        _ => Point::End {
            end: inside(doc, alias),
        },
    };
    let text = text.into();
    replica.apply(&Command::InsertText { at, text }).unwrap();
}

fn empty(replica: &mut Replica, alias: &str) {
    let node = text_in(replica.view().unwrap(), alias);
    let (range, text) = (None, String::new());
    replica
        .apply(&Command::ReplaceText { node, range, text })
        .unwrap();
}

#[test]
fn typing_in_an_inline_control_keeps_the_text_in_it() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let original = a.export().unwrap();
    type_in(&mut a, "Name", "Ada");
    let out = a.export().unwrap();
    assert_valid("typed inline", &out);
    let sdt = exported_control(&out);
    assert!(
        !sdt.contains("Type here") && !sdt.contains("showingPlcHdr"),
        "{sdt}"
    );
    assert!(
        sdt.contains(
            r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Ada</w:t></w:r></w:sdtContent>"#
        ),
        "{sdt}"
    );
    // More text typed at the end of the control's text stays in it, while
    // the other replica types after the control.
    let p = paragraph(a.view().unwrap());
    type_in(&mut a, "Name", " Lovelace");
    b.apply(&Command::InsertText {
        at: Point::End { end: p },
        text: " Hi".into(),
    })
    .unwrap();
    sync(&mut a, &mut b);
    let out = a.export().unwrap();
    let sdt = exported_control(&out);
    assert!(sdt.contains("Ada Lovelace"), "{sdt}");
    assert!(part(&out, "word/document.xml").contains("today. Hi"));
    for _ in 0..2 {
        a.undo().unwrap();
    }
    b.undo().unwrap();
    sync(&mut a, &mut b);
    assert!(
        a.export().unwrap() == original,
        "undo did not restore the placeholder"
    );
}

#[test]
fn a_paragraph_does_not_start_inside_inline_or_plain_text_controls() {
    let plain = PLACEHOLDER
        .replace("<w:showingPlcHdr/>", "<w:showingPlcHdr/><w:text/>")
        .replace("Product", "Plain");
    let mut a = Replica::seed(1, &with_body(&format!("{INLINE}{plain}{PLACEHOLDER}"))).unwrap();
    type_in(&mut a, "Name", "Ada");
    type_in(&mut a, "Plain", "Ada");
    let before = a.export().unwrap();
    let doc = a.view().unwrap();
    for at in [
        Point::Text {
            node: text_in(doc, "Name"),
            offset: 1,
        },
        Point::End {
            end: inside(doc, "Plain"),
        },
    ] {
        let refused = a.apply(&Command::SplitParagraph { at });
        assert!(refused.is_err(), "{at:?}");
    }
    assert!(a.export().unwrap() == before);
    // A paragraph starts after the inline control, and in a rich-text
    // control that holds text.
    type_in(&mut a, "Product", "Ada");
    for end in [paragraph, |doc: &Document| inside(doc, "Product")] {
        let end = end(a.view().unwrap());
        a.apply(&Command::SplitParagraph {
            at: Point::End { end },
        })
        .unwrap();
    }
    assert_valid("split", &a.export().unwrap());
}

#[test]
fn a_placeholder_is_not_text_and_shows_again_when_the_control_is_emptied() {
    for (body, alias) in [
        (PLACEHOLDER, "Product"),
        (INLINE, "Name"),
        (WRAPPED_CELL, "Product"),
    ] {
        let bytes = with_body(body);
        let mut a = Replica::seed(1, &bytes).unwrap();
        let original = a.export().unwrap();
        let node = text_in(a.view().unwrap(), alias);
        let (range, text) = (None, String::new());
        let refused = a.apply(&Command::ReplaceText { node, range, text });
        assert!(refused.is_err(), "{alias}: {refused:?}");

        type_in(&mut a, alias, "Ada");
        assert!(!exported_control(&a.export().unwrap()).contains("showingPlcHdr"));
        empty(&mut a, alias);
        assert!(
            a.export().unwrap() == original,
            "{alias}: the emptied control is not as the file had it"
        );
    }
}

#[test]
fn a_placeholder_returns_when_the_break_between_empty_paragraphs_is_deleted() {
    for body in [PLACEHOLDER, WRAPPED_CELL] {
        let mut a = Replica::seed(1, &with_body(body)).unwrap();
        let original = a.export().unwrap();
        type_in(&mut a, "Product", "First");
        let p = inside(a.view().unwrap(), "Product");
        a.apply(&Command::SplitParagraph {
            at: Point::End { end: p },
        })
        .unwrap();
        empty(&mut a, "Product");

        let doc = a.view().unwrap();
        let id = control(doc, "Product");
        assert_eq!(doc.text(id).as_deref(), Some("\n"));
        let sdt = exported_control(&a.export().unwrap());
        assert!(
            !sdt.contains("PlaceholderText") && !sdt.contains("showingPlcHdr"),
            "{sdt}"
        );

        let doc = a.view().unwrap();
        let second = doc
            .node(doc.node(p).unwrap().parent.unwrap())
            .unwrap()
            .children[1];
        a.apply(&Command::ReplaceRange {
            from: Point::Start { start: p },
            to: Point::End { end: second },
            text: String::new(),
            track: None,
        })
        .unwrap();
        assert!(a.export().unwrap() == original);
        assert!(
            a.view().unwrap().export().unwrap() == original,
            "cached view lost the placeholder"
        );
        for _ in 0..4 {
            a.undo().unwrap();
        }
        assert!(a.export().unwrap() == original);
    }
}

#[test]
fn a_remote_split_redraws_the_placeholder_after_a_concurrent_deletion() {
    for body in [PLACEHOLDER, WRAPPED_CELL] {
        let bytes = with_body(body);
        let mut a = Replica::seed(1, &bytes).unwrap();
        type_in(&mut a, "Product", "one");
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        let p = inside(a.view().unwrap(), "Product");
        a.apply(&Command::SplitParagraph {
            at: Point::End { end: p },
        })
        .unwrap();
        empty(&mut b, "Product");
        sync(&mut a, &mut b);
        for replica in [&mut a, &mut b] {
            let fresh = replica.export().unwrap();
            assert!(!exported_control(&fresh).contains("PlaceholderText"));
            assert!(
                replica.view().unwrap().export().unwrap() == fresh,
                "cached view kept the placeholder"
            );
        }
    }
}

#[test]
fn enter_and_multiline_paste_replace_an_empty_rich_text_controls_placeholder() {
    for body in [PLACEHOLDER, WRAPPED_CELL] {
        let bytes = with_body(body);
        let mut a = Replica::seed(1, &bytes).unwrap();
        let at = Point::End {
            end: inside(a.view().unwrap(), "Product"),
        };
        for (command, expected) in [
            (Command::SplitParagraph { at }, "\n"),
            (
                Command::ReplaceRange {
                    from: at,
                    to: at,
                    text: "one\ntwo".into(),
                    track: None,
                },
                "one\ntwo",
            ),
        ] {
            a.apply(&command).unwrap();
            let doc = a.view().unwrap();
            assert_eq!(doc.text(control(doc, "Product")).as_deref(), Some(expected));
            let cached = doc.export().unwrap();
            let out = a.export().unwrap();
            assert!(cached == out);
            let xml = exported_control(&out);
            assert!(
                !xml.contains("showingPlcHdr") && !xml.contains("PlaceholderText"),
                "{xml}"
            );
            for line in expected.lines().filter(|line| !line.is_empty()) {
                let formatted = format!(
                    r#"<w:lang w:val="da-DK"/></w:rPr><w:t xml:space="preserve">{line}</w:t>"#
                );
                assert!(xml.contains(&formatted), "{xml}");
            }
            a.undo().unwrap();
            assert!(a.export().unwrap() == bytes);
        }
    }
}

#[test]
fn a_placeholder_never_mixes_with_what_people_type_at_once() {
    for (body, alias) in [(PLACEHOLDER, "Product"), (INLINE, "Name")] {
        let bytes = with_body(body);
        let mut a = Replica::seed(1, &bytes).unwrap();
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        let original = a.export().unwrap();
        type_in(&mut a, alias, "Ada");
        sync(&mut a, &mut b);

        // One empties the control while the other types in it.
        empty(&mut a, alias);
        type_in(&mut b, alias, " Lovelace");
        sync(&mut a, &mut b);
        let sdt = exported_control(&a.export().unwrap());
        let placeholder = ["Click here", "Type here", "showingPlcHdr", "Ada"];
        assert!(
            sdt.contains(r#"<w:t xml:space="preserve"> Lovelace</w:t>"#),
            "{sdt}"
        );
        assert!(placeholder.iter().all(|text| !sdt.contains(text)), "{sdt}");

        // Both empty it.
        empty(&mut a, alias);
        empty(&mut b, alias);
        sync(&mut a, &mut b);
        assert!(a.export().unwrap() == original, "{alias}");

        // Each undoes a fill the other replaced. What is left is text.
        let fill = |replica: &mut Replica, text: &str| {
            let control = control(replica.view().unwrap(), alias);
            let fill = docx_engine::Fill::Text(text.into());
            replica
                .apply(&Command::FillContentControl { control, fill })
                .unwrap();
        };
        fill(&mut a, "Ada");
        fill(&mut a, "Grace");
        sync(&mut a, &mut b);
        fill(&mut b, "Concurrent");
        sync(&mut a, &mut b);
        b.undo().unwrap();
        a.undo().unwrap();
        a.undo().unwrap();
        sync(&mut a, &mut b);
        let sdt = exported_control(&a.export().unwrap());
        assert!(
            placeholder[..3].iter().all(|text| !sdt.contains(text)),
            "{sdt}"
        );
    }
}

#[test]
fn tracked_typing_in_an_empty_control_records_only_the_insertion() {
    for (body, alias) in [(PLACEHOLDER, "Product"), (INLINE, "Name")] {
        let mut a = Replica::seed(1, &with_body(body)).unwrap();
        let doc = a.view().unwrap();
        let at = match alias {
            "Name" => Point::After {
                after: control(doc, alias),
            },
            _ => Point::End {
                end: inside(doc, alias),
            },
        };
        a.apply(&Command::ReplaceRange {
            from: at,
            to: at,
            text: "Ada".into(),
            track: Some(docx_engine::Track {
                author: "Ada".into(),
                date: "2026-01-01T00:00:00Z".into(),
            }),
        })
        .unwrap();
        let out = a.export().unwrap();
        assert_valid("tracked", &out);
        let sdt = exported_control(&out);
        assert!(sdt.contains("<w:ins ") && !sdt.contains("<w:del "), "{sdt}");
        assert!(!sdt.contains("showingPlcHdr"), "{sdt}");
    }
}

#[test]
fn deleting_an_inline_control_that_shows_its_placeholder_removes_it() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    let original = a.export().unwrap();
    let name = control(a.view().unwrap(), "Name");
    a.apply(&Command::ReplaceRange {
        from: Point::Before { before: name },
        to: Point::After { after: name },
        text: String::new(),
        track: None,
    })
    .unwrap();
    let out = a.export().unwrap();
    assert_valid("removed", &out);
    assert!(!part(&out, "word/document.xml").contains("<w:sdt>"));
    a.undo().unwrap();
    assert!(a.export().unwrap() == original);
}

#[test]
fn typing_in_a_wrapped_cell_redraws_its_paragraph_alone() {
    let mut a = Replica::seed(1, &with_body(WRAPPED_CELL)).unwrap();
    a.take_redraw().unwrap();
    for text in ["Hello", " world"] {
        type_in(&mut a, "Product", text);
        let redraw = a.take_redraw().unwrap();
        assert!(
            matches!(&redraw, docx_engine_yrs::Redraw::Splices(splices) if splices.len() == 1),
            "{redraw:?}"
        );
    }
}
