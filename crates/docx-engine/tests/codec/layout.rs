use super::common;

use common::*;
use docx_engine::{Command, Document, EditError, NodeId, NodeKind, StoryKind};
use serde_json::{json, Value};

fn view(doc: &Document, id: NodeId) -> Value {
    serde_json::to_value(doc.inspect_node(id).unwrap()).unwrap()
}

/// The nearest node holding `needle`'s text node that `kind` names.
fn around(doc: &Document, needle: &str, kind: &str) -> NodeId {
    let mut id = text_node(doc, needle);
    while doc.node(id).unwrap().kind.name() != kind {
        id = doc.node(id).unwrap().parent.unwrap();
    }
    id
}

fn effective(doc: &Document, needle: &str) -> Value {
    view(doc, around(doc, needle, "paragraph"))["effective"].clone()
}

/// The cell at a row and column, counted from one, of the body's `table`th
/// table, counted from zero.
fn cell_at(doc: &Document, table: usize, row: usize, column: usize) -> NodeId {
    let table = doc
        .blocks()
        .iter()
        .copied()
        .filter(|&b| doc.node(b).unwrap().kind.name() == "table")
        .nth(table)
        .unwrap();
    let row = doc.node(table).unwrap().children[row - 1];
    doc.node(row).unwrap().children[column - 1]
}

/// The effective formatting of the first run under `id`.
fn first_run(doc: &Document, mut id: NodeId) -> Value {
    while doc.node(id).unwrap().kind.name() != "run" {
        id = doc.node(id).unwrap().children[0];
    }
    view(doc, id)["effective"].clone()
}

fn every(doc: &Document, kind: &str) -> Vec<Value> {
    let roots: Vec<NodeId> = doc.stories().map(|s| s.id).collect();
    roots
        .into_iter()
        .flat_map(|r| doc.descendants(r))
        .filter(|&id| doc.node(id).unwrap().kind.name() == kind)
        .map(|id| view(doc, id))
        .collect()
}

#[test]
fn notes_are_stories_and_references_are_numbered_in_order() {
    let mut doc = EditingDocument::open(&generated("notes")).unwrap();
    let kinds: Vec<StoryKind> = doc
        .stories()
        .map(|s| match &s.kind {
            NodeKind::Story { story, .. } => *story,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(
        kinds,
        [StoryKind::Body, StoryKind::Footnotes, StoryKind::Endnotes]
    );

    let references: Vec<(Value, Value, Value)> = every(&doc, "note_reference")
        .into_iter()
        .map(|r| (r["kind"].clone(), r["note_id"].clone(), r["number"].clone()))
        .collect();
    assert_eq!(
        references,
        [
            (json!("footnote"), json!("1"), json!("1")),
            (json!("footnote"), json!("2"), json!("2")),
            // A custom mark takes no number, so the next reference is 3.
            (json!("footnote"), json!("3"), Value::Null),
            (json!("footnote"), json!("4"), json!("3")),
            // The settings start endnotes at 4, in upper-case Roman numerals.
            (json!("endnote"), json!("1"), json!("IV")),
        ]
    );
    let marks: Vec<Value> = every(&doc, "note_mark")
        .into_iter()
        .map(|m| m["number"].clone())
        .collect();
    assert_eq!(marks, [json!("1"), json!("2"), json!("3"), json!("IV")]);

    let notes = every(&doc, "note");
    let separators: Vec<bool> = notes.iter().map(|n| n["separator"] == true).collect();
    assert_eq!(
        separators,
        [true, true, false, false, false, false, true, true, false]
    );
    assert_eq!(notes[2]["support"], "read_only");
    let note_text = text_node(&doc, "The first footnote.");
    assert!(matches!(
        doc.run(Command::ReplaceText {
            node: note_text,
            range: None,
            text: "x".into()
        }),
        Err(SessionError::Edit(EditError::ReadOnly { .. }))
    ));

    let reference = doc
        .descendants(doc.blocks()[0])
        .into_iter()
        .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::NoteReference { .. }))
        .unwrap();
    let refused = doc.run(Command::RemoveNode { node: reference });
    assert!(
        matches!(
            refused,
            Err(SessionError::Edit(EditError::Refused { reason, .. })) if reason.contains("would orphan the note")
        ),
        "{refused:?}"
    );

    let bytes = generated("notes");
    let first = r#"<w:r><w:rPr><w:vertAlign w:val="superscript"/></w:rPr><w:footnoteReference w:id="1"/></w:r>"#;
    let inserted = part(&bytes, "word/document.xml").replace(
        first,
        &format!(r#"<w:ins w:id="90" w:author="A" w:date="2026-11-01T00:00:00Z">{first}</w:ins>"#),
    );
    let mut doc = EditingDocument::open(&rewrite(
        &bytes,
        "word/document.xml",
        Some(inserted.as_bytes()),
    ))
    .unwrap();
    let insertion = doc
        .descendants(doc.blocks()[0])
        .into_iter()
        .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::Revision(_)))
        .unwrap();
    let refused = doc.run(Command::RemoveNode { node: insertion });
    assert!(
        matches!(
            refused,
            Err(SessionError::Edit(EditError::Refused { reason, .. })) if reason.contains("would orphan the note")
        ),
        "removing what holds a reference: {refused:?}"
    );
}

#[test]
fn note_numbers_follow_the_settings_format() {
    let bytes = generated("notes");
    let settings = part(&bytes, "word/settings.xml")
        .replace(
            "<w:footnotePr>",
            r#"<w:footnotePr><w:numFmt w:val="lowerLetter"/><w:numStart w:val="26"/>"#,
        )
        .replace(
            r#"<w:numFmt w:val="upperRoman"/><w:numStart w:val="4"/>"#,
            r#"<w:numFmt w:val="chicago"/><w:numStart w:val="5"/>"#,
        );
    let doc = Document::open(&rewrite(
        &bytes,
        "word/settings.xml",
        Some(settings.as_bytes()),
    ))
    .unwrap();
    let numbers: Vec<Value> = every(&doc, "note_reference")
        .into_iter()
        .map(|r| r["number"].clone())
        .collect();
    assert_eq!(
        numbers,
        [
            json!("z"),
            json!("aa"),
            Value::Null,
            json!("bb"),
            json!("**")
        ]
    );
}

#[test]
fn notes_then_comments_import_after_the_other_stories_so_their_ids_stay() {
    let doc = Document::open(&generated("complex-mixed")).unwrap();
    let roots: Vec<&docx_engine::Node> = doc.stories().collect();
    let kinds: Vec<StoryKind> = roots
        .iter()
        .map(|r| match &r.kind {
            NodeKind::Story { story, .. } => *story,
            _ => unreachable!(),
        })
        .collect();
    assert_eq!(
        kinds[kinds.len() - 2..],
        [StoryKind::Footnotes, StoryKind::Comments]
    );
    for pair in roots.windows(2) {
        let before = doc.descendants(pair[0].id).into_iter().max().unwrap();
        assert!(pair[1].id > before);
    }
}

