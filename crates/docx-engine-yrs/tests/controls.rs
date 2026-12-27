#[path = "../../docx-engine/tests/common/mod.rs"]
mod common;
use common::*;
use docx_engine::{Command, Document, NodeId, NodeKind, Point};
use docx_engine_yrs::{Redraw, Replica};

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
        NodeKind::Paragraph(_) => Point::End { end: control },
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
fn a_range_deletion_between_empty_paragraphs_restores_the_placeholder() {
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
            "Name" => Point::End {
                end: control(doc, alias),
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

fn fill_text(a: &mut Replica, id: NodeId, text: &str) {
    a.apply(&Command::FillContentControl {
        control: id,
        fill: docx_engine::Fill::Text(text.into()),
    })
    .unwrap();
}

#[test]
fn a_fill_replaces_text_typed_at_both_edges_of_a_placeholder_and_keeps_it_for_later() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let id = control(a.view().unwrap(), "Name");
    for (writer, at, text) in [
        (&mut a, Point::Start { start: id }, "Left"),
        (&mut b, Point::End { end: id }, "Right"),
    ] {
        writer
            .apply(&Command::InsertText {
                at,
                text: text.into(),
            })
            .unwrap();
    }
    sync(&mut a, &mut b);
    fill_text(&mut a, id, "New");
    let doc = a.view().unwrap();
    assert_eq!(
        doc.text(paragraph(doc)).as_deref(),
        Some("Name: New today.")
    );
    empty(&mut a, "Name");
    sync(&mut a, &mut b);
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn filling_an_empty_source_run_keeps_the_inline_control() {
    let body = INLINE.replace("<w:showingPlcHdr/>", "").replace(
        r#"<w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Type here</w:t></w:r>"#,
        "<w:r><w:rPr><w:i/></w:rPr></w:r>",
    );
    let mut a = Replica::seed(1, &with_body(&body)).unwrap();
    let id = control(a.view().unwrap(), "Name");
    fill_text(&mut a, id, "New");
    let xml = exported_control(&a.export().unwrap());
    assert!(xml.contains("New") && xml.contains("<w:i/>"), "{xml}");
}

#[test]
fn typing_at_an_empty_formatted_inline_control_goes_in_it_as_a_fill_does() {
    let body = INLINE.replace("<w:showingPlcHdr/>", "").replace(
        r#"<w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Type here</w:t></w:r>"#,
        "<w:r><w:rPr><w:i/></w:rPr></w:r>",
    );
    for before in [false, true] {
        let mut a = Replica::seed(1, &with_body(&body)).unwrap();
        let id = control(a.view().unwrap(), "Name");
        let at = match before {
            true => Point::Start { start: id },
            false => Point::End { end: id },
        };
        let text = "Ada".into();
        a.apply(&Command::InsertText { at, text }).unwrap();
        let out = a.export().unwrap();
        assert_valid("typed in an empty control", &out);
        let xml = exported_control(&out);
        assert!(
            xml.contains(r#"<w:rPr><w:i/></w:rPr><w:t xml:space="preserve">Ada</w:t>"#),
            "before {before}: {xml}"
        );
    }
}

#[test]
fn multiline_paste_at_either_edge_keeps_the_controls_value() {
    for offset in [0, 3] {
        let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
        type_in(&mut a, "Name", "Ada");
        let at = Point::Text {
            node: text_in(a.view().unwrap(), "Name"),
            offset,
        };
        a.apply(&Command::ReplaceRange {
            from: at,
            to: at,
            text: "One\nTwo".into(),
            track: None,
        })
        .unwrap();
        let xml = exported_control(&a.export().unwrap());
        assert!(
            xml.contains("Ada") && !xml.contains("One") && !xml.contains("Two"),
            "{xml}"
        );
    }
}

#[test]
fn a_named_edge_of_adjacent_placeholders_targets_that_control() {
    let sdt = INLINE
        .split_once("<w:sdt>")
        .unwrap()
        .1
        .split_once("</w:sdt>")
        .unwrap()
        .0;
    let body = format!(
        "<w:p><w:sdt>{sdt}</w:sdt><w:sdt>{}</w:sdt></w:p>",
        sdt.replace("Name", "Surname")
            .replace(r#"val="9""#, r#"val="10""#)
    );
    let mut a = Replica::seed(1, &with_body(&body)).unwrap();
    let id = control(a.view().unwrap(), "Surname");
    a.apply(&Command::InsertText {
        at: Point::Start { start: id },
        text: "Jones".into(),
    })
    .unwrap();
    let doc = a.view().unwrap();
    let leaf = text_in(doc, "Surname");
    assert_eq!(doc.text(leaf).as_deref(), Some("Jones"));
    a.apply(&Command::InsertText {
        at: Point::Text {
            node: leaf,
            offset: 0,
        },
        text: "A".into(),
    })
    .unwrap();
    let doc = a.view().unwrap();
    assert_eq!(doc.text(paragraph(doc)).as_deref(), Some("Type hereAJones"));
}

#[test]
fn removing_a_control_and_emptying_its_named_range_are_distinct() {
    for range in [false, true] {
        let bytes = with_body(INLINE);
        let mut a = Replica::seed(1, &bytes).unwrap();
        type_in(&mut a, "Name", "Ada");
        let id = control(a.view().unwrap(), "Name");
        let cmd = if range {
            Command::ReplaceRange {
                from: Point::Start { start: id },
                to: Point::End { end: id },
                text: String::new(),
                track: None,
            }
        } else {
            Command::RemoveNode { node: id }
        };
        a.apply(&cmd).unwrap();
        let out = a.export().unwrap();
        if range {
            assert!(out == bytes);
        } else {
            assert!(!part(&out, "word/document.xml").contains("<w:sdt>"));
        }
        a.undo().unwrap();
        assert!(exported_control(&a.export().unwrap()).contains("Ada"));
    }
}

#[test]
fn a_placeholder_with_a_protected_revision_stays_read_only() {
    let body = PLACEHOLDER
        .replace(
            "<w:sdtContent><w:p><w:r>",
            r#"<w:sdtContent><w:p><w:ins w:id="4" w:author="Bob"><w:r>"#,
        )
        .replace(
            "</w:r></w:p></w:sdtContent>",
            "</w:r></w:ins></w:p></w:sdtContent>",
        );
    let bytes = with_body(&body);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let p = inside(a.view().unwrap(), "Product");
    assert!(a
        .apply(&Command::InsertText {
            at: Point::End { end: p },
            text: "New".into()
        })
        .is_err());
    assert!(a.export().unwrap() == bytes);
}

/// A text box that holds a content control locked against deletion.
const LOCKED_BOX: &str = r#"<w:drawing><wp:inline xmlns:wp="http://schemas.openxmlformats.org/drawingml/2006/wordprocessingDrawing" xmlns:a="http://schemas.openxmlformats.org/drawingml/2006/main" xmlns:wps="http://schemas.microsoft.com/office/word/2010/wordprocessingShape" distT="0" distB="0" distL="0" distR="0"><wp:extent cx="914400" cy="457200"/><wp:docPr id="1" name="Box"/><a:graphic><a:graphicData uri="http://schemas.microsoft.com/office/word/2010/wordprocessingShape"><wps:wsp><wps:spPr/><wps:txbx><w:txbxContent><w:sdt><w:sdtPr><w:lock w:val="sdtLocked"/></w:sdtPr><w:sdtContent><w:p><w:r><w:t>Locked</w:t></w:r></w:p></w:sdtContent></w:sdt></w:txbxContent></wps:txbx><wps:bodyPr/></wps:wsp></a:graphicData></a:graphic></wp:inline></w:drawing>"#;

#[test]
fn a_placeholder_that_holds_protected_content_stays_read_only() {
    let body = PLACEHOLDER.replace(
        "<w:t>Click here</w:t>",
        &format!("<w:t>Click here</w:t>{LOCKED_BOX}"),
    );
    let bytes = with_body(&body);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let p = inside(a.view().unwrap(), "Product");
    assert!(a
        .apply(&Command::InsertText {
            at: Point::End { end: p },
            text: "New".into()
        })
        .is_err());
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn a_single_line_plain_text_control_refuses_a_soft_break() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut a, "Name", "Ada");
    let at = Point::Text {
        node: text_in(a.view().unwrap(), "Name"),
        offset: 1,
    };
    assert!(a.apply(&Command::InsertBreak { at, to: None }).is_err());
}

#[test]
fn a_collapsed_comment_cannot_replace_a_block_placeholder() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let at = Point::End {
        end: inside(a.view().unwrap(), "Product"),
    };
    let by = docx_engine::Track {
        author: "Ada".into(),
        date: "2026-01-01T00:00:00Z".into(),
    };
    assert!(a
        .apply(&Command::AddComment {
            from: at,
            to: at,
            text: "note".into(),
            by,
            initials: None,
            id: None
        })
        .is_err());
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn a_multiline_paste_in_an_empty_formatted_run_uses_its_properties() {
    let bytes = with_body(
        "<w:p><w:r><w:t>Before</w:t></w:r><w:r><w:rPr><w:i/></w:rPr><w:t></w:t></w:r></w:p>",
    );
    let mut a = Replica::seed(1, &bytes).unwrap();
    let doc = a.view().unwrap();
    let leaf = doc
        .descendants(paragraph(doc))
        .into_iter()
        .find(|&n| matches!(&doc.node(n).unwrap().kind, NodeKind::Text{text} if text.is_empty()))
        .unwrap();
    let at = Point::Text {
        node: leaf,
        offset: 0,
    };
    a.apply(&Command::ReplaceRange {
        from: at,
        to: at,
        text: "a\nb".into(),
        track: None,
    })
    .unwrap();
    let xml = part(&a.export().unwrap(), "word/document.xml");
    assert_eq!(xml.matches("<w:i/>").count(), 2, "{xml}");
}

#[test]
fn a_deletion_that_reaches_into_an_inline_control_keeps_the_control() {
    let bytes = with_body(INLINE);
    for tracked in [false, true] {
        let mut a = Replica::seed(1, &bytes).unwrap();
        type_in(&mut a, "Name", "Hello");
        let doc = a.view().unwrap();
        let (from, to) = (at(text_node(doc, "Name: "), 2), at(text_in(doc, "Name"), 3));
        let track = tracked.then(|| docx_engine::Track {
            author: "Ada".into(),
            date: "2026-01-01T00:00:00Z".into(),
        });
        let text = String::new();
        a.apply(&Command::ReplaceRange {
            from,
            to,
            text,
            track,
        })
        .unwrap();
        assert_valid("reached into a control", &a.export().unwrap());
        if !tracked {
            empty(&mut a, "Name");
        }
        let sdt = exported_control(&a.export().unwrap());
        assert_eq!(sdt.contains("showingPlcHdr"), !tracked, "{sdt}");
    }
}

#[test]
fn text_typed_before_a_placeholder_is_beside_what_is_typed_after_it() {
    // The control ends its paragraph, so the paragraph's end is beside it.
    let body = INLINE
        .replace("<w:text/>", "")
        .replace(r#"<w:r><w:t xml:space="preserve"> today.</w:t></w:r>"#, "");
    for line_break in [false, true] {
        let mut a = Replica::seed(1, &with_body(&body)).unwrap();
        let at = Point::Start {
            start: control(a.view().unwrap(), "Name"),
        };
        a.apply(&if line_break {
            Command::InsertBreak { at, to: None }
        } else {
            let text = "x".into();
            Command::InsertText { at, text }
        })
        .unwrap();
        let end = control(a.view().unwrap(), "Name");
        a.apply(&Command::InsertText {
            at: Point::End { end },
            text: "z".into(),
        })
        .unwrap();
        let sdt = exported_control(&a.export().unwrap());
        assert!(sdt.contains("z</w:t>"), "{sdt}");
    }
}

#[test]
fn a_multiline_paste_over_a_whole_inline_control_removes_it() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut a, "Name", "Ada");
    let doc = a.view().unwrap();
    let (name, p) = (text_in(doc, "Name"), paragraph(doc));
    let text: String = "one\ntwo".into();
    let inside = Command::ReplaceRange {
        from: at(name, 0),
        to: at(name, 3),
        text: text.clone(),
        track: None,
    };
    assert!(a.apply(&inside).is_err());
    a.apply(&Command::ReplaceRange {
        from: Point::Start { start: p },
        to: Point::End { end: p },
        text,
        track: None,
    })
    .unwrap();
    let out = a.export().unwrap();
    assert_valid("pasted over a control", &out);
    let xml = part(&out, "word/document.xml");
    assert!(
        !xml.contains("<w:sdt>") && xml.contains("one") && xml.contains("two"),
        "{xml}"
    );
}

#[test]
fn a_plain_text_control_refuses_a_picture() {
    let png = entries(&generated("image"))
        .into_iter()
        .find(|(n, _)| n == "word/media/image1.png")
        .unwrap()
        .1;
    for (body, plain) in [
        (INLINE.to_string(), true),
        (INLINE.replace("<w:text/>", ""), false),
    ] {
        for typed in [false, true] {
            let mut a = Replica::seed(1, &with_body(&body)).unwrap();
            if typed {
                type_in(&mut a, "Name", "Ada");
            }
            let before = a.export().unwrap();
            let end = control(a.view().unwrap(), "Name");
            let command = Command::InsertPicture {
                at: Point::End { end },
                to: None,
                media: a.media_name(&png).unwrap(),
                width_emu: 914400,
                height_emu: 457200,
                description: None,
                id: None,
            };
            let result = a.apply_all_with_media(&[command], &[&png]);
            assert_eq!(result.is_err(), plain, "plain {plain}, typed {typed}");
            if plain {
                assert!(a.export().unwrap() == before);
            }
        }
    }
}

#[test]
fn a_text_control_nobody_types_in_takes_a_fill_as_an_assignment() {
    let body = INLINE.replace(
        r#"<w:id w:val="9"/>"#,
        r#"<w:id w:val="9"/><w:lock w:val="sdtLocked"/>"#,
    );
    let bytes = with_body(&body);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let id = control(a.view().unwrap(), "Name");
    fill_text(&mut a, id, "One");
    fill_text(&mut b, id, "Two");
    sync(&mut a, &mut b);
    let sdt = exported_control(&a.export().unwrap());
    assert!(sdt.contains("One") != sdt.contains("Two"), "{sdt}");
}

fn comment(from: Point, to: Point) -> Command {
    Command::AddComment {
        from,
        to,
        text: "Review this".into(),
        by: docx_engine::Track {
            author: "Ada".into(),
            date: "2026-01-01T00:00:00Z".into(),
        },
        initials: None,
        id: Some(0),
    }
}

#[test]
fn filling_an_inline_control_keeps_the_comment_on_its_label() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let label = text_node(a.view().unwrap(), "Name: ");
    a.apply(&comment(at(label, 0), at(label, 6))).unwrap();
    type_in(&mut a, "Name", "Ada");
    let out = a.export().unwrap();
    let reopened = Document::open(&out).unwrap();
    let markers: Vec<_> = reopened
        .descendants(paragraph(&reopened))
        .into_iter()
        .filter_map(|id| match &reopened.node(id)?.kind {
            NodeKind::Marker { element, .. } => Some(element.as_str()),
            _ => None,
        })
        .collect();
    assert_eq!(
        markers,
        [
            "w:commentRangeStart",
            "w:commentRangeEnd",
            "w:commentReference"
        ]
    );
    let xml = part(&out, "word/document.xml");
    assert!(xml.find("w:commentReference").unwrap() < xml.find("<w:sdt>").unwrap());
}

#[test]
fn an_inline_control_with_a_comment_on_its_text_reopens_typed_in() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut a, "Name", "Hello");
    let node = text_in(a.view().unwrap(), "Name");
    a.apply(&comment(at(node, 1), at(node, 4))).unwrap();
    let saved = a.export().unwrap();

    // Text typed beside the commented text and inside it stays where it is typed.
    let mut b = Replica::seed(1, &saved).unwrap();
    for (beside, text) in [("H", "a"), ("ell", "x")] {
        let node = text_node(b.view().unwrap(), beside);
        let text = text.into();
        b.apply(&Command::InsertText {
            at: at(node, 1),
            text,
        })
        .unwrap();
    }
    let out = b.export().unwrap();
    assert_valid("typed beside a comment", &out);
    let sdt = exported_control(&out);
    assert!(sdt.contains(">Ha</w:t>"), "{sdt}");
    let commented = sdt
        .split_once("<w:commentRangeStart")
        .and_then(|(_, rest)| rest.split_once("<w:commentRangeEnd"))
        .map(|(inside, _)| inside);
    assert!(
        commented.is_some_and(|text| text.contains(">exll</w:t>")),
        "{sdt}"
    );
}

#[test]
fn tracked_replacement_over_an_inline_control_preserves_its_anchor() {
    for text in ["", "one\ntwo"] {
        let bytes = with_body(INLINE);
        let mut a = Replica::seed(1, &bytes).unwrap();
        type_in(&mut a, "Name", "Ada");
        let before = a.export().unwrap();
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        let p = paragraph(a.view().unwrap());
        a.apply(&Command::ReplaceRange {
            from: Point::Start { start: p },
            to: Point::End { end: p },
            text: text.into(),
            track: Some(docx_engine::Track {
                author: "Ada".into(),
                date: "2026-01-01T00:00:00Z".into(),
            }),
        })
        .unwrap();
        sync(&mut a, &mut b);
        let sdt = exported_control(&a.export().unwrap());
        assert!(
            sdt.contains("<w:del ") && sdt.contains(">Ada</w:delText>"),
            "{sdt}"
        );
        a.undo().unwrap();
        assert!(a.export().unwrap() == before);
    }
}

#[test]
fn splitting_before_an_inline_controls_text_moves_its_placeholder_with_it() {
    for paste in [false, true] {
        let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
        type_in(&mut a, "Name", "Ada");
        let point = at(text_in(a.view().unwrap(), "Name"), 0);
        let split = if paste {
            Command::ReplaceRange {
                from: point,
                to: point,
                text: "one\ntwo".into(),
                track: None,
            }
        } else {
            Command::SplitParagraph { at: point }
        };
        a.apply(&split).unwrap();
        empty(&mut a, "Name");
        let out = a.export().unwrap();
        let reopened = Document::open(&out).unwrap();
        let id = control(&reopened, "Name");
        assert_ne!(
            reopened.node(id).unwrap().parent,
            Some(paragraph(&reopened))
        );
        assert!(exported_control(&out).contains("showingPlcHdr"));
    }
}

