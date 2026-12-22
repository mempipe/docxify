use super::common;

use common::*;
use docx_engine::{Command, Control, Document, EditError, Fill, Format, NodeId, NodeKind};

const DOCUMENT: &str = "word/document.xml";

/// The content control with this alias.
fn control(doc: &Document, alias: &str) -> NodeId {
    let body = doc.stories().next().unwrap().id;
    doc.descendants(body)
        .into_iter()
        .find(|&id| {
            matches!(&doc.node(id).unwrap().kind,
                NodeKind::ContentControl { alias: Some(a), .. } if a == alias)
        })
        .unwrap_or_else(|| panic!("no control {alias:?}"))
}

/// What a control shows, a line break as a line feed.
fn shown(doc: &Document, id: NodeId) -> String {
    doc.descendants(id)
        .into_iter()
        .filter_map(|d| match &doc.node(d).unwrap().kind {
            NodeKind::Text { text } => Some(text.clone()),
            NodeKind::Break { .. } => Some("\n".to_string()),
            _ => None,
        })
        .collect()
}

/// A control's type and whether its placeholder shows.
fn state(doc: &Document, id: NodeId) -> (Control, bool) {
    match &doc.node(id).unwrap().kind {
        NodeKind::ContentControl {
            control,
            placeholder,
            ..
        } => (control.clone(), *placeholder),
        kind => panic!("{kind:?}"),
    }
}

fn fill(doc: &Document, alias: &str, fill: Fill) -> Command {
    Command::FillContentControl {
        control: control(doc, alias),
        fill,
    }
}

fn fills() -> Vec<(&'static str, Fill)> {
    vec![
        ("Name", Fill::Text("Ada Lovelace".into())),
        ("Agree", Fill::Checked(true)),
        ("Size", Fill::Item("M".into())),
        ("Colour", Fill::Item("Green".into())),
        ("Start date", Fill::Date("2026-11-16".into())),
        ("Address", Fill::Text("1 New Street\nLondon".into())),
        ("Notes", Fill::Text("Two lines\nhere".into())),
    ]
}

#[test]
fn each_type_fills_as_word_writes_it_and_reopens_with_its_value() {
    let base = generated("content-controls");
    let mut doc = EditingDocument::open(&base).unwrap();
    for (alias, value) in fills() {
        let command = fill(&doc, alias, value);
        edit(&mut doc, command);
    }
    assert_eq!(doc.dirty_parts(), [DOCUMENT]);
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    for expected in [
        // The placeholder flag goes, and the run takes the control's run
        // properties instead of the placeholder style.
        concat!(
            r#"<w:sdtPr><w:rPr><w:b/></w:rPr><w:alias w:val="Name"/><w:tag w:val="name"/><w:id w:val="101"/><w:text/></w:sdtPr>"#,
            r#"<w:sdtContent><w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Ada Lovelace</w:t></w:r></w:sdtContent>"#,
        ),
        // A check box keeps its symbol's font.
        r#"<w14:checkbox><w14:checked w14:val="1"/><w14:checkedState"#,
        r#"<w:sdtContent><w:r><w:rPr><w:rFonts w:ascii="MS Gothic" w:eastAsia="MS Gothic" w:hAnsi="MS Gothic" w:hint="eastAsia"/></w:rPr><w:t xml:space="preserve">☒</w:t></w:r></w:sdtContent>"#,
        // A list shows the item's display text and records its value.
        r#"<w:id w:val="103"/><w:dropDownList w:lastValue="M"><w:listItem"#,
        r#"<w:t xml:space="preserve">Medium</w:t>"#,
        r#"<w:comboBox w:lastValue="Green">"#,
        r#"<w:t xml:space="preserve">Sea green</w:t>"#,
        // A date shows through its picture, in a paragraph like the one it replaces.
        r#"<w:date w:fullDate="2026-11-16T00:00:00Z"><w:dateFormat w:val="dddd, MMMM d, yyyy"/>"#,
        r#"<w:sdtContent><w:p><w:pPr><w:jc w:val="center"/></w:pPr><w:r><w:t xml:space="preserve">Monday, November 16, 2026</w:t></w:r></w:p></w:sdtContent>"#,
        // A line feed is a line break, formatted like the text it replaces.
        r#"<w:p><w:r><w:rPr><w:i/></w:rPr><w:t xml:space="preserve">1 New Street</w:t><w:br/><w:t xml:space="preserve">London</w:t></w:r></w:p>"#,
        r#"<w:t xml:space="preserve">Two lines</w:t><w:br/><w:t xml:space="preserve">here</w:t>"#,
    ] {
        assert!(xml.contains(expected), "{expected}\n{xml}");
    }
    assert!(!xml.contains("showingPlcHdr") && !xml.contains("PlaceholderText"));

    let doc = reopen("content-controls", &doc);
    let id = |alias| control(&doc, alias);
    assert_eq!(shown(&doc, id("Name")), "Ada Lovelace");
    assert_eq!(shown(&doc, id("Address")), "1 New Street\nLondon");
    assert_eq!(
        doc.text(id("Start date")).unwrap(),
        "Monday, November 16, 2026"
    );
    assert!(matches!(
        state(&doc, id("Agree")),
        (Control::Checkbox { checked: true, .. }, false)
    ));
    assert!(matches!(
        state(&doc, id("Size")),
        (Control::DropDown { last_value: Some(v), .. }, false) if v == "M"
    ));
    assert!(matches!(
        state(&doc, id("Start date")),
        (Control::Date { full_date: Some(d), .. }, false) if d == "2026-11-16T00:00:00Z"
    ));
    assert!(!state(&doc, id("Name")).1);
}

#[test]
fn undo_gives_back_the_file_and_redo_the_fill() {
    let base = generated("content-controls");
    for (alias, value) in fills() {
        let mut doc = EditingDocument::open(&base).unwrap();
        let command = fill(&doc, alias, value);
        edit(&mut doc, command);
        assert_editor_undo(alias, &base, &mut doc);
    }
}