#[test]
fn paragraphs_resolve_defaults_styles_numbering_and_direct_formatting() {
    let doc = Document::open(&generated("paragraph-layout")).unwrap();
    assert_eq!(
        doc.inspect_json()["settings"],
        json!({ "default_tab_stop_twips": 709, "even_and_odd_headers": false, "update_fields": false, "compatibility_mode": 12 })
    );

    let heading = effective(&doc, "Paragraph layout");
    assert_eq!(heading["keep_next"], true);
    assert_eq!(heading["keep_lines"], true);
    assert_eq!(
        heading["spacing"],
        json!({ "before_twips": 480, "after_twips": 120, "line": 259, "line_rule": "auto" }),
        "the style's spacing over the document defaults' line"
    );

    let justified = effective(&doc, "runs long enough");
    assert_eq!(justified["alignment"], "justify");
    assert_eq!(
        justified["indent"],
        json!({ "left_twips": 0, "right_twips": 0, "first_line_twips": 720 })
    );
    assert_eq!(
        justified["spacing"],
        json!({ "before_twips": 120, "after_twips": 240, "line": 360, "line_rule": "auto" })
    );
    let exact = effective(&doc, "Exactly fifteen");
    assert_eq!(exact["alignment"], "center");
    assert_eq!(exact["spacing"]["line_rule"], "exact");
    assert_eq!(exact["spacing"]["line"], 300);

    let hanging = view(&doc, doc.paragraphs()[3])["effective"].clone();
    assert_eq!(hanging["alignment"], "right");
    assert_eq!(hanging["spacing"]["line_rule"], "at_least");
    assert_eq!(
        hanging["indent"],
        json!({ "left_twips": 1440, "right_twips": 720, "first_line_twips": -360 }),
        "a hanging indent wins over a first-line one in the same layer"
    );

    assert_eq!(
        effective(&doc, "Contextual spacing")["contextual_spacing"],
        true
    );
    assert_eq!(
        effective(&doc, "Centre")["tabs"],
        json!([
            { "pos_twips": 1440, "align": "left" },
            { "pos_twips": 4320, "align": "center" },
            { "pos_twips": 7200, "align": "decimal" },
            { "pos_twips": 9360, "align": "right", "leader": "dot" },
        ]),
        "the paragraph clears the style's stop at 4680 and adds its own"
    );
    assert_eq!(effective(&doc, "Kept with")["keep_next"], true);
    assert_eq!(
        effective(&doc, "Starts on a new page")["page_break_before"],
        true
    );
    assert_eq!(
        effective(&doc, "Automatic spacing")["spacing"]["before_twips"],
        280
    );

    let indent = |needle: &str| effective(&doc, needle)["indent"].clone();
    assert_eq!(
        indent("A numbered item"),
        json!({ "left_twips": 720, "right_twips": 0, "first_line_twips": -360 })
    );
    assert_eq!(indent("A lettered sub-item")["left_twips"], 1440);
    assert_eq!(
        indent("Direct numbering")["left_twips"],
        720,
        "a level applied directly overrides the paragraph style's indent"
    );
    assert_eq!(
        indent("The style's indent"),
        json!({ "left_twips": 2160, "right_twips": 0, "first_line_twips": -360 }),
        "a level a style applies sits below that style"
    );

    let list =
        |needle: &str| view(&doc, around(&doc, needle, "paragraph"))["list"]["definition"].clone();
    assert_eq!(
        list("A numbered item"),
        json!({ "format": "decimal", "text": "%1.", "start": 1, "suffix": "tab", "justification": "left", "run": { "bold": true } })
    );
    assert_eq!(list("A lettered")["suffix"], "space");
    assert_eq!(list("A lettered")["justification"], "right");
    assert!(list("A lettered").get("run").is_none());
}

#[test]
fn an_undefined_paragraph_style_uses_the_default_paragraph_styles_run_formatting() {
    let doc = Document::open(&generated("undefined-paragraph-style")).unwrap();
    let run = |text| view(&doc, around(&doc, text, "run"))["effective"].clone();
    let default = run("Unstyled paragraph.");
    assert_eq!(default["color"], "C00000");
    assert_eq!(default["size_half_points"], 72);
    assert_eq!(run("Undefined style."), default);
}

fn styled_body(body: &str, styles: &str) -> Vec<u8> {
    let xml = format!(
        r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">{styles}</w:styles>"#
    );
    rewrite(&with_body(body), "word/styles.xml", Some(xml.as_bytes()))
}

#[test]
fn toggles_combine_across_style_levels_only() {
    let toggles = "<w:b/><w:i/><w:vanish/><w:caps/><w:strike/>";
    let styles = format!(
        r#"<w:style w:type="paragraph" w:styleId="Base"><w:rPr>{toggles}</w:rPr></w:style>
           <w:style w:type="paragraph" w:styleId="P"><w:basedOn w:val="Base"/><w:rPr><w:b/><w:vanish/></w:rPr></w:style>
           <w:style w:type="character" w:styleId="C"><w:rPr>{toggles}</w:rPr></w:style>
           <w:style w:type="character" w:styleId="W"><w:basedOn w:val="P"/></w:style>
           <w:style w:type="table" w:styleId="T"><w:rPr>{toggles}</w:rPr></w:style>"#
    );
    let body = r#"<w:p><w:pPr><w:pStyle w:val="P"/></w:pPr>
        <w:r><w:t>one</w:t></w:r>
        <w:r><w:rPr><w:rStyle w:val="C"/></w:rPr><w:t>two</w:t></w:r>
        <w:r><w:rPr><w:rStyle w:val="P"/></w:rPr><w:t>wrong type</w:t></w:r>
        <w:r><w:rPr><w:rStyle w:val="W"/></w:rPr><w:t>wrong base</w:t></w:r></w:p>
        <w:tbl><w:tblPr><w:tblStyle w:val="T"/></w:tblPr><w:tblGrid><w:gridCol/></w:tblGrid>
        <w:tr><w:tc><w:p><w:pPr><w:pStyle w:val="P"/></w:pPr>
        <w:r><w:rPr><w:rStyle w:val="C"/></w:rPr><w:t>three</w:t></w:r>
        </w:p></w:tc></w:tr></w:tbl>
        <w:tbl><w:tblPr><w:tblStyle w:val="P"/></w:tblPr><w:tblGrid><w:gridCol/></w:tblGrid>
        <w:tr><w:tc><w:p><w:pPr><w:pStyle w:val="P"/></w:pPr>
        <w:r><w:t>wrong table</w:t></w:r>
        </w:p></w:tc></w:tr></w:tbl>"#;
    let bytes = styled_body(body, &styles);
    let mut doc = EditingDocument::open(&bytes).unwrap();
    assert!(doc.export().unwrap() == bytes);
    for (text, on) in [
        ("one", true),
        ("two", false),
        ("wrong type", true),
        ("wrong base", true),
        ("three", true),
        ("wrong table", true),
    ] {
        let run = view(&doc, around(&doc, text, "run"));
        for key in ["bold", "italic", "hidden", "caps", "strike"] {
            assert_eq!(run["effective"][key], on, "{text} {key}");
        }
    }
    let p = view(&doc, around(&doc, "three", "paragraph"));
    assert_eq!(p["mark"]["bold"], false);
    let node = text_node(&doc, "two");
    edit(
        &mut doc,
        Command::FormatRange {
            from: at(node, 0),
            to: at(node, 3),
            format: docx_engine::Format {
                bold: Some(true),
                ..Default::default()
            },
        },
    );
    let saved = Document::open(&doc.export().unwrap()).unwrap();
    let run = &view(&saved, around(&saved, "two", "run"))["effective"];
    assert_eq!(run["bold"], true);
    assert_eq!(run["hidden"], false);
}

#[test]
fn toggles_respect_document_defaults_and_explicit_false() {
    let bytes = styled_body(
        r#"<w:p><w:r><w:rPr><w:rStyle w:val="C"/></w:rPr><w:t>styled</w:t></w:r>
           <w:r><w:rPr><w:b w:val="0"/></w:rPr><w:t>direct</w:t></w:r></w:p>
           <w:tbl><w:tblPr><w:tblStyle w:val="T"/></w:tblPr><w:tblGrid><w:gridCol/></w:tblGrid>
           <w:tr><w:tc><w:p><w:r><w:t>cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl>"#,
        r#"<w:docDefaults><w:rPrDefault><w:rPr><w:b/></w:rPr></w:rPrDefault></w:docDefaults>
           <w:style w:type="paragraph" w:styleId="P" w:default="1"><w:rPr><w:i/><w:smallCaps/><w:dstrike/></w:rPr></w:style>
           <w:style w:type="character" w:styleId="C"><w:rPr><w:b w:val="0"/><w:i w:val="0"/><w:smallCaps/><w:dstrike/></w:rPr></w:style>
           <w:style w:type="table" w:styleId="T"><w:rPr><w:i/></w:rPr></w:style>"#,
    );
    let doc = Document::open(&bytes).unwrap();
    let run = &view(&doc, around(&doc, "styled", "run"))["effective"];
    assert_eq!(run["bold"], false);
    assert_eq!(run["italic"], true);
    assert_eq!(run["small_caps"], false);
    assert_eq!(run["strike"], true);
    assert_eq!(
        view(&doc, around(&doc, "direct", "run"))["effective"]["bold"],
        false
    );
    // Word combines the default paragraph style with a table style too.
    assert_eq!(
        view(&doc, around(&doc, "cell", "run"))["effective"]["italic"],
        false
    );
}