#[test]
fn a_comment_cannot_displace_two_block_placeholders() {
    let (before, control) = PLACEHOLDER.split_once("<w:sdt>").unwrap();
    let (control, after) = control.split_once("</w:sdt>").unwrap();
    let other = control
        .replace("Product", "Order")
        .replace(r#"w:id w:val="7""#, r#"w:id w:val="8""#);
    let bytes = with_body(&format!(
        "{before}<w:sdt>{control}</w:sdt><w:sdt>{other}</w:sdt>{after}"
    ));
    let mut a = Replica::seed(1, &bytes).unwrap();
    let doc = a.view().unwrap();
    let from = Point::Start {
        start: inside(doc, "Product"),
    };
    let to = Point::End {
        end: inside(doc, "Order"),
    };
    assert!(a.apply(&comment(from, to)).is_err());
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn deleting_across_a_populated_inline_control_depends_on_the_two_selection_edges() {
    for (start, i, end, j, expected, placeholder) in [
        ("Ada", 0, " today.", 2, "Name: Type hereoday.", true),
        ("Name: ", 6, " today.", 2, "Name: oday.", false),
        ("Name: ", 4, "Ada", 3, "NameType here today.", true),
        ("Name: ", 4, " today.", 2, "Nameoday.", false),
    ] {
        let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
        type_in(&mut a, "Name", "Ada");
        let before = a.export().unwrap();
        let doc = a.view().unwrap();
        let from = at(text_node(doc, start), i);
        let to = at(text_node(doc, end), j);
        a.apply(&Command::ReplaceRange {
            from,
            to,
            text: String::new(),
            track: None,
        })
        .unwrap();
        let out = a.export().unwrap();
        assert_valid("deleted across a control", &out);
        let reopened = Document::open(&out).unwrap();
        assert_eq!(reopened.text(paragraph(&reopened)).unwrap(), expected);
        let xml = part(&out, "word/document.xml");
        assert_eq!(xml.contains("<w:sdt>"), placeholder);
        assert_eq!(xml.contains("showingPlcHdr"), placeholder);
        a.undo().unwrap();
        assert!(a.export().unwrap() == before);
    }
}

#[test]
fn deleting_the_commented_value_of_a_block_control_restores_its_placeholder() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    type_in(&mut a, "Product", "Hello");
    let node = text_in(a.view().unwrap(), "Product");
    a.apply(&comment(at(node, 0), at(node, 5))).unwrap();
    let commented = a.export().unwrap();
    assert!(exported_control(&commented).contains("commentRangeStart"));
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let node = text_in(a.view().unwrap(), "Product");
    a.apply(&Command::ReplaceRange {
        from: at(node, 0),
        to: at(node, 5),
        text: String::new(),
        track: None,
    })
    .unwrap();
    sync(&mut a, &mut b);
    assert!(
        a.export().unwrap() == bytes,
        "the placeholder and comment parts differ from the original"
    );
    type_in(&mut a, "Product", "Again");
    assert!(!exported_control(&a.export().unwrap()).contains("comment"));
    a.undo().unwrap();
    a.undo().unwrap();
    sync(&mut a, &mut b);
    assert!(a.export().unwrap() == commented);
}

#[test]
fn two_people_deleting_opposite_halves_of_a_commented_value_restore_the_placeholder() {
    let bytes = with_body(PLACEHOLDER);
    let mut a = Replica::seed(1, &bytes).unwrap();
    type_in(&mut a, "Product", "Hello");
    let node = text_in(a.view().unwrap(), "Product");
    a.apply(&comment(at(node, 0), at(node, 5))).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    for (replica, from, to) in [(&mut a, 0, 2), (&mut b, 2, 5)] {
        let node = text_in(replica.view().unwrap(), "Product");
        replica
            .apply(&Command::ReplaceRange {
                from: at(node, from),
                to: at(node, to),
                text: String::new(),
                track: None,
            })
            .unwrap();
        assert!(exported_control(&replica.export().unwrap()).contains("commentRangeStart"));
    }
    sync(&mut a, &mut b);
    assert!(a.export().unwrap() == bytes);
    let doc = b.view().unwrap();
    assert_eq!(doc.text(inside(doc, "Product")).unwrap(), "Click here");
    a.undo().unwrap();
    sync(&mut a, &mut b);
    let restored = exported_control(&a.export().unwrap());
    assert!(restored.contains("commentRangeStart") && restored.contains(">He</w:t>"));
}

/// A rich-text control around a table of one cell.
const AROUND_TABLE: &str = r#"<w:sdt><w:sdtPr><w:alias w:val="Box"/><w:id w:val="5"/></w:sdtPr><w:sdtContent><w:tbl><w:tblPr><w:tblW w:w="0" w:type="auto"/></w:tblPr><w:tblGrid><w:gridCol w:w="4000"/></w:tblGrid><w:tr><w:tc><w:tcPr><w:tcW w:w="4000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>One</w:t></w:r></w:p></w:tc></w:tr></w:tbl></w:sdtContent></w:sdt><w:p/>"#;

#[test]
fn a_comment_on_control_text_goes_with_its_text_in_a_row_of_the_file_and_in_a_new_one() {
    for inserted in [false, true] {
        let mut a = Replica::seed(1, &with_body(AROUND_TABLE)).unwrap();
        let text = if inserted {
            let doc = a.view().unwrap();
            let row = doc
                .descendants(control(doc, "Box"))
                .into_iter()
                .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Row(_)))
                .unwrap();
            a.apply(&Command::InsertRow {
                row,
                below: true,
                like: None,
            })
            .unwrap();
            let doc = a.view().unwrap();
            let end = (doc.descendants(control(doc, "Box")).into_iter())
                .rfind(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Paragraph(_)))
                .unwrap();
            a.apply(&Command::InsertText {
                at: Point::End { end },
                text: "Two".into(),
            })
            .unwrap();
            "Two"
        } else {
            "One"
        };
        let node = text_node(a.view().unwrap(), text);
        a.apply(&comment(at(node, 0), at(node, 3))).unwrap();
        a.apply(&Command::ReplyToComment {
            comment: "0".into(),
            text: "Agreed".into(),
            by: docx_engine::Track {
                author: "Bob".into(),
                date: "2026-01-02T00:00:00Z".into(),
            },
            initials: None,
            id: None,
        })
        .unwrap();
        let commented = a.export().unwrap();
        assert!(part(&commented, "word/document.xml").contains("commentRangeStart"));
        let node = text_node(a.view().unwrap(), text);
        a.apply(&Command::ReplaceRange {
            from: at(node, 0),
            to: at(node, 3),
            text: String::new(),
            track: None,
        })
        .unwrap();
        let out = a.export().unwrap();
        assert_valid("emptied a commented cell", &out);
        assert!(
            !part(&out, "word/document.xml").contains("comment"),
            "inserted row: {inserted}"
        );
        a.undo().unwrap();
        assert!(a.export().unwrap() == commented, "inserted row: {inserted}");
    }
}

#[test]
fn clearing_and_retyping_a_saved_inline_value_keeps_its_control() {
    for kind in ["<w:text/>", "<w:richText/>"] {
        let source = INLINE.replace("<w:text/>", &format!(r#"<w:tag w:val="name"/>{kind}"#));
        let mut a = Replica::seed(1, &with_body(&source)).unwrap();
        type_in(&mut a, "Name", "Ada");
        let saved = a.export().unwrap();
        let mut b = Replica::seed(2, &saved).unwrap();
        empty(&mut b, "Name");
        let cleared = b.export().unwrap();
        let xml = exported_control(&cleared);
        assert!(xml.contains(r#"<w:tag w:val="name"/>"#) && xml.contains(r#"<w:id w:val="9"/>"#));
        assert!(!xml.contains("Ada") && !xml.contains("showingPlcHdr"));
        let mut reopened = Replica::seed(3, &cleared).unwrap();
        for r in [&mut b, &mut reopened] {
            type_in(r, "Name", "Bob");
            assert_valid("retyped saved control", &r.export().unwrap());
            assert!(exported_control(&r.export().unwrap()).contains(">Bob</w:t>"));
            r.undo().unwrap();
            let id = control(r.view().unwrap(), "Name");
            r.apply(&Command::RemoveNode { node: id }).unwrap();
            assert!(!part(&r.export().unwrap(), "word/document.xml").contains("<w:sdt>"));
        }
    }
}

#[test]
fn replacing_at_a_named_labels_end_leaves_the_adjacent_prompt_alone() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    let node = text_node(a.view().unwrap(), "Name: ");
    a.apply(&Command::ReplaceText {
        node,
        range: Some(docx_engine::TextRange { start: 6, end: 6 }),
        text: "X".into(),
    })
    .unwrap();
    let out = a.export().unwrap();
    assert!(part(&out, "word/document.xml").contains("Name: X</w:t>"));
    assert!(exported_control(&out).contains("showingPlcHdr"));
}

#[test]
fn a_named_control_edge_keeps_its_owner_after_reopening_a_comment() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut a, "Name", "Hello");
    let node = text_in(a.view().unwrap(), "Name");
    a.apply(&comment(at(node, 0), at(node, 5))).unwrap();
    let mut b = Replica::seed(2, &a.export().unwrap()).unwrap();
    let id = control(b.view().unwrap(), "Name");
    b.apply(&Command::InsertText {
        at: Point::Start { start: id },
        text: "X".into(),
    })
    .unwrap();
    let control = exported_control(&b.export().unwrap());
    assert!(
        control
            .find(">X</w:t>")
            .is_some_and(|x| x < control.find("commentRangeStart").unwrap()),
        "{control}"
    );
    let before = b.export().unwrap();
    assert!(b
        .apply(&Command::FillContentControl {
            control: id,
            fill: docx_engine::Fill::Text("New".into())
        })
        .is_err());
    assert_eq!(before, b.export().unwrap());
}

#[test]
fn a_text_fill_can_replace_a_value_with_a_session_comment() {
    let mut a = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut a, "Name", "Hello");
    let node = text_in(a.view().unwrap(), "Name");
    a.apply(&comment(at(node, 0), at(node, 5))).unwrap();
    let before = a.export().unwrap();
    let id = control(a.view().unwrap(), "Name");
    fill_text(&mut a, id, "New");
    assert!(exported_control(&a.export().unwrap()).contains("New"));
    a.undo().unwrap();
    assert_eq!(before, a.export().unwrap());
}

#[test]
fn a_self_closing_inline_control_reopens_with_the_new_value_inside_its_content() {
    let bytes = with_body(
        r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:text/></w:sdtPr><w:sdtEndPr/><w:sdtContent/></w:sdt></w:p>"#,
    );
    let mut r = Replica::seed(1, &bytes).unwrap();
    type_in(&mut r, "Name", "Bob");
    let out = r.export().unwrap();
    let reopened = Document::open(&out).unwrap();
    assert_eq!(
        reopened.text(text_in(&reopened, "Name")).unwrap(),
        "Bob",
        "{}",
        exported_control(&out)
    );
}

#[test]
fn concurrent_deletions_keep_a_prefilled_control_available_to_both_people() {
    let mut template = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut template, "Name", "Ada");
    let bytes = template.export().unwrap();
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    for (replica, start, end) in [(&mut a, 0, 2), (&mut b, 2, 3)] {
        let node = text_in(replica.view().unwrap(), "Name");
        replica
            .apply(&Command::ReplaceRange {
                from: at(node, start),
                to: at(node, end),
                text: String::new(),
                track: None,
            })
            .unwrap();
    }
    sync(&mut a, &mut b);
    let cleared = a.export().unwrap();
    assert!(!exported_control(&cleared).contains("Ada"));
    for (replica, text) in [(&mut a, "B"), (&mut b, "ob")] {
        type_in(replica, "Name", text);
    }
    sync(&mut a, &mut b);
    let xml = exported_control(&a.export().unwrap());
    assert!(xml.contains("B") && xml.contains("ob"), "{xml}");
    a.undo().unwrap();
    sync(&mut a, &mut b);
    let doc = a.view().unwrap();
    assert_eq!(doc.text(text_in(doc, "Name")).unwrap(), "ob");
}

#[test]
fn a_cleared_commented_control_reopens_editable_with_its_own_formatting() {
    let mut r = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut r, "Name", "Ada");
    let value = text_in(r.view().unwrap(), "Name");
    r.apply(&comment(at(value, 0), at(value, 3))).unwrap();
    let mut saved = Replica::seed(2, &r.export().unwrap()).unwrap();
    empty(&mut saved, "Name");
    let bytes = saved.export().unwrap();
    let mut reopened = Replica::seed(3, &bytes).unwrap();
    type_in(&mut reopened, "Name", "Bob");
    let out = reopened.export().unwrap();
    let control = exported_control(&out);
    assert!(
        control.contains("<w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">Bob</w:t>"),
        "{control}"
    );
    let xml = part(&out, "word/document.xml");
    for marker in ["commentRangeStart", "commentRangeEnd", "commentReference"] {
        assert_eq!(xml.matches(marker).count(), 1, "{xml}");
    }
    assert_valid("retyped commented control", &out);
    reopened.undo().unwrap();
    assert_eq!(reopened.export().unwrap(), bytes);
}

#[test]
fn removing_an_inline_control_concurrently_with_typing_keeps_the_text_outside_it() {
    for remove_node in [true, false] {
        let bytes = with_body(
            &INLINE
                .replace("<w:showingPlcHdr/>", "")
                .replace("Type here", "Ada"),
        );
        let mut a = Replica::seed(1, &bytes).unwrap();
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        let doc = a.view().unwrap();
        let remove = if remove_node {
            Command::RemoveNode {
                node: control(doc, "Name"),
            }
        } else {
            Command::ReplaceRange {
                from: at(text_node(doc, "Name: "), 5),
                to: at(text_node(doc, " today."), 1),
                text: String::new(),
                track: None,
            }
        };
        a.apply(&remove).unwrap();
        type_in(&mut b, "Name", "X");
        sync(&mut a, &mut b);
        let out = a.export().unwrap();
        let xml = part(&out, "word/document.xml");
        assert!(
            xml.contains(">X</w:t>") && !xml.contains("<w:sdt>"),
            "{xml}"
        );
        assert_eq!(
            Replica::join(3, &bytes, &a.save())
                .unwrap()
                .export()
                .unwrap(),
            out
        );
        let survivor = text_node(b.view().unwrap(), "X");
        b.apply(&Command::InsertBreak {
            at: at(survivor, 1),
            to: None,
        })
        .unwrap();
        assert!(part(&b.export().unwrap(), "word/document.xml").contains("<w:br"));
        b.undo().unwrap();
        a.undo().unwrap();
        sync(&mut a, &mut b);
        let doc = b.view().unwrap();
        assert_eq!(
            doc.text(paragraph(doc)).as_deref(),
            Some("Name: AdaX today.")
        );
        assert!(exported_control(&b.export().unwrap()).contains("AdaX"));
    }
}

#[test]
fn splitting_before_an_empty_control_moves_it_to_the_next_paragraph() {
    let bytes = with_body(
        r#"<w:p><w:r><w:t>Label</w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:text/></w:sdtPr><w:sdtContent/></w:sdt></w:p>"#,
    );
    let mut r = Replica::seed(1, &bytes).unwrap();
    let id = control(r.view().unwrap(), "Name");
    r.apply(&Command::SplitParagraph {
        at: Point::Before { before: id },
    })
    .unwrap();
    let doc = r.view().unwrap();
    assert_ne!(doc.node(id).unwrap().parent, Some(paragraph(doc)));
    r.undo().unwrap();
    assert_eq!(r.export().unwrap(), bytes);
}

#[test]
fn deleting_an_empty_formatted_inline_control_removes_the_control_in_one_edit() {
    let bytes = with_body(
        r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:text/></w:sdtPr><w:sdtContent><w:r><w:rPr><w:i/></w:rPr></w:r></w:sdtContent></w:sdt></w:p>"#,
    );
    let mut r = Replica::seed(1, &bytes).unwrap();
    let id = control(r.view().unwrap(), "Name");
    r.apply(&Command::ReplaceRange {
        from: Point::Before { before: id },
        to: Point::After { after: id },
        text: String::new(),
        track: None,
    })
    .unwrap();
    assert!(!part(&r.export().unwrap(), "word/document.xml").contains("<w:sdt>"));
    r.undo().unwrap();
    assert_eq!(r.export().unwrap(), bytes);
}

#[test]
fn text_at_a_saved_comment_reference_uses_the_controls_formatting() {
    let mut r = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut r, "Name", "Ada");
    let value = text_in(r.view().unwrap(), "Name");
    r.apply(&comment(at(value, 0), at(value, 1))).unwrap();
    let mut saved = Replica::seed(2, &r.export().unwrap()).unwrap();
    for value in ["A", "da"] {
        let node = text_node(saved.view().unwrap(), value);
        saved
            .apply(&Command::ReplaceText {
                node,
                range: None,
                text: String::new(),
            })
            .unwrap();
    }
    type_in(&mut saved, "Name", "Bob");
    let xml = exported_control(&saved.export().unwrap());
    assert!(
        xml.contains("<w:rPr><w:b/></w:rPr><w:t xml:space=\"preserve\">Bob</w:t>"),
        "{xml}"
    );
}

#[test]
fn an_empty_inline_control_has_an_inside_and_two_outside_positions() {
    for (edge, expected) in [
        ("before", false),
        ("start", true),
        ("end", true),
        ("after", false),
    ] {
        let mut r = Replica::seed(1, &with_body(INLINE)).unwrap();
        let id = control(r.view().unwrap(), "Name");
        let at: Point = serde_json::from_value(serde_json::json!({edge: id})).unwrap();
        let sticky = r.sticky(&at).unwrap().unwrap();
        let resolved = r.resolve(&sticky.0, &sticky.1).unwrap().unwrap().1;
        assert_eq!(r.sticky(&resolved).unwrap().unwrap(), sticky);
        r.apply(&Command::InsertText {
            at,
            text: "X".into(),
        })
        .unwrap();
        assert_eq!(
            exported_control(&r.export().unwrap()).contains(">X</w:t>"),
            expected,
            "{edge}"
        );
    }
}

#[test]
fn undoing_one_of_two_control_removals_leaves_the_other_removal_in_effect() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    for r in [&mut a, &mut b] {
        let node = control(r.view().unwrap(), "Name");
        r.apply(&Command::RemoveNode { node }).unwrap();
    }
    sync(&mut a, &mut b);
    a.undo().unwrap();
    sync(&mut a, &mut b);
    assert!(!part(&a.export().unwrap(), "word/document.xml").contains("<w:sdt>"));
    b.undo().unwrap();
    sync(&mut a, &mut b);
    assert_eq!(a.export().unwrap(), bytes);
}

#[test]
fn undo_restores_one_control_when_its_surviving_text_was_split_while_outside() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let id = control(a.view().unwrap(), "Name");
    a.apply(&Command::RemoveNode { node: id }).unwrap();
    type_in(&mut b, "Name", "XY");
    sync(&mut a, &mut b);
    let leaf = text_node(b.view().unwrap(), "XY");
    b.apply(&Command::SplitParagraph { at: at(leaf, 1) })
        .unwrap();
    sync(&mut a, &mut b);
    let split = b.export().unwrap();
    a.undo().unwrap();
    sync(&mut a, &mut b);
    let restored = a.export().unwrap();
    assert_eq!(
        part(&restored, "word/document.xml")
            .matches("<w:sdt>")
            .count(),
        1
    );
    let xml = exported_control(&restored);
    assert!(
        xml.contains(">X</w:t>") && xml.contains(">Y</w:t>"),
        "{xml}"
    );
    assert_eq!(
        Replica::join(3, &bytes, &b.save())
            .unwrap()
            .export()
            .unwrap(),
        restored
    );
    a.redo().unwrap();
    sync(&mut a, &mut b);
    assert_eq!(a.export().unwrap(), split);
}

#[test]
fn a_saved_control_comment_and_its_thread_survive_clearing_the_text() {
    let mut writer = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut writer, "Name", "Ada");
    let leaf = text_in(writer.view().unwrap(), "Name");
    writer.apply(&comment(at(leaf, 0), at(leaf, 3))).unwrap();
    writer
        .apply(&Command::ReplyToComment {
            comment: "0".into(),
            text: "Acknowledged".into(),
            by: docx_engine::Track {
                author: "Lin".into(),
                date: "2026-01-01T00:00:00Z".into(),
            },
            initials: None,
            id: Some(2),
        })
        .unwrap();
    let bytes = writer.export().unwrap();
    let main = part(&bytes, "word/document.xml");
    let reference = r#"<w:r><w:commentReference w:id="0"/></w:r>"#;
    assert!(main.contains(reference), "{main}");
    let main = main
        .replace(reference, "")
        .replacen("</w:p>", &format!("{reference}</w:p>"), 1);
    let saved = rewrite(&bytes, "word/document.xml", Some(main.as_bytes()));
    let mut r = Replica::seed(2, &saved).unwrap();
    let untouched = r.export().unwrap();
    assert_eq!(part(&untouched, "word/document.xml"), main);
    empty(&mut r, "Name");
    let cleared = r.export().unwrap();
    assert!(part(&cleared, "word/document.xml").contains("commentReference"));
    assert!(part(&cleared, "word/comments.xml").contains("Acknowledged"));
    assert!(part(&cleared, "word/commentsExtended.xml").contains("paraId="));
    assert_eq!(r.view().unwrap().export().unwrap(), cleared);
    r.undo().unwrap();
    assert_eq!(r.export().unwrap(), saved);
}

#[test]
fn a_linked_control_reopens_and_accepts_the_same_edit() {
    let mut writer =
        Replica::seed(1, &with_body(&INLINE.replace("<w:text/>", "<w:richText/>"))).unwrap();
    type_in(&mut writer, "Name", "Ada");
    let leaf = text_in(writer.view().unwrap(), "Name");
    writer
        .apply(&Command::SetLink {
            from: at(leaf, 0),
            to: at(leaf, 3),
            target: Some("https://example.org".into()),
        })
        .unwrap();
    let saved = writer.export().unwrap();
    let mut reopened = Replica::seed(2, &saved).unwrap();
    for r in [&mut writer, &mut reopened] {
        let leaf = text_in(r.view().unwrap(), "Name");
        r.apply(&Command::InsertText {
            at: at(leaf, 1),
            text: "X".into(),
        })
        .unwrap();
        let bytes = r.export().unwrap();
        let control = exported_control(&bytes);
        assert!(
            control.contains("<w:hyperlink") && control.contains("AXda"),
            "{control}"
        );
        assert_eq!(r.view().unwrap().export().unwrap(), bytes);
    }
}

#[test]
fn retyping_beside_a_tracked_control_deletion_preserves_formatting_after_reopen() {
    let mut writer = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut writer, "Name", "Ada");
    let leaf = text_in(writer.view().unwrap(), "Name");
    writer
        .apply(&Command::ReplaceRange {
            from: at(leaf, 0),
            to: at(leaf, 3),
            text: String::new(),
            track: Some(docx_engine::Track {
                author: "Bob".into(),
                date: "2026-01-01T00:00:00Z".into(),
            }),
        })
        .unwrap();
    let bytes = writer.export().unwrap();
    let mut reopened = Replica::seed(2, &bytes).unwrap();
    for r in [&mut writer, &mut reopened] {
        let control = control(r.view().unwrap(), "Name");
        r.apply(&Command::InsertText {
            at: Point::End { end: control },
            text: "X".into(),
        })
        .unwrap();
        let xml = exported_control(&r.export().unwrap());
        assert!(
            xml.contains(r#"<w:rPr><w:b/></w:rPr><w:t xml:space="preserve">X</w:t>"#),
            "{xml}"
        );
    }
}

#[test]
fn editing_the_label_keeps_distinct_saved_revisions_intact() {
    let revision = |id, text| {
        format!(
            r#"<w:ins w:id="{id}" w:author="R" w:date="2026-01-01T00:00:00Z"><w:r><w:t>{text}</w:t></w:r></w:ins>"#
        )
    };
    let control = format!(
        "<w:sdt><w:sdtPr><w:richText/></w:sdtPr><w:sdtContent>{}{}</w:sdtContent></w:sdt>",
        revision(7, "apple"),
        revision(8, "pie")
    );
    let bytes = with_body(&format!("<w:p><w:r><w:t>Label</w:t></w:r>{control}</w:p>"));
    let mut r = Replica::seed(1, &bytes).unwrap();
    let label = text_node(r.view().unwrap(), "Label");
    r.apply(&Command::InsertText {
        at: at(label, 1),
        text: "X".into(),
    })
    .unwrap();
    assert_eq!(exported_control(&r.export().unwrap()), control);
}