#[test]
fn the_engine_reports_the_fill_as_it_does_an_edit() {
    let mut doc = EditingDocument::open(&generated("content-controls")).unwrap();
    let command = fill(&doc, "Name", Fill::Text("Ada".into()));
    edit(&mut doc, command);

    let command = fill(&doc, "Start date", Fill::Date("2026-01-02".into()));
    edit(&mut doc, command);

    // What a form fill makes stays out of other commands' reach, as the
    // control's content did. A text control's content is typed in.
    let text = text_node(&doc, "Friday, January 2, 2026");
    let refused = doc.run(Command::ReplaceText {
        node: text,
        range: None,
        text: "Bob".into(),
    });
    assert!(
        matches!(refused, Err(SessionError::Edit(EditError::ReadOnly { .. }))),
        "{refused:?}"
    );
    let text = text_node(&doc, "Ada");
    edit(
        &mut doc,
        Command::ReplaceText {
            node: text,
            range: None,
            text: "Bob".into(),
        },
    );

    // A filled control fills again, its run formatted like the last fill.
    let command = fill(&doc, "Name", Fill::Text("Grace Hopper".into()));
    edit(&mut doc, command);
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        xml.contains(
            r#"<w:r><w:rPr><w:b/></w:rPr><w:t xml:space="preserve">Grace Hopper</w:t></w:r>"#
        ),
        "{xml}"
    );
}

#[test]
fn a_fill_refuses_what_a_form_would_not_allow() {
    let base = generated("content-controls");
    let mut doc = EditingDocument::open(&base).unwrap();
    let text = |s: &str| Fill::Text(s.into());
    let cases: Vec<(&str, Fill, &str)> = vec![
        ("Reference", text("REF-2"), "it is locked against editing"),
        (
            "Company",
            text("Acme"),
            "it is bound to custom XML, which a fill would leave stale",
        ),
        (
            "Signature block",
            text("x"),
            "it holds more than text, which a fill would lose",
        ),
        (
            "Source",
            text("x"),
            "the control takes another kind of value",
        ),
        (
            "Name",
            Fill::Checked(true),
            "the control takes another kind of value",
        ),
        (
            "Agree",
            text("yes"),
            "the control takes another kind of value",
        ),
        (
            "Size",
            Fill::Date("2026-01-01".into()),
            "the control takes another kind of value",
        ),
        ("Name", text(""), "a text fill needs text"),
        ("Name", text("two\nlines"), "the control holds one line"),
        ("Agree", Fill::Checked(false), "it is unchecked already"),
        (
            "Size",
            Fill::Item("XL".into()),
            "no list item has that value",
        ),
        (
            "Colour",
            Fill::Item("Sea green".into()),
            "no list item has that value",
        ),
        (
            "Start date",
            Fill::Date("2026-02-30".into()),
            "the date is not a real date written YYYY-MM-DD",
        ),
        (
            "Start date",
            Fill::Date("16/11/2026".into()),
            "the date is not a real date written YYYY-MM-DD",
        ),
    ];
    for (alias, value, reason) in cases {
        let command = fill(&doc, alias, value);
        match doc.run(command.clone()) {
            Err(SessionError::Edit(EditError::Refused { reason: r, .. })) => {
                assert_eq!(r, reason, "{command:?}")
            }
            other => panic!("{command:?}: {other:?}"),
        }
    }
    let command = fill(&doc, "Name", text("tab\there"));
    assert!(matches!(
        doc.run(command),
        Err(SessionError::Edit(EditError::InvalidText {
            found: '\t',
            ..
        }))
    ));
    let paragraph = paragraph_with(&doc, "A form");
    let refused = doc.run(Command::FillContentControl {
        control: paragraph,
        fill: text("x"),
    });
    assert!(
        matches!(
            refused,
            Err(SessionError::Edit(EditError::WrongKind { .. }))
        ),
        "{refused:?}"
    );
    assert!(doc.dirty_parts().is_empty());
    assert_eq!(stories(&doc), stories(&Document::open(&base).unwrap()));
    // A control inside one people type in is filled like any other.
    let command = fill(&doc, "Signature", text("Ada"));
    edit(&mut doc, command);
    assert!(
        texts(&doc).contains(&"Signed: Ada".to_string()),
        "{:?}",
        texts(&doc)
    );
}

#[test]
fn a_fill_refuses_a_control_bound_with_word_2013_markup() {
    let base = generated("content-controls");
    let xml = part(&base, DOCUMENT);
    assert!(xml.contains("<w:dataBinding "));
    let xml = xml.replace(
        "<w:dataBinding ",
        r#"<w15:dataBinding xmlns:w15="http://schemas.microsoft.com/office/word/2012/wordml" "#,
    );
    let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&bytes).unwrap();
    let command = fill(&doc, "Company", Fill::Text("Acme".into()));
    let refused = doc.run(command);
    assert!(
        matches!(&refused, Err(SessionError::Edit(EditError::Refused { reason, .. }))
            if *reason == "it is bound to custom XML, which a fill would leave stale"),
        "{refused:?}"
    );
    assert!(doc.dirty_parts().is_empty());
}

#[test]
fn a_fill_respects_protection_in_either_compatibility_branch() {
    let base = generated("content-controls");
    let xml = part(&base, DOCUMENT);
    let wrapped = |property: &str, choice: bool| {
        let (a, b) = if choice {
            (property, "")
        } else {
            ("", property)
        };
        format!(
            r#"<mc:AlternateContent><mc:Choice Requires="w14">{a}</mc:Choice><mc:Fallback>{b}</mc:Fallback></mc:AlternateContent>"#
        )
    };
    for (alias, tag, reason) in [
        ("Company", "<w:dataBinding ", "bound to custom XML"),
        ("Reference", "<w:lock ", "locked against editing"),
    ] {
        let start = xml.find(tag).unwrap();
        let end = start + xml[start..].find("/>").unwrap() + 2;
        for choice in [true, false] {
            let mut alternate = xml.clone();
            alternate.replace_range(start..end, &wrapped(&xml[start..end], choice));
            let bytes = rewrite(&base, DOCUMENT, Some(alternate.as_bytes()));
            let mut doc = EditingDocument::open(&bytes).unwrap();
            let cmd = fill(&doc, alias, Fill::Text("Changed".into()));
            assert!(doc.run(cmd).unwrap_err().to_string().contains(reason));
            assert!(doc.dirty_parts().is_empty());
        }
    }
    // The choice protects the value and the fallback protects the container.
    let alternate = xml.replace(
        r#"<w:lock w:val="contentLocked"/>"#,
        r#"<mc:AlternateContent><mc:Choice Requires="w14"><w:lock w:val="contentLocked"/></mc:Choice><mc:Fallback><w:lock w:val="sdtLocked"/></mc:Fallback></mc:AlternateContent>"#,
    );
    let bytes = rewrite(&base, DOCUMENT, Some(alternate.as_bytes()));
    let doc = Document::open(&bytes).unwrap();
    assert!(
        matches!(&doc.node(control(&doc, "Reference")).unwrap().kind,
        NodeKind::ContentControl { lock: Some(lock), .. } if lock == "sdtContentLocked")
    );
}