#[test]
fn toggles_with_enabled_document_defaults_match_word() {
    let mut styles = String::from(
        "<w:docDefaults><w:rPrDefault><w:rPr><w:b/><w:vanish/></w:rPr></w:rPrDefault></w:docDefaults>",
    );
    for (suffix, props) in [
        ("N", ""),
        ("F", r#"<w:b w:val="0"/><w:vanish w:val="0"/>"#),
        ("T", "<w:b/><w:vanish/>"),
    ] {
        styles.push_str(&format!(
            r#"<w:style w:type="paragraph" w:styleId="P{suffix}"><w:rPr>{props}</w:rPr></w:style>
               <w:style w:type="character" w:styleId="C{suffix}"><w:rPr>{props}</w:rPr></w:style>"#
        ));
    }
    // Word 16.115.3 for Mac. Rows and columns are omitted, off and on.
    let expected = [
        [true, false, true],
        [false, true, false],
        [true, false, true],
    ];
    for (p, row) in ["N", "F", "T"].into_iter().zip(expected) {
        for (c, on) in ["N", "F", "T"].into_iter().zip(row) {
            let body = format!(
                r#"<w:p><w:pPr><w:pStyle w:val="P{p}"/></w:pPr>
                   <w:r><w:rPr><w:rStyle w:val="C{c}"/></w:rPr><w:t>sample</w:t></w:r></w:p>"#
            );
            let doc = Document::open(&styled_body(&body, &styles)).unwrap();
            let run = first_run(&doc, doc.blocks()[0]);
            assert_eq!(run["hidden"], on, "P{p} C{c}");
            assert_eq!(run["bold"], on, "P{p} C{c}");
        }
    }
}

#[test]
fn last_default_style_wins_per_type_in_document_order() {
    let body = r#"<w:p><w:r><w:t>implicit</w:t></w:r></w:p>
        <w:p><w:pPr><w:pStyle w:val="AP"/></w:pPr><w:r><w:t>explicit</w:t></w:r></w:p>
        <w:tbl><w:tblGrid><w:gridCol/></w:tblGrid><w:tr><w:tc><w:p/></w:tc></w:tr></w:tbl>"#;
    let pair = |id, width| {
        format!(
            r#"<w:style w:type="paragraph" w:styleId="{id}P" w:default="1"><w:pPr><w:ind w:left="{width}"/></w:pPr></w:style>
           <w:style w:type="table" w:styleId="{id}T" w:default="true"><w:tblPr><w:tblCellMar>
           <w:left w:type="dxa" w:w="{width}"/></w:tblCellMar></w:tblPr></w:style>"#
        )
    };
    let (a, z) = (pair("A", 240), pair("Z", 960));
    for (styles, id, width) in [
        (format!("{a}{z}"), "ZP", 960),
        (format!("{z}{a}"), "AP", 240),
    ] {
        let bytes = styled_body(body, &styles);
        let doc = Document::open(&bytes).unwrap();
        assert_eq!(effective(&doc, "implicit")["indent"]["left_twips"], width);
        assert_eq!(effective(&doc, "explicit")["indent"]["left_twips"], 240);
        assert_eq!(
            view(&doc, cell_at(&doc, 0, 1, 1))["margins_twips"]["left"],
            width
        );
        let defaults: Vec<_> = doc
            .styles()
            .styles
            .values()
            .filter(|s| s.kind == "paragraph" && s.is_default)
            .map(|s| s.id.as_str())
            .collect();
        assert_eq!(defaults, [id]);
        assert!(doc.export().unwrap() == bytes);
    }
    let reused_id = r#"<w:style w:type="paragraph" w:styleId="T" w:default="1"/>
        <w:style w:type="table" w:styleId="T" w:default="1"><w:tblPr><w:tblCellMar>
        <w:left w:type="dxa" w:w="960"/></w:tblCellMar></w:tblPr></w:style>
        <w:style w:type="paragraph" w:styleId="P" w:default="1"/>"#;
    let doc = Document::open(&styled_body(body, reused_id)).unwrap();
    assert_eq!(
        view(&doc, cell_at(&doc, 0, 1, 1))["margins_twips"]["left"],
        960
    );
}

#[test]
fn runs_and_marks_resolve_theme_fonts_and_word_defaults() {
    let doc = Document::open(&generated("paragraph-layout")).unwrap();
    let run = |needle: &str| view(&doc, around(&doc, needle, "run"))["effective"].clone();
    assert_eq!(
        run("Paragraph layout"),
        json!({ "size_half_points": 32, "font": "Georgia" }),
        "the heading style names the theme's major font"
    );
    assert_eq!(
        run("Exactly fifteen")["font"],
        "Verdana",
        "the defaults name the minor font"
    );
    assert_eq!(run("small capitals")["small_caps"], true);

    let empty = *doc.paragraphs().last().unwrap();
    assert_eq!(
        view(&doc, empty)["mark"],
        json!({ "size_half_points": 40, "font": "Verdana" })
    );

    let bare = Document::open(&rewrite(
        &generated("simple-paragraphs"),
        "word/_rels/document.xml.rels",
        Some(br#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"/>"#),
    ))
    .unwrap();
    let first = bare.node(bare.blocks()[0]).unwrap().children[0];
    assert_eq!(
        view(&bare, first)["effective"],
        json!({ "size_half_points": 20, "font": "Times New Roman" }),
        "Word's own defaults when nothing states a font or size"
    );
}

#[test]
fn tables_resolve_borders_by_position_with_fills_margins_and_alignment() {
    let doc = Document::open(&generated("table-layout")).unwrap();
    let tables = every(&doc, "table");
    assert_eq!(
        (&tables[0]["indent_twips"], &tables[0]["alignment"]),
        (&json!(144), &json!("left"))
    );
    assert_eq!(
        (&tables[1]["indent_twips"], &tables[1]["alignment"]),
        (&json!(0), &json!("center"))
    );

    let rows = every(&doc, "row");
    assert_eq!(rows[0]["header"], true);
    assert_eq!(rows[0]["cant_split"], true);
    assert_eq!(rows[1]["height"], json!({ "twips": 720, "rule": "exact" }));
    assert_eq!(
        rows[2]["height"],
        json!({ "twips": 1080, "rule": "at_least" })
    );
    assert_eq!(rows[3]["grid_before"], 1);

    let cell = |needle: &str| view(&doc, around(&doc, needle, "cell"));
    let heavy = json!({ "style": "single", "size_eighths": 12 });
    let thin = json!({ "style": "single", "size_eighths": 4 });
    let dotted = json!({ "style": "dotted", "size_eighths": 4, "color": "808080" });
    assert_eq!(
        cell("Header A")["borders"],
        json!({ "top": heavy, "left": thin, "bottom": thin, "right": dotted }),
        "the table's top and left, and inside borders where it meets other cells"
    );
    assert_eq!(cell("Header C")["borders"]["right"], thin);
    assert_eq!(cell("Padded")["borders"]["top"], thin);
    assert_eq!(
        cell("Own borders")["borders"],
        json!({ "top": { "style": "double", "size_eighths": 12, "color": "FF0000" }, "left": dotted, "bottom": thin, "right": dotted }),
        "the cell's own top replaces the inside border, and its nil bottom gives way to the cell below's border"
    );
    let red = json!({ "style": "single", "size_eighths": 24, "color": "C00000" });
    assert_eq!(
        (
            &cell("Bottom aligned")["borders"]["top"],
            &cell("Bottom aligned")["borders"]["bottom"]
        ),
        (&thin, &red)
    );
    assert_eq!(
        cell("After a skipped column")["borders"],
        json!({ "top": thin, "left": dotted, "bottom": heavy, "right": thin }),
        "a skipped grid column puts an inside border on the cell's left, and a top across two cells keeps its own border"
    );

    assert_eq!(cell("Header A")["shading"], "D9E2F3");
    assert!(cell("Merged down").get("shading").is_none());
    assert_eq!(cell("Style fill")["shading"], "E2EFDA");
    assert_eq!(cell("Own fill")["shading"], "FFF2CC");

    assert_eq!(
        cell("Header A")["margins_twips"],
        json!({ "top": 0, "left": 108, "bottom": 0, "right": 108 })
    );
    assert_eq!(
        cell("Padded")["margins_twips"],
        json!({ "top": 120, "left": 360, "bottom": 0, "right": 360 })
    );
    assert_eq!(
        cell("Style fill")["margins_twips"],
        json!({ "top": 0, "left": 144, "bottom": 0, "right": 144 })
    );
    assert_eq!(cell("Header A")["vertical_align"], "top");
    assert_eq!(cell("Bottom aligned")["vertical_align"], "bottom");
    assert_eq!(cell("Centred")["vertical_align"], "center");

    assert_eq!(
        effective(&doc, "Header A")["spacing"],
        json!({ "before_twips": 0, "after_twips": 0, "line": 240, "line_rule": "auto" }),
        "the table style's paragraph properties"
    );
    let colour =
        |needle: &str| view(&doc, around(&doc, needle, "run"))["effective"]["color"].clone();
    assert_eq!(colour("Before the tables"), "333333");
    assert_eq!(
        colour("Style fill"),
        "C00000",
        "a table style overrides the default paragraph style"
    );
    assert_eq!(
        colour("Own fill"),
        "333333",
        "but not a paragraph style the author chose"
    );
}

/// Word 16.115.3 measures these fixed-width cells in pipelines 00025 and 00026.
#[test]
fn table_cell_margins_follow_the_named_or_default_style_and_direct_overrides() {
    let doc = Document::open(&generated("table-cell-margins")).unwrap();
    for (table, (label, left, right)) in [
        ("implicit custom default", 160, 240),
        ("named bare", 0, 0),
        ("based on custom", 160, 240),
        ("only one side stated", 180, 0),
        ("one side inherited", 180, 240),
        ("missing style", 160, 240),
        ("table and cell overrides", 80, 120),
        ("explicit zero", 0, 60),
        ("renamed Normal Table", 108, 108),
        ("Normal Table child", 180, 108),
        ("missing parent", 0, 0),
        ("style ID alone is not Normal Table", 0, 0),
        ("nil edge on the table", 0, 240),
        ("nil edge on the cell", 160, 240),
        ("nil edge in the table style", 0, 240),
        ("nil edge without a width on the cell", 0, 240),
        ("auto edge on the table", 0, 240),
    ]
    .into_iter()
    .enumerate()
    {
        assert_eq!(
            view(&doc, cell_at(&doc, table, 1, 1))["margins_twips"],
            json!({ "top": 0, "left": left, "bottom": 0, "right": right }),
            "{label}"
        );
    }
}

/// Word 16.115.3 measures these edges in pipeline 00026, each over an inherited 160.
#[test]
fn table_cell_margin_edges_without_a_twip_width_follow_their_layer() {
    let bytes = generated("table-cell-margins");
    let document = part(&bytes, "word/document.xml");
    let styles = part(&bytes, "word/styles.xml");
    for (edge, table_level, cell_level) in [
        (r#"<w:left w:w="300" w:type="dxa"/>"#, 300, 300),
        (r#"<w:left w:w="300" w:type="nil"/>"#, 0, 160),
        (r#"<w:left w:w="300" w:type="auto"/>"#, 0, 160),
        (r#"<w:left w:w="300" w:type="pct"/>"#, 0, 160),
        (r#"<w:left w:type="nil"/>"#, 0, 0),
        (r#"<w:left w:type="auto"/>"#, 0, 0),
        (r#"<w:left w:type="pct"/>"#, 0, 0),
        (r#"<w:left w:type="dxa"/>"#, 0, 0),
        (r#"<w:left/>"#, 0, 0),
    ] {
        let restate = |xml: &str| xml.replace(r#"<w:left w:w="0" w:type="nil"/>"#, edge);
        let bytes = rewrite(
            &bytes,
            "word/document.xml",
            Some(restate(&document).as_bytes()),
        );
        let bytes = rewrite(&bytes, "word/styles.xml", Some(restate(&styles).as_bytes()));
        let doc = Document::open(&bytes).unwrap();
        for (table, layer, left) in [
            (12, "table", table_level),
            (13, "cell", cell_level),
            (14, "style", table_level),
        ] {
            assert_eq!(
                view(&doc, cell_at(&doc, table, 1, 1))["margins_twips"],
                json!({ "top": 0, "left": left, "bottom": 0, "right": 240 }),
                "{edge} on the {layer}"
            );
        }
    }
}

#[test]
fn table_cell_margins_without_an_explicit_style_follow_only_the_default_table_style() {
    let bytes = generated("table-cell-margins");
    let styles = part(&bytes, "word/styles.xml");
    let no_default = styles.replace(
        r#"w:default="1" w:styleId="Custom""#,
        r#"w:styleId="Custom""#,
    );
    let custom_empty = styles.replace(
        r#"<w:tblCellMar><w:left w:w="160" w:type="dxa"/><w:right w:w="240" w:type="dxa"/></w:tblCellMar>"#,
        "",
    );
    let custom_partial = styles.replace(r#"<w:right w:w="240" w:type="dxa"/>"#, "");
    let normal_default = no_default.replace(
        r#"w:styleId="RenamedNormal""#,
        r#"w:default="1" w:styleId="RenamedNormal""#,
    );
    let normal_empty = normal_default.replace(
        r#"<w:tblCellMar><w:left w:w="0" w:type="dxa"/><w:right w:w="0" w:type="dxa"/></w:tblCellMar>"#,
        "",
    );
    for (name, xml, left, right) in [
        ("no default", no_default, 0, 0),
        ("custom default without margins", custom_empty, 0, 0),
        ("custom default with only left", custom_partial, 160, 0),
        (
            "Normal Table default with stated zero",
            normal_default,
            108,
            108,
        ),
        (
            "Normal Table default without margins",
            normal_empty,
            108,
            108,
        ),
    ] {
        let doc =
            Document::open(&rewrite(&bytes, "word/styles.xml", Some(xml.as_bytes()))).unwrap();
        for table in [0, 5] {
            assert_eq!(
                view(&doc, cell_at(&doc, table, 1, 1))["margins_twips"],
                json!({ "top": 0, "left": left, "bottom": 0, "right": right }),
                "{name}, table {table}"
            );
        }
        assert_eq!(
            view(&doc, cell_at(&doc, 1, 1, 1))["margins_twips"],
            json!({ "top": 0, "left": 0, "bottom": 0, "right": 0 }),
            "a bare named style never inherits the default: {name}"
        );
    }
}

#[test]
fn table_cell_margins_fall_back_when_a_table_names_a_paragraph_style() {
    let bytes = generated("table-cell-margins");
    let xml = part(&bytes, "word/document.xml").replace(
        r#"<w:tblStyle w:val="Missing"/>"#,
        r#"<w:tblStyle w:val="Normal"/>"#,
    );
    let doc = Document::open(&rewrite(&bytes, "word/document.xml", Some(xml.as_bytes()))).unwrap();
    assert_eq!(
        view(&doc, cell_at(&doc, 5, 1, 1))["margins_twips"],
        json!({ "top": 0, "left": 160, "bottom": 0, "right": 240 })
    );
}

#[test]
fn a_table_takes_no_table_properties_from_a_paragraph_style() {
    let styles = r#"<w:style w:type="paragraph" w:styleId="P"><w:tblPr><w:jc w:val="center"/></w:tblPr>
        <w:tcPr><w:shd w:val="clear" w:color="auto" w:fill="FFAACC"/></w:tcPr></w:style>"#;
    let table = |style| {
        format!(
            "<w:tbl><w:tblPr>{style}</w:tblPr><w:tblGrid><w:gridCol/></w:tblGrid>\
             <w:tr><w:tc><w:p/></w:tc></w:tr></w:tbl><w:p/>"
        )
    };
    let body = table(r#"<w:tblStyle w:val="P"/>"#) + &table("");
    let doc = Document::open(&styled_body(&body, styles)).unwrap();
    let tables = every(&doc, "table");
    assert_eq!(tables[0]["alignment"], tables[1]["alignment"]);
    let cells = every(&doc, "cell");
    assert_eq!(cells[0].get("shading"), cells[1].get("shading"));
}

#[test]
fn table_cell_margins_are_zero_in_unmarked_tables_without_a_default_style() {
    let doc = Document::open(&generated("table")).unwrap();
    for cell in every(&doc, "cell") {
        assert_eq!(
            cell["margins_twips"],
            json!({ "top": 0, "left": 0, "bottom": 0, "right": 0 })
        );
    }
}

/// Word starts a cell's text clear of the border the cell states, even where
/// it draws a neighbour's.
#[test]
fn a_cell_reports_its_own_borders_beside_the_ones_drawn() {
    let line = r#"w:val="single" w:sz="48""#;
    let cell = |text: &str, borders: &str| {
        format!(
            "<w:tc><w:tcPr><w:tcBorders>{borders}</w:tcBorders></w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"
        )
    };
    let doc = Document::open(&with_body(&format!(
        r#"<w:tbl><w:tblPr><w:tblBorders><w:insideV w:val="single" w:sz="4"/></w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{}{}</w:tr></w:tbl><w:p/>"#,
        cell("First", &format!("<w:right {line}/>")),
        cell("Second", &format!("<w:bottom {line}/>"))
    )))
    .unwrap();
    let wide = json!({ "style": "single", "size_eighths": 48 });
    let thin = json!({ "style": "single", "size_eighths": 4 });
    let second = view(&doc, around(&doc, "Second", "cell"));
    assert_eq!(second["borders"], json!({ "left": wide, "bottom": wide }));
    assert_eq!(
        second["own_borders"],
        json!({ "left": thin, "bottom": wide })
    );
}

/// Word places a table by the version the document is marked for, and by
/// whether the table states an indent at all.
#[test]
fn a_document_reports_its_compatibility_mode_and_a_table_only_an_indent_it_states() {
    for (mark, mode) in [
        ("<w:compat/>", 12),
        (
            r#"<w:compat><w:compatSetting w:name="compatibilityMode" w:uri="urn:other" w:val="11"/><w:compatSetting w:name="compatibilityMode" w:uri="http://schemas.microsoft.com/office/word" w:val="15"/></w:compat>"#,
            15,
        ),
        (
            r#"<w:compat><w:compatSetting w:name="compatibilityMode" w:uri="urn:other" w:val="15"/></w:compat>"#,
            12,
        ),
        (
            r#"<w:compat><w:compatSetting w:name="compatibilityMode" w:val="15"/></w:compat>"#,
            12,
        ),
    ] {
        let bytes = generated("table-border-room");
        let settings = format!(
            r#"<w:settings xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main">{mark}</w:settings>"#
        );
        let bytes = rewrite(&bytes, "word/settings.xml", Some(settings.as_bytes()));
        let doc = Document::open(&bytes).unwrap();
        assert_eq!(doc.inspect_json()["settings"]["compatibility_mode"], mode);
    }
    let indent = |stated: &str| {
        let doc = Document::open(&with_body(&format!(
            r#"<w:tbl><w:tblPr>{stated}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>Cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
        )))
        .unwrap();
        view(&doc, around(&doc, "Cell", "table"))["indent_twips"].clone()
    };
    assert_eq!(indent(""), Value::Null);
    assert_eq!(indent(r#"<w:tblInd w:w="0" w:type="dxa"/>"#), 0);
    assert_eq!(indent(r#"<w:tblInd w:w="0" w:type="auto"/>"#), Value::Null);
}

/// Word 16.115.3 placed these tables in pipeline 00027. Normal Table counts as
/// an indent of zero, whatever its saved definition says.
#[test]
fn a_table_takes_its_indent_from_the_same_default_style_as_its_margins() {
    let indent = |name: &str, default: bool, saved: &str, table: &str| {
        let default = if default { r#" w:default="1""# } else { "" };
        let styles = format!(
            r#"<w:styles xmlns:w="http://schemas.openxmlformats.org/wordprocessingml/2006/main"><w:style w:type="table"{default} w:styleId="Base"><w:name w:val="{name}"/><w:tblPr>{saved}</w:tblPr></w:style><w:style w:type="table" w:styleId="Child"><w:name w:val="Child"/><w:basedOn w:val="Base"/></w:style><w:style w:type="table" w:styleId="Own"><w:name w:val="Own"/><w:basedOn w:val="Base"/><w:tblPr><w:tblInd w:w="300" w:type="dxa"/></w:tblPr></w:style><w:style w:type="table" w:styleId="Lone"><w:name w:val="Lone"/></w:style></w:styles>"#
        );
        let bytes = rewrite(
            &generated("table-cell-margins"),
            "word/styles.xml",
            Some(styles.as_bytes()),
        );
        let body = format!(
            r#"<w:tbl><w:tblPr>{table}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:tc><w:p><w:r><w:t>Cell</w:t></w:r></w:p></w:tc></w:tr></w:tbl><w:p/>"#
        );
        let xml = part(&bytes, "word/document.xml");
        let (start, end) = (
            xml.find("<w:body>").unwrap() + 8,
            xml.rfind("<w:sectPr").unwrap(),
        );
        let xml = format!("{}{body}{}", &xml[..start], &xml[end..]);
        let doc =
            Document::open(&rewrite(&bytes, "word/document.xml", Some(xml.as_bytes()))).unwrap();
        view(&doc, around(&doc, "Cell", "table"))["indent_twips"].clone()
    };
    let styled = |id: &str| format!(r#"<w:tblStyle w:val="{id}"/>"#);
    let far = r#"<w:tblInd w:w="500" w:type="dxa"/>"#;
    for saved in ["", far] {
        assert_eq!(indent("Normal Table", true, saved, ""), 0);
        assert_eq!(indent("Normal Table", true, saved, &styled("Missing")), 0);
        assert_eq!(indent("Normal Table", true, saved, &styled("Child")), 0);
        assert_eq!(indent("Normal Table", true, saved, &styled("Own")), 300);
        assert_eq!(
            indent("Normal Table", true, saved, &styled("Lone")),
            Value::Null
        );
        assert_eq!(indent("Normal Table", false, saved, ""), Value::Null);
    }
    assert_eq!(indent("Mine", true, far, ""), 500);
    assert_eq!(indent("Mine", true, far, &styled("Missing")), 500);
    assert_eq!(indent("Mine", true, "", ""), Value::Null);
    assert_eq!(
        indent("Mine", true, far, r#"<w:tblInd w:w="200" w:type="dxa"/>"#),
        200
    );
}

/// A page that starts with repeated header rows shows the stronger of the
/// header's border and the next row's between them, as Word does.
#[test]
fn a_row_reports_the_border_it_has_below_a_repeated_header() {
    let row = |text: &str, header: bool, side: &str, style: &str, size: u32| {
        let header = if header {
            "<w:trPr><w:tblHeader/></w:trPr>"
        } else {
            ""
        };
        format!(
            r#"<w:tr>{header}<w:tc><w:tcPr><w:tcBorders><w:{side} w:val="{style}" w:sz="{size}"/></w:tcBorders></w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr>"#
        )
    };
    let table = |rows: String| {
        Document::open(&with_body(&format!(
            r#"<w:tbl><w:tblPr/><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid>{rows}</w:tbl><w:p/>"#
        )))
        .unwrap()
    };
    let below = |doc: &Document, text: &str| {
        view(doc, around(doc, text, "cell"))["header_border"]["size_eighths"].clone()
    };
    let doc = table(
        row("Head", true, "bottom", "dashed", 48)
            + &row("One", false, "top", "single", 8)
            + &row("Two", false, "bottom", "single", 8),
    );
    assert_eq!(below(&doc, "Head"), Value::Null);
    assert_eq!(below(&doc, "One"), 8, "a dashed border loses to any other");
    assert_eq!(below(&doc, "Two"), 48);
    let doc =
        table(row("Head", false, "bottom", "single", 48) + &row("One", false, "top", "single", 8));
    assert_eq!(below(&doc, "One"), Value::Null, "no header row is repeated");
}

/// Where a page break cuts a table, Word gives a row the border it would have
/// as the table's first or last, and takes nothing from the row it is cut from.
#[test]
fn a_cell_reports_its_borders_at_a_page_break() {
    let row = |text: &str, borders: &str| {
        format!(
            "<w:tr><w:tc><w:tcPr><w:tcBorders>{borders}</w:tcBorders></w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr>"
        )
    };
    let edge = |side: &str, size: u32| format!(r#"<w:{side} w:val="single" w:sz="{size}"/>"#);
    let doc = Document::open(&with_body(&format!(
        "<w:tbl><w:tblPr><w:tblBorders>{}{}{}</w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w=\"2000\"/></w:tblGrid>{}{}{}{}</w:tbl><w:p/>",
        edge("top", 48),
        edge("bottom", 24),
        edge("insideH", 4),
        row("First", &edge("bottom", 32)),
        row("Plain", ""),
        row("Own", &(edge("top", 16) + r#"<w:bottom w:val="nil"/>"#)),
        row("Last", "")
    )))
    .unwrap();
    let at_break = |text: &str| view(&doc, around(&doc, text, "cell"))["break_borders"].clone();
    let line = |size: u32| json!({ "style": "single", "size_eighths": size });
    assert_eq!(
        at_break("Plain"),
        json!({ "top": line(48), "bottom": line(24) })
    );
    let own = at_break("Own");
    assert_eq!(
        (&own["top"], &own["bottom"]["style"]),
        (&line(16), &json!("nil"))
    );
}

/// Word states a merged cell's top border on its first part and its bottom
/// border on its last. A page break between them shows neither.
#[test]
fn a_merged_cell_reports_the_borders_of_its_middle_rows() {
    let edge = |side: &str, size: u32| format!(r#"<w:{side} w:val="single" w:sz="{size}"/>"#);
    let row = |text: &str, header: &str, part: &str| {
        format!(
            "<w:tr><w:trPr>{header}</w:trPr><w:tc><w:tcPr>{part}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc></w:tr>"
        )
    };
    let doc = Document::open(&with_body(&format!(
        "<w:tbl><w:tblPr><w:tblBorders>{}{}{}</w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w=\"2000\"/></w:tblGrid>{}{}{}{}</w:tbl><w:p/>",
        edge("top", 16),
        edge("bottom", 24),
        edge("insideH", 4),
        row("Head", "<w:tblHeader/>", &format!("<w:tcBorders>{}</w:tcBorders>", edge("bottom", 8))),
        row("Merged", "", &format!(r#"<w:vMerge w:val="restart"/><w:tcBorders>{}</w:tcBorders>"#, edge("top", 48))),
        row("", "", "<w:vMerge/>"),
        row("", "", &format!("<w:vMerge/><w:tcBorders>{}</w:tcBorders>", edge("bottom", 48))),
    )))
    .unwrap();
    let merged = view(&doc, around(&doc, "Merged", "cell"));
    let line = |size: u32| json!({ "style": "single", "size_eighths": size });
    assert_eq!(
        merged["middle_borders"],
        json!({ "top": line(16), "bottom": line(24), "header": line(8) })
    );
    assert_eq!(merged["break_borders"]["top"], line(48));
    assert_eq!(
        view(&doc, around(&doc, "Head", "cell")).get("middle_borders"),
        None
    );
}

/// Each expectation is what Word for Mac 16.109.1 drew for the fixture's
/// tables, lettered as the fixture labels them.
#[test]
fn table_styles_format_the_parts_each_table_turns_on() {
    let doc = Document::open(&generated("table-styles")).unwrap();
    let at = |table: char, row, column| cell_at(&doc, (table as u8 - b'A') as usize, row, column);
    let fill = |table, row, column| view(&doc, at(table, row, column))["shading"].clone();
    let border = |table, row, column, side: &str| {
        view(&doc, at(table, row, column))["borders"][side].clone()
    };
    let run = |table, row, column| first_run(&doc, at(table, row, column));
    let none = Value::Null;

    // A: the header row, the first column and banded rows.
    let header = json!({ "style": "single", "size_eighths": 4, "color": "156082" });
    assert_eq!(fill('A', 1, 3), "156082");
    assert_eq!(
        (&run('A', 1, 3)["bold"], &run('A', 1, 3)["color"]),
        (&json!(true), &json!("FFFFFF"))
    );
    assert_eq!(
        [
            fill('A', 2, 3),
            fill('A', 3, 3),
            fill('A', 4, 3),
            fill('A', 5, 3)
        ],
        [json!("C1E4F5"), none.clone(), json!("C1E4F5"), none.clone()],
        "bands count from the row after the header"
    );
    assert_eq!(
        fill('A', 2, 1),
        "C1E4F5",
        "a row band crosses the first column"
    );
    assert_eq!(
        run('A', 1, 1)["bold"],
        true,
        "header and first column share one style level"
    );
    assert_eq!(run('A', 3, 1)["bold"], true);
    assert_eq!(run('A', 3, 2).get("bold"), None);
    assert_eq!(fill('A', 3, 2), none, "no column bands");
    assert_eq!(border('A', 1, 3, "top"), header);
    assert_eq!(
        border('A', 1, 3, "left"),
        none,
        "the header's inside borders are nil"
    );
    assert_eq!(
        border('A', 1, 3, "bottom"),
        header,
        "the header's own border wins its edge"
    );
    assert_eq!(border('A', 2, 3, "top"), header, "for both cells");

    // G states the same options as a bitmask, and H states none.
    for table in ['G', 'H'] {
        assert_eq!(
            [fill(table, 1, 3), fill(table, 2, 3), fill(table, 3, 2)],
            [json!("156082"), json!("C1E4F5"), none.clone()],
            "{table}"
        );
        assert_eq!(run(table, 3, 1)["bold"], true, "{table}");
    }

    // I: both header rows take the header row's part.
    assert_eq!(
        [fill('I', 2, 3), fill('I', 3, 3), fill('I', 4, 3)],
        [json!("156082"), json!("C1E4F5"), none.clone()]
    );
    assert_eq!(run('I', 2, 3)["color"], "FFFFFF");

    // F: banded columns alone start at the first column.
    assert_eq!(
        [fill('F', 1, 1), fill('F', 1, 2), fill('F', 3, 3)],
        [json!("F2F2F2"), none.clone(), json!("F2F2F2")]
    );

    // J and K: rows over columns over bands, and corners over all.
    assert_eq!(
        [
            fill('J', 1, 1),
            fill('J', 1, 5),
            fill('J', 5, 1),
            fill('J', 2, 1),
            fill('J', 2, 5)
        ],
        ["FF0000", "FF0000", "0000FF", "FF00FF", "808080"].map(|f| json!(f))
    );
    assert_eq!(
        [fill('J', 2, 2), fill('J', 2, 3), fill('J', 3, 2)],
        ["FFFF99", "FFCC99", "FFFF99"].map(|f| json!(f)),
        "column bands cover row bands"
    );
    assert_eq!(
        [
            fill('K', 1, 1),
            fill('K', 1, 5),
            fill('K', 5, 1),
            fill('K', 5, 5),
            fill('K', 1, 2)
        ],
        ["663300", "006666", "660066", "999900", "FF0000"].map(|f| json!(f))
    );

    // L: each band crosses the other direction's edges, not its own.
    assert_eq!(run('L', 1, 2)["italic"], true);
    assert_eq!(run('L', 1, 3)["color"], "C00000");
    assert_eq!(
        (run('L', 1, 1).get("italic"), run('L', 1, 5).get("color")),
        (None, None)
    );
    assert_eq!(run('L', 2, 1)["underline"], "single");
    assert_eq!(run('L', 3, 5)["strike"], true);
    assert_eq!(
        (&run('L', 5, 2)["italic"], run('L', 5, 2).get("underline")),
        (&json!(true), None)
    );

    // M: a corner needs both of its options.
    assert_eq!(
        [fill('M', 1, 1), fill('M', 1, 5), fill('M', 5, 5)],
        ["FF0000", "006666", "808080"].map(|f| json!(f))
    );

    // E and D: where two cells' borders meet.
    let thick = json!({ "style": "single", "size_eighths": 12, "color": "666666" });
    assert_eq!(
        (border('E', 1, 2, "bottom"), border('E', 2, 2, "top")),
        (thick.clone(), thick)
    );
    let orange = json!({ "style": "single", "size_eighths": 4, "color": "E97132" });
    assert_eq!(
        (border('D', 2, 1, "right"), border('D', 2, 2, "left")),
        (orange.clone(), orange),
        "a stated border beats the first column's nil"
    );
    let double = json!({ "style": "double", "size_eighths": 4, "color": "E97132" });
    assert_eq!(
        (border('D', 4, 3, "bottom"), border('D', 5, 3, "top")),
        (double.clone(), double),
        "the heavier border wins"
    );

    // N to P: a row that is the header row is not also the last row, and a
    // column that is the first column is not also the last.
    assert_eq!(
        [fill('N', 1, 1), fill('N', 1, 4)],
        [json!("FF0000"), json!("FF0000")]
    );
    assert_eq!(
        [fill('O', 1, 1), fill('O', 1, 2), fill('O', 1, 3)],
        [json!("663300"), json!("FF0000"), json!("006666")]
    );
    assert_eq!(fill('P', 2, 1), "FF00FF");

    // Q: every header row takes the top corners, and the rows after them do not.
    assert_eq!(
        [fill('Q', 2, 1), fill('Q', 2, 2), fill('Q', 2, 3)],
        [json!("663300"), json!("FF0000"), json!("006666")]
    );
    assert_eq!(
        [fill('Q', 3, 1), fill('Q', 3, 3)],
        [json!("FF00FF"), json!("808080")]
    );
}

#[test]
fn table_style_bands_cover_the_rows_and_columns_the_style_groups() {
    let bytes = generated("table-styles");
    let styles = part(&bytes, "word/styles.xml");
    let at = styles.find(r#"w:styleId="Bands""#).unwrap();
    let wide = styles[at..]
        .replacen(
            r#"<w:tblStyleRowBandSize w:val="1"/>"#,
            r#"<w:tblStyleRowBandSize w:val="2"/>"#,
            1,
        )
        .replacen(
            r#"<w:tblStyleColBandSize w:val="1"/>"#,
            r#"<w:tblStyleColBandSize w:val="2"/>"#,
            1,
        );
    let styles = format!("{}{wide}", &styles[..at]);
    let doc = Document::open(&rewrite(&bytes, "word/styles.xml", Some(styles.as_bytes()))).unwrap();
    let run = |row, column| first_run(&doc, cell_at(&doc, 11, row, column));
    assert_eq!(
        [
            &run(2, 1)["underline"],
            &run(3, 1)["underline"],
            &run(4, 1)["strike"]
        ],
        [&json!("single"), &json!("single"), &json!(true)],
        "rows two and three are the first band"
    );
    assert_eq!(
        [
            &run(1, 2)["italic"],
            &run(1, 3)["italic"],
            &run(1, 4)["color"]
        ],
        [&json!(true), &json!(true), &json!("C00000")],
        "columns two and three are the first band"
    );
}

#[test]
fn sections_report_how_they_start_and_lay_out_pages() {
    let doc = Document::open(&generated("sections")).unwrap();
    let json = doc.inspect_json();
    assert_eq!(json["settings"]["even_and_odd_headers"], true);
    let sections: Vec<Value> = json["stories"][0]["children"]
        .as_array()
        .unwrap()
        .iter()
        .filter_map(|b| match b["type"].as_str() {
            Some("paragraph") => b.get("section").cloned(),
            Some("section") => Some(b.clone()),
            _ => None,
        })
        .collect();
    assert_eq!(sections.len(), 3);
    assert_eq!(sections[0]["start"], "nextPage");
    assert_eq!(sections[0]["title_page"], true);
    assert_eq!(
        sections[0]["page_numbers"],
        json!({ "start": 1, "format": "lowerRoman" })
    );
    let kinds: Vec<&Value> = sections[0]["headers"]
        .as_array()
        .unwrap()
        .iter()
        .map(|h| &h["kind"])
        .collect();
    assert_eq!(kinds, ["default", "first", "even"]);
    assert_eq!(sections[1]["orientation"], "landscape");
    assert_eq!(sections[1]["start"], "nextPage");
    assert!(sections[1].get("title_page").is_none());
    assert!(sections[1].get("columns").is_none());
    assert_eq!(sections[2]["start"], "continuous");
    assert_eq!(
        sections[2]["columns"],
        json!({ "count": 2, "space_twips": 708 })
    );
}

#[test]
fn field_results_name_the_innermost_field_holding_them() {
    let doc = Document::open(&generated("sections")).unwrap();
    let field = |doc: &Document, needle: &str| view(doc, text_node(doc, needle))["field"].clone();
    assert_eq!(field(&doc, "1"), " PAGE ");
    assert_eq!(field(&doc, "4"), " NUMPAGES ");
    assert!(field(&doc, "Page ").is_null());

    let mixed = Document::open(&generated("complex-mixed")).unwrap();
    assert_eq!(
        field(&mixed, "Chapter two ... 2"),
        r#" TOC \o "1-3" "#,
        "a field's result can span paragraphs"
    );

    let bytes = generated("header-footer");
    let nested = part(&bytes, "word/footer1.xml").replace(
        r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>1</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#,
        concat!(
            r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> IF </w:instrText></w:r>"#,
            r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGE </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>7</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#,
            r#"<w:r><w:instrText xml:space="preserve"> = 1 "one" "many" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>many</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#,
            r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> TOC </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>Intro</w:t></w:r>"#,
            r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> PAGEREF _Toc1 </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>3</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#,
            r#"<w:r><w:fldChar w:fldCharType="end"/></w:r>"#
        ),
    );
    let doc = Document::open(&rewrite(
        &bytes,
        "word/footer1.xml",
        Some(nested.as_bytes()),
    ))
    .unwrap();
    assert_eq!(field(&doc, "7"), " PAGE ");
    assert_eq!(field(&doc, "many"), r#" IF  = 1 "one" "many" "#);
    assert_eq!(field(&doc, "Intro"), " TOC ");
    assert_eq!(
        field(&doc, "3"),
        " PAGEREF _Toc1 ",
        "a field inside another's result names its own instruction"
    );
}

#[test]
fn drawings_report_whether_they_sit_inline_or_anchored() {
    let doc = Document::open(&generated("anchored-image")).unwrap();
    let placements: Vec<Value> = every(&doc, "drawing")
        .into_iter()
        .map(|d| d["placement"].clone())
        .collect();
    assert_eq!(
        placements,
        [
            json!({
                "kind": "anchor",
                "horizontal": { "relative_to": "column", "offset_emu": 3657600 },
                "vertical": { "relative_to": "paragraph", "align": "top" },
                "wrap": "square",
                "behind": false,
                "distance_emu": { "top": 0, "left": 114300, "bottom": 0, "right": 114300 },
            }),
            json!({
                "kind": "anchor",
                "horizontal": { "relative_to": "page", "align": "center" },
                "vertical": { "relative_to": "page", "offset_emu": 914400 },
                "wrap": "none",
                "behind": true,
                "distance_emu": { "top": 0, "left": 0, "bottom": 0, "right": 0 },
            }),
            json!({ "kind": "inline" }),
        ]
    );
}

#[test]
fn runs_keep_their_formatting_before_a_tracked_change() {
    let doc = Document::open(&generated("tracked-changes")).unwrap();
    let run = view(&doc, around(&doc, "newly bold", "run"));
    assert_eq!(run["format_revision"], true);
    assert_eq!(run["props"], json!({ "bold": true }));
    assert_eq!(run["previous"], json!({}));
    assert_eq!(
        run["format_change"],
        json!({ "author": "Alice", "date": "2026-11-01T10:05:00Z" })
    );
    assert!(view(&doc, around(&doc, "Kept text", "run"))
        .get("previous")
        .is_none());
}

#[test]
fn tracked_paragraph_marks_name_who_changed_them() {
    let doc = Document::open(&generated("tracked-changes")).unwrap();
    let paragraph = view(
        &doc,
        around(&doc, "A whole inserted paragraph.", "paragraph"),
    );
    assert_eq!(paragraph["mark_revision"], "ins");
    assert_eq!(
        paragraph["mark_change"],
        json!({ "author": "Alice", "date": "2026-11-01T10:06:00Z" })
    );
    assert!(view(&doc, around(&doc, "Kept text", "paragraph"))
        .get("mark_change")
        .is_none());
}

#[test]
fn a_move_names_its_range_so_its_source_and_destination_pair() {
    let doc = Document::open(&generated("tracked-changes")).unwrap();
    let revisions: Vec<(Value, Value)> = every(&doc, "revision")
        .into_iter()
        .map(|r| (r["change"].clone(), r["move_name"].clone()))
        .collect();
    assert_eq!(
        revisions,
        [
            (json!("ins"), Value::Null),
            (json!("del"), Value::Null),
            (json!("ins"), Value::Null),
            (json!("moveFrom"), json!("move1")),
            (json!("moveTo"), json!("move1")),
        ]
    );
}

#[test]
fn comments_are_a_story_and_runs_name_the_comments_holding_them() {
    let doc = Document::open(&generated("complex-mixed")).unwrap();
    let comments = every(&doc, "comment");
    assert_eq!(comments.len(), 1);
    assert_eq!(comments[0]["comment_id"], "0");
    assert_eq!(comments[0]["author"], "Reviewer");
    assert_eq!(comments[0]["initials"], "R");
    assert_eq!(comments[0]["date"], "2026-11-14T00:00:00Z");
    assert_eq!(
        around(&doc, "Check this wording.", "comment").to_string(),
        comments[0]["id"]
    );
    assert!(matches!(
        doc.node(text_node(&doc, "Check this wording.")).unwrap().support,
        docx_engine::Support::ReadOnly(reason) if reason.contains("comment")
    ));

    assert_eq!(
        view(
            &doc,
            around(&doc, "Closing paragraph with a comment.", "run")
        )["comments"],
        json!(["0"])
    );
    // The range ends before the reference's own run.
    let reference = every(&doc, "marker")
        .into_iter()
        .find(|m| m["element"].as_str().unwrap().ends_with("commentReference"))
        .unwrap();
    assert_eq!(reference["marker_id"], "0");
    let marker: NodeId = reference["id"].as_str().unwrap().parse().unwrap();
    let run = doc.node(marker).unwrap().parent.unwrap();
    assert!(view(&doc, run).get("comments").is_none());
}

#[test]
fn part_bytes_read_any_part_as_opened() {
    let doc = Document::open(&generated("image")).unwrap();
    let png = doc.part_bytes("word/media/image1.png").unwrap();
    assert!(png.starts_with(b"\x89PNG"));
    assert_eq!(
        png,
        part_bytes_of(&generated("image"), "word/media/image1.png")
    );
    assert!(doc.part_bytes("word/media/missing.png").is_none());
}

fn part_bytes_of(bytes: &[u8], name: &str) -> Vec<u8> {
    entries(bytes)
        .into_iter()
        .find(|(n, _)| n == name)
        .unwrap()
        .1
}

#[test]
fn a_cell_beside_a_wrapped_cell_shares_an_inside_border_with_it() {
    let cell = |text: &str| {
        format!(
            r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"#
        )
    };
    let wrapped = |text: &str| {
        format!(
            "<w:sdt><w:sdtPr/><w:sdtContent>{}</w:sdtContent></w:sdt>",
            cell(text)
        )
    };
    let borders = r#"<w:tblBorders><w:top w:val="single" w:sz="24"/><w:left w:val="single" w:sz="24"/><w:bottom w:val="single" w:sz="24"/><w:right w:val="single" w:sz="24"/><w:insideH w:val="single" w:sz="4"/><w:insideV w:val="single" w:sz="4"/></w:tblBorders>"#;
    let table = |row: String| {
        with_body(&format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/>{borders}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{row}</w:tr></w:tbl><w:p/>"#
        ))
    };
    let (outer, inside) = (
        json!({ "style": "single", "size_eighths": 24 }),
        json!({ "style": "single", "size_eighths": 4 }),
    );

    let doc = Document::open(&table(wrapped("Wrapped") + &cell("Plain"))).unwrap();
    let plain = view(&doc, around(&doc, "Plain", "cell"));
    assert_eq!(plain["borders"]["left"], inside, "after a wrapped cell");
    assert_eq!(plain["borders"]["right"], outer);

    let doc = Document::open(&table(cell("Plain") + &wrapped("Wrapped"))).unwrap();
    let plain = view(&doc, around(&doc, "Plain", "cell"));
    assert_eq!(plain["borders"]["left"], outer);
    assert_eq!(plain["borders"]["right"], inside, "before a wrapped cell");
}

#[test]
fn page_fields_tell_a_layout_which_field_and_what_number_to_draw() {
    let field = |begin: &str, instruction: &str, result: &str| {
        format!(
            r#"<w:r><w:fldChar w:fldCharType="begin"{begin}/></w:r><w:r><w:instrText xml:space="preserve"> {instruction} </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r><w:r><w:t>{result}</w:t></w:r><w:r><w:fldChar w:fldCharType="end"/></w:r>"#
        )
    };
    let bytes = with_body(&[
        format!(
            "<w:p>{}<w:r><w:tab/></w:r>{}</w:p>",
            field("", "PAGE", "first"),
            field("", "PAGE", "second")
        ),
        format!("<w:p>{}</w:p>", field("", r"PAGE \* roman \* MERGEFORMAT", "rom")),
        format!("<w:p>{}</w:p>", field("", r"NUMPAGES \* Arabic", "total")),
        format!("<w:p>{}</w:p>", field("", "SECTIONPAGES", "section")),
        format!("<w:p>{}</w:p>", field(r#" w:fldLock="1""#, "PAGE", "42")),
        format!("<w:p>{}</w:p>", field("", r"PAGE \* Ordinal", "1st")),
        format!("<w:p>{}</w:p>", field("", "DATE", "today")),
        r#"<w:p><w:fldSimple w:instr=" PAGE "><w:r><w:t>simple</w:t></w:r></w:fldSimple></w:p>"#.to_string(),
    ]
    .concat());
    let doc = Document::open(&bytes).unwrap();
    let page = |needle: &str| view(&doc, text_node(&doc, needle))["page_field"].clone();
    // Two fields with one instruction are two fields.
    assert_eq!(page("first")["number"], "page");
    assert_ne!(page("first")["field"], page("second")["field"]);
    assert!(page("first").get("format").is_none());
    assert_eq!(
        page("rom"),
        json!({ "field": page("rom")["field"], "number": "page", "format": "lowerRoman" })
    );
    assert_eq!(page("total")["number"], "num_pages");
    assert_eq!(page("total")["format"], "decimal");
    assert_eq!(page("section")["number"], "section_pages");
    // A locked field, a format the engine does not know and another kind of
    // field keep the result the file holds.
    for kept in ["42", "1st", "today"] {
        assert!(page(kept).is_null(), "{kept}");
    }
    assert_eq!(page("simple")["number"], "page");
    assert_eq!(view(&doc, text_node(&doc, "simple"))["field"], "PAGE");
}

#[test]
fn section_references_match_the_part_names_of_their_stories() {
    let base = generated("header-footer");
    let rels = "word/_rels/document.xml.rels";
    let targets = part(&base, rels)
        .replace("header1.xml", "Header1.xml")
        .replace("footer1.xml", "Footer1.xml");
    let doc = Document::open(&rewrite(&base, rels, Some(targets.as_bytes()))).unwrap();
    let section = &every(&doc, "section")[0];
    for (key, part) in [
        ("headers", "word/header1.xml"),
        ("footers", "word/footer1.xml"),
    ] {
        assert_eq!(section[key][0]["part"], part);
    }
}

#[test]
fn a_paragraph_reports_the_style_in_effect() {
    let styled = |style: &str, text: &str| {
        format!(
            r#"<w:p><w:pPr><w:pStyle w:val="{style}"/></w:pPr><w:r><w:t>{text}</w:t></w:r></w:p>"#
        )
    };
    let doc = Document::open(&with_body(&format!(
        r#"<w:p><w:r><w:t>Inherited</w:t></w:r></w:p>{}{}{}"#,
        styled("Normal", "Explicit"),
        styled("Missing", "Undefined"),
        styled("ListBullet", "Bullet"),
    )))
    .unwrap();
    let style = |text| view(&doc, around(&doc, text, "paragraph"))["effective_style"].clone();
    for text in ["Inherited", "Explicit", "Undefined"] {
        assert_eq!(style(text), "Normal", "{text}");
    }
    assert_eq!(style("Bullet"), "ListBullet");
}

#[test]
fn a_vertical_merge_takes_the_bottom_border_of_the_last_row_it_covers() {
    let cell = |merge: &str, text: &str| {
        let merge = match merge {
            "" => String::new(),
            merge => format!(r#"<w:vMerge w:val="{merge}"/>"#),
        };
        format!(
            r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/>{merge}</w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"#
        )
    };
    let borders = r#"<w:tblBorders><w:top w:val="single" w:sz="24"/><w:left w:val="single" w:sz="24"/><w:bottom w:val="single" w:sz="24"/><w:right w:val="single" w:sz="24"/><w:insideH w:val="single" w:sz="4"/><w:insideV w:val="single" w:sz="4"/></w:tblBorders>"#;
    // The first column merges rows one and two; the second merges rows two and three.
    let rows = [
        cell("restart", "Upper") + &cell("", "Alone"),
        cell("continue", "") + &cell("restart", "Lower"),
        cell("", "Last") + &cell("continue", ""),
    ]
    .map(|row| format!("<w:tr>{row}</w:tr>"))
    .concat();
    let doc = Document::open(&with_body(&format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/>{borders}</w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid>{rows}</w:tbl><w:p/>"#
    )))
    .unwrap();
    let (outer, inside) = (
        json!({ "style": "single", "size_eighths": 24 }),
        json!({ "style": "single", "size_eighths": 4 }),
    );
    let bottom = |text| view(&doc, around(&doc, text, "cell"))["borders"]["bottom"].clone();
    assert_eq!(
        bottom("Upper"),
        inside,
        "a merge that ends above the last row"
    );
    assert_eq!(bottom("Lower"), outer, "a merge that reaches the last row");
    assert_eq!(bottom("Last"), outer);
}

#[test]
fn a_vertical_merge_uses_the_stated_bottom_border_of_its_terminal_cell() {
    let xml = r#"<w:tbl><w:tblPr><w:tblBorders><w:bottom w:val="single" w:sz="12"/></w:tblBorders></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid>
        <w:tr><w:tc><w:tcPr><w:vMerge w:val="restart"/><w:tcBorders><w:bottom w:val="single" w:sz="4"/></w:tcBorders></w:tcPr><w:p><w:r><w:t>Head</w:t></w:r></w:p></w:tc></w:tr>
        <w:tr>{terminal}</w:tr></w:tbl><w:p/>"#;
    let continuation = |border| format!("<w:tc><w:tcPr><w:vMerge/>{border}</w:tcPr><w:p/></w:tc>");
    for (terminal, bottom) in [
        (
            continuation(r#"<w:tcBorders><w:bottom w:val="single" w:sz="18"/></w:tcBorders>"#),
            json!(18),
        ),
        (
            continuation(r#"<w:tcBorders><w:bottom w:val="nil"/></w:tcBorders>"#),
            Value::Null,
        ),
        (continuation(""), json!(12)),
        // A content control around the cell leaves it a cell.
        (
            format!(
                "<w:sdt><w:sdtPr/><w:sdtContent>{}</w:sdtContent></w:sdt>",
                continuation("")
            ),
            json!(12),
        ),
        (
            format!(
                r#"<w:customXml w:element="x">{}</w:customXml>"#,
                continuation("")
            ),
            json!(4),
        ),
    ] {
        let doc = Document::open(&with_body(&xml.replace("{terminal}", &terminal))).unwrap();
        let cell = around(&doc, "Head", "cell");
        let row = around(&doc, "Head", "row");
        let table = around(&doc, "Head", "table");
        for projection in [
            view(&doc, cell),
            view(&doc, row)["children"][0].clone(),
            view(&doc, table)["children"][0]["children"][0].clone(),
        ] {
            assert_eq!(projection["borders"]["bottom"]["size_eighths"], bottom);
        }
    }
}
