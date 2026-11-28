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

/// A paragraph holding a plain-text control that shows its placeholder,
/// between two runs of text.
const INLINE: &str = r#"<w:p><w:r><w:t xml:space="preserve">Name: </w:t></w:r><w:sdt><w:sdtPr><w:rPr><w:b/></w:rPr><w:alias w:val="Name"/><w:id w:val="9"/><w:placeholder><w:docPart w:val="DefaultPlaceholder_-1854013440"/></w:placeholder><w:showingPlcHdr/><w:text/></w:sdtPr><w:sdtContent><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Type here</w:t></w:r></w:sdtContent></w:sdt><w:r><w:t xml:space="preserve"> today.</w:t></w:r></w:p>"#;

fn paragraph(doc: &Document) -> NodeId {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Paragraph(_)))
        .unwrap()
}

#[test]
fn typing_in_an_inline_control_keeps_the_text_in_it() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let original = a.export().unwrap();
    let name = control(a.view().unwrap(), "Name");
    a.apply(&Command::InsertText {
        at: Point::End { end: name },
        text: "Ada".into(),
    })
    .unwrap();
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
    let name = control(a.view().unwrap(), "Name");
    a.apply(&Command::InsertText {
        at: Point::End { end: name },
        text: " Lovelace".into(),
    })
    .unwrap();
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
fn a_paragraph_starts_neither_in_an_inline_control_nor_in_a_plain_text_one() {
    let block = PLACEHOLDER.replace("<w:showingPlcHdr/>", "<w:showingPlcHdr/><w:text/>");
    let mut a = Replica::seed(1, &with_body(&format!("{INLINE}{block}"))).unwrap();
    let name = control(a.view().unwrap(), "Name");
    a.apply(&Command::InsertText {
        at: Point::End { end: name },
        text: "Ada".into(),
    })
    .unwrap();
    let doc = a.view().unwrap();
    let text = doc
        .descendants(control(doc, "Name"))
        .into_iter()
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Text { .. }))
        .unwrap();
    let product = inside(doc, "Product");
    let before = a.export().unwrap();
    for at in [
        Point::Text {
            node: text,
            offset: 1,
        },
        Point::End { end: product },
    ] {
        let refused = a.apply(&Command::SplitParagraph { at });
        assert!(refused.is_err(), "{at:?}");
    }
    assert!(a.export().unwrap() == before);
    // A paragraph still starts after the inline control.
    let p = paragraph(a.view().unwrap());
    a.apply(&Command::SplitParagraph {
        at: Point::End { end: p },
    })
    .unwrap();
}

/// The text node inside a control.
fn text_in(doc: &Document, alias: &str) -> NodeId {
    doc.descendants(control(doc, alias))
        .into_iter()
        .find(|id| matches!(doc.node(*id).unwrap().kind, NodeKind::Text { .. }))
        .unwrap()
}

#[test]
fn emptying_a_control_brings_its_placeholder_back() {
    let block = |doc: &Document| inside(doc, "Product");
    let inline = |doc: &Document| control(doc, "Name");
    type End = fn(&Document) -> NodeId;
    for (body, alias, end) in [
        (PLACEHOLDER, "Product", block as End),
        (INLINE, "Name", inline as End),
    ] {
        let bytes = with_body(body);
        let mut a = Replica::seed(1, &bytes).unwrap();
        let original = exported_control(&a.export().unwrap());
        // Deleting a shown placeholder changes nothing.
        let shown = text_in(a.view().unwrap(), alias);
        a.apply(&Command::ReplaceText {
            node: shown,
            range: Some(docx_engine::TextRange { start: 0, end: 2 }),
            text: String::new(),
        })
        .unwrap();
        assert_eq!(exported_control(&a.export().unwrap()), original, "{alias}");

        let end = end(a.view().unwrap());
        a.apply(&Command::InsertText {
            at: Point::End { end },
            text: "Ada".into(),
        })
        .unwrap();
        let typed = text_in(a.view().unwrap(), alias);
        a.apply(&Command::ReplaceText {
            node: typed,
            range: None,
            text: String::new(),
        })
        .unwrap();
        let out = a.export().unwrap();
        assert_valid("emptied", &out);
        let restored = exported_control(&out).replace(r#"<w:t xml:space="preserve">"#, "<w:t>");
        assert_eq!(restored, original, "{alias}");
    }
}

#[test]
fn emptying_a_control_while_someone_types_in_it_keeps_their_text() {
    let bytes = with_body(INLINE);
    let mut a = Replica::seed(1, &bytes).unwrap();
    let mut b = Replica::join(2, &bytes, &a.save()).unwrap();
    let end = control(a.view().unwrap(), "Name");
    a.apply(&Command::InsertText {
        at: Point::End { end },
        text: "Ada".into(),
    })
    .unwrap();
    sync(&mut a, &mut b);
    let typed = text_in(a.view().unwrap(), "Name");
    a.apply(&Command::ReplaceText {
        node: typed,
        range: None,
        text: String::new(),
    })
    .unwrap();
    let end = control(b.view().unwrap(), "Name");
    b.apply(&Command::InsertText {
        at: Point::End { end },
        text: " Lovelace".into(),
    })
    .unwrap();
    sync(&mut a, &mut b);
    let sdt = exported_control(&a.export().unwrap());
    assert!(sdt.contains("Lovelace") && !sdt.contains("Ada"), "{sdt}");
    assert!(!sdt.contains("showingPlcHdr"), "{sdt}");
}