#[test]
fn a_check_box_fills_whatever_prefix_the_document_gives_word_2010_markup() {
    let base = generated("content-controls");
    let xml = part(&base, DOCUMENT)
        .replace("xmlns:w14=", "xmlns:v14=")
        .replace("mc:Ignorable=\"w14 x\"", "mc:Ignorable=\"v14 x\"")
        .replace("w14:", "v14:");
    let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&bytes).unwrap();
    let command = fill(&doc, "Agree", Fill::Checked(true));
    edit(&mut doc, command);
    let out = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        out.contains(r#"<v14:checkbox><v14:checked v14:val="1"/>"#),
        "{out}"
    );
    assert!(matches!(
        state(&doc, control(&doc, "Agree")),
        (Control::Checkbox { checked: true, .. }, false)
    ));
    assert_editor_undo("v14", &bytes, &mut doc);

    // A check box without a checked state gets one.
    let xml = part(&base, DOCUMENT).replace(r#"<w14:checked w14:val="0"/>"#, "");
    let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&bytes).unwrap();
    let command = fill(&doc, "Agree", Fill::Checked(true));
    edit(&mut doc, command);
    let out = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        out.contains(r#"<w14:checkbox><w14:checked w14:val="1"/><w14:checkedState"#),
        "{out}"
    );
}