#[test]
fn formatting_plain_control_text_applies_to_the_value_including_concurrent_typing() {
    for (source, alias) in [
        (INLINE.to_string(), "Name"),
        (
            PLACEHOLDER.replace("<w:showingPlcHdr/>", "<w:showingPlcHdr/><w:text/>"),
            "Product",
        ),
    ] {
        let bytes = with_body(&source);
        let mut a = Replica::seed(1, &bytes).unwrap();
        type_in(&mut a, alias, "Ada");
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        let leaf = text_in(a.view().unwrap(), alias);
        a.apply(&Command::FormatRange {
            from: at(leaf, 1),
            to: at(leaf, 2),
            format: docx_engine::Format {
                italic: Some(true),
                ..Default::default()
            },
        })
        .unwrap();
        b.apply(&Command::InsertText {
            at: at(leaf, 3),
            text: "!".into(),
        })
        .unwrap();
        sync(&mut a, &mut b);
        let xml = exported_control(&a.export().unwrap());
        assert!(xml.contains("Ada") && xml.contains('!'), "{xml}");
        assert_eq!(a.view().unwrap().export().unwrap(), a.export().unwrap());
        for run in xml.split("<w:r>").skip(1) {
            assert!(
                run.split("</w:r>").next().unwrap().contains("<w:i/>"),
                "{xml}"
            );
        }
        a.undo().unwrap();
        sync(&mut a, &mut b);
        let xml = exported_control(&a.export().unwrap());
        assert!(!xml.contains("<w:i/>") && xml.contains('!'), "{xml}");
    }
}

#[test]
fn formatting_across_a_control_edge_includes_only_selected_label_text() {
    let mut r = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut r, "Name", "Ada");
    let label = text_node(r.view().unwrap(), "Name: ");
    let value = text_in(r.view().unwrap(), "Name");
    r.apply(&Command::FormatRange {
        from: at(label, 4),
        to: at(value, 1),
        format: docx_engine::Format {
            italic: Some(true),
            ..Default::default()
        },
    })
    .unwrap();
    let xml = part(&r.export().unwrap(), "word/document.xml");
    let doc = roxmltree::Document::parse(&xml).unwrap();
    let italic: String = doc
        .descendants()
        .filter(|n| {
            n.tag_name().name() == "r" && n.descendants().any(|p| p.tag_name().name() == "i")
        })
        .flat_map(|r| r.descendants().filter(|n| n.tag_name().name() == "t"))
        .filter_map(|t| t.text())
        .collect();
    assert_eq!(italic, ": Ada");
}

#[test]
fn a_link_cannot_be_added_to_plain_control_text() {
    let bytes = with_body(INLINE);
    let mut r = Replica::seed(1, &bytes).unwrap();
    type_in(&mut r, "Name", "Ada");
    let before = r.export().unwrap();
    let leaf = text_in(r.view().unwrap(), "Name");
    let label = text_node(r.view().unwrap(), "Name: ");
    for from in [at(leaf, 0), at(label, 2)] {
        assert!(r
            .apply(&Command::SetLink {
                from,
                to: at(leaf, 2),
                target: Some("https://example.org".into())
            })
            .is_err());
        assert_eq!(r.export().unwrap(), before);
    }
}

#[test]
fn a_link_cannot_span_the_typing_position_of_an_empty_plain_text_control() {
    let bytes = with_body(INLINE);
    let mut r = Replica::seed(1, &bytes).unwrap();
    let doc = r.view().unwrap();
    let label = text_node(doc, "Name: ");
    let after = text_node(doc, " today.");
    let control = control(doc, "Name");
    let link = |from, to| Command::SetLink {
        from,
        to,
        target: Some("https://example.org".into()),
    };
    for (from, to) in [
        (at(label, 2), at(after, 2)),
        (at(label, 2), Point::Start { start: control }),
        (Point::End { end: control }, at(after, 2)),
    ] {
        let error = r.apply(&link(from, to)).unwrap_err();
        assert!(
            error.to_string().contains("cannot contain a hyperlink"),
            "{error}"
        );
        assert_eq!(r.export().unwrap(), bytes);
    }
    r.apply(&link(at(label, 2), Point::Before { before: control }))
        .unwrap();
    r.apply(&link(Point::After { after: control }, at(after, 2)))
        .unwrap();
}

#[test]
fn editing_the_label_after_control_removal_redraws_only_its_paragraph() {
    let mut r = Replica::seed(1, &with_body(INLINE)).unwrap();
    let id = control(r.view().unwrap(), "Name");
    r.apply(&Command::RemoveNode { node: id }).unwrap();
    r.take_redraw().unwrap();
    let leaf = text_node(r.view().unwrap(), "Name: ");
    r.apply(&Command::InsertText {
        at: at(leaf, 1),
        text: "X".into(),
    })
    .unwrap();
    assert!(matches!(r.take_redraw().unwrap(),docx_engine_yrs::Redraw::Splices(s) if s.len()==1));
    assert_eq!(r.view().unwrap().export().unwrap(), r.export().unwrap());
}

