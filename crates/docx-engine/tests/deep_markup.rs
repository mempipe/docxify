//! Markup that nests deeply without adding document nodes, so the node-depth
//! limit does not refuse it. A stack overflow aborts the whole test binary, so
//! these tests live apart from the others.

mod common;

use common::*;
use docx_engine::editing::Editor;
use docx_engine::{Command, Document, Fill, NodeId, NodeKind};

/// `inner` inside compatibility blocks nested `levels` deep.
fn nested_compatibility_markup(levels: usize, inner: &str) -> String {
    format!(
        "{}{inner}{}",
        r#"<mc:AlternateContent><mc:Choice Requires="w14">"#.repeat(levels),
        "</mc:Choice><mc:Fallback/></mc:AlternateContent>".repeat(levels)
    )
}

const LEVELS: usize = 100_000;

/// The first content control in the body.
fn control(doc: &Document) -> NodeId {
    let body = doc.stories().next().unwrap().id;
    doc.descendants(body)
        .into_iter()
        .find(|&id| matches!(doc.node(id).unwrap().kind, NodeKind::ContentControl { .. }))
        .unwrap()
}

/// Rust gives a spawned thread, and so a typical worker, a 2 MiB stack.
fn on_a_worker_stack(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(2 << 20)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn deeply_nested_compatibility_markup_opens_and_the_process_stays_usable() {
    on_a_worker_stack(|| {
        let lock = nested_compatibility_markup(LEVELS, r#"<w:lock w:val="contentLocked"/>"#);
        let bytes = with_body(&format!(
            "<w:sdt>{}<w:sdtContent><w:p><w:r><w:t>x</w:t></w:r></w:p></w:sdtContent></w:sdt>",
            nested_compatibility_markup(LEVELS, &format!("<w:sdtPr>{lock}</w:sdtPr>"))
        ));
        let doc = Document::open(&bytes).unwrap();
        assert!(matches!(
            &doc.node(control(&doc)).unwrap().kind,
            NodeKind::ContentControl { lock: Some(lock), .. } if lock == "contentLocked"
        ));
        doc.inspect_json();
        doc.export().unwrap();
        Editor::open(&bytes).unwrap();

        let ordinary = Document::open(&generated("simple-paragraphs")).unwrap();
        assert_eq!(ordinary.paragraphs().len(), 3);
    });
}

#[test]
fn a_control_with_deeply_nested_compatibility_markup_is_filled() {
    on_a_worker_stack(|| {
        // Clearing the placeholder flag rewrites the properties around this.
        let nested = nested_compatibility_markup(LEVELS, "");
        let bytes = with_body(&format!(
            "<w:p><w:sdt><w:sdtPr><w:showingPlcHdr/>{nested}<w:text/></w:sdtPr><w:sdtContent><w:r><w:t>Type here</w:t></w:r></w:sdtContent></w:sdt></w:p>"
        ));
        let mut editor = Editor::open(&bytes).unwrap();
        let id = control(editor.view().unwrap());
        editor
            .apply(&Command::FillContentControl {
                control: id,
                fill: Fill::Text("Ada".into()),
            })
            .unwrap();
        let exported = part(&editor.export().unwrap(), "word/document.xml");
        assert!(exported.contains(">Ada<"));
        assert!(!exported.contains("showingPlcHdr"));
        assert!(exported.contains(&nested));
    });
}