#[test]
fn checking_a_box_only_changes_the_word_checkbox_state() {
    let base = generated("content-controls");
    let original = part(&base, DOCUMENT);
    let w14 = "http://schemas.microsoft.com/office/word/2010/wordml";
    for (source, expected) in [
        (
            r#"<e:checked e:val="foreign"/><c:checked e:val="keep" c:val="0"/>"#,
            r#"<e:checked e:val="foreign"/><c:checked e:val="keep" c:val="1"/>"#,
        ),
        (r#"<e:checked/>"#, r#"<c:checked c:val="1"/><e:checked/>"#),
    ] {
        let xml = original
            .replace(
                "<w:body>",
                &format!(r#"<w:body xmlns:c="{w14}" xmlns:e="urn:ext">"#),
            )
            .replace(
                "<w14:checkbox>",
                r#"<e:checkbox e:val="keep"/><c:checkbox>"#,
            )
            .replace("</w14:checkbox>", "</c:checkbox>")
            .replace(r#"<w14:checked w14:val="0"/>"#, source);
        let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
        let mut doc = EditingDocument::open(&bytes).unwrap();
        let command = fill(&doc, "Agree", Fill::Checked(true));
        edit(&mut doc, command);
        let out = doc.export().unwrap();
        let xml = part(&out, DOCUMENT);
        assert!(xml.contains(expected), "{xml}");
        assert!(xml.contains(r#"<e:checkbox e:val="keep"/>"#));
        let doc = Document::open(&out).unwrap();
        assert!(matches!(
            state(&doc, control(&doc, "Agree")).0,
            Control::Checkbox { checked: true, .. }
        ));
    }
}

#[test]
fn filling_a_list_preserves_foreign_and_single_quoted_attributes() {
    let base = generated("content-controls");
    let xml = part(&base, DOCUMENT)
        .replace(
            r#"w:lastValue="Red""#,
            "x:lastValue='extension' w:lastValue='Red'",
        )
        .replace(r#"w:value="Green""#, r#"w:value="Robin's green""#);
    let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&bytes).unwrap();
    let command = fill(&doc, "Colour", Fill::Item("Robin's green".into()));
    edit(&mut doc, command);
    let out = doc.export().unwrap();
    assert!(
        part(&out, DOCUMENT).contains("x:lastValue='extension' w:lastValue='Robin&apos;s green'")
    );
    let reopened = Document::open(&out).unwrap();
    assert_eq!(shown(&reopened, control(&reopened, "Colour")), "Sea green");
}

/// The properties of the first run a control holds.
fn run_props(doc: &Document, id: NodeId) -> docx_engine::ir::RunProps {
    doc.descendants(id)
        .into_iter()
        .find_map(|d| match &doc.node(d).unwrap().kind {
            NodeKind::Run(info) => Some(info.props.clone()),
            _ => None,
        })
        .expect("a run")
}

#[test]
fn a_fill_keeps_the_namespace_its_copied_run_properties_were_written_in() {
    let base = generated("content-controls");
    let w = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    let xml = part(&base, DOCUMENT)
        // What the control shows is formatted by its first run.
        .replace(
            "<w:r><w:rPr><w:i/></w:rPr><w:t>1 Old Street</w:t></w:r>",
            &format!(r#"<w:r xmlns:q="{w}"><w:rPr><q:i/></w:rPr><w:t>1 Old Street</w:t></w:r>"#),
        )
        // A placeholder is replaced in the format the control's properties give.
        .replace(
            "<w:sdtPr><w:rPr><w:b/></w:rPr>",
            &format!(r#"<w:sdtPr xmlns:q="{w}"><w:rPr><q:b/></w:rPr>"#),
        );
    let bytes = rewrite(&base, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&bytes).unwrap();
    for (alias, text) in [("Address", "2 New Street"), ("Name", "Ada")] {
        let command = fill(&doc, alias, Fill::Text(text.into()));
        edit(&mut doc, command);
    }
    assert_eq!(run_props(&doc, control(&doc, "Address")).italic, Some(true));
    assert_eq!(run_props(&doc, control(&doc, "Name")).bold, Some(true));
    let out = doc.export().unwrap();
    assert_valid("scoped run properties", &out);
    let reopened = Document::open(&out).unwrap();
    assert_eq!(
        shown(&reopened, control(&reopened, "Address")),
        "2 New Street"
    );
    assert_eq!(
        run_props(&reopened, control(&reopened, "Address")).italic,
        Some(true)
    );
    assert_eq!(
        run_props(&reopened, control(&reopened, "Name")).bold,
        Some(true)
    );
    assert!(doc.0.undo() && doc.0.undo());
    assert_eq!(entries(&doc.export().unwrap()), entries(&bytes));
}

#[test]
fn fills_use_the_actual_content_wrapper_namespace() {
    const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    for (block, empty) in [(false, false), (true, false), (true, true)] {
        let run = "<q:r><q:rPr><q:b/></q:rPr><q:t>Old</q:t></q:r>";
        let value = if empty {
            "<q:p/>".to_string()
        } else if block {
            format!("<q:p>{run}</q:p>")
        } else {
            run.to_string()
        };
        let control_xml = format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="Name"/><w:text/></w:sdtPr><q:sdtContent xmlns:q="{W}" xmlns:w="urn:extension">{value}</q:sdtContent></w:sdt>"#
        );
        let body = if block {
            control_xml
        } else {
            format!("<w:p>{control_xml}</w:p>")
        };
        let bytes = with_body(&body);
        let mut doc = EditingDocument::open(&bytes).unwrap();
        let cmd = fill(&doc, "Name", Fill::Text("New".into()));
        edit(&mut doc, cmd);
        let opened = reopen("control content scope", &doc);
        for view in [&*doc, &opened] {
            let id = control(view, "Name");
            assert_eq!(shown(view, id), "New");
            assert_eq!(run_props(view, id).bold, (!empty).then_some(true));
        }
        assert_editor_undo("control content scope", &bytes, &mut doc);
    }
}

#[test]
fn a_fill_requires_a_type_outside_compatibility_branches() {
    let alternate = |choice: &str, fallback: &str| {
        format!(
            r#"<mc:AlternateContent><mc:Choice Requires="w14">{choice}</mc:Choice><mc:Fallback>{fallback}</mc:Fallback></mc:AlternateContent>"#
        )
    };
    let checkbox = r#"<w14:checkbox><w14:checked w14:val="1"/></w14:checkbox>"#;
    let cases = [
        ("<w:sdtPr><x:picture/><w:text/></w:sdtPr>".into(), true),
        (
            format!("<w:sdtPr>{}</w:sdtPr>", alternate(checkbox, "<w:text/>")),
            false,
        ),
        (
            alternate(
                "<w:sdtPr><w:text/></w:sdtPr>",
                &format!("<w:sdtPr>{checkbox}</w:sdtPr>"),
            ),
            false,
        ),
        (
            format!(
                "<w:sdtPr><w:text/>{}</w:sdtPr>",
                alternate("<w:tag w:val=\"Name\"/>", "<x:picture/>")
            ),
            true,
        ),
    ];
    for (properties, allowed) in cases {
        let bytes = with_body(&format!("<w:p><w:sdt>{properties}<w:sdtContent><w:r><w:t>☒</w:t></w:r></w:sdtContent></w:sdt></w:p>"));
        let mut doc = EditingDocument::open(&bytes).unwrap();
        let control = doc
            .descendants(doc.paragraphs()[0])
            .into_iter()
            .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::ContentControl { .. }))
            .unwrap();
        let result = doc.run(Command::FillContentControl {
            control,
            fill: Fill::Text("Hello".into()),
        });
        if allowed {
            result.unwrap();
            let reopened = Document::open(&doc.export().unwrap()).unwrap();
            assert_eq!(shown(&reopened, control), "Hello");
        } else {
            assert!(result.is_err(), "{properties}");
            assert!(!doc.0.undo());
            assert_eq!(doc.export().unwrap(), bytes);
        }
    }
}

/// `name` with `w:temporary` added to the controls with these aliases.
fn one_time(name: &str, aliases: &[&str]) -> Vec<u8> {
    let bytes = generated(name);
    let mut xml = part(&bytes, DOCUMENT);
    for alias in aliases {
        let tag = format!(r#"<w:alias w:val="{alias}"/>"#);
        assert_eq!(xml.matches(&tag).count(), 1, "{alias}");
        xml = xml.replace(&tag, &format!("{tag}<w:temporary/>"));
    }
    rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()))
}

fn has_control(bytes: &[u8], alias: &str) -> bool {
    part(bytes, DOCUMENT).contains(&format!(r#"<w:alias w:val="{alias}"/>"#))
}

#[test]
fn a_fill_removes_a_one_time_control_and_keeps_what_it_put_there() {
    for (alias, value) in fills() {
        let base = one_time("content-controls", &[alias]);
        let mut doc = EditingDocument::open(&base).unwrap();
        let command = fill(&doc, alias, value.clone());
        edit(&mut doc, command);
        let out = doc.export().unwrap();
        assert_valid(alias, &out);
        assert!(!has_control(&out, alias), "{alias} stayed");
        let kept = match &value {
            Fill::Text(text) => text.split('\n').next().unwrap().to_string(),
            Fill::Checked(_) => "☒".into(),
            Fill::Item(value) => if value == "M" { "Medium" } else { "Sea green" }.into(),
            Fill::Date(_) => "Monday, November 16, 2026".into(),
        };
        assert!(
            texts(&Document::open(&out).unwrap())
                .concat()
                .contains(&kept),
            "{alias}: {kept}"
        );
        assert_editor_undo(alias, &base, &mut doc);
    }
}

#[test]
fn typing_or_deleting_removes_a_one_time_control_but_formatting_does_not() {
    let base = one_time("content-controls", &["Notes"]);
    for name in ["typing", "deleting", "formatting"] {
        let mut doc = EditingDocument::open(&base).unwrap();
        let node = text_node(&doc, "West");
        let command = match name {
            "typing" => Command::InsertText {
                at: at(node, 1),
                text: "x".into(),
            },
            "deleting" => Command::ReplaceText {
                node,
                range: Some(docx_engine::TextRange { start: 0, end: 1 }),
                text: String::new(),
            },
            _ => Command::FormatRange {
                from: at(node, 0),
                to: at(node, 4),
                format: docx_engine::Format {
                    bold: Some(true),
                    ..Default::default()
                },
            },
        };
        edit(&mut doc, command);
        let out = doc.export().unwrap();
        assert_valid(name, &out);
        assert_eq!(has_control(&out, "Notes"), name == "formatting", "{name}");
        assert_editor_undo(name, &base, &mut doc);
    }
}

#[test]
fn a_one_time_control_does_not_come_back_when_its_contents_are_cleared() {
    let base = one_time("content-controls", &["Notes"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let command = fill(&doc, "Notes", Fill::Text("Ada".into()));
    edit(&mut doc, command);
    let ada = text_node(&doc, "Ada");
    edit(
        &mut doc,
        Command::ReplaceText {
            node: ada,
            range: None,
            text: String::new(),
        },
    );
    let out = doc.export().unwrap();
    assert_valid("cleared", &out);
    assert!(!has_control(&out, "Notes"));
}

#[test]
fn a_one_time_control_locked_against_deletion_stays_when_its_contents_change() {
    let locked = |name, alias| {
        let bytes = one_time(name, &[alias]);
        let xml = part(&bytes, DOCUMENT).replace(
            "<w:temporary/>",
            r#"<w:temporary/><w:lock w:val="sdtLocked"/>"#,
        );
        rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()))
    };
    for (alias, value) in fills() {
        let mut doc = EditingDocument::open(&locked("content-controls", alias)).unwrap();
        let command = fill(&doc, alias, value);
        edit(&mut doc, command);
        assert!(has_control(&doc.export().unwrap(), alias), "{alias} went");
    }
    let mut doc = EditingDocument::open(&locked("control-placeholders", "Notes")).unwrap();
    let at = docx_engine::Point::Start {
        start: paragraph_with(&doc, "Enter notes."),
    };
    let text = "Typed".into();
    edit(&mut doc, Command::InsertText { at, text });
    let out = doc.export().unwrap();
    assert!(part(&out, DOCUMENT).contains("Typed"));
    assert!(has_control(&out, "Notes"), "Notes went");
}

#[test]
fn merging_or_removing_inside_a_one_time_control_removes_it() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let (start, end) = (
        xml.find("<w:sdt>").unwrap(),
        xml.rfind("</w:sdt>").unwrap() + 8,
    );
    let cell = "<w:tc><w:tcPr><w:tcW w:w=\"2000\" w:type=\"dxa\"/></w:tcPr><w:p><w:r><w:t>Cell</w:t></w:r></w:p></w:tc>";
    let controls = [
        r#"<w:sdt><w:sdtPr><w:alias w:val="Name"/><w:id w:val="301"/><w:temporary/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t><w:tab/><w:t>L</w:t></w:r></w:sdtContent></w:sdt><w:r><w:t xml:space="preserve"> today.</w:t></w:r></w:p>"#.to_string(),
        r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/><w:id w:val="302"/><w:temporary/></w:sdtPr><w:sdtContent><w:p><w:bookmarkStart w:id="1" w:name="Mark"/><w:r><w:t>First</w:t></w:r><w:bookmarkEnd w:id="1"/></w:p><w:p><w:r><w:t>Second</w:t><w:tab/><w:t>tab</w:t></w:r></w:p></w:sdtContent></w:sdt>"#.to_string(),
        format!(r#"<w:sdt><w:sdtPr><w:alias w:val="Grid"/><w:id w:val="303"/><w:temporary/></w:sdtPr><w:sdtContent><w:p><w:r><w:t>Above</w:t></w:r></w:p><w:tbl><w:tblPr><w:tblW w:w="2000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{cell}</w:tr></w:tbl><w:p><w:r><w:t>Below</w:t></w:r></w:p></w:sdtContent></w:sdt>"#),
    ];
    let xml = format!("{}{}{}", &xml[..start], controls.concat(), &xml[end..]);
    let base = rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()));
    // Node IDs are the same each time the same bytes are opened.
    let probe = EditingDocument::open(&base).unwrap();
    let inside = |alias, kind: fn(&NodeKind) -> bool| {
        (probe.descendants(control(&probe, alias)).into_iter())
            .find(|&id| kind(&probe.node(id).unwrap().kind))
            .unwrap()
    };
    let tab = |k: &NodeKind| matches!(k, NodeKind::Tab);
    let cases = [
        (
            "Name",
            Command::RemoveNode {
                node: inside("Name", tab),
            },
        ),
        (
            "Notes",
            Command::RemoveNode {
                node: inside("Notes", tab),
            },
        ),
        (
            "Notes",
            Command::MergeParagraphs {
                paragraph: paragraph_with(&probe, "First"),
            },
        ),
        (
            "Grid",
            Command::RemoveNode {
                node: inside("Grid", |k| matches!(k, NodeKind::Table(_))),
            },
        ),
    ];
    for (alias, command) in cases {
        let mut doc = EditingDocument::open(&base).unwrap();
        let name = format!("{command:?}");
        edit(&mut doc, command);
        let out = doc.export().unwrap();
        assert_valid(alias, &out);
        assert!(!has_control(&out, alias), "{name} left {alias}");
        assert_editor_undo(alias, &base, &mut doc);
    }

    // Removing a bookmark leaves the contents as they were, and Word keeps
    // the control.
    let mut doc = EditingDocument::open(&base).unwrap();
    let node = inside("Notes", |k| matches!(k, NodeKind::Marker { .. }));
    edit(&mut doc, Command::RemoveNode { node });
    let out = doc.export().unwrap();
    assert!(!part(&out, DOCUMENT).contains("bookmarkStart"));
    assert!(has_control(&out, "Notes"));

    // Word keeps the control when the paragraph before it joins its first
    // paragraph, since its contents stay as they were. The engine refuses
    // that join, which keeps it too.
    let mut doc = EditingDocument::open(&base).unwrap();
    let paragraph = paragraph_with(&doc, "today.");
    assert!(doc.run(Command::MergeParagraphs { paragraph }).is_err());
    assert!(has_control(&doc.export().unwrap(), "Notes"));
}

/// The run that holds exactly `text`.
fn run_with<'x>(xml: &'x str, text: &str) -> &'x str {
    let at = xml
        .find(&format!(">{text}</w:t>"))
        .unwrap_or_else(|| panic!("no run {text:?}"));
    &xml[xml[..at]
        .rfind("<w:r>")
        .or_else(|| xml[..at].rfind("<w:r "))
        .unwrap()..at]
}

fn at_start(doc: &Document, needle: &str) -> docx_engine::Point {
    docx_engine::Point::Text {
        node: text_node(doc, needle),
        offset: 0,
    }
}

#[test]
fn later_edits_keep_a_removed_one_time_control_removed() {
    // Each edit after the first rebuilds only the paragraph it changes.
    let base = one_time("control-placeholders", &["Notes"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let start = docx_engine::Point::Start {
        start: paragraph_with(&doc, "Enter notes."),
    };
    for text in ["A", "B", "C"] {
        let at = match text {
            "A" => start,
            _ => at_start(&doc, "A"),
        };
        edit(
            &mut doc,
            Command::InsertText {
                at,
                text: text.into(),
            },
        );
    }
    let out = doc.export().unwrap();
    assert!(!has_control(&out, "Notes"));
    assert!(part(&out, DOCUMENT).contains("CBA"));

    let base = one_time("content-controls", &["Agree"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let command = fill(&doc, "Agree", Fill::Checked(true));
    edit(&mut doc, command);
    let at = docx_engine::Point::End {
        end: paragraph_with(&doc, "☒"),
    };
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "!".into(),
        },
    );
    assert!(!has_control(&doc.export().unwrap(), "Agree"));
}

#[test]
fn clearing_a_removed_one_time_control_does_not_bring_its_prompt_back() {
    let base = one_time("control-placeholders", &["Notes"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let at = docx_engine::Point::Start {
        start: paragraph_with(&doc, "Enter notes."),
    };
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "Typed".into(),
        },
    );
    let node = text_node(&doc, "Typed");
    edit(
        &mut doc,
        Command::ReplaceText {
            node,
            range: None,
            text: String::new(),
        },
    );
    let out = doc.export().unwrap();
    assert!(!part(&out, DOCUMENT).contains("Enter notes."));
    assert!(!has_control(&out, "Notes"));
}

#[test]
fn a_removed_plain_text_control_takes_later_formatting() {
    let not_bold = Format {
        bold: Some(false),
        ..Default::default()
    };
    let base = one_time("content-controls", &["Name"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let command = fill(&doc, "Name", Fill::Text("Ada".into()));
    edit(&mut doc, command);
    let node = text_node(&doc, "Ada");
    let (from, to) = (
        docx_engine::Point::Text { node, offset: 0 },
        docx_engine::Point::Text { node, offset: 1 },
    );
    edit(
        &mut doc,
        Command::FormatRange {
            from,
            to,
            format: not_bold,
        },
    );
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        !run_with(&xml, "A").contains("<w:b/>"),
        "{}",
        run_with(&xml, "A")
    );
    assert!(run_with(&xml, "da").contains("<w:b/>"));

    let base = one_time("content-controls", &["Address"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let paragraph = paragraph_with(&doc, "1 Old Street");
    let (from, to) = (
        docx_engine::Point::Start { start: paragraph },
        docx_engine::Point::End { end: paragraph },
    );
    let bold = Format {
        bold: Some(true),
        ..Default::default()
    };
    edit(
        &mut doc,
        Command::FormatRange {
            from,
            to,
            format: bold,
        },
    );
    let at = at_start(&doc, "1 Old");
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "X".into(),
        },
    );
    let node = text_node(&doc, "X1 Old");
    let (from, to) = (
        docx_engine::Point::Text { node, offset: 0 },
        docx_engine::Point::Text { node, offset: 1 },
    );
    edit(
        &mut doc,
        Command::FormatRange {
            from,
            to,
            format: not_bold,
        },
    );
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(!has_control(&doc.export().unwrap(), "Address"));
    assert!(
        !run_with(&xml, "X").contains("<w:b/>"),
        "{}",
        run_with(&xml, "X")
    );
}

#[test]
fn a_one_time_control_that_declares_a_namespace_stays_and_exports_valid() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT).replacen(
        r#"<w:temporary/><w:showingPlcHdr/></w:sdtPr><w:sdtContent><w:p>"#,
        r#"<w:temporary/></w:sdtPr><w:sdtContent><w:p>"#,
        1,
    );
    const Q: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
    // The second declaration follows an attribute value holding a `>`.
    for open in [
        format!(r#"<w:sdtContent xmlns:q="{Q}">"#),
        format!(r#"<w:sdtContent q:note="a > b" xmlns:q="{Q}">"#),
    ] {
        let xml = xml.replacen(
            r#"<w:sdtContent><w:p><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Enter notes.</w:t></w:r></w:p></w:sdtContent>"#,
            &format!("{open}<q:p><q:r><q:t>Ada</q:t></q:r></q:p></w:sdtContent>"),
            1,
        );
        let base = rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()));
        let mut doc = EditingDocument::open(&base).unwrap();
        let at = at_start(&doc, "Ada");
        edit(
            &mut doc,
            Command::InsertText {
                at,
                text: "x".into(),
            },
        );
        let out = doc.export().unwrap();
        assert_valid(&open, &out);
        assert!(has_control(&out, "Notes"), "{open}");
    }
}

#[test]
fn a_paragraph_split_from_a_removed_plain_text_control_keeps_its_format() {
    let base = one_time("content-controls", &["Address"]);
    let mut doc = EditingDocument::open(&base).unwrap();
    let paragraph = paragraph_with(&doc, "1 Old Street");
    let (from, to) = (
        docx_engine::Point::Start { start: paragraph },
        docx_engine::Point::End { end: paragraph },
    );
    edit(
        &mut doc,
        Command::FormatRange {
            from,
            to,
            format: Format {
                bold: Some(true),
                ..Default::default()
            },
        },
    );
    let at = at_start(&doc, "1 Old");
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "X".into(),
        },
    );
    let at = docx_engine::Point::Text {
        node: text_node(&doc, "X1 Old"),
        offset: 3,
    };
    edit(&mut doc, Command::SplitParagraph { at });
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        run_with(&xml, "X1 ").contains("<w:b/>"),
        "{}",
        run_with(&xml, "X1 ")
    );
    assert!(
        run_with(&xml, "Old Street").contains("<w:b/>"),
        "{}",
        run_with(&xml, "Old Street")
    );

    // Emptying the first paragraph and joining it takes away the mark the
    // control's format was stated on.
    let node = text_node(&doc, "X1 ");
    edit(
        &mut doc,
        Command::ReplaceText {
            node,
            range: None,
            text: String::new(),
        },
    );
    let paragraphs = doc.paragraphs();
    let second = paragraph_with(&doc, "Old Street");
    let paragraph = paragraphs[paragraphs.iter().position(|&p| p == second).unwrap() - 1];
    edit(&mut doc, Command::MergeParagraphs { paragraph });
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(
        run_with(&xml, "Old Street").contains("<w:b/>"),
        "{}",
        run_with(&xml, "Old Street")
    );
}