#[test]
fn a_tracked_replacement_entering_plain_text_uses_the_destination_run() {
    let source = INLINE
        .replace("<w:showingPlcHdr/>", "")
        .replace(r#"<w:rStyle w:val="PlaceholderText"/>"#, "<w:i/>")
        .replace("Type here", "Paris");
    let mut r = Replica::seed(1, &with_body(&source)).unwrap();
    let label = text_node(r.view().unwrap(), "Name: ");
    let value = text_node(r.view().unwrap(), "Paris");
    r.apply(&Command::ReplaceRange {
        from: at(label, 4),
        to: at(value, 2),
        text: "X".into(),
        track: Some(docx_engine::Track {
            author: "Lin".into(),
            date: "2026-01-01T00:00:00Z".into(),
        }),
    })
    .unwrap();
    let out = r.export().unwrap();
    let control = exported_control(&out);
    for value in ["X", "ris"] {
        let before = control.split_once(&format!(">{value}</w:t>")).unwrap().0;
        assert!(
            before.rsplit_once("<w:r>").unwrap().1.contains("<w:i/>"),
            "{control}"
        );
    }
    assert_eq!(r.view().unwrap().export().unwrap(), out);
}

#[test]
fn a_comment_expires_only_when_its_text_was_selected_within_one_control() {
    let left = "<w:p><w:r><w:t>Left</w:t></w:r></w:p>";
    let right = "<w:p><w:r><w:t>Right</w:t></w:r></w:p>";
    let wrap = |paragraphs: &str| {
        format!("<w:sdt><w:sdtPr><w:richText/></w:sdtPr><w:sdtContent>{paragraphs}</w:sdtContent></w:sdt>")
    };
    for (body, expires) in [
        (format!("{}{right}", wrap(left)), false),
        (format!("{}{}", wrap(left), wrap(right)), false),
        (wrap(&format!("{left}{right}")), true),
    ] {
        let mut r = Replica::seed(1, &with_body(&body)).unwrap();
        let left = text_node(r.view().unwrap(), "Left");
        let right = text_node(r.view().unwrap(), "Right");
        r.apply(&comment(at(left, 2), at(right, 2))).unwrap();
        for selected in ["ft", "Ri"] {
            let node = text_node(r.view().unwrap(), selected);
            r.apply(&Command::ReplaceText {
                node,
                range: None,
                text: String::new(),
            })
            .unwrap();
        }
        let out = r.export().unwrap();
        assert_eq!(
            part(&out, "word/document.xml").contains("commentRangeStart"),
            !expires,
            "{body}"
        );
        assert_eq!(r.view().unwrap().export().unwrap(), out);
    }
}

const SCOPED_FIELD: &str = r#"<w:p><w:r><w:t>Label</w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:richText/></w:sdtPr><w:sdtContent xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><q:r><q:t>Ada</q:t></q:r></w:sdtContent></w:sdt></w:p>"#;

#[test]
fn paste_at_a_control_edge_carries_its_content_namespace() {
    let mut replica = Replica::seed(1, &with_body(SCOPED_FIELD)).unwrap();
    let control = control(replica.view().unwrap(), "Name");
    let end = Point::End { end: control };
    replica
        .apply(&Command::ReplaceRange {
            from: end,
            to: end,
            text: "one\ntwo".into(),
            track: None,
        })
        .unwrap();
    let out = replica.export().unwrap();
    assert_valid("paste outside control", &out);
    assert_eq!(
        texts(&Document::open(&out).unwrap()),
        ["LabelAdaone", "two"]
    );
}

#[test]
fn typing_that_outlives_a_control_keeps_its_content_namespace() {
    let bytes = with_body(SCOPED_FIELD);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let control = control(a.view().unwrap(), "Name");
    a.apply(&Command::RemoveNode { node: control }).unwrap();
    type_in(&mut b, "Name", "X");
    sync(&mut a, &mut b);
    assert_eq!(
        texts(&Document::open(&a.export().unwrap()).unwrap()),
        ["LabelX"]
    );
}

#[test]
fn a_control_moving_to_another_paragraph_carries_its_namespace() {
    let bytes = with_body(
        r#"<w:p><w:r><w:t>Label</w:t></w:r></w:p><w:p xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><q:sdt><q:sdtPr><q:alias q:val="Name"/></q:sdtPr><q:sdtContent><q:r><q:t>Ada</q:t></q:r></q:sdtContent></q:sdt></w:p>"#,
    );
    let mut replica = Replica::seed(1, &bytes).unwrap();
    let paragraph = paragraph_with(replica.view().unwrap(), "Label");
    replica
        .apply(&Command::MergeParagraphs { paragraph })
        .unwrap();
    let out = replica.export().unwrap();
    assert_valid("moved control", &out);
    let reopened = Document::open(&out).unwrap();
    assert_eq!(texts(&reopened), ["LabelAda"]);
    assert_eq!(
        reopened.text(text_in(&reopened, "Name")).as_deref(),
        Some("Ada")
    );
}

#[test]
fn a_control_that_stays_in_its_namespace_preserves_its_bytes() {
    let body = SCOPED_FIELD.replace("<w:sdt>", r#"<w:sdt xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main">"#)
        .replace(r#"<w:sdtContent xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main">"#, "<w:sdtContent>");
    let bytes = with_body(&body);
    let mut replica = Replica::seed(1, &bytes).unwrap();
    let original = part(&bytes, "word/document.xml");
    assert_eq!(
        part(&replica.export().unwrap(), "word/document.xml"),
        original
    );
    let label = text_node(replica.view().unwrap(), "Label");
    replica
        .apply(&Command::InsertText {
            at: at(label, 2),
            text: "X".into(),
        })
        .unwrap();
    let edited = part(&replica.export().unwrap(), "word/document.xml");
    let field_xml = &body[body.find("<w:sdt ").unwrap()..body.find("</w:p>").unwrap()];
    assert!(edited.contains(field_xml), "{edited}");
    replica.undo().unwrap();
    assert_eq!(
        part(&replica.export().unwrap(), "word/document.xml"),
        original
    );
}

#[test]
fn generated_control_markup_reopens_in_the_word_namespace() {
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    const R: &str = "http://schemas.openxmlformats.org/officeDocument/2006/relationships";
    let rich = SCOPED_FIELD
        .replace(
            "<w:sdtContent ",
            r#"<q:sdtContent xmlns:w="urn:other" xmlns:r="urn:other" "#,
        )
        .replace("</w:sdtContent>", "</q:sdtContent>");
    let plain = rich.replace("<w:richText/>", "<w:text/>");
    for (source, kind) in [
        (&rich, "anchor"),
        (&rich, "url"),
        (&rich, "ins"),
        (&rich, "del"),
        (&rich, "comment"),
        (&plain, "comment"),
    ] {
        let mut writer = Replica::seed(1, &with_body(source)).unwrap();
        let leaf = text_in(writer.view().unwrap(), "Name");
        let (from, to) = (at(leaf, 0), at(leaf, 1));
        let command = match kind {
            "comment" => comment(from, to),
            "anchor" | "url" => Command::SetLink {
                from,
                to,
                target: Some(
                    if kind == "url" {
                        "https://example.org"
                    } else {
                        "#place"
                    }
                    .into(),
                ),
            },
            _ => Command::ReplaceRange {
                from,
                to: if kind == "ins" { from } else { to },
                text: if kind == "ins" {
                    "X".into()
                } else {
                    String::new()
                },
                track: Some(docx_engine::Track {
                    author: "Ada".into(),
                    date: "2026-01-01T00:00:00Z".into(),
                }),
            },
        };
        writer.apply(&command).unwrap();
        let out = writer.export().unwrap();
        let xml = part(&out, "word/document.xml");
        let tree = roxmltree::Document::parse(&xml).unwrap();
        let expected: &[(&str, &str, &str)] = match kind {
            "comment" => &[
                ("commentRangeStart", W, "id"),
                ("commentRangeEnd", W, "id"),
                ("commentReference", W, "id"),
            ],
            "url" => &[("hyperlink", R, "id")],
            "anchor" => &[("hyperlink", W, "anchor")],
            _ => &[(kind, W, "id")],
        };
        for &(name, ns, attr) in expected {
            let node = tree
                .descendants()
                .find(|n| n.has_tag_name((W, name)))
                .expect(name);
            assert!(node.attribute((ns, attr)).is_some(), "{name} {xml}");
            let inside = node.ancestors().any(|n| n.has_tag_name((W, "sdtContent")));
            assert_eq!(
                inside,
                !(source == &plain && name == "commentReference"),
                "{xml}"
            );
        }
        let mut reopened = Replica::seed(2, &out).unwrap();
        assert_eq!(reopened.export().unwrap(), out);
    }
}

#[test]
fn a_plain_controls_entry_format_survives_clearing_and_reopening() {
    for (source, alias) in [
        (INLINE.to_owned(), "Name"),
        (
            PLACEHOLDER.replace("<w:showingPlcHdr/>", "<w:showingPlcHdr/><w:text/>"),
            "Product",
        ),
    ] {
        let mut writer = Replica::seed(1, &with_body(&source)).unwrap();
        type_in(&mut writer, alias, "Ada");
        // Compare a form opened with a prompt and the same form opened prefilled.
        let filled = writer.export().unwrap();
        for mut writer in [writer, Replica::seed(3, &filled).unwrap()] {
            let value = text_in(writer.view().unwrap(), alias);
            writer
                .apply(&Command::FormatRange {
                    from: at(value, 1),
                    to: at(value, 2),
                    format: docx_engine::Format {
                        italic: Some(true),
                        ..Default::default()
                    },
                })
                .unwrap();
            empty(&mut writer, alias);
            let cleared = writer.export().unwrap();
            let mut reopened = Replica::seed(2, &cleared).unwrap();
            for replica in [&mut writer, &mut reopened] {
                type_in(replica, alias, "X");
                let xml = part(&replica.export().unwrap(), "word/document.xml");
                let tree = roxmltree::Document::parse(&xml).unwrap();
                let run = tree
                    .descendants()
                    .find(|n| n.is_element() && n.text() == Some("X"))
                    .unwrap()
                    .parent()
                    .unwrap();
                assert!(
                    run.descendants().any(|n| n.tag_name().name() == "i"),
                    "{alias}: {xml}"
                );
                replica.undo().unwrap();
                assert_eq!(replica.export().unwrap(), cleared);
            }
            writer.undo().unwrap();
            writer.undo().unwrap();
            assert_eq!(writer.export().unwrap(), filled);
        }
    }
}

#[test]
fn editing_the_label_preserves_an_imported_comment_reference_in_a_control() {
    let mut writer = Replica::seed(1, &with_body(INLINE)).unwrap();
    type_in(&mut writer, "Name", "Ada");
    let leaf = text_in(writer.view().unwrap(), "Name");
    writer.apply(&comment(at(leaf, 0), at(leaf, 2))).unwrap();
    let bytes = writer.export().unwrap();
    let reference = r#"<w:r><w:commentReference w:id="0"/></w:r>"#;
    let end = r#"<w:commentRangeEnd w:id="0"/>"#;
    let xml = part(&bytes, "word/document.xml")
        .replace(reference, "")
        .replace(end, &format!("{end}{reference}"));
    let saved = rewrite(&bytes, "word/document.xml", Some(xml.as_bytes()));
    let mut replica = Replica::seed(2, &saved).unwrap();
    let label = text_node(replica.view().unwrap(), "Name: ");
    replica
        .apply(&Command::InsertText {
            at: at(label, 1),
            text: "X".into(),
        })
        .unwrap();
    assert_eq!(
        exported_control(&replica.export().unwrap()),
        exported_control(&saved)
    );
}

#[test]
fn formatting_part_of_a_plain_control_preserves_its_saved_format_revision() {
    let revision = r#"<w:rPrChange w:id="1" w:author="Reviewer" w:date="2026-01-01T00:00:00Z"><w:rPr/></w:rPrChange>"#;
    let bytes = with_body(&format!(
        r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:text/></w:sdtPr><w:sdtContent><w:r><w:rPr><w:b/>{revision}</w:rPr><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#
    ));
    let mut r = Replica::seed(1, &bytes).unwrap();
    let leaf = text_in(r.view().unwrap(), "Name");
    r.apply(&Command::FormatRange {
        from: at(leaf, 0),
        to: at(leaf, 1),
        format: docx_engine::Format {
            italic: Some(true),
            ..Default::default()
        },
    })
    .unwrap();
    let xml = exported_control(&r.export().unwrap());
    let run = xml.split_once("<w:sdtContent>").unwrap().1;
    assert!(
        run.contains("<w:i/>")
            && run.contains(">Ada</w:t>")
            && run.contains("w:author=\"Reviewer\""),
        "{run}"
    );
    assert_eq!(run.matches("<w:rPrChange ").count(), 1);
    r.undo().unwrap();
    assert_eq!(r.export().unwrap(), bytes);
}

const TITLE_FIELD: &str = r#"<w:p><w:r><w:t>Label</w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText> DOCPROPERTY Title </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:sdt><w:sdtPr><w:alias w:val="Title"/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t>Tail</w:t></w:r></w:p>"#;

#[test]
fn a_control_in_a_complex_field_result_accepts_a_fill_and_refuses_typing() {
    for kind in ["<w:text/>", "<w:richText/>"] {
        let bytes = with_body(&TITLE_FIELD.replace("<w:text/>", kind));
        let mut r = Replica::seed(1, &bytes).unwrap();
        let id = control(r.view().unwrap(), "Title");
        let leaf = text_in(r.view().unwrap(), "Title");
        for point in [
            Point::Start { start: id },
            at(leaf, 1),
            Point::End { end: id },
        ] {
            assert!(
                r.apply(&Command::InsertText {
                    at: point,
                    text: "X".into()
                })
                .is_err(),
                "{kind} {point:?}"
            );
        }
        assert_eq!(r.export().unwrap(), bytes);
        fill_text(&mut r, id, "X");
        let saved = r.export().unwrap();
        let xml = part(&saved, "word/document.xml");
        assert!(xml.contains(" DOCPROPERTY Title "), "{xml}");
        for delimiter in ["begin", "separate", "end"] {
            assert!(
                xml.contains(&format!(r#"w:fldCharType="{delimiter}""#)),
                "{xml}"
            );
        }
        let reopened = Document::open(&saved).unwrap();
        assert_eq!(
            reopened.text(text_in(&reopened, "Title")).as_deref(),
            Some("X")
        );
        r.undo().unwrap();
        assert_eq!(r.export().unwrap(), bytes);
    }
}

#[test]
fn removing_a_control_in_a_complex_word_field_removes_the_complete_field() {
    let bytes = with_body(TITLE_FIELD);
    let mut r = Replica::seed(1, &bytes).unwrap();
    let node = control(r.view().unwrap(), "Title");
    r.apply(&Command::RemoveNode { node }).unwrap();
    let xml = part(&r.export().unwrap(), "word/document.xml");
    for removed in ["fldChar", "DOCPROPERTY", "<w:sdt>", "Ada"] {
        assert!(!xml.contains(removed), "{xml}");
    }
    assert!(xml.contains("Label") && xml.contains("Tail"));
    r.undo().unwrap();
    assert_eq!(r.export().unwrap(), bytes);
}

#[test]
fn whole_value_formatting_preserves_protected_revision_text_atomically() {
    for (source, alias) in [
        (INLINE.to_owned(), "Name"),
        (
            PLACEHOLDER.replace("<w:showingPlcHdr/>", "<w:showingPlcHdr/><w:text/>"),
            "Product",
        ),
    ] {
        let mut live = Replica::seed(1, &with_body(&source)).unwrap();
        type_in(&mut live, alias, "Ada");
        let leaf = text_in(live.view().unwrap(), alias);
        live.apply(&Command::ReplaceRange {
            from: at(leaf, 3),
            to: at(leaf, 3),
            text: "B".into(),
            track: Some(docx_engine::Track {
                author: "Pat".into(),
                date: "2026-01-01T00:00:00Z".into(),
            }),
        })
        .unwrap();
        let saved = live.export().unwrap();
        let mut reopened = Replica::seed(2, &saved).unwrap();
        let format = |r: &mut Replica| {
            let leaf = text_node(r.view().unwrap(), "Ada");
            r.apply(&Command::FormatRange {
                from: at(leaf, 0),
                to: at(leaf, 1),
                format: docx_engine::Format {
                    italic: Some(true),
                    ..Default::default()
                },
            })
        };
        let refusal = format(&mut reopened).unwrap_err();
        assert!(refusal.to_string().contains("protected text"), "{refusal}");
        assert_eq!(reopened.export().unwrap(), saved);
        format(&mut live).unwrap();
        let formatted = live.export().unwrap();
        let xml = exported_control(&formatted);
        assert!(
            xml.split("<w:ins ").nth(1).unwrap().contains("<w:i/>"),
            "{xml}"
        );
        let mut already_italic = Replica::seed(3, &formatted).unwrap();
        format(&mut already_italic).unwrap();
        assert_eq!(already_italic.export().unwrap(), formatted);
    }
}

#[test]
fn undo_restores_a_control_only_while_its_contents_fit() {
    let png = entries(&generated("image"))
        .into_iter()
        .find(|(name, _)| name == "word/media/image1.png")
        .unwrap()
        .1;
    for (kind, allowed) in [
        ("<w:text/>", [false, false, false]),
        (r#"<w:text w:multiLine="1"/>"#, [true, false, false]),
        ("<w:richText/>", [true, true, true]),
    ] {
        let bytes = with_body(&INLINE.replace("<w:text/>", kind));
        for (edit, fits) in allowed.into_iter().enumerate() {
            let mut a = Replica::seed(1, &bytes).unwrap();
            let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
            let node = control(a.view().unwrap(), "Name");
            a.apply(&Command::RemoveNode { node }).unwrap();
            type_in(&mut b, "Name", "XY");
            sync(&mut a, &mut b);
            let leaf = text_node(b.view().unwrap(), "XY");
            let point = at(leaf, 1);
            let (command, marker) = match edit {
                0 => (
                    Command::InsertBreak {
                        at: point,
                        to: None,
                    },
                    "<w:br",
                ),
                1 => (
                    Command::SetLink {
                        from: at(leaf, 0),
                        to: point,
                        target: Some("https://example.org".into()),
                    },
                    "<w:hyperlink",
                ),
                _ => (
                    Command::InsertPicture {
                        at: point,
                        to: None,
                        media: b.media_name(&png).unwrap(),
                        width_emu: 914400,
                        height_emu: 457200,
                        description: None,
                        id: None,
                    },
                    "<w:drawing",
                ),
            };
            let media = if edit == 2 {
                vec![png.as_slice()]
            } else {
                vec![]
            };
            b.apply_all_with_media(&[command], &media).unwrap();
            sync(&mut a, &mut b);
            a.undo().unwrap();
            sync(&mut a, &mut b);
            let export = a.export().unwrap();
            let xml = part(&export, "word/document.xml");
            assert!(xml.contains(marker), "{xml}");
            assert_eq!(xml.contains("<w:sdt>"), fits, "{kind}: {xml}");
            assert_eq!(
                Replica::join(3, &bytes, &b.save())
                    .unwrap()
                    .export()
                    .unwrap(),
                export
            );
            b.undo().unwrap();
            sync(&mut a, &mut b);
            let restored = exported_control(&a.export().unwrap());
            assert!(
                restored.contains("XY") && !restored.contains(marker),
                "{restored}"
            );
        }
    }
}

#[test]
fn a_one_time_control_stays_removed_while_either_replicas_typing_stands() {
    for (body, alias) in [(PLACEHOLDER, "Product"), (INLINE, "Name")] {
        let tag = format!(r#"<w:alias w:val="{alias}"/>"#);
        let bytes = with_body(&body.replace(&tag, &format!("{tag}<w:temporary/>")));
        let mut a = Replica::seed(1, &bytes).unwrap();
        let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
        type_in(&mut a, alias, "A");
        type_in(&mut b, alias, "B");
        sync(&mut a, &mut b);
        let has_control =
            |r: &mut Replica| part(&r.export().unwrap(), "word/document.xml").contains("<w:sdt>");
        assert!(!has_control(&mut a), "{alias}");
        let mut joined = Replica::join(3, &bytes, &a.save()).unwrap();
        assert_eq!(joined.export().unwrap(), a.export().unwrap(), "{alias}");
        a.undo().unwrap();
        sync(&mut a, &mut b);
        assert!(!has_control(&mut a), "{alias}: one typing stands");
        b.undo().unwrap();
        sync(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes, "{alias}");
    }
}

#[test]
fn typing_in_a_removed_one_time_control_rebuilds_only_its_paragraph() {
    let tag = r#"<w:alias w:val="Name"/>"#;
    let bytes = with_body(&INLINE.replace(tag, &format!("{tag}<w:temporary/>")));
    let mut a = Replica::seed(1, &bytes).unwrap();
    type_in(&mut a, "Name", "Ada");
    a.take_redraw().unwrap();
    for (value, middle) in [("Ada", "x"), ("Axa", "y")] {
        let doc = a.view().unwrap();
        let node = text_node(doc, value);
        let start = doc.text(node).unwrap().find(value).unwrap();
        let point = |offset| Point::Text { node, offset };
        a.apply(&Command::ReplaceRange {
            from: point(start + 1),
            to: point(start + 2),
            text: middle.into(),
            track: None,
        })
        .unwrap();
        let redraw = a.take_redraw().unwrap();
        assert!(matches!(redraw, Redraw::Splices(_)), "{redraw:?}");
    }
}

/// A one-time plain-text control around a paragraph that reads `Ada`.
const ONE_TIME_BLOCK: &str = r#"<w:p><w:r><w:t>Before</w:t></w:r></w:p><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:p><w:r><w:t>Ada</w:t></w:r></w:p></w:sdtContent></w:sdt><w:p><w:r><w:t>After</w:t></w:r></w:p>"#;
/// The same control around the first cell of a two-by-two table.
const ONE_TIME_CELL: &str = r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>Ada</w:t></w:r></w:p></w:tc></w:sdtContent></w:sdt><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>B1</w:t></w:r></w:p></w:tc></w:tr><w:tr><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>A2</w:t></w:r></w:p></w:tc><w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>B2</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#;

fn pair(body: &str) -> (Vec<u8>, Replica, Replica) {
    let bytes = with_body(body);
    let a = Replica::seed(1, &bytes).unwrap();
    let b = Replica::join(2, &bytes, &a.save()).unwrap();
    (bytes, a, b)
}

/// The document both replicas export, which each also shows.
fn agreed(a: &mut Replica, b: &mut Replica) -> String {
    sync(a, b);
    for replica in [&mut *a, &mut *b] {
        let shown = replica.view().unwrap().export().unwrap();
        assert!(
            shown == replica.export().unwrap(),
            "cached and fresh exports differ"
        );
    }
    part(&a.export().unwrap(), "word/document.xml")
}

/// The text of each run, and whether the run states bold.
fn runs(xml: &str) -> Vec<(String, bool)> {
    xml.split("<w:r>")
        .skip(1)
        .filter_map(|run| {
            let run = &run[..run.find("</w:r>")?];
            let text = &run[run.find("<w:t>").or(run.find("<w:t "))?..];
            let text = &text[text.find('>')? + 1..text.find("</w:t>")?];
            Some((text.to_string(), run.contains("<w:b/>")))
        })
        .collect()
}

fn bold_text(xml: &str) -> String {
    (runs(xml).into_iter())
        .filter_map(|(text, bold)| bold.then_some(text))
        .collect()
}

fn first_table(doc: &Document) -> NodeId {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Table(_)))
        .unwrap()
}

fn format_all(replica: &mut Replica, text: &str, format: docx_engine::Format) {
    let node = text_node(replica.view().unwrap(), text);
    replica
        .apply(&Command::FormatRange {
            from: at(node, 0),
            to: at(node, text.chars().count()),
            format,
        })
        .unwrap();
}

fn bold() -> docx_engine::Format {
    docx_engine::Format {
        bold: Some(true),
        ..Default::default()
    }
}

#[test]
fn undo_keeps_a_one_time_plain_text_control_removed_around_what_it_cannot_hold() {
    for (case, body, link) in [
        ("break in a block", ONE_TIME_BLOCK, false),
        ("link in a block", ONE_TIME_BLOCK, true),
        ("break in a cell", ONE_TIME_CELL, false),
        ("link in a cell", ONE_TIME_CELL, true),
    ] {
        let (bytes, mut a, mut b) = pair(body);
        type_in(&mut a, "Plain", "x");
        sync(&mut a, &mut b);
        let node = text_node(b.view().unwrap(), "Ada");
        let command = if link {
            Command::SetLink {
                from: at(node, 0),
                to: at(node, 2),
                target: Some("https://example.org".into()),
            }
        } else {
            Command::InsertBreak {
                at: at(node, 1),
                to: None,
            }
        };
        b.apply(&command).unwrap();
        sync(&mut a, &mut b);
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:sdt>"), "{case}: {xml}");
        if body == ONE_TIME_CELL {
            let table = first_table(a.view().unwrap());
            let refused = a.apply(&Command::RemoveColumn { table, index: 1 });
            assert!(refused.is_err(), "{case}: the source grid has the control");
        }
        b.undo().unwrap();
        sync(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes, "{case}: not restored");
    }
}

#[test]
fn undo_keeps_a_one_time_control_removed_around_a_second_paragraph() {
    let prompt = ONE_TIME_BLOCK.replace("<w:temporary/>", "<w:temporary/><w:showingPlcHdr/>");
    for (body, join) in [
        (ONE_TIME_BLOCK, false),
        (ONE_TIME_BLOCK, true),
        (ONE_TIME_CELL, false),
        (ONE_TIME_CELL, true),
        (&prompt, false),
    ] {
        let (bytes, mut a, mut b) = pair(body);
        type_in(&mut a, "Plain", "xy");
        sync(&mut a, &mut b);
        let node = text_node(b.view().unwrap(), "xy");
        let paragraph = paragraph_around(b.view().unwrap(), node);
        b.apply(&Command::SplitParagraph { at: at(node, 1) })
            .unwrap();
        if join {
            // The paragraph Enter made is the only one left, so the control
            // can hold it.
            let from = Point::Start { start: paragraph };
            let to = Point::End { end: paragraph };
            let (text, track) = (String::new(), None);
            b.apply(&Command::ReplaceRange {
                from,
                to,
                text,
                track,
            })
            .unwrap();
            b.apply(&Command::MergeParagraphs { paragraph }).unwrap();
        }
        let split = agreed(&mut a, &mut b);
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(xml.contains("<w:sdt>"), join, "{xml}");
        assert_eq!(
            xml.matches("</w:p>").count(),
            split.matches("</w:p>").count(),
            "{xml}"
        );
        while b.undo().unwrap() {}
        agreed(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn a_removed_one_time_control_keeps_a_format_given_to_its_whole_value_meanwhile() {
    let inline = r#"<w:p><w:r><w:t xml:space="preserve">Name: </w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt><w:r><w:t xml:space="preserve"> today.</w:t></w:r></w:p>"#;
    for body in [inline, ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (_, mut a, mut b) = pair(body);
        format_all(&mut a, "Ada", bold());
        type_in(&mut b, "Plain", "x");
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:sdt>"), "{xml}");
        assert_eq!(bold_text(&xml), "Adax", "{xml}");
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:b/>"), "{xml}");
    }
}

#[test]
fn undoing_a_whole_value_format_reaches_a_paragraph_split_from_a_removed_control() {
    for body in [ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (_, mut a, mut b) = pair(body);
        format_all(&mut a, "Ada", bold());
        sync(&mut a, &mut b);
        type_in(&mut b, "Plain", "x");
        let node = text_node(b.view().unwrap(), "Ada");
        b.apply(&Command::SplitParagraph { at: at(node, 1) })
            .unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(bold_text(&xml), "Adax", "{xml}");
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:b/>"), "{xml}");
        a.redo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(bold_text(&xml), "Adax", "{xml}");
    }
}

#[test]
fn formatting_part_of_a_removed_one_time_value_does_not_outlast_the_removal() {
    let inline = r#"<w:p><w:r><w:t xml:space="preserve">Name: </w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#;
    for body in [inline, ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (_, mut a, mut b) = pair(body);
        type_in(&mut a, "Plain", "x");
        sync(&mut a, &mut b);
        let node = text_node(b.view().unwrap(), "Ada");
        b.apply(&Command::FormatRange {
            from: at(node, 0),
            to: at(node, 1),
            format: bold(),
        })
        .unwrap();
        let removed = agreed(&mut a, &mut b);
        assert_eq!(bold_text(&removed), "A", "{removed}");
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        let sdt = exported_control(&a.export().unwrap());
        assert_eq!(bold_text(&sdt), "", "{sdt}");
        a.redo().unwrap();
        assert_eq!(agreed(&mut a, &mut b), removed);
    }
}

#[test]
fn formatting_after_typing_twice_in_a_removed_one_time_control_reaches_only_its_range() {
    let (_, mut a, mut b) = pair(ONE_TIME_BLOCK);
    type_in(&mut a, "Plain", "x");
    // The second edit rebuilds only this paragraph.
    let node = text_node(a.view().unwrap(), "Ada");
    let text = "y".into();
    a.apply(&Command::InsertText {
        at: at(node, 0),
        text,
    })
    .unwrap();
    let node = text_node(a.view().unwrap(), "da");
    let offset = (a.view().unwrap().text(node).unwrap()).find("da").unwrap();
    a.apply(&Command::FormatRange {
        from: at(node, offset),
        to: at(node, offset + 2),
        format: bold(),
    })
    .unwrap();
    let xml = agreed(&mut a, &mut b);
    assert_eq!(bold_text(&xml), "da", "{xml}");
}

/// A one-time control around `content`, between two paragraphs.
fn one_time_around(content: &str) -> String {
    format!(
        r#"<w:p><w:r><w:t>Before</w:t></w:r></w:p><w:sdt><w:sdtPr><w:alias w:val="Rich"/><w:id w:val="6"/><w:temporary/></w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt><w:p><w:r><w:t>After</w:t></w:r></w:p>"#
    )
}

fn table_of(cells: &[&str]) -> String {
    let cell = |content: &&str| {
        format!(r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr>{content}</w:tc>"#)
    };
    let rows: String = (cells.chunks(2))
        .map(|row| format!("<w:tr>{}</w:tr>", row.iter().map(cell).collect::<String>()))
        .collect();
    format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid>{rows}</w:tbl>"#
    )
}

fn node_where(doc: &Document, found: fn(&NodeKind) -> bool) -> NodeId {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .find(|id| found(&doc.node(*id).unwrap().kind))
        .unwrap()
}

#[test]
fn changing_a_table_or_a_field_in_a_one_time_control_removes_it() {
    let paragraph = |text: &str| format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>");
    let cells = ["A1", "B1", "A2", "B2"].map(paragraph);
    let table = table_of(&cells.each_ref().map(String::as_str));
    let table = one_time_around(&format!("{table}<w:p/>"));
    let field = r#"<w:r><w:t>On </w:t></w:r><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE \@ "yyyy" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1999</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r><w:r><w:t> it ends</w:t></w:r>"#;
    let block = one_time_around(&format!("<w:p>{field}</w:p>"));
    let inline = format!(
        r#"<w:p><w:r><w:t>Name</w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Rich"/><w:id w:val="6"/><w:temporary/></w:sdtPr><w:sdtContent>{field}</w:sdtContent></w:sdt></w:p>"#
    );
    let row = |doc: &Document| node_where(doc, |k| matches!(k, NodeKind::Row(_)));
    let begin = |doc: &Document| node_where(doc, |k| matches!(k, NodeKind::Marker { .. }));
    type Edit<'a> = &'a dyn Fn(&Document) -> Command;
    let on_table: [Edit; 4] = [
        &|doc| Command::InsertRow {
            row: row(doc),
            below: true,
            like: None,
        },
        &|doc| Command::RemoveNode { node: row(doc) },
        &|doc| Command::InsertColumn {
            table: first_table(doc),
            index: 1,
            like: 0,
        },
        &|doc| Command::RemoveColumn {
            table: first_table(doc),
            index: 1,
        },
    ];
    let on_field: [Edit; 3] = [
        &|_| Command::UpdateFields {
            now: "2026-12-21T09:00:00".into(),
            pages: None,
        },
        &|doc| Command::SetFieldResult {
            field: begin(doc),
            text: "2027".into(),
        },
        &|doc| Command::RemoveNode { node: begin(doc) },
    ];
    let cases = (on_table.iter().map(|edit| (&table, edit)))
        .chain(on_field.iter().map(|edit| (&block, edit)))
        .chain(on_field.iter().map(|edit| (&inline, edit)));
    for (body, edit) in cases {
        let (bytes, mut a, mut b) = pair(body);
        let command = edit(a.view().unwrap());
        a.apply(&command).unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:sdt>"), "{command:?}: {xml}");
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes, "{command:?}: not restored");
    }
}

#[test]
fn a_cell_is_copied_after_a_one_time_control_in_it_is_removed() {
    let start = ONE_TIME_BLOCK.find("<w:sdt>").unwrap();
    let end = ONE_TIME_BLOCK.find("</w:sdt>").unwrap() + 8;
    let control = &ONE_TIME_BLOCK[start..end];
    let centered = control.replace("<w:p>", r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr>"#);
    for (control, whole_bold) in [(centered.as_str(), false), (control, true)] {
        let cell = format!("{control}<w:p/>");
        let body = format!("{}<w:p/>", table_of(&[&cell, "<w:p/>"]));
        for column in [false, true] {
            let (_, mut a, mut b) = pair(&body);
            if whole_bold {
                format_all(&mut a, "Ada", bold());
            }
            type_in(&mut a, "Plain", "x");
            let doc = a.view().unwrap();
            let command = if column {
                Command::InsertColumn {
                    table: first_table(doc),
                    index: 1,
                    like: 0,
                }
            } else {
                Command::InsertRow {
                    row: node_where(doc, |k| matches!(k, NodeKind::Row(_))),
                    below: true,
                    like: None,
                }
            };
            a.apply(&command).unwrap();
            let xml = agreed(&mut a, &mut b);
            let cells = xml.matches("<w:tc>").count();
            assert_eq!(cells, if column { 3 } else { 4 }, "{xml}");
            a.undo().unwrap();
            a.undo().unwrap();
            assert!(agreed(&mut a, &mut b).contains("<w:sdt>"));
        }
    }
}

#[test]
fn a_tracked_deletion_that_changes_nothing_keeps_a_one_time_control() {
    let body = one_time_around(
        r#"<w:p><w:r><w:t>Ada</w:t></w:r><w:del w:id="1" w:author="Bob" w:date="2026-11-16T10:00:00Z"><w:r><w:delText>gone</w:delText></w:r></w:del><w:r><w:t>Tail</w:t></w:r></w:p>"#,
    );
    let (bytes, mut a, _) = pair(&body);
    let mut delete = |from: &str, to: &str| {
        let doc = a.view().unwrap();
        let (from, to) = (text_node(doc, from), text_node(doc, to));
        a.apply(&Command::ReplaceRange {
            from: at(from, 3),
            to: at(to, usize::from(from == to) * 4),
            text: String::new(),
            track: Some(docx_engine::Track {
                author: "Alice".into(),
                date: "2026-12-21T10:00:00Z".into(),
            }),
        })
        .unwrap();
        a.export().unwrap()
    };
    assert!(delete("Ada", "Tail") == bytes, "nothing was deleted");
    let out = delete("Tail", "Tail");
    assert!(!part(&out, "word/document.xml").contains("<w:sdt>"));
}

#[test]
fn a_tracked_deletion_removes_only_the_one_time_controls_it_changes() {
    let control = |id: u32, content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:id w:val="{id}"/><w:temporary/></w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    let first = control(6, "<w:r><w:t>Start</w:t></w:r>");
    let second = control(
        8,
        r#"<w:del w:id="1" w:author="Bob" w:date="2026-11-16T10:00:00Z"><w:r><w:delText>gone</w:delText></w:r></w:del><w:r><w:t>Ada</w:t></w:r>"#,
    );
    let (bytes, mut a, mut b) = pair(&format!("<w:p>{first}{second}</w:p>"));
    let doc = a.view().unwrap();
    let (from, to) = (text_node(doc, "Start"), text_node(doc, "Ada"));
    a.apply(&Command::ReplaceRange {
        from: at(from, 3),
        to: at(to, 0),
        text: String::new(),
        track: Some(docx_engine::Track {
            author: "Alice".into(),
            date: "2026-12-21T10:00:00Z".into(),
        }),
    })
    .unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(!xml.contains(r#"<w:id w:val="6"/>"#), "{xml}");
    assert!(xml.contains(r#"<w:id w:val="8"/>"#), "{xml}");
    a.undo().unwrap();
    agreed(&mut a, &mut b);
    assert!(a.export().unwrap() == bytes, "not restored");
}

#[test]
fn deleting_across_the_edge_of_a_control_keeps_the_one_time_controls_it_leaves_as_they_were() {
    let control = |id: u32, temporary: &str, content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="C{id}"/><w:id w:val="{id}"/>{temporary}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    let run = |text: &str| format!("<w:r><w:t>{text}</w:t></w:r>");
    let line = |inner: &str| format!("<w:p>{}{inner}{}</w:p>", run("Start"), run("Tail"));
    let once = "<w:temporary/>";
    let inline = line(&control(6, once, &run("Ada")));
    let nested = control(8, once, &line(&control(6, "", &run("Ada"))));
    for (body, chars) in [(&inline, 0), (&inline, 2), (&nested, 0)] {
        let (bytes, mut a, mut b) = pair(body);
        let doc = a.view().unwrap();
        let (from, to) = (text_node(doc, "Ada"), text_node(doc, "Tail"));
        a.apply(&Command::ReplaceRange {
            from: at(from, 3),
            to: at(to, chars),
            text: String::new(),
            track: None,
        })
        .unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(
            xml.matches("<w:sdt>").count(),
            body.matches("<w:sdt>").count()
        );
        assert_eq!(a.export().unwrap() == bytes, chars == 0, "{xml}");
    }

    let empty = control(8, once, &line(&control(6, "", "")));
    let (bytes, mut a, mut b) = pair(&empty);
    let node = crate::control(a.view().unwrap(), "C6");
    a.apply(&Command::RemoveNode { node }).unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(!xml.contains("<w:sdt>"), "{xml}");
    a.undo().unwrap();
    assert!(a.export().unwrap() == bytes, "not restored");
}

#[test]
fn a_caret_in_an_emptied_one_time_control_stays_beside_the_text_before_it() {
    let once = r#"<w:sdt><w:sdtPr><w:id w:val="6"/><w:temporary/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt>"#;
    let line = format!("<w:p><w:r><w:t>Start</w:t></w:r>{once}<w:r><w:t>Tail</w:t></w:r></w:p>");
    let (_, mut a, mut b) = pair(&line);
    let doc = a.view().unwrap();
    let (start, value, tail) = ["Start", "Ada", "Tail"].map(|t| text_node(doc, t)).into();
    let (key, token) = b.sticky(&at(value, 0)).unwrap().unwrap();
    a.apply(&Command::ReplaceRange {
        from: at(value, 0),
        to: at(tail, 0),
        text: String::new(),
        track: None,
    })
    .unwrap();
    agreed(&mut a, &mut b);
    for replica in [&mut a, &mut b] {
        let (_, point) = replica.resolve(&key, &token).unwrap().unwrap();
        assert_eq!(point, at(start, 5));
    }
}

#[test]
fn updating_a_field_in_nested_inline_controls_removes_the_inner_one() {
    let date = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE \@ "yyyy" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1999</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let sdt = |alias: &str, temporary: &str, content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="{alias}"/>{temporary}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    for outer in ["", "<w:temporary/>"] {
        let inner = sdt("Inner", "<w:temporary/>", date);
        let body = format!(
            "<w:p>{}</w:p><w:p>{date}</w:p>",
            sdt("Outer", outer, &inner)
        );
        let (bytes, mut a, mut b) = pair(&body);
        a.apply(&Command::UpdateFields {
            now: "2026-12-21T09:00:00".into(),
            pages: None,
        })
        .unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(xml.contains("Outer") && !xml.contains("Inner"), "{xml}");
        assert_eq!(xml.matches(">2026<").count(), 2, "{xml}");
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn a_row_inserted_through_a_merge_that_starts_in_a_removed_control_continues_it() {
    let mut body = ONE_TIME_CELL.to_string();
    let width = r#"<w:tcW w:w="2000" w:type="dxa"/>"#;
    let first = body.find(width).unwrap() + width.len();
    body.insert_str(first, r#"<w:vMerge w:val="restart"/>"#);
    let below = body.rfind("<w:tr>").unwrap();
    let second = below + body[below..].find(width).unwrap() + width.len();
    body.insert_str(second, "<w:vMerge/>");
    let body = body.replacen("<w:p>", r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr>"#, 1);
    // Copying the lower row runs the merge through the new one. Copying the
    // upper one starts a cell of its own above it.
    for (like, merged) in [(1, 3), (0, 2)] {
        let (_, mut a, mut b) = pair(&body);
        type_in(&mut a, "Plain", "x");
        let doc = a.view().unwrap();
        let rows = doc.node(first_table(doc)).unwrap().children.clone();
        a.apply(&Command::InsertRow {
            row: rows[like],
            below: false,
            like: Some(rows[like]),
        })
        .unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(xml.matches("<w:tr>").count(), 3, "{xml}");
        assert_eq!(xml.matches("<w:vMerge").count(), merged, "{xml}");
        a.undo().unwrap();
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(xml.contains("<w:sdt>"), "{xml}");
    }
}

#[test]
fn removing_a_bookmark_removes_a_one_time_control_only_with_the_field_around_it() {
    let bookmark = |content: &str| {
        format!(r#"<w:bookmarkStart w:id="1" w:name="Mark"/>{content}<w:bookmarkEnd w:id="1"/>"#)
    };
    let year = bookmark("<w:r><w:t>1999</w:t></w:r>");
    let field = format!(
        r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>{year}<w:r><w:fldChar w:fldCharType="end"/></w:r>"#
    );
    for (content, kept) in [(&year, true), (&field, false)] {
        let (bytes, mut a, mut b) = pair(&one_time_around(&format!("<w:p>{content}</w:p>")));
        let start = node_where(
            a.view().unwrap(),
            |k| matches!(k, NodeKind::Marker { element, .. } if element.ends_with("bookmarkStart")),
        );
        a.apply(&Command::RemoveNode { node: start }).unwrap();
        let xml = agreed(&mut a, &mut b);
        assert_eq!(xml.contains("1999"), kept, "{xml}");
        assert_eq!(xml.contains("<w:sdt>"), kept, "{xml}");
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn a_control_kept_removed_by_a_link_returns_when_the_link_goes() {
    for body in [ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (_, mut a, mut b) = pair(body);
        type_in(&mut a, "Plain", "x");
        agreed(&mut a, &mut b);
        for (target, kept) in [
            (Some("https://example.org".to_string()), false),
            (None, true),
        ] {
            let node = text_node(b.view().unwrap(), if kept { "Ad" } else { "Adax" });
            b.apply(&Command::SetLink {
                from: at(node, 0),
                to: at(node, 2),
                target,
            })
            .unwrap();
            agreed(&mut a, &mut b);
            if !kept {
                a.undo().unwrap();
            }
            let xml = agreed(&mut a, &mut b);
            assert_eq!(xml.contains("<w:sdt>"), kept, "{xml}");
        }
    }
}

fn paragraph_around(doc: &Document, text: NodeId) -> NodeId {
    let run = doc.node(text).unwrap().parent.unwrap();
    doc.node(run).unwrap().parent.unwrap()
}

/// Two people join the same two paragraphs, `One` and `Two`, each deleting the
/// other's paragraph mark, so the text left has none.
fn join_from_both_sides(a: &mut Replica, b: &mut Replica) {
    let one = text_node(a.view().unwrap(), "One");
    let paragraph = paragraph_around(a.view().unwrap(), one);
    let merge = Command::MergeParagraphs { paragraph };
    a.apply(&Command::ReplaceRange {
        from: at(one, 0),
        to: at(one, 3),
        text: String::new(),
        track: None,
    })
    .unwrap();
    a.apply(&merge).unwrap();
    b.apply(&merge).unwrap();
}

#[test]
fn text_that_lost_its_paragraph_mark_does_not_belong_to_the_control_before_it() {
    let after = "<w:p><w:r><w:t>One</w:t></w:r></w:p><w:p><w:r><w:t>Two</w:t></w:r></w:p>";
    let control = &ONE_TIME_BLOCK[..ONE_TIME_BLOCK.find("</w:sdt>").unwrap() + 8];
    let ordinary = control.replace("<w:temporary/>", "");
    for control in [control, &ordinary] {
        let (_, mut a, mut b) = pair(&format!("{control}{after}"));
        format_all(&mut a, "Two", bold());
        agreed(&mut a, &mut b);
        join_from_both_sides(&mut a, &mut b);
        let xml = agreed(&mut a, &mut b);
        assert_eq!(bold_text(&xml), "Two", "{xml}");
        let node = text_node(a.view().unwrap(), "Two");
        a.apply(&Command::SetLink {
            from: at(node, 0),
            to: at(node, 2),
            target: Some("https://example.org".into()),
        })
        .unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(xml.contains("<w:sdt>"), "{xml}");
    }
}

#[test]
fn a_link_keeps_a_control_removed_around_text_that_lost_its_paragraph_mark() {
    for body in [ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (bytes, mut a, mut b) = pair(&body.replace("Ada", "OneTwo"));
        let mut typist = Replica::join(3, &bytes, &a.save()).unwrap();
        type_in(&mut typist, "Plain", "x");
        agreed(&mut a, &mut typist);
        let node = text_node(a.view().unwrap(), "OneTwox");
        a.apply(&Command::SplitParagraph { at: at(node, 3) })
            .unwrap();
        agreed(&mut a, &mut b);
        join_from_both_sides(&mut a, &mut b);
        agreed(&mut a, &mut b);
        agreed(&mut a, &mut typist);
        let node = text_node(a.view().unwrap(), "Twox");
        a.apply(&Command::SetLink {
            from: at(node, 0),
            to: at(node, 2),
            target: Some("https://example.org".into()),
        })
        .unwrap();
        agreed(&mut a, &mut typist);
        typist.undo().unwrap();
        let xml = agreed(&mut a, &mut typist);
        assert!(!xml.contains("<w:sdt>"), "{xml}");
        a.undo().unwrap();
        let xml = agreed(&mut a, &mut typist);
        assert!(xml.contains("<w:sdt>"), "{xml}");
    }
}

#[test]
fn updating_a_field_removes_the_one_time_control_around_its_result() {
    let sdt = |alias: &str, content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="{alias}"/><w:temporary/></w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    let code = r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE \@ "yyyy" </w:instrText></w:r>"#;
    let result = r#"<w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1999</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#;
    let body = format!("<w:p>{}{}</w:p>", sdt("Code", code), sdt("Year", result));
    let (bytes, mut a, mut b) = pair(&body);
    a.apply(&Command::UpdateFields {
        now: "2026-12-21T09:00:00".into(),
        pages: None,
    })
    .unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(xml.contains(">2026<"), "{xml}");
    assert!(xml.contains(r#"w:val="Code""#), "{xml}");
    assert!(!xml.contains(r#"w:val="Year""#), "{xml}");
    a.undo().unwrap();
    agreed(&mut a, &mut b);
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn a_paragraph_made_once_the_first_mark_is_gone_is_like_its_own_region() {
    let first = r#"<w:sdt><w:sdtPr><w:alias w:val="First"/><w:id w:val="4"/><w:text/></w:sdtPr><w:sdtContent><w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:t>First</w:t></w:r></w:p></w:sdtContent></w:sdt>"#;
    let block = &ONE_TIME_BLOCK[ONE_TIME_BLOCK.find("<w:sdt>").unwrap()..];
    for body in [block, ONE_TIME_CELL] {
        let body = format!("{first}{}", body.replace("Ada", "OneTwoThree"));
        let (_, mut a, mut b) = pair(&body);
        type_in(&mut a, "Plain", "x");
        let node = text_node(a.view().unwrap(), "OneTwoThreex");
        a.apply(&Command::SplitParagraph { at: at(node, 3) })
            .unwrap();
        agreed(&mut a, &mut b);
        let one = text_node(b.view().unwrap(), "One");
        let paragraph = paragraph_around(b.view().unwrap(), one);
        b.apply(&Command::ReplaceRange {
            from: at(one, 0),
            to: at(one, 3),
            text: String::new(),
            track: None,
        })
        .unwrap();
        b.apply(&Command::MergeParagraphs { paragraph }).unwrap();
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        let node = text_node(b.view().unwrap(), "TwoThreex");
        b.apply(&Command::SplitParagraph { at: at(node, 3) })
            .unwrap();
        // The new paragraph is like its own region's, not the control before it.
        format_all(&mut b, "First", bold());
        let xml = agreed(&mut a, &mut b);
        assert_eq!(bold_text(&xml), "First", "{xml}");
        assert_eq!(xml.matches("<w:jc").count(), 1, "{xml}");
    }
}

#[test]
fn a_control_a_link_hides_returns_after_an_edit_in_its_text() {
    let inline = r#"<w:p><w:r><w:t>Name </w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#;
    for body in [inline, ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (_, mut a, mut b) = pair(body);
        type_in(&mut a, "Plain", "x");
        agreed(&mut a, &mut b);
        let node = text_node(b.view().unwrap(), "Adax");
        b.apply(&Command::SetLink {
            from: at(node, 0),
            to: at(node, 1),
            target: Some("https://example.org".into()),
        })
        .unwrap();
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        let node = text_node(a.view().unwrap(), "da");
        a.apply(&Command::ReplaceRange {
            from: at(node, 0),
            to: at(node, 1),
            text: "D".into(),
            track: None,
        })
        .unwrap();
        assert!(!agreed(&mut a, &mut b).contains("<w:sdt>"));
        b.undo().unwrap();
        let xml = agreed(&mut a, &mut b);
        assert!(xml.contains("<w:sdt>"), "{xml}");
    }
}

/// Removing a control drops its tags, and with them the namespaces they
/// declare. Its content can use those, and so can what is made from it.
#[test]
fn the_text_a_control_leaves_keeps_the_namespaces_its_tags_declared() {
    const Q: &str = r#"xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main""#;
    let properties =
        r#"<w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr>"#;
    let run = "<q:r><q:rPr><q:b/></q:rPr><q:t>Ada</q:t></q:r>";
    let paragraph = format!("<q:p><q:pPr><q:jc q:val=\"center\"/></q:pPr>{run}</q:p>");
    let around = |content: &str| {
        [
            format!("<w:sdt {Q}>{properties}<w:sdtContent>{content}</w:sdtContent></w:sdt>"),
            format!("<w:sdt>{properties}<w:sdtContent {Q}>{content}</w:sdtContent></w:sdt>"),
        ]
    };
    let blocks = around(&paragraph).map(|control| format!("{control}<w:p/>"));
    let lines = around(run).map(|control| format!("<w:p>{control}</w:p>"));
    let nested = around(&paragraph).map(|control| one_time_around(&control));
    let cells = around(&format!("<q:tc><q:tcPr/>{paragraph}</q:tc>")).map(|control| {
        let start = ONE_TIME_CELL.find("<w:sdt>").unwrap();
        let end = ONE_TIME_CELL.find("</w:sdt>").unwrap() + "</w:sdt>".len();
        format!(
            "{}{control}{}",
            &ONE_TIME_CELL[..start],
            &ONE_TIME_CELL[end..]
        )
    });
    for body in [blocks, lines, nested, cells].concat() {
        let (bytes, mut a, mut b) = pair(&body);
        let mut reads = |a: &mut Replica, text: &str| {
            let xml = agreed(a, &mut b);
            let doc = Document::open(&a.export().unwrap()).unwrap_or_else(|e| panic!("{e}: {xml}"));
            find_text(&doc, text).unwrap_or_else(|| panic!("no {text:?}: {xml}"));
            xml
        };
        type_in(&mut a, "Plain", "x");
        reads(&mut a, "Adax");
        let node = text_node(a.view().unwrap(), "Adax");
        a.apply(&Command::InsertText {
            at: at(node, 4),
            text: "y".into(),
        })
        .unwrap();
        // The second edit is in what was the nested control's outer one.
        let xml = reads(&mut a, "Adaxy");
        assert!(!xml.contains("<w:sdt"), "{xml}");
        let node = text_node(a.view().unwrap(), "Adaxy");
        a.apply(&Command::SplitParagraph { at: at(node, 2) })
            .unwrap();
        reads(&mut a, "axy");
        while a.undo().unwrap() {
            reads(&mut a, "a");
        }
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn a_filled_control_keeps_the_namespaces_of_the_paragraph_it_came_from() {
    let body = r#"<w:p><w:r><w:t>First</w:t></w:r></w:p><w:p xmlns:q="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:r><w:t>Size </w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Size"/><w:id w:val="5"/><w:temporary/><w:dropDownList><w:listItem w:displayText="Small" w:value="S"/><w:listItem w:displayText="Large" w:value="L"/></w:dropDownList></w:sdtPr><w:sdtContent><w:r><w:rPr><q:b/></w:rPr><w:t>Small</w:t></w:r></w:sdtContent></w:sdt></w:p>"#;
    for fill_first in [true, false] {
        let (_, mut a, mut b) = pair(body);
        for fills in [fill_first, !fill_first] {
            let doc = a.view().unwrap();
            let command = match fills {
                true => Command::FillContentControl {
                    control: control(doc, "Size"),
                    fill: docx_engine::Fill::Item("L".into()),
                },
                false => Command::MergeParagraphs {
                    paragraph: paragraph_around(doc, text_node(doc, "First")),
                },
            };
            a.apply(&command).unwrap();
        }
        let xml = agreed(&mut a, &mut b);
        assert!(!xml.contains("<w:sdt"), "{xml}");
        let doc = Document::open(&a.export().unwrap()).unwrap_or_else(|e| panic!("{e}: {xml}"));
        text_node(&doc, "Large");
    }
}

#[test]
fn a_line_break_or_a_picture_put_in_a_one_time_control_removes_it() {
    let block = one_time_around("<w:p><w:r><w:t>Ada</w:t></w:r></w:p>");
    let inline = r#"<w:p><w:r><w:t>Name </w:t></w:r><w:sdt><w:sdtPr><w:alias w:val="Rich"/><w:id w:val="6"/><w:temporary/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#;
    let png = entries(&generated("image"))
        .into_iter()
        .find(|(name, _)| name == "word/media/image1.png")
        .unwrap()
        .1;
    for body in [block.as_str(), inline] {
        for (picture, to) in [(false, None), (false, Some(2)), (true, None)] {
            let (bytes, mut a, mut b) = pair(body);
            let node = text_node(a.view().unwrap(), "Ada");
            let (point, to) = (at(node, 1), to.map(|end| at(node, end)));
            if picture {
                let command = Command::InsertPicture {
                    at: point,
                    to,
                    media: a.media_name(&png).unwrap(),
                    width_emu: 914400,
                    height_emu: 457200,
                    description: None,
                    id: None,
                };
                a.apply_all_with_media(&[command], &[&png]).unwrap();
            } else {
                a.apply(&Command::InsertBreak { at: point, to }).unwrap();
            }
            let xml = agreed(&mut a, &mut b);
            assert!(!xml.contains("<w:sdt>"), "{xml}");
            a.undo().unwrap();
            agreed(&mut a, &mut b);
            assert!(a.export().unwrap() == bytes);
        }
    }
}

#[test]
fn an_edit_records_a_control_as_removed_once() {
    let field = r#"<w:p><w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE \@ "yyyy" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1999</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r></w:p>"#;
    let (bytes, mut a, mut b) = pair(&one_time_around(&field.repeat(3)));
    a.apply(&Command::UpdateFields {
        now: "2026-12-21T09:00:00".into(),
        pages: None,
    })
    .unwrap();
    agreed(&mut a, &mut b);
    let saved = a.save();
    let records = saved.windows(12).filter(|w| w == b"sdt-removed/").count();
    assert_eq!(records, 1);
    a.undo().unwrap();
    agreed(&mut a, &mut b);
    assert!(a.export().unwrap() == bytes);
}

#[test]
fn nested_controls_leave_their_namespaces_in_one_order() {
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let inner = format!(
        r#"<w:sdt xmlns:q="{W}"><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><q:p><aa:r><q:t>Ada</q:t></aa:r></q:p></w:sdtContent></w:sdt>"#
    );
    let body =
        one_time_around(&inner).replacen("<w:sdt>", &format!(r#"<w:sdt xmlns:aa="{W}">"#), 1);
    // The order was random, so one pass can miss it.
    for _ in 0..20 {
        let (_, mut a, mut b) = pair(&body);
        // The first two letters each remove a control. The third rebuilds only
        // the paragraph.
        for text in ["x", "y", "z"] {
            let node = text_node(a.view().unwrap(), "da");
            let (at, text) = (at(node, 0), text.into());
            a.apply(&Command::InsertText { at, text }).unwrap();
            agreed(&mut a, &mut b);
        }
        assert!(a.export().unwrap() == b.export().unwrap());
    }
}

/// What Word 16.115.3 keeps after `x` is typed at the end of each text.
#[test]
fn an_edit_changes_only_the_innermost_control_around_it() {
    let run = |text: &str| format!(r#"<w:r><w:t xml:space="preserve">{text}</w:t></w:r>"#);
    let paragraph = |content: &str| format!("<w:p>{content}</w:p>");
    let sdt = |alias: &str, content: &str| {
        let temporary = alias.replace("Once", "<w:temporary/>").replace("Kept", "");
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="{alias}"/>{temporary}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    let once = |content: &str| sdt("Once", content);
    let kept = |content: &str| sdt("Kept", content);
    let body = [
        once(&once(&paragraph(&run("Jan")))),
        once(&format!(
            "{}{}",
            paragraph(&run("Kim")),
            kept(&paragraph(&run("Leo")))
        )),
        once(&format!(
            "{}<w:p/>",
            table_of(&[&paragraph(&run("Max")), &paragraph(&run("T2"))])
        )),
        once(&paragraph(&format!("{}{}", run("say"), kept(&run("Ned"))))),
        kept(&once(&paragraph(&run("Dee")))),
        "<w:p/>".to_string(),
    ]
    .concat();
    for (text, removed) in [
        ("Jan", 1),
        ("Kim", 1),
        ("Leo", 0),
        ("Max", 1),
        ("say", 1),
        ("Ned", 0),
        ("Dee", 1),
    ] {
        let (bytes, mut a, mut b) = pair(&body);
        let mut left = part(&bytes, "word/document.xml")
            .matches("<w:temporary/>")
            .count();
        let node = text_node(a.view().unwrap(), text);
        let at = at(node, text.len());
        let text = "x".into();
        a.apply(&Command::InsertText { at, text }).unwrap();
        left -= removed;
        let xml = agreed(&mut a, &mut b);
        assert_eq!(xml.matches("<w:temporary/>").count(), left, "{xml}");
        assert_eq!(xml.matches("Kept").count(), 3, "{xml}");
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn a_table_edit_that_names_a_missing_node_is_refused() {
    let (bytes, mut a, _) = pair(ONE_TIME_CELL);
    let missing: NodeId = "n9999".parse().unwrap();
    for command in [
        Command::InsertRow {
            row: missing,
            below: true,
            like: None,
        },
        Command::InsertColumn {
            table: missing,
            index: 0,
            like: 0,
        },
        Command::RemoveColumn {
            table: missing,
            index: 0,
        },
    ] {
        assert!(a.apply(&command).is_err());
        assert!(a.export().unwrap() == bytes);
    }
}

#[test]
fn removing_a_bookmark_beside_a_removed_control_keeps_the_one_around_it() {
    let inner = r#"<w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="5"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt>"#;
    let mark = r#"<w:bookmarkStart w:id="1" w:name="Mark"/><w:bookmarkEnd w:id="1"/>"#;
    let line = format!("<w:p>{inner}{mark}<w:r><w:t>Tail</w:t></w:r></w:p>");
    let (_, mut a, mut b) = pair(&one_time_around(&line));
    type_in(&mut a, "Plain", "x");
    assert!(!agreed(&mut a, &mut b).contains("Plain"));
    let (from, to) = {
        let doc = a.view().unwrap();
        (at(text_node(doc, "Adax"), 4), at(text_node(doc, "Tail"), 0))
    };
    a.apply(&Command::ReplaceRange {
        from,
        to,
        text: String::new(),
        track: None,
    })
    .unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(
        xml.contains("Rich") && !xml.contains("bookmarkStart"),
        "{xml}"
    );
}

#[test]
fn styling_a_paragraph_that_lost_its_mark_keeps_the_control_around_it() {
    for body in [ONE_TIME_BLOCK, ONE_TIME_CELL] {
        let (bytes, mut a, mut b) = pair(&body.replace("Ada", "OneTwo"));
        let mut typist = Replica::join(3, &bytes, &a.save()).unwrap();
        type_in(&mut typist, "Plain", "x");
        agreed(&mut a, &mut typist);
        let node = text_node(a.view().unwrap(), "OneTwox");
        a.apply(&Command::SplitParagraph { at: at(node, 3) })
            .unwrap();
        agreed(&mut a, &mut b);
        join_from_both_sides(&mut a, &mut b);
        agreed(&mut a, &mut b);
        agreed(&mut a, &mut typist);
        typist.undo().unwrap();
        assert!(agreed(&mut a, &mut typist).contains("<w:sdt>"));
        let node = text_node(a.view().unwrap(), "Two");
        let paragraph = paragraph_around(a.view().unwrap(), node);
        a.apply(&Command::SetList {
            from: Point::Start { start: paragraph },
            to: Point::End { end: paragraph },
            kind: Some(docx_engine::ListKind::Bullet),
        })
        .unwrap();
        let xml = agreed(&mut a, &mut typist);
        assert!(
            xml.contains("<w:sdt>") && xml.contains("<w:numPr>"),
            "{xml}"
        );
    }
}

/// Paragraphs `Before`, `Ada` and `After`, each with its own alignment, the
/// second in a one-time control with `props`.
fn one_time_between(props: &str) -> String {
    let aligned = |text: &str, to: &str| {
        format!(r#"<w:p><w:pPr><w:jc w:val="{to}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#)
    };
    format!(
        r#"{}<w:sdt><w:sdtPr><w:alias w:val="Between"/><w:id w:val="9"/><w:temporary/>{props}</w:sdtPr><w:sdtContent>{}</w:sdtContent></w:sdt>{}<w:p/>"#,
        aligned("Before", "left"),
        aligned("Ada", "center"),
        aligned("After", "right"),
    )
}

/// Replaces from `from`'s offset to `to`'s, each named by its text.
fn replace_between(
    replica: &mut Replica,
    (from, a): (&str, usize),
    (to, b): (&str, usize),
    text: &str,
    track: Option<docx_engine::Track>,
) -> Result<(), docx_engine_yrs::CollabError> {
    let doc = replica.view().unwrap();
    let (from, to) = (at(text_node(doc, from), a), at(text_node(doc, to), b));
    replica.apply(&Command::ReplaceRange {
        from,
        to,
        text: text.into(),
        track,
    })
}

/// What the paragraphs of the body read, with the alignment each states.
fn aligned_paragraphs(xml: &str) -> Vec<(String, String)> {
    xml.split("<w:p>")
        .skip(1)
        .map(|p| {
            let text = runs(p).into_iter().map(|(text, _)| text).collect();
            let to = p.split(r#"<w:jc w:val=""#).nth(1).unwrap_or_default();
            (text, to.split('"').next().unwrap().to_string())
        })
        .filter(|(text, _): &(String, String)| !text.is_empty())
        .collect()
}

/// The clause removes the control, so nothing stands between its paragraphs
/// and those around it (ECMA-376 Part 1, §17.5.2.43). The first paragraph's
/// properties stay, as in Word.
#[test]
fn a_removed_one_time_controls_paragraphs_join_those_around_it() {
    let read = |xml: &str| -> Vec<String> {
        aligned_paragraphs(xml)
            .into_iter()
            .map(|(text, to)| format!("{text}:{to}"))
            .collect()
    };
    let tracked = || docx_engine::Track {
        author: "Ada".into(),
        date: "2026-12-27T00:00:00Z".into(),
    };
    for props in ["", "<w:text/>"] {
        for (from, to, text, want) in [
            (
                ("Before", 6),
                ("Adax", 0),
                "",
                vec!["BeforeAdax:left", "After:right"],
            ),
            (
                ("Adax", 4),
                ("After", 0),
                "",
                vec!["Before:left", "AdaxAfter:center"],
            ),
            (("Before", 3), ("After", 2), "+", vec!["Bef+ter:left"]),
        ] {
            let (bytes, mut a, mut b) = pair(&one_time_between(props));
            type_in(&mut a, "Between", "x");
            agreed(&mut a, &mut b);
            let typed = a.export().unwrap();
            replace_between(&mut a, from, to, text, None).unwrap();
            let joined = agreed(&mut a, &mut b);
            assert_eq!(read(&joined), want, "{props}");
            // Reopening first gives the same document.
            let mut again = Replica::seed(9, &typed).unwrap();
            replace_between(&mut again, from, to, text, None).unwrap();
            let again = part(&again.export().unwrap(), "word/document.xml");
            assert_eq!(read(&again), want, "{props}: reopened");
            // One undo for the join, and one for the typing.
            a.undo().unwrap();
            agreed(&mut a, &mut b);
            assert_eq!(a.export().unwrap(), typed, "{props}");
            a.undo().unwrap();
            agreed(&mut a, &mut b);
            assert_eq!(a.export().unwrap(), bytes, "{props}");
            a.redo().unwrap();
            a.redo().unwrap();
            assert_eq!(read(&agreed(&mut a, &mut b)), want, "{props}: redone");

            let mut track = Replica::seed(1, &typed).unwrap();
            replace_between(&mut track, from, to, text, Some(tracked())).unwrap();
            let track = part(&track.export().unwrap(), "word/document.xml");
            let (_, mut a, mut b) = pair(&one_time_between(props));
            type_in(&mut a, "Between", "x");
            replace_between(&mut a, from, to, text, Some(tracked())).unwrap();
            let live = agreed(&mut a, &mut b);
            assert_eq!(
                live.matches("<w:del ").count(),
                track.matches("<w:del ").count(),
                "{props}"
            );
            assert_eq!(read(&live), read(&track), "{props}: tracked");
        }
    }
}

const DATE: &str = r#"<w:date><w:dateFormat w:val="yyyy-MM-dd"/><w:lid w:val="en-US"/></w:date>"#;
const LIST: &str =
    r#"<w:dropDownList><w:listItem w:displayText="Red" w:value="r"/></w:dropDownList>"#;
const CHECK: &str = r#"<w14:checkbox xmlns:w14="http://schemas.microsoft.com/office/word/2010/wordml"><w14:checked w14:val="0"/><w14:checkedState w14:val="2612" w14:font="MS Gothic"/><w14:uncheckedState w14:val="2610" w14:font="MS Gothic"/></w14:checkbox>"#;

/// A one-time form that shows `Pick` in italics, in a line or around a
/// paragraph, between `Due ` and ` end`.
fn one_time_form(kind: &str, block: bool) -> String {
    let run = r#"<w:r><w:rPr><w:i/></w:rPr><w:t>Pick</w:t></w:r>"#;
    let around = |text: &str| format!(r#"<w:r><w:t xml:space="preserve">{text}</w:t></w:r>"#);
    let form = |content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="Form"/><w:id w:val="9"/><w:temporary/>{kind}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    match block {
        false => format!(
            "<w:p>{}{}{}</w:p>",
            around("Due "),
            form(run),
            around(" end")
        ),
        true => format!(
            r#"<w:p>{}</w:p>{}<w:p>{}</w:p>"#,
            around("Due "),
            form(&format!(
                r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr>{run}</w:p>"#
            )),
            around(" end")
        ),
    }
}

fn fill(replica: &mut Replica, alias: &str, fill: docx_engine::Fill) {
    let control = control(replica.view().unwrap(), alias);
    replica
        .apply(&Command::FillContentControl { control, fill })
        .unwrap();
}

fn date(value: &str) -> docx_engine::Fill {
    docx_engine::Fill::Date(value.into())
}

fn body_text(xml: &str) -> String {
    runs(xml).into_iter().map(|(text, _)| text).collect()
}

/// What a fill leaves once the control is gone is text like any other: it is
/// typed in, formatted and deleted, and joins what is around it.
#[test]
fn the_value_a_one_time_form_leaves_is_edited_as_text() {
    for (kind, value, shown) in [
        (DATE, date("2026-12-27"), "2026-12-27"),
        (LIST, docx_engine::Fill::Item("r".into()), "Red"),
        (CHECK, docx_engine::Fill::Checked(true), "\u{2612}"),
    ] {
        for block in [false, true] {
            let what = format!("{shown}, block {block}");
            let (bytes, mut a, mut b) = pair(&one_time_form(kind, block));
            fill(&mut a, "Form", value.clone());
            let filled = agreed(&mut a, &mut b);
            assert!(!filled.contains("<w:sdt>"), "{what}: {filled}");
            assert_eq!(body_text(&filled), format!("Due {shown} end"), "{what}");
            assert!(
                filled.contains(r#"<w:rPr><w:i/></w:rPr><w:t"#),
                "{what}: {filled}"
            );
            assert_eq!(
                filled.contains(r#"<w:jc w:val="center"/>"#),
                block,
                "{what}"
            );
            let end = shown.chars().count();
            replace_between(&mut a, (shown, end), (shown, end), "!", None).unwrap();
            let typed = format!("{shown}!");
            assert_eq!(
                body_text(&agreed(&mut a, &mut b)),
                format!("Due {typed} end"),
                "{what}"
            );
            format_all(&mut a, &typed, bold());
            assert_eq!(bold_text(&agreed(&mut a, &mut b)), typed, "{what}");
            replace_between(&mut a, ("Due ", 4), (" end", 0), "", None).unwrap();
            let cleared = agreed(&mut a, &mut b);
            assert_eq!(body_text(&cleared), "Due  end", "{what}");
            assert!(
                !cleared.contains("<w:sdt>"),
                "{what}: a cleared value brings nothing back"
            );
            for _ in 0..3 {
                a.undo().unwrap();
                agreed(&mut a, &mut b);
            }
            assert_eq!(agreed(&mut a, &mut b), filled, "{what}");
            a.undo().unwrap();
            agreed(&mut a, &mut b);
            assert_eq!(a.export().unwrap(), bytes, "{what}: undone");
            a.redo().unwrap();
            assert_eq!(agreed(&mut a, &mut b), filled, "{what}: redone");
        }
    }
}

/// Text typed at the start of a line takes after the value a form there left,
/// as it does after any text a line starts with.
#[test]
fn typing_before_a_value_that_starts_a_line_takes_after_it() {
    let due = r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#;
    let body = one_time_form(DATE, false).replace(due, "");
    let (_, mut a, mut b) = pair(&body);
    fill(&mut a, "Form", date("2026-12-27"));
    let start = paragraph_with(a.view().unwrap(), " end");
    let (at, text) = (Point::Start { start }, "+".into());
    a.apply(&Command::InsertText { at, text }).unwrap();
    let xml = agreed(&mut a, &mut b);
    let value = r#"<w:rPr><w:i/></w:rPr><w:t xml:space="preserve">+2026-12-27</w:t>"#;
    assert!(xml.contains(value), "{xml}");
}

/// Fills made at once both stay, as typing in one text control does. The
/// form returns once nothing of either is left.
#[test]
fn two_fills_of_a_one_time_form_both_stay() {
    for block in [false, true] {
        let (bytes, mut a, mut b) = pair(&one_time_form(DATE, block));
        fill(&mut a, "Form", date("2026-01-01"));
        fill(&mut b, "Form", date("2026-02-02"));
        let both = agreed(&mut a, &mut b);
        assert!(
            !both.contains("<w:sdt>") && !both.contains("Pick"),
            "{both}"
        );
        assert!(
            both.contains("2026-01-01") && both.contains("2026-02-02"),
            "{both}"
        );
        a.undo().unwrap();
        let one = agreed(&mut a, &mut b);
        assert_eq!(body_text(&one), "Due 2026-02-02 end");
        assert!(!one.contains("<w:sdt>"), "{one}");
        b.undo().unwrap();
        agreed(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// Text someone typed in the value outlives an undo of the fill. The form
/// cannot hold it, so a block form stays removed until it goes.
#[test]
fn undoing_a_fill_keeps_what_someone_else_typed_in_the_value() {
    for block in [false, true] {
        let (bytes, mut a, mut b) = pair(&one_time_form(DATE, block));
        fill(&mut a, "Form", date("2026-01-01"));
        agreed(&mut a, &mut b);
        replace_between(&mut b, ("2026-01-01", 10), ("2026-01-01", 10), "x", None).unwrap();
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        let left = agreed(&mut a, &mut b);
        assert!(body_text(&left).contains('x'), "{left}");
        assert_eq!(left.contains("<w:sdt>"), !block, "{left}");
        b.undo().unwrap();
        agreed(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// A join across the edge of a removed control rests on the removal, so the
/// control stays removed while the join stands, whoever undoes their typing.
#[test]
fn a_join_across_a_removed_controls_edge_keeps_it_removed() {
    for (from, to, want) in [
        (
            ("Before", 6),
            ("Adax", 0),
            vec![("BeforeAda", "left"), ("After", "right")],
        ),
        (
            ("Adax", 4),
            ("After", 0),
            vec![("Before", "left"), ("AdaAfter", "center")],
        ),
    ] {
        let (bytes, mut a, mut b) = pair(&one_time_between(""));
        type_in(&mut a, "Between", "x");
        agreed(&mut a, &mut b);
        replace_between(&mut b, from, to, "", None).unwrap();
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        let joined = agreed(&mut a, &mut b);
        assert!(!joined.contains("<w:sdt>"), "{joined}");
        let read = aligned_paragraphs(&joined);
        let read: Vec<_> = read.iter().map(|(t, a)| (t.as_str(), a.as_str())).collect();
        assert_eq!(read, want);
        b.undo().unwrap();
        agreed(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// A join takes the file's paragraph mark, which carries the whole-value
/// format of a plain-text control. Its text keeps the format, as in Word, and
/// text joined onto it does not take it.
#[test]
fn a_join_leaves_each_side_of_a_removed_controls_edge_its_format() {
    for (from, to) in [(("Before", 6), ("Adax", 0)), (("Adax", 4), ("After", 0))] {
        let (_, mut a, mut b) = pair(&one_time_between("<w:text/>"));
        format_all(&mut a, "Ada", bold());
        type_in(&mut a, "Between", "x");
        let adax = text_node(a.view().unwrap(), "Adax");
        a.apply(&Command::FormatRange {
            from: at(adax, 1),
            to: at(adax, 2),
            format: docx_engine::Format {
                bold: Some(false),
                ..Default::default()
            },
        })
        .unwrap();
        let shown = |replica: &mut Replica| {
            let doc = replica.view().unwrap();
            (text_node(doc, "A"), text_node(doc, "ax"))
        };
        let (first, last) = shown(&mut a);
        let point = |(text, offset): (&str, usize), doc: &Document| match text {
            "Adax" if offset == 0 => at(first, 0),
            "Adax" => at(last, 2),
            _ => at(text_node(doc, text), offset),
        };
        let doc = a.view().unwrap();
        let (from, to) = (point(from, doc), point(to, doc));
        a.apply(&Command::ReplaceRange {
            from,
            to,
            text: String::new(),
            track: None,
        })
        .unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Aax");
    }
}

fn author() -> docx_engine::Track {
    docx_engine::Track {
        author: "Ada".into(),
        date: "2026-12-27T00:00:00Z".into(),
    }
}

/// An edit across the value a fill left records what it does after a reopen.
#[test]
fn an_edit_passes_over_a_filled_one_time_form() {
    for block in [false, true] {
        let (_, mut a, mut b) = pair(&one_time_form(DATE, block));
        fill(&mut a, "Form", date("2026-12-27"));
        let mut again = Replica::seed(9, &a.export().unwrap()).unwrap();
        for replica in [&mut a, &mut again] {
            let (from, to) = (("Due ", 1), (" end", 2));
            replace_between(replica, from, to, "new", Some(author())).unwrap();
        }
        let live = agreed(&mut a, &mut b);
        let again = part(&again.export().unwrap(), "word/document.xml");
        for tag in ["<w:del ", "<w:delText", "<w:ins "] {
            assert_eq!(
                live.matches(tag).count(),
                again.matches(tag).count(),
                "{live}"
            );
        }
        assert!(
            !live.contains("Pick") && !live.contains("<w:sdt>"),
            "{live}"
        );
        assert_eq!(aligned_paragraphs(&live), aligned_paragraphs(&again));
    }
}

/// A form in another control is a control of its own: a fill leaves the outer
/// one, and an edit of the value then changes the outer one's contents.
#[test]
fn a_fill_keeps_the_one_time_control_around_the_form() {
    let run = "<w:r><w:t>Pick</w:t></w:r>";
    let form = |content: &str| {
        format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="Form"/><w:id w:val="9"/><w:temporary/>{DATE}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        )
    };
    let paragraph = format!("<w:p>{run}</w:p>");
    for content in [
        format!("<w:p>{}</w:p>", form(run)),
        form(&paragraph),
        format!("<w:p/>{}<w:p/>", form(&paragraph)),
    ] {
        let (bytes, mut a, mut b) = pair(&one_time_around(&content));
        fill(&mut a, "Form", date("2026-12-27"));
        let filled = agreed(&mut a, &mut b);
        assert_eq!(filled.matches("<w:sdt>").count(), 1, "{filled}");
        assert_eq!(body_text(&filled), "Before2026-12-27After");
        let end = ("2026-12-27", 10);
        replace_between(&mut b, end, end, "!", None).unwrap();
        let typed = agreed(&mut a, &mut b);
        assert!(!typed.contains("<w:sdt>"), "{typed}");
        b.undo().unwrap();
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// Forms next to each other leave paragraphs that join each other.
#[test]
fn values_of_adjacent_one_time_forms_join() {
    let form = |alias: &str| {
        one_time_form(DATE, true)
            .replace(r#"w:val="Form""#, &format!(r#"w:val="{alias}""#))
            .split_once("<w:sdt>")
            .map(|(_, rest)| format!("<w:sdt>{}", rest.split_once("</w:sdt>").unwrap().0))
            .unwrap()
            + "</w:sdt>"
    };
    let (bytes, mut a, mut b) = pair(&format!("{}{}<w:p/>", form("One"), form("Two")));
    fill(&mut a, "Two", date("2026-02-02"));
    fill(&mut a, "One", date("2026-01-01"));
    let (one, two) = (("2026-01-01", 10), ("2026-02-02", 0));
    replace_between(&mut a, one, two, "", None).unwrap();
    let joined = agreed(&mut a, &mut b);
    assert_eq!(
        aligned_paragraphs(&joined),
        [("2026-01-012026-02-02".to_string(), "center".to_string())]
    );
    for _ in 0..3 {
        a.undo().unwrap();
        agreed(&mut a, &mut b);
    }
    assert_eq!(a.export().unwrap(), bytes);
}

/// A control that is still shown keeps its edge, and so does a table, until
/// it is removed too.
#[test]
fn a_removed_control_joins_nothing_across_what_is_still_there() {
    let shown = one_time_between("").replace("<w:temporary/>", "");
    let (_, mut a, _) = pair(&shown);
    type_in(&mut a, "Between", "x");
    assert!(replace_between(&mut a, ("Before", 6), ("Adax", 0), "", None).is_err());

    let table = table_of(&["<w:p/>", "<w:p/>"]);
    let body = one_time_between("").replace("<w:sdt>", &format!("{table}<w:sdt>"));
    let (_, mut a, mut b) = pair(&body);
    type_in(&mut a, "Between", "x");
    agreed(&mut a, &mut b);
    let merge = |replica: &mut Replica| {
        let paragraph = paragraph_with(replica.view().unwrap(), "Before");
        replica.apply(&Command::MergeParagraphs { paragraph })
    };
    assert!(merge(&mut a).is_err());
    let node = first_table(a.view().unwrap());
    a.apply(&Command::RemoveNode { node }).unwrap();
    agreed(&mut a, &mut b);
    merge(&mut a).unwrap();
    let joined = agreed(&mut a, &mut b);
    assert_eq!(aligned_paragraphs(&joined)[0].0, "BeforeAdax");
    a.undo().unwrap();
    a.undo().unwrap();
    agreed(&mut a, &mut b);
    assert!(merge(&mut a).is_err(), "the table is back");
}

/// A comment on a form stays on its value, and one across a removed edge
/// keeps both its ends when the paragraphs join.
#[test]
fn comments_stay_on_a_filled_value_and_across_a_join() {
    let comment = |replica: &mut Replica, from: Point, to: Point| {
        let (text, by) = ("Note".to_string(), author());
        replica
            .apply(&Command::AddComment {
                from,
                to,
                text,
                by,
                initials: None,
                id: None,
            })
            .unwrap();
    };
    let commented = |xml: &str| {
        let from = xml.find("<w:commentRangeStart").unwrap();
        let to = xml.find("<w:commentRangeEnd").unwrap();
        body_text(&xml[from..to])
    };
    let (_, mut a, mut b) = pair(&one_time_form(DATE, false));
    let form = control(a.view().unwrap(), "Form");
    let (from, to) = (Point::Before { before: form }, Point::After { after: form });
    comment(&mut a, from, to);
    fill(&mut a, "Form", date("2026-12-27"));
    assert_eq!(commented(&agreed(&mut a, &mut b)), "2026-12-27");

    let (_, mut a, mut b) = pair(&one_time_between(""));
    type_in(&mut a, "Between", "x");
    let doc = a.view().unwrap();
    let ends = (
        at(text_node(doc, "Before"), 2),
        at(text_node(doc, "Adax"), 2),
    );
    comment(&mut a, ends.0, ends.1);
    let before = agreed(&mut a, &mut b);
    replace_between(&mut b, ("fore", 4), ("Ad", 0), "", None).unwrap();
    assert_eq!(commented(&agreed(&mut a, &mut b)), "foreAd");
    b.undo().unwrap();
    assert_eq!(agreed(&mut a, &mut b), before);
}

/// A form's value stays in the link the form was in.
#[test]
fn the_value_a_form_in_a_link_leaves_stays_in_the_link() {
    let body = one_time_form(DATE, false)
        .replace("<w:sdt>", r#"<w:hyperlink w:anchor="here"><w:sdt>"#)
        .replace("</w:sdt>", "</w:sdt></w:hyperlink>");
    let (bytes, mut a, mut b) = pair(&body);
    fill(&mut a, "Form", date("2026-12-27"));
    let end = ("2026-12-27", 10);
    replace_between(&mut a, end, end, "!", None).unwrap();
    let xml = agreed(&mut a, &mut b);
    let link = &xml[xml.find("<w:hyperlink").unwrap()..xml.find("</w:hyperlink>").unwrap()];
    assert_eq!(body_text(link), "2026-12-27!", "{xml}");
    a.undo().unwrap();
    a.undo().unwrap();
    agreed(&mut a, &mut b);
    assert_eq!(a.export().unwrap(), bytes);
}

/// Typing in a value a form left, and in a paragraph joined across a removed
/// control's edge, redraws that paragraph alone.
#[test]
fn typing_in_what_a_removed_control_left_rebuilds_only_its_paragraph() {
    for block in [false, true] {
        let mut a = Replica::seed(1, &with_body(&one_time_form(DATE, block))).unwrap();
        fill(&mut a, "Form", date("2026-12-27"));
        a.take_redraw().unwrap();
        let end = ("2026-12-27", 10);
        replace_between(&mut a, end, end, "!", None).unwrap();
        let redraw = a.take_redraw().unwrap();
        assert!(matches!(redraw, Redraw::Splices(_)), "{redraw:?}");
    }
    let mut a = Replica::seed(1, &with_body(&one_time_between(""))).unwrap();
    type_in(&mut a, "Between", "x");
    replace_between(&mut a, ("Before", 6), ("Adax", 0), "", None).unwrap();
    a.take_redraw().unwrap();
    for (text, at) in [("Before", 3), ("Adax", 2)] {
        replace_between(&mut a, (text, at), (text, at), "-", None).unwrap();
        let redraw = a.take_redraw().unwrap();
        assert!(matches!(redraw, Redraw::Splices(_)), "{redraw:?}");
    }
}

/// A join across a removed control's edge holds whatever is left of the
/// control's paragraphs, so undoing the edits around it does not end it.
#[test]
fn a_join_stands_when_someone_undoes_what_they_did_around_it() {
    let two = one_time_between("").replace(
        "</w:sdtContent>",
        "<w:p><w:r><w:t>Second</w:t></w:r></w:p></w:sdtContent>",
    );
    let (bytes, mut a, mut b) = pair(&two);
    replace_between(&mut a, ("Ada", 0), ("Ada", 3), "", None).unwrap();
    agreed(&mut a, &mut b);
    let paragraph = paragraph_with(b.view().unwrap(), "Before");
    b.apply(&Command::MergeParagraphs { paragraph }).unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    let joined = agreed(&mut a, &mut b);
    assert!(!joined.contains("<w:sdt>"), "{joined}");
    assert_eq!(aligned_paragraphs(&joined)[0].0, "BeforeAda");
    b.undo().unwrap();
    agreed(&mut a, &mut b);
    assert_eq!(a.export().unwrap(), bytes);

    // A join inside the control crosses no edge of it.
    type_in(&mut a, "Between", "x");
    agreed(&mut a, &mut b);
    let paragraph = paragraph_with(b.view().unwrap(), "Ada");
    b.apply(&Command::MergeParagraphs { paragraph }).unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    let joined = agreed(&mut a, &mut b);
    assert!(joined.contains("<w:sdt>"), "{joined}");

    let (bytes, mut a, mut b) = pair(&one_time_between(""));
    type_in(&mut a, "Between", "x");
    let node = text_node(a.view().unwrap(), "Adax");
    a.apply(&Command::SplitParagraph { at: at(node, 2) })
        .unwrap();
    agreed(&mut a, &mut b);
    replace_between(&mut b, ("Before", 6), ("Ad", 2), "", None).unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    a.undo().unwrap();
    let joined = agreed(&mut a, &mut b);
    assert!(!joined.contains("<w:sdt>"), "{joined}");
    assert_eq!(aligned_paragraphs(&joined)[0].0, "Beforea");
    b.undo().unwrap();
    agreed(&mut a, &mut b);
    assert_eq!(a.export().unwrap(), bytes);
}

/// A form returns only while its own paragraph is still there to fill.
#[test]
fn a_form_stays_removed_while_its_paragraph_is_deleted() {
    for merge in [false, true] {
        let (bytes, mut a, mut b) = pair(&one_time_form(DATE, true));
        fill(&mut a, "Form", date("2026-12-27"));
        let node = text_node(a.view().unwrap(), "2026-12-27");
        a.apply(&Command::SplitParagraph { at: at(node, 4) })
            .unwrap();
        agreed(&mut a, &mut b);
        if merge {
            replace_between(&mut a, ("2026", 0), ("2026", 4), "", None).unwrap();
            agreed(&mut a, &mut b);
            let doc = b.view().unwrap();
            let next = paragraph_with(doc, "-12-27");
            let body = &doc
                .node(doc.node(next).unwrap().parent.unwrap())
                .unwrap()
                .children;
            let paragraph = body[body.iter().position(|&id| id == next).unwrap() - 1];
            b.apply(&Command::MergeParagraphs { paragraph }).unwrap();
        } else {
            replace_between(&mut b, ("Due ", 4), ("2026", 4), "", None).unwrap();
        }
        agreed(&mut a, &mut b);
        while a.undo().unwrap() {
            agreed(&mut a, &mut b);
        }
        let left = agreed(&mut a, &mut b);
        assert!(!left.contains("<w:sdt>"), "{left}");
        assert_eq!(body_text(&left), "Due  end");
        b.undo().unwrap();
        let back = agreed(&mut a, &mut b);
        if merge {
            assert_eq!(a.export().unwrap(), bytes);
        } else {
            // The text comes back with the deletion of it undone, as anywhere.
            assert_eq!(body_text(&back), "Due 2026 end");
        }
    }
}

fn paragraph_after(doc: &Document, text: &str) -> NodeId {
    let paragraph = paragraph_with(doc, text);
    let siblings = &(doc
        .node(doc.node(paragraph).unwrap().parent.unwrap())
        .unwrap())
    .children;
    siblings[siblings.iter().position(|&id| id == paragraph).unwrap() + 1]
}

/// Text put in across a removed control's edge reads like the text it takes
/// after, as it does once the file is reopened.
#[test]
fn text_put_in_across_a_removed_controls_edge_takes_the_format_beside_it() {
    let join = (("Adax", 4), ("After", 0), "", None);
    for edits in [
        vec![(("Adax", 2), ("After", 2), "+", Some(author()))],
        vec![(("Before", 2), ("Adax", 2), "+", Some(author()))],
        vec![(("Adax", 2), ("After", 2), "+", None)],
        vec![(("Before", 2), ("Adax", 2), "+", None)],
        vec![join.clone(), (("After", 0), ("After", 5), "+", None)],
        vec![join.clone(), (("After", 0), ("After", 0), "+", None)],
        vec![join.clone(), (("Adax", 4), ("Adax", 4), "+", None)],
        vec![join, (("Adax", 0), ("After", 5), "", None)],
    ] {
        let (_, mut a, mut b) = pair(&one_time_between("<w:text/>"));
        format_all(&mut a, "Ada", bold());
        type_in(&mut a, "Between", "x");
        let mut again = Replica::seed(9, &a.export().unwrap()).unwrap();
        for (from, to, text, track) in &edits {
            replace_between(&mut a, *from, *to, text, track.clone()).unwrap();
            replace_between(&mut again, *from, *to, text, track.clone()).unwrap();
        }
        if edits.last().unwrap().2.is_empty() {
            for replica in [&mut a, &mut again] {
                let start = paragraph_after(replica.view().unwrap(), "Before");
                let (at, text) = (Point::Start { start }, "+".into());
                replica.apply(&Command::InsertText { at, text }).unwrap();
            }
        }
        let live = bold_text(&agreed(&mut a, &mut b));
        let again = part(&again.export().unwrap(), "word/document.xml");
        assert_eq!(live, bold_text(&again), "{edits:?}");
        while a.undo().unwrap() {}
        agreed(&mut a, &mut b);
    }
}

/// The value a form in a link leaves can be taken out of the link.
#[test]
fn a_link_is_removed_from_the_value_a_form_leaves() {
    let body = one_time_form(DATE, false)
        .replace("<w:sdt>", r#"<w:hyperlink w:anchor="here"><w:sdt>"#)
        .replace("</w:sdt>", "</w:sdt></w:hyperlink>");
    let (_, mut a, mut b) = pair(&body);
    fill(&mut a, "Form", date("2026-12-27"));
    let node = text_node(a.view().unwrap(), "2026-12-27");
    let (from, to, target) = (at(node, 0), at(node, 10), None);
    a.apply(&Command::SetLink { from, to, target }).unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(!xml.contains("<w:hyperlink"), "{xml}");
}

/// A table that was alone in a one-time control leaves nothing between the
/// paragraphs around it.
#[test]
fn paragraphs_join_across_a_removed_table_that_was_in_a_one_time_control() {
    let table = one_time_around(&table_of(&["<w:p/>"]));
    let table = &table[table.find("<w:sdt>").unwrap()..table.find("</w:sdt>").unwrap() + 8];
    let body = one_time_between("");
    for (body, from, to, want) in [
        (
            body.replace("<w:sdt>", &format!("{table}<w:sdt>")),
            ("Before", 6),
            ("Adax", 0),
            "BeforeAdax",
        ),
        (
            body.replace("</w:sdt>", &format!("</w:sdt>{table}")),
            ("Adax", 4),
            ("After", 0),
            "AdaxAfter",
        ),
    ] {
        let (bytes, mut a, mut b) = pair(&body);
        type_in(&mut a, "Between", "x");
        let node = first_table(a.view().unwrap());
        a.apply(&Command::RemoveNode { node }).unwrap();
        agreed(&mut a, &mut b);
        replace_between(&mut a, from, to, "", None).unwrap();
        let joined = aligned_paragraphs(&agreed(&mut a, &mut b));
        assert!(joined.iter().any(|(text, _)| text == want), "{joined:?}");
        while a.undo().unwrap() {
            agreed(&mut a, &mut b);
        }
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// The paragraph a form's value is written in is no client's, so a client
/// with any id can split it.
#[test]
fn a_client_numbered_zero_splits_a_filled_form() {
    let bytes = with_body(&one_time_form(DATE, true));
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(0, &bytes, &a.save()).unwrap();
    fill(&mut a, "Form", date("2026-12-27"));
    agreed(&mut a, &mut b);
    let node = text_node(b.view().unwrap(), "2026-12-27");
    b.apply(&Command::SplitParagraph { at: at(node, 5) })
        .unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(!xml.contains("<w:sdt>"), "{xml}");
    assert_eq!(xml.matches("</w:p>").count(), 4, "{xml}");
}

/// A bold plain-text value `Adax` that a one-time control left.
fn bold_adax() -> (Vec<u8>, Replica, Replica) {
    let (bytes, mut a, mut b) = pair(&one_time_between("<w:text/>"));
    format_all(&mut a, "Ada", bold());
    type_in(&mut a, "Between", "x");
    agreed(&mut a, &mut b);
    (bytes, a, b)
}

/// The control's text keeps the control's format whatever is done to the
/// joins at its edges.
#[test]
fn the_format_of_a_removed_controls_text_outlives_each_join() {
    let edges = [(("Before", 6), ("Adax", 0)), (("Adax", 4), ("After", 0))];
    for [first, second] in [edges, [edges[1], edges[0]]] {
        let (_, mut a, mut b) = bold_adax();
        replace_between(&mut a, first.0, first.1, "", None).unwrap();
        agreed(&mut a, &mut b);
        replace_between(&mut b, second.0, second.1, "", None).unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax");
        a.undo().unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax", "{first:?}");
        a.redo().unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax", "{first:?}");
    }
    // Text that was deleted when the paragraphs joined.
    let (_, mut a, mut b) = bold_adax();
    replace_between(&mut a, ("Adax", 3), ("Adax", 4), "", None).unwrap();
    agreed(&mut a, &mut b);
    replace_between(&mut b, ("Before", 6), ("Ada", 0), "", None).unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax");
}

/// What someone else does to the control's text while paragraphs join across
/// its edge holds.
#[test]
fn a_join_leaves_what_others_do_to_the_controls_text_at_that_moment() {
    let plain = docx_engine::Format {
        bold: Some(false),
        ..Default::default()
    };
    for swap in [false, true] {
        let (_, mut a, mut b) = bold_adax();
        let (joins, other) = match swap {
            false => (&mut a, &mut b),
            true => (&mut b, &mut a),
        };
        replace_between(joins, ("Before", 6), ("Adax", 0), "", None).unwrap();
        let node = text_node(other.view().unwrap(), "Adax");
        other
            .apply(&Command::FormatRange {
                from: at(node, 1),
                to: at(node, 2),
                format: plain,
            })
            .unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Aax", "{swap}");
        for offset in [1, 4] {
            let (_, mut a, mut b) = bold_adax();
            let (joins, other) = match swap {
                false => (&mut a, &mut b),
                true => (&mut b, &mut a),
            };
            replace_between(joins, ("Before", 6), ("Adax", 0), "", None).unwrap();
            let here = ("Adax", offset);
            replace_between(other, here, here, "+", None).unwrap();
            let bold = bold_text(&agreed(&mut a, &mut b));
            assert_eq!(bold.len(), 5, "{swap}, {offset}: {bold}");
        }
    }
}

/// Deleting a paragraph break that is already deleted changes nothing, so it
/// joins nothing either.
#[test]
fn a_repeated_tracked_deletion_records_no_join() {
    for form in [false, true] {
        let body = match form {
            true => one_time_form(DATE, true),
            false => one_time_between("").replace("Before", "Due "),
        };
        let (bytes, mut a, mut b) = pair(&body);
        let shown = match form {
            true => {
                fill(&mut a, "Form", date("2026-12-27"));
                "2026-12-27"
            }
            false => {
                type_in(&mut a, "Between", "x");
                "Adax"
            }
        };
        let edge = (("Due ", 4), (shown, 0));
        replace_between(&mut a, edge.0, edge.1, "", Some(author())).unwrap();
        agreed(&mut a, &mut b);
        replace_between(&mut b, edge.0, edge.1, "", Some(author())).unwrap();
        assert_eq!(b.history(), (0, 0));
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        a.undo().unwrap();
        agreed(&mut a, &mut b);
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// An empty paragraph a removed control leaves goes when it is joined to the
/// next, which keeps its own properties, as in any text.
#[test]
fn joining_an_emptied_paragraph_keeps_the_next_ones_properties() {
    let centered = |control: &str| {
        control
            .replace(r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#, "")
            .replace(r#"<w:r><w:t xml:space="preserve"> end</w:t></w:r>"#, "")
            .replacen("<w:p>", r#"<w:p><w:pPr><w:jc w:val="center"/></w:pPr>"#, 1)
    };
    let form = centered(&one_time_form(DATE, false));
    let typed = form.replace(DATE, "<w:text/>");
    let around = one_time_between("");
    let (before, rest) = around.split_at(around.find("<w:sdt>").unwrap());
    let after = &rest[rest.find("</w:sdt>").unwrap() + 8..];
    let prompt = one_time_between("<w:showingPlcHdr/>");
    for body in [
        prompt,
        format!("{before}{form}{after}"),
        format!("{form}{after}"),
        format!("{before}{typed}{after}"),
        format!("{typed}{after}"),
    ] {
        let (bytes, mut a, mut b) = pair(&body);
        let shown = if body.contains(DATE) {
            fill(&mut a, "Form", date("2026-12-27"));
            "2026-12-27"
        } else if body.contains("Pick") {
            replace_between(&mut a, ("Pick", 4), ("Pick", 4), "x", None).unwrap();
            "Pickx"
        } else {
            type_in(&mut a, "Between", "x");
            "x"
        };
        replace_between(&mut a, (shown, 0), (shown, shown.len()), "", None).unwrap();
        let doc = a.view().unwrap();
        let next = paragraph_with(doc, "After");
        let siblings = &(doc.node(doc.node(next).unwrap().parent.unwrap()).unwrap()).children;
        let paragraph = siblings[siblings.iter().position(|&id| id == next).unwrap() - 1];
        a.apply(&Command::MergeParagraphs { paragraph }).unwrap();
        let xml = agreed(&mut a, &mut b);
        let read = aligned_paragraphs(&xml);
        assert_eq!(read.last().unwrap(), &("After".into(), "right".into()));
        let paragraphs = body.matches("</w:p>").count();
        assert_eq!(xml.matches("</w:p>").count(), paragraphs - 1, "{xml}");
        while a.undo().unwrap() {
            agreed(&mut a, &mut b);
        }
        assert_eq!(a.export().unwrap(), bytes);
    }
}

/// Text typed before a removed control that starts a line takes after its text.
#[test]
fn typing_before_text_a_control_left_takes_after_it() {
    let due = r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#;
    let body = (one_time_form("<w:text/>", false).replace(due, ""))
        .replace("<w:showingPlcHdr/>", "")
        .replace("Pick", "Ada");
    let (_, mut a, mut b) = pair(&body);
    replace_between(&mut a, ("Ada", 3), ("Ada", 3), "x", None).unwrap();
    let start = paragraph_with(a.view().unwrap(), " end");
    let (at, text) = (Point::Start { start }, "+".into());
    a.apply(&Command::InsertText { at, text }).unwrap();
    let xml = agreed(&mut a, &mut b);
    let value = r#"<w:rPr><w:i/></w:rPr><w:t xml:space="preserve">+</w:t>"#;
    assert!(xml.contains(value), "{xml}");
}

/// Text and breaks take after what is shown beside them, and not after a form
/// that was filled there.
#[test]
fn what_goes_in_beside_a_filled_form_takes_after_what_is_shown() {
    let bold_due = r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Due "#;
    let body = one_time_form(DATE, false)
        .replace(r#"<w:r><w:t xml:space="preserve">Due "#, bold_due)
        .replace(r#"<w:r><w:t xml:space="preserve"> end</w:t></w:r>"#, "");
    let (_, mut a, mut b) = pair(&body);
    fill(&mut a, "Form", date("2026-12-27"));
    replace_between(&mut a, ("2026-12-27", 0), ("2026-12-27", 10), "", None).unwrap();
    let end = paragraph_with(a.view().unwrap(), "Due ");
    let (at, text) = (Point::End { end }, "+".into());
    a.apply(&Command::InsertText { at, text }).unwrap();
    assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Due +");

    let due = r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#;
    let (_, mut a, mut b) = pair(&one_time_form(DATE, false).replace(due, ""));
    fill(&mut a, "Form", date("2026-12-27"));
    let start = paragraph_with(a.view().unwrap(), " end");
    let (at, to) = (Point::Start { start }, None);
    a.apply(&Command::InsertBreak { at, to }).unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(xml.contains("<w:rPr><w:i/></w:rPr><w:br/>"), "{xml}");
}

/// A paragraph's text keeps its format with one record, however long it is.
#[test]
fn a_join_does_not_write_the_format_on_each_letter() {
    let added = |format: bool| {
        let body = one_time_between("<w:text/>").replace("Ada", &"A".repeat(400));
        let mut a = Replica::seed(1, &with_body(&body)).unwrap();
        if format {
            format_all(&mut a, &"A".repeat(400), bold());
        }
        type_in(&mut a, "Between", "x");
        let before = a.save().len();
        let paragraph = paragraph_with(a.view().unwrap(), "Before");
        a.apply(&Command::MergeParagraphs { paragraph }).unwrap();
        a.save().len() - before
    };
    assert!(added(true) < added(false) + 50);
}

/// Text put in past the end of a removed control in a line takes after the
/// control's text that it replaces.
#[test]
fn a_tracked_replacement_out_of_a_removed_inline_control_keeps_its_format() {
    let run = |text: &str| format!("<w:r><w:t>{text}</w:t></w:r>");
    let body = format!(
        r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent>{}</w:sdtContent></w:sdt>{}</w:p>"#,
        run("Ada"),
        run("Tail")
    );
    let (_, mut a, mut b) = pair(&body);
    format_all(&mut a, "Ada", bold());
    type_in(&mut a, "Plain", "x");
    replace_between(&mut a, ("Adax", 2), ("Tail", 2), "+", Some(author())).unwrap();
    assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Ad+");
}

/// An edit that ends where a filled form's value starts leaves the form to
/// whoever undoes the fill, and removes nothing around it.
#[test]
fn an_edit_up_to_a_filled_value_leaves_the_form_behind_it() {
    let (_, mut a, mut b) = pair(&one_time_form(DATE, false));
    fill(&mut a, "Form", date("2026-12-27"));
    agreed(&mut a, &mut b);
    replace_between(&mut b, ("Due ", 4), ("2026-12-27", 0), "", None).unwrap();
    assert_eq!(b.history(), (0, 0));
    replace_between(&mut b, ("Due ", 0), ("2026-12-27", 0), "", None).unwrap();
    replace_between(&mut b, ("2026-12-27", 2), ("2026-12-27", 2), "x", None).unwrap();
    agreed(&mut a, &mut b);
    a.undo().unwrap();
    let xml = agreed(&mut a, &mut b);
    assert!(xml.contains("<w:sdt>") && xml.contains("Pick"), "{xml}");
    assert!(body_text(&xml).contains('x'), "{xml}");
}

/// A control's format can be undone after paragraphs join across its edges.
#[test]
fn undoing_a_format_reaches_the_controls_text_through_later_joins() {
    let edges = [(("Before", 6), ("Adax", 0)), (("Adax", 4), ("After", 0))];
    for order in [[0, 1], [1, 0]] {
        for undo_after in 0..=2 {
            let (_, mut a, mut b) = pair(&one_time_between("<w:text/>"));
            format_all(&mut a, "Ada", bold());
            agreed(&mut a, &mut b);
            type_in(&mut b, "Between", "x");
            for step in 0..=2 {
                agreed(&mut a, &mut b);
                if step == undo_after {
                    a.undo().unwrap();
                    agreed(&mut a, &mut b);
                }
                if let Some(&edge) = order.get(step) {
                    let (from, to) = edges[edge];
                    replace_between(&mut b, from, to, "", None).unwrap();
                }
            }
            assert_eq!(bold_text(&agreed(&mut a, &mut b)), "", "{order:?}");
            a.redo().unwrap();
            assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax", "{order:?}");
        }
    }
}

/// A format given to the whole value while someone joins it holds.
#[test]
fn a_format_given_to_the_whole_value_during_a_join_holds() {
    let (_, mut a, mut b) = pair(&one_time_between("<w:text/>"));
    type_in(&mut a, "Between", "x");
    replace_between(&mut a, ("Before", 6), ("Adax", 0), "", None).unwrap();
    format_all(&mut b, "Ada", bold());
    assert_eq!(bold_text(&agreed(&mut a, &mut b)), "Adax");
}

/// Hidden text after a filled value is kept by an edit that starts before it.
#[test]
fn hidden_text_after_a_cleared_value_outlives_an_edit_across_it() {
    let due = r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#;
    let hidden = r#"</w:sdt><w:r><w:rPr><w:vanish/></w:rPr><w:t>Secret</w:t></w:r>"#;
    let body = one_time_form(DATE, false)
        .replace(due, "")
        .replace("</w:sdt>", hidden);
    let (_, mut a, mut b) = pair(&body);
    fill(&mut a, "Form", date("2026-12-27"));
    replace_between(&mut a, ("2026-12-27", 0), ("2026-12-27", 10), "", None).unwrap();
    let doc = a.view().unwrap();
    let from = Point::Start {
        start: paragraph_with(doc, " end"),
    };
    let to = at(text_node(doc, " end"), 2);
    let (text, track) = (String::new(), None);
    a.apply(&Command::ReplaceRange {
        from,
        to,
        text,
        track,
    })
    .unwrap();
    assert_eq!(body_text(&agreed(&mut a, &mut b)), "Secretnd");
}

/// One command's format wins or loses over its whole selection, in the text of
/// a plain-text control as in the text beside it.
#[test]
fn a_format_over_a_selection_holds_alike_in_and_beside_a_plain_control() {
    let span = |replica: &mut Replica, on: bool| {
        let doc = replica.view().unwrap();
        let (from, to) = (text_node(doc, "Before"), text_node(doc, "Ada"));
        let format = docx_engine::Format {
            bold: Some(on),
            ..Default::default()
        };
        let (from, to) = (at(from, 0), at(to, 3));
        (replica.apply(&Command::FormatRange { from, to, format })).unwrap();
    };
    let one_time = one_time_between("<w:text/>");
    let ordinary = one_time.replace("<w:temporary/>", "");
    for body in [one_time, ordinary] {
        let (_, mut a, mut b) = pair(&body);
        format_all(&mut a, "Ada", bold());
        agreed(&mut a, &mut b);
        span(&mut b, true);
        agreed(&mut a, &mut b);
        a.undo().unwrap();
        assert_eq!(bold_text(&agreed(&mut a, &mut b)), "BeforeAda");

        let (_, mut a, mut b) = pair(&body);
        format_all(&mut a, "Ada", bold());
        agreed(&mut a, &mut b);
        let italic = docx_engine::Format {
            italic: Some(true),
            ..Default::default()
        };
        format_all(&mut a, "After", italic);
        span(&mut a, true);
        span(&mut b, false);
        let bold = bold_text(&agreed(&mut a, &mut b));
        assert!(["", "BeforeAda"].contains(&bold.as_str()), "{bold}");
    }
}

#[test]
fn formatting_a_plain_control_redraws_only_its_paragraph() {
    let ordinary = INLINE.replace("<w:showingPlcHdr/>", "");
    let mut a = Replica::seed(1, &with_body(&ordinary)).unwrap();
    type_in(&mut a, "Name", "Ada");
    a.take_redraw().unwrap();
    format_all(&mut a, "Ada", bold());
    let redraw = a.take_redraw().unwrap();
    assert!(matches!(redraw, Redraw::Splices(_)), "{redraw:?}");
}

/// A caret in an emptied first paragraph goes to the start of the next when
/// someone joins the two.
#[test]
fn a_caret_in_an_emptied_first_paragraph_outlives_a_join() {
    let body = (one_time_form("<w:text/>", false))
        .replace(r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#, "")
        .replace(r#"<w:r><w:t xml:space="preserve"> end</w:t></w:r>"#, "");
    let after = "<w:p><w:r><w:t>After</w:t></w:r></w:p>";
    let (_, mut a, mut b) = pair(&format!("{body}{after}"));
    replace_between(&mut a, ("Pick", 0), ("Pick", 4), "", None).unwrap();
    agreed(&mut a, &mut b);
    let doc = a.view().unwrap();
    let next = paragraph_with(doc, "After");
    let siblings = &(doc.node(doc.node(next).unwrap().parent.unwrap()).unwrap()).children;
    let paragraph = siblings[siblings.iter().position(|&id| id == next).unwrap() - 1];
    let start = Point::Start { start: paragraph };
    let (key, token) = b.sticky(&start).unwrap().unwrap();
    a.apply(&Command::MergeParagraphs { paragraph }).unwrap();
    agreed(&mut a, &mut b);
    for replica in [&mut a, &mut b] {
        let start = paragraph_with(replica.view().unwrap(), "After");
        let (_, point) = replica.resolve(&key, &token).unwrap().unwrap();
        assert_eq!(point, Point::Start { start });
    }
}

/// What a removed control left before hidden text does not hide it from the
/// rule that keeps it.
#[test]
fn hidden_text_behind_a_removed_control_outlives_an_edit_across_it() {
    let due = r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#;
    let hidden = r#"</w:sdt><w:r><w:rPr><w:vanish/></w:rPr><w:t>Secret</w:t></w:r>"#;
    for kind in ["<w:text/>", DATE] {
        let body = one_time_form(kind, false)
            .replace(due, "")
            .replace("</w:sdt>", hidden);
        let (_, mut a, mut b) = pair(&body);
        let shown = if kind == DATE {
            fill(&mut a, "Form", date("2026-01-01"));
            fill(&mut b, "Form", date("2026-02-02"));
            agreed(&mut a, &mut b);
            b.undo().unwrap();
            agreed(&mut a, &mut b);
            "2026-01-01"
        } else {
            "Pick"
        };
        replace_between(&mut a, (shown, 0), (shown, shown.len()), "", None).unwrap();
        let doc = a.view().unwrap();
        let from = Point::Start {
            start: paragraph_with(doc, " end"),
        };
        let to = at(text_node(doc, " end"), 2);
        let (text, track) = (String::new(), None);
        (a.apply(&Command::ReplaceRange {
            from,
            to,
            text,
            track,
        }))
        .unwrap();
        assert_eq!(body_text(&agreed(&mut a, &mut b)), "Secretnd");
    }
}

/// Text typed in a paragraph Enter made after a join is formatted as it would
/// be after a reopen.
#[test]
fn a_paragraph_made_after_a_join_formats_its_text_as_a_reopened_one_does() {
    for (from, to, whole) in [
        (("Before", 6), ("Adax", 0), "BeforeAdax"),
        (("Adax", 4), ("After", 0), "AdaxAfter"),
    ] {
        let (_, mut a, mut b) = pair(&one_time_between("<w:text/>"));
        format_all(&mut a, "Ada", bold());
        type_in(&mut a, "Between", "x");
        replace_between(&mut a, from, to, "", None).unwrap();
        let doc = a.view().unwrap();
        let end = paragraph_with(doc, whole);
        a.apply(&Command::SplitParagraph {
            at: Point::End { end },
        })
        .unwrap();
        let mut again = Replica::seed(9, &a.export().unwrap()).unwrap();
        for replica in [&mut a, &mut again] {
            let doc = replica.view().unwrap();
            let before = paragraph_with(doc, whole);
            let parent = doc.node(before).unwrap().parent.unwrap();
            let siblings = &doc.node(parent).unwrap().children;
            let at = siblings.iter().position(|&id| id == before).unwrap() + 1;
            let at = Point::Start {
                start: siblings[at],
            };
            let text = "+".into();
            replica.apply(&Command::InsertText { at, text }).unwrap();
        }
        let live = agreed(&mut a, &mut b);
        let again = part(&again.export().unwrap(), "word/document.xml");
        assert_eq!(bold_text(&live), bold_text(&again), "{whole}");
    }
}

/// Text typed over hidden text alone replaces it, also where a removed control
/// held it.
#[test]
fn typing_over_the_hidden_text_a_control_left_replaces_it() {
    let hide = "<w:rPr><w:vanish/></w:rPr>";
    let body = one_time_form("<w:text/>", false)
        .replace("<w:rPr><w:i/></w:rPr>", hide)
        .replace(r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#, "")
        .replace(r#"<w:r><w:t xml:space="preserve"> end</w:t></w:r>"#, "");
    let (_, mut a, mut b) = pair(&body);
    replace_between(&mut a, ("Pick", 1), ("Pick", 2), "x", None).unwrap();
    let paragraph = paragraph_with(a.view().unwrap(), "Pxck");
    let (from, to) = (
        Point::Start { start: paragraph },
        Point::End { end: paragraph },
    );
    let (text, track) = ("+".into(), None);
    a.apply(&Command::ReplaceRange {
        from,
        to,
        text,
        track,
    })
    .unwrap();
    assert_eq!(body_text(&agreed(&mut a, &mut b)), "+");
}

/// A selection up to a value does not take in what an undone fill left there.
#[test]
fn an_edit_up_to_a_value_leaves_the_control_around_it() {
    let inline = one_time_form(DATE, false);
    let outer = r#"<w:sdt><w:sdtPr><w:alias w:val="Outer"/><w:temporary/></w:sdtPr><w:sdtContent>"#;
    let (_, mut a, mut b) = pair(&format!("{outer}{inline}</w:sdtContent></w:sdt>"));
    fill(&mut a, "Form", date("2026-01-01"));
    fill(&mut b, "Form", date("2026-02-02"));
    agreed(&mut a, &mut b);
    b.undo().unwrap();
    let before = agreed(&mut a, &mut b);
    replace_between(&mut b, ("Due ", 4), ("2026-01-01", 0), "", None).unwrap();
    assert_eq!(agreed(&mut a, &mut b), before);
    assert_eq!(b.history().0, 0);
}

/// A value can be hidden by the properties of the control it was filled in.
/// It is then hidden text like any other.
#[test]
fn a_value_hidden_by_its_controls_properties_is_hidden_text() {
    let entry = "<w:sdtPr><w:rPr><w:vanish/></w:rPr>";
    let prompt = "<w:temporary/><w:showingPlcHdr/>";
    for block in [false, true] {
        let body = one_time_form(DATE, block)
            .replace("<w:sdtPr>", entry)
            .replace("<w:temporary/>", prompt)
            .replace(r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#, "");
        let (_, mut a, mut b) = pair(&body);
        fill(&mut a, "Form", date("2026-12-27"));
        let again = a.export().unwrap();
        let edits = |replica: &mut Replica| {
            let doc = replica.view().unwrap();
            let value = text_node(doc, "2026-12-27");
            let at = at(value, 10);
            let text = "+".into();
            replica.apply(&Command::InsertText { at, text }).unwrap();
            let typed = part(&replica.export().unwrap(), "word/document.xml");
            replace_between(replica, ("2026-12-27", 0), (" end", 2), "", None).unwrap();
            let deleted = part(&replica.export().unwrap(), "word/document.xml");
            [typed, deleted].map(|xml| (body_text(&xml), xml.matches("<w:vanish/>").count()))
        };
        let live = edits(&mut a);
        agreed(&mut a, &mut b);
        assert!(live[1].0.contains("2026-12-27"), "{live:?}");
        assert_eq!(live, edits(&mut Replica::seed(9, &again).unwrap()));
    }
}

/// Text typed between two hidden runs stays hidden, also where a control was
/// cleared between them.
#[test]
fn text_between_hidden_runs_stays_hidden_where_a_control_was_cleared() {
    let run = |text: &str| format!("<w:r><w:rPr><w:vanish/></w:rPr><w:t>{text}</w:t></w:r>");
    let form = one_time_form("<w:text/>", false)
        .replace(
            r#"<w:r><w:t xml:space="preserve">Due </w:t></w:r>"#,
            &run("One"),
        )
        .replace(
            r#"<w:r><w:t xml:space="preserve"> end</w:t></w:r>"#,
            &run("Two"),
        );
    let (_, mut a, mut b) = pair(&form);
    replace_between(&mut a, ("Pick", 0), ("Pick", 4), "", None).unwrap();
    let at = at(text_node(a.view().unwrap(), "One"), 3);
    let text = "+".into();
    a.apply(&Command::InsertText { at, text }).unwrap();
    let xml = agreed(&mut a, &mut b);
    assert_eq!(body_text(&xml), "One+Two");
    let runs = xml.matches("<w:r>").count();
    assert_eq!(xml.matches("<w:vanish/>").count(), runs, "{xml}");
}

/// Text the style of its paragraph hides is hidden text, in a value a fill left
/// and in one a join moved to that paragraph.
#[test]
fn a_value_its_paragraphs_style_hides_is_hidden_text() {
    let styled = generated("simple-paragraphs");
    let styles = part(&styled, "word/styles.xml").replace(
        "</w:styles>",
        r#"<w:style w:type="paragraph" w:styleId="Cloak"><w:name w:val="Cloak"/><w:rPr><w:vanish/></w:rPr></w:style></w:styles>"#,
    );
    let styled = rewrite(&styled, "word/styles.xml", Some(styles.as_bytes()));
    let cloak = r#"<w:pStyle w:val="Cloak"/>"#;
    let form = one_time_form(DATE, true);
    let prompt = form.replace("<w:temporary/>", "<w:temporary/><w:showingPlcHdr/>");
    let filled = prompt.replace(r#"<w:jc w:val="center"/>"#, cloak);
    let joined = form.replacen("<w:p>", &format!("<w:p><w:pPr>{cloak}</w:pPr>"), 1);
    for (body, join) in [(filled, false), (joined, true)] {
        let document = part(&with_body(&body), "word/document.xml");
        let bytes = rewrite(&styled, "word/document.xml", Some(document.as_bytes()));
        let mut a = Replica::seed(1, &bytes).unwrap();
        fill(&mut a, "Form", date("2026-12-27"));
        if join {
            let from = "Due ".len();
            replace_between(&mut a, ("Due ", from), ("2026-12-27", 0), "", None).unwrap();
        }
        let mut again = Replica::seed(9, &a.export().unwrap()).unwrap();
        let [live, again] = [&mut a, &mut again].map(|replica| {
            let doc = replica.view().unwrap();
            let value = text_node(doc, "2026-12-27");
            let whole = doc.text(value).unwrap();
            let start = whole.find("2026").unwrap();
            let end = whole.chars().count();
            let (from, to) = (at(value, start), at(value, end));
            let (text, track) = (String::new(), None);
            let command = Command::ReplaceRange {
                from,
                to,
                text,
                track,
            };
            replica.apply(&command).unwrap();
            body_text(&part(&replica.export().unwrap(), "word/document.xml"))
        });
        assert!(live.contains("2026-12-27"), "{live}");
        assert_eq!(live, again);
    }
}

/// Text marked as deleted does not end the hidden text it is in.
#[test]
fn a_tracked_replacement_in_hidden_text_keeps_the_rest_from_a_deletion() {
    let hidden = "<w:r><w:rPr><w:vanish/></w:rPr><w:t>Secret</w:t></w:r>";
    let body = format!("<w:p>{hidden}<w:r><w:t>Visible</w:t></w:r></w:p>");
    let (_, mut a, mut b) = pair(&body);
    replace_between(&mut a, ("Secret", 0), ("Secret", 1), "X", Some(author())).unwrap();
    let doc = a.view().unwrap();
    let (start, to) = (paragraph_with(doc, "Visible"), text_node(doc, "Visible"));
    let (from, to) = (Point::Start { start }, at(to, 3));
    let (text, track) = (String::new(), None);
    a.apply(&Command::ReplaceRange {
        from,
        to,
        text,
        track,
    })
    .unwrap();
    let xml = agreed(&mut a, &mut b);
    assert_eq!(body_text(&xml), "Xecretible", "{xml}");
    assert!(xml.contains(">S</w:delText>"), "{xml}");
}

/// Joins made at once can take every mark and letter before the first block.
/// A paragraph stays there, as anywhere else.
#[test]
fn a_paragraph_stays_before_the_first_block_when_joins_empty_it() {
    let form = one_time_form(DATE, true).replace("<w:temporary/>", "");
    let (_, mut a, mut b) = pair(&form);
    let start = paragraph_with(a.view().unwrap(), "Due ");
    let end = Point::End { end: start };
    a.apply(&Command::SplitParagraph { at: end }).unwrap();
    agreed(&mut a, &mut b);
    replace_between(&mut a, ("Due ", 0), ("Due ", 4), "", None).unwrap();
    for replica in [&mut a, &mut b] {
        replica
            .apply(&Command::MergeParagraphs { paragraph: start })
            .unwrap();
    }
    let xml = agreed(&mut a, &mut b);
    let before = &xml[..xml.find("<w:sdt>").unwrap()];
    assert_eq!(before.matches("<w:p>").count(), 1, "{xml}");
}