#[test]
fn removing_a_control_inside_a_cell_leaves_column_edits_alone() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let start = xml
        .find(r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/>"#)
        .unwrap();
    let end = xml.rfind("</w:sdt>").unwrap() + 8;
    let cell = |body: &str| {
        format!(
            r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p>{body}</w:p></w:tc>"#
        )
    };
    let inner = r#"<w:sdt><w:sdtPr><w:alias w:val="In"/><w:id w:val="402"/></w:sdtPr><w:sdtContent><w:r><w:t>In</w:t></w:r></w:sdtContent></w:sdt>"#;
    let table = format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{}{}</w:tr></w:tbl>"#,
        cell(inner),
        cell("<w:r><w:t>B1</w:t></w:r>")
    );
    let base = rewrite(
        &bytes,
        DOCUMENT,
        Some(format!("{}{table}{}", &xml[..start], &xml[end..]).as_bytes()),
    );
    let mut doc = EditingDocument::open(&base).unwrap();
    let node = control(&doc, "In");
    edit(&mut doc, Command::RemoveNode { node });
    let table = (doc
        .descendants(doc.stories().next().unwrap().id)
        .into_iter())
    .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::Table(_)))
    .unwrap();
    edit(&mut doc, Command::RemoveColumn { table, index: 1 });
    assert!(!part(&doc.export().unwrap(), DOCUMENT).contains("B1"));
}

#[test]
fn a_removed_cell_control_refuses_column_edits_until_reopened() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let start = xml
        .find(r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/>"#)
        .unwrap();
    let end = xml.rfind("</w:sdt>").unwrap() + 8;
    let cell = |text: &str| {
        format!(
            r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr><w:p><w:r><w:t>{text}</w:t></w:r></w:p></w:tc>"#
        )
    };
    let table = format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr><w:sdt><w:sdtPr><w:alias w:val="Cell"/><w:id w:val="401"/><w:temporary/></w:sdtPr><w:sdtContent>{}</w:sdtContent></w:sdt>{}</w:tr><w:tr>{}{}</w:tr></w:tbl>"#,
        cell("A1"),
        cell("B1"),
        cell("KeepA"),
        cell("KeepB")
    );
    let base = rewrite(
        &bytes,
        DOCUMENT,
        Some(format!("{}{table}{}", &xml[..start], &xml[end..]).as_bytes()),
    );
    let mut doc = EditingDocument::open(&base).unwrap();
    let at = at_start(&doc, "A1");
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "x".into(),
        },
    );
    assert!(!has_control(&doc.export().unwrap(), "Cell"));
    let table = (doc
        .descendants(doc.stories().next().unwrap().id)
        .into_iter())
    .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::Table(_)))
    .unwrap();
    let refused = doc.run(Command::RemoveColumn { table, index: 0 });
    assert!(
        matches!(refused, Err(SessionError::Unsupported { .. })),
        "{refused:?}"
    );
}

#[test]
fn a_removed_cell_control_in_a_nested_table_leaves_the_outer_columns_alone() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let start = xml
        .find(r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/>"#)
        .unwrap();
    let end = xml.rfind("</w:sdt>").unwrap() + 8;
    let cell = |body: &str| {
        format!(r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/></w:tcPr>{body}</w:tc>"#)
    };
    let text = |text: &str| cell(&format!("<w:p><w:r><w:t>{text}</w:t></w:r></w:p>"));
    let table = |cells: &str| {
        format!(
            r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid><w:tr>{cells}</w:tr></w:tbl>"#
        )
    };
    let inner = table(&format!(
        r#"<w:sdt><w:sdtPr><w:alias w:val="Cell"/><w:id w:val="401"/><w:temporary/></w:sdtPr><w:sdtContent>{}</w:sdtContent></w:sdt>{}"#,
        text("Inner"),
        text("InnerB")
    ));
    let outer = table(&format!(
        "{}{}",
        cell(&format!("{inner}<w:p/>")),
        text("OuterB")
    ));
    let base = rewrite(
        &bytes,
        DOCUMENT,
        Some(format!("{}{outer}{}", &xml[..start], &xml[end..]).as_bytes()),
    );
    let mut doc = EditingDocument::open(&base).unwrap();
    let at = at_start(&doc, "Inner");
    edit(
        &mut doc,
        Command::InsertText {
            at,
            text: "x".into(),
        },
    );
    assert!(!has_control(&doc.export().unwrap(), "Cell"));
    let tables: Vec<_> = (doc
        .descendants(doc.stories().next().unwrap().id)
        .into_iter())
    .filter(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::Table(_)))
    .collect();
    let refused = doc.run(Command::RemoveColumn {
        table: tables[1],
        index: 1,
    });
    assert!(
        matches!(refused, Err(SessionError::Unsupported { .. })),
        "{refused:?}"
    );
    edit(
        &mut doc,
        Command::RemoveColumn {
            table: tables[0],
            index: 1,
        },
    );
    let xml = part(&doc.export().unwrap(), DOCUMENT);
    assert!(!xml.contains("OuterB") && xml.contains("InnerB"), "{xml}");
}

#[test]
fn an_unedited_one_time_plain_text_control_is_exported_as_it_was() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let start = xml
        .find(r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/>"#)
        .unwrap();
    let end = xml.rfind("</w:sdt>").unwrap() + 8;
    for content in [
        r#"<w:bookmarkStart w:id="1" w:name="Mark"/><w:p><w:r><w:t>Ada</w:t></w:r></w:p><w:bookmarkEnd w:id="1"/>"#,
        r#"<w:p><w:hyperlink w:anchor="Mark"><w:r><w:t>Ada</w:t></w:r></w:hyperlink></w:p>"#,
        r#"<w:p><w:r><w:t>Ada</w:t><w:br/><w:t>Bob</w:t></w:r></w:p>"#,
        r#"<w:p><w:r><w:t>Ada</w:t></w:r></w:p><w:p><w:r><w:t>Bob</w:t></w:r></w:p>"#,
    ] {
        let control = format!(
            r#"<w:sdt><w:sdtPr><w:alias w:val="Plain"/><w:id w:val="401"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
        );
        let base = rewrite(
            &bytes,
            DOCUMENT,
            Some(format!("{}{control}{}", &xml[..start], &xml[end..]).as_bytes()),
        );
        let mut doc = EditingDocument::open(&base).unwrap();
        assert!(doc.export().unwrap() == base, "{content}");
        // An edit elsewhere leaves it too.
        let at = at_start(&doc, "A form with");
        edit(
            &mut doc,
            Command::InsertText {
                at,
                text: "x".into(),
            },
        );
        assert!(
            part(&doc.export().unwrap(), DOCUMENT).contains(&control),
            "{content}"
        );
    }
}

#[test]
fn filling_a_control_inside_a_one_time_control_removes_the_outer_one() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT);
    let start = xml
        .find(r#"<w:sdt><w:sdtPr><w:alias w:val="Notes"/>"#)
        .unwrap();
    let end = xml.rfind("</w:sdt>").unwrap() + 8;
    let inner = r#"<w:sdt><w:sdtPr><w:alias w:val="Inner"/><w:id w:val="402"/><w:dropDownList><w:listItem w:displayText="Alpha" w:value="A"/><w:listItem w:displayText="Beta" w:value="B"/></w:dropDownList></w:sdtPr><w:sdtContent><w:r><w:t>Beta</w:t></w:r></w:sdtContent></w:sdt>"#;
    let outer = format!(
        r#"<w:sdt><w:sdtPr><w:alias w:val="Outer"/><w:id w:val="401"/><w:temporary/></w:sdtPr><w:sdtContent><w:p><w:r><w:t xml:space="preserve">Pick: </w:t></w:r>{inner}</w:p></w:sdtContent></w:sdt>"#
    );
    let xml = format!("{}{}{}", &xml[..start], outer, &xml[end..]);
    let base = rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&base).unwrap();
    let command = fill(&doc, "Inner", Fill::Item("A".into()));
    edit(&mut doc, command);
    let out = doc.export().unwrap();
    assert!(!has_control(&out, "Outer"));
    assert!(has_control(&out, "Inner"));
    assert_editor_undo("nested", &base, &mut doc);
}

#[test]
fn deleting_only_a_bookmark_keeps_a_one_time_control() {
    let bytes = generated("control-one-time");
    let xml = part(&bytes, DOCUMENT).replacen(
        r#"<w:temporary/><w:showingPlcHdr/></w:sdtPr><w:sdtContent><w:p>"#,
        r#"<w:temporary/></w:sdtPr><w:sdtContent><w:p>"#,
        1,
    );
    let xml = xml.replacen(
        r#"<w:sdtContent><w:p><w:r><w:rPr><w:rStyle w:val="PlaceholderText"/></w:rPr><w:t>Enter notes.</w:t></w:r></w:p></w:sdtContent>"#,
        r#"<w:sdtContent><w:p><w:r><w:t>Ada</w:t></w:r><w:bookmarkStart w:id="1" w:name="Mark"/><w:bookmarkEnd w:id="1"/><w:r><w:t>Bob</w:t></w:r></w:p></w:sdtContent>"#,
        1,
    );
    let base = rewrite(&bytes, DOCUMENT, Some(xml.as_bytes()));
    let mut doc = EditingDocument::open(&base).unwrap();
    let from = docx_engine::Point::Text {
        node: text_node(&doc, "Ada"),
        offset: 3,
    };
    let to = at_start(&doc, "Bob");
    edit(
        &mut doc,
        Command::ReplaceRange {
            from,
            to,
            text: String::new(),
            track: None,
        },
    );
    let out = doc.export().unwrap();
    assert!(!part(&out, DOCUMENT).contains("bookmarkStart"));
    assert!(has_control(&out, "Notes"));
}

#[test]
fn typing_removes_a_one_time_control_around_a_paragraph_or_a_cell() {
    for alias in ["Notes", "Product"] {
        let base = one_time("control-placeholders", &[alias]);
        let mut doc = EditingDocument::open(&base).unwrap();
        let prompt = if alias == "Notes" {
            "Enter notes."
        } else {
            "product."
        };
        let start = docx_engine::Point::Start {
            start: paragraph_with(&doc, prompt),
        };
        edit(
            &mut doc,
            Command::InsertText {
                at: start,
                text: "Typed".into(),
            },
        );
        let out = doc.export().unwrap();
        assert_valid(alias, &out);
        assert!(!has_control(&out, alias), "{alias} stayed");
        let xml = part(&out, DOCUMENT);
        assert!(xml.contains("Typed"), "{alias}");
        assert_eq!(xml.matches("<w:tc>").count(), 2, "{alias}: the cells stay");
        assert_editor_undo(alias, &base, &mut doc);
    }
}

#[test]
fn typing_removes_a_control_that_compatibility_branches_make_one_time() {
    let temporary = |value: &str| {
        let branch = format!("<w:temporary{value}/>");
        format!(
            r#"<mc:AlternateContent><mc:Choice Requires="w14">{branch}</mc:Choice><mc:Fallback>{branch}</mc:Fallback></mc:AlternateContent>"#
        )
    };
    for (value, stays) in [("", false), (r#" w:val="0""#, true)] {
        let bytes = with_body(&format!(
            r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Name"/>{}</w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#,
            temporary(value)
        ));
        let mut doc = EditingDocument::open(&bytes).unwrap();
        let at = at_start(&doc, "Ada");
        edit(
            &mut doc,
            Command::InsertText {
                at,
                text: "x".into(),
            },
        );
        assert_eq!(has_control(&doc.export().unwrap(), "Name"), stays);
    }
}

#[test]
fn a_one_time_plain_text_control_keeps_its_formatting_when_typing_removes_it() {
    let bytes = with_body(
        r#"<w:p><w:sdt><w:sdtPr><w:alias w:val="Name"/><w:temporary/><w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Ada</w:t></w:r></w:sdtContent></w:sdt></w:p>"#,
    );
    let mut doc = EditingDocument::open(&bytes).unwrap();
    let ada = text_node(&doc, "Ada");
    let bold = docx_engine::Format {
        bold: Some(true),
        ..Default::default()
    };
    edit(
        &mut doc,
        Command::FormatRange {
            from: at(ada, 0),
            to: at(ada, 1),
            format: bold,
        },
    );
    let ada = text_node(&doc, "Ada");
    edit(
        &mut doc,
        Command::InsertText {
            at: at(ada, 3),
            text: "x".into(),
        },
    );
    let out = doc.export().unwrap();
    assert_valid("formatted", &out);
    let xml = part(&out, DOCUMENT);
    assert!(!xml.contains("<w:sdt>"), "{xml}");
    let body = &xml[xml.find("<w:body>").unwrap()..];
    assert!(
        body.contains("<w:b/>")
            && texts(&Document::open(&out).unwrap())
                .concat()
                .contains("Adax"),
        "{body}"
    );
}
