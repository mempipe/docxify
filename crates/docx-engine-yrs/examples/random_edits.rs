//! Random edits on two replicas, in and around content controls, fields,
//! merged cells and hidden text, with checks that hold whatever the edits are.
//! It is not part of the repository's checks.
//!
//! cargo run --release -p docx-engine-yrs --example random_edits [seeds] [--trace]
//!
//! A failure can be one that `main` has too, so run it there before blaming a
//! change. `--trace` prints every step with a hash of the exported document.
//! Comparing the output of `main` and of a branch shows which edits a change
//! affects.
#[path = "../../docx-engine/tests/common/mod.rs"]
mod common;
use common::{assert_valid, generated, part, rewrite, with_body};
use docx_engine::{Command, Document, Fill, Format, ListKind, NodeId, NodeKind, Point, Track};
use docx_engine_yrs::Replica;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::panic::{catch_unwind, AssertUnwindSafe};

const W: &str = "http://schemas.openxmlformats.org/wordprocessingml/2006/main";
const DOCUMENT: &str = "word/document.xml";
const STEPS: usize = 16;

struct Rng(u64);
impl Rng {
    fn below(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
    fn pick<T: Copy>(&mut self, from: &[T]) -> Option<T> {
        (!from.is_empty()).then(|| from[self.below(from.len())])
    }
}

const ONE_TIME: &str = "<w:temporary/>";
const ONE_TIME_TEXT: &str = "<w:temporary/><w:text/>";
const ONE_TIME_LIST: &str = r#"<w:temporary/><w:dropDownList><w:listItem w:displayText="Red" w:value="r"/><w:listItem w:displayText="Blue" w:value="b"/></w:dropDownList>"#;
const HIDDEN: &str = "<w:r><w:rPr><w:vanish/></w:rPr><w:t>Hid</w:t></w:r>";
/// A paragraph style that hides its text. `package` adds it.
const CLOAK: &str = r#"<w:pStyle w:val="Cloak"/>"#;

fn run(text: &str) -> String {
    format!(r#"<w:r><w:t xml:space="preserve">{text}</w:t></w:r>"#)
}
fn paragraph(content: &str) -> String {
    format!("<w:p>{content}</w:p>")
}
fn para(text: &str) -> String {
    paragraph(&run(text))
}
fn styled(ppr: &str, text: &str) -> String {
    paragraph(&format!("<w:pPr>{ppr}</w:pPr>{}", run(text)))
}
fn control(name: &str, props: &str, content: &str) -> String {
    format!(
        r#"<w:sdt><w:sdtPr><w:alias w:val="{name}"/>{props}</w:sdtPr><w:sdtContent>{content}</w:sdtContent></w:sdt>"#
    )
}
/// The control showing its prompt, with the format `rpr` for what replaces it.
fn prompting(control: &str, rpr: &str) -> String {
    control
        .replacen("<w:sdtPr>", &format!("<w:sdtPr><w:rPr>{rpr}</w:rPr>"), 1)
        .replacen(ONE_TIME, "<w:temporary/><w:showingPlcHdr/>", 1)
}
fn field(result: &str) -> String {
    format!(
        r#"<w:r><w:fldChar w:fldCharType="begin"/></w:r><w:r><w:instrText xml:space="preserve"> DATE \@ "yyyy" </w:instrText></w:r><w:r><w:fldChar w:fldCharType="separate"/></w:r>{result}<w:r><w:fldChar w:fldCharType="end"/></w:r>"#
    )
}
fn cell(tcpr: &str, content: &str) -> String {
    format!(r#"<w:tc><w:tcPr><w:tcW w:w="2000" w:type="dxa"/>{tcpr}</w:tcPr>{content}</w:tc>"#)
}
fn table(rows: &[String]) -> String {
    let rows: String = rows.iter().map(|r| format!("<w:tr>{r}</w:tr>")).collect();
    format!(
        r#"<w:tbl><w:tblPr><w:tblW w:w="4000" w:type="dxa"/></w:tblPr><w:tblGrid><w:gridCol w:w="2000"/><w:gridCol w:w="2000"/></w:tblGrid>{rows}</w:tbl>"#
    )
}
fn two_by_two(first: &str) -> String {
    let plain = |text: &str| cell("", &para(text));
    table(&[
        format!("{first}{}", plain("B1")),
        plain("A2") + &plain("B2"),
    ])
}
/// The first column is one merge that starts in a control.
fn merged(rich: bool) -> String {
    let (start, on) = (r#"<w:vMerge w:val="restart"/>"#, "<w:vMerge/>");
    let props = if rich { ONE_TIME } else { ONE_TIME_TEXT };
    let (ada, b1) = (cell(start, &para("Ada")), cell("", &para("B1")));
    let first = if rich {
        control("Plain", props, &(ada + &b1))
    } else {
        control("Plain", props, &ada) + &b1
    };
    table(&[
        first,
        cell(on, &para("A2")) + &control("Other", props, &cell(start, &para("Bob"))),
        cell(on, &para("A3")) + &cell(on, &para("B3")),
    ]) + "<w:p/>"
}

fn bodies() -> Vec<(&'static str, String)> {
    let (before, after) = (para("Before"), para("After"));
    let between = |content: &str| format!("{before}{content}{after}");
    let rich = |content: &str| control("Rich", ONE_TIME, content);
    let block = control("Plain", ONE_TIME_TEXT, &para("Ada"));
    let inline = control("Text", ONE_TIME_TEXT, &run("Ada"));
    let pick = r#"<w:r><w:rPr><w:i/></w:rPr><w:t>Pick</w:t></w:r>"#;
    let list = |name: &str| control(name, ONE_TIME_LIST, pick);
    let block_list = |name: &str, ppr: &str| {
        control(
            name,
            ONE_TIME_LIST,
            &paragraph(&format!("<w:pPr>{ppr}</w:pPr>{pick}")),
        )
    };
    let center = r#"<w:jc w:val="center"/>"#;
    let centered = control("Plain", ONE_TIME_TEXT, &styled(center, "Ada"));
    let marked = field(&format!(
        r#"<w:bookmarkStart w:id="1" w:name="Mark"/>{}<w:bookmarkEnd w:id="1"/>"#,
        run("1999")
    ));
    let around_field = |outer: &str| {
        let inner = control("Inner", ONE_TIME, &marked);
        paragraph(&(run("Ada") + &control("Outer", outer, &inner))) + &paragraph(&marked)
    };
    let kept_cell = two_by_two(&control("Plain", "<w:text/>", &cell("", &para("Ada"))));
    let in_cell = two_by_two(&cell("", &format!("{centered}<w:p/>"))) + "<w:p/>";
    let hush = "<w:r><w:rPr><w:vanish/></w:rPr><w:t>Hush</w:t></w:r>";
    let split_field = {
        let whole = field(&run("1999"));
        let (code, result) = whole.split_at(
            whole
                .find(r#"<w:r><w:fldChar w:fldCharType="separate"/>"#)
                .unwrap(),
        );
        paragraph(
            &(run("Ada") + &control("Code", ONE_TIME, code) + &control("Year", ONE_TIME, result)),
        )
    };
    vec![
        ("two blocks", {
            let next = control("Next", ONE_TIME_TEXT, &para("Bob"));
            format!(
                "{block}{}{}{next}{}",
                para("One"),
                para("Two"),
                para("Three")
            )
        }),
        ("field across controls", split_field),
        ("block", between(&block)),
        (
            "cell",
            two_by_two(&control("Plain", ONE_TIME_TEXT, &cell("", &para("Ada")))) + "<w:p/>",
        ),
        (
            "inline",
            paragraph(&(run("Name: ") + &inline + &run(" today."))),
        ),
        ("block in a cell", in_cell.clone()),
        (
            "field and table in a control",
            between(&rich(
                &(paragraph(&(field(&run("1999")) + &run("Ada"))) + &in_cell),
            )),
        ),
        (
            "inline field",
            paragraph(&(rich(&(run("Ada") + &field(&run("1999")))) + &run("Tail"))),
        ),
        ("nested around a field", around_field(ONE_TIME)),
        ("kept around a field", around_field("")),
        ("merged cells, rich", merged(true)),
        ("merged cells, plain", merged(false)),
        ("list", between(&block_list("A", center))),
        (
            "two lists",
            between(&(block_list("A", center) + &block_list("B", center))),
        ),
        (
            "inline list",
            paragraph(&(run("Before") + &list("A") + &run("After"))),
        ),
        (
            "list in a control",
            between(&rich(
                &(para("In") + &block_list("A", center) + &para("Out")),
            )),
        ),
        (
            "inline list in a control",
            between(&rich(&paragraph(&(run("In") + &list("A"))))),
        ),
        (
            "table before a list",
            between(&(kept_cell.clone() + &block_list("A", center))),
        ),
        (
            "list, block, kept block",
            block_list("A", center) + &block + &control("Kept", "<w:text/>", &para("Ord")) + &after,
        ),
        (
            "control in a control",
            between(&rich(&between(&rich(&para("Ada"))))) + &block_list("A", center),
        ),
        (
            "bold mark",
            between(&control(
                "Plain",
                ONE_TIME_TEXT,
                &styled("<w:rPr><w:b/></w:rPr>", "Ada"),
            )),
        ),
        (
            "table alone in a control",
            between(&(rich(&kept_cell) + &block)),
        ),
        (
            "two paragraphs in a control",
            between(&rich(&(para("Ada") + &para("Second")))),
        ),
        (
            "list in a link",
            paragraph(&format!(
                r#"{}<w:hyperlink w:anchor="here">{}</w:hyperlink>{}"#,
                run("Before"),
                list("A"),
                run("After")
            )),
        ),
        (
            "hidden after a list",
            between(&paragraph(&(list("A") + HIDDEN + &run("end")))),
        ),
        (
            "hidden in a control",
            between(&rich(
                &(paragraph(&(inline.clone() + HIDDEN + &run("end"))) + &para("In")),
            )),
        ),
        (
            "hidden between controls",
            between(&rich(
                &(paragraph(&(run("In") + &list("A") + HIDDEN + &inline)) + &para("Out")),
            )),
        ),
        (
            "hidden content",
            paragraph(&inline)
                + &block
                + &paragraph(&control("Hush", ONE_TIME_TEXT, hush))
                + &after,
        ),
        (
            "hiding prompt",
            between(&paragraph(
                &(prompting(&list("A"), "<w:b/><w:vanish/>") + &run("end")),
            )),
        ),
        (
            "hiding block prompt",
            between(&prompting(&block_list("A", center), "<w:vanish/>")),
        ),
        (
            "prompts among hidden text",
            between(
                &(paragraph(&(HIDDEN.to_string() + &prompting(&list("A"), "<w:i/>") + HIDDEN))
                    + &prompting(&block_list("B", center), "<w:b/>")),
            ),
        ),
        (
            "text prompt",
            before.clone()
                + &paragraph(&(HIDDEN.to_string() + &inline + HIDDEN + &run("end")))
                + &prompting(&block, "<w:b/>"),
        ),
        (
            "hiding style in a control",
            between(&(prompting(&block_list("A", CLOAK), "<w:i/>") + &block_list("B", center))),
        ),
        (
            "hiding style around a control",
            styled(CLOAK, "Before") + &block + &styled(CLOAK, "After"),
        ),
        (
            "hiding style and hidden text",
            before.clone()
                + &paragraph(&(inline.clone() + HIDDEN + &list("A") + &run("end")))
                + &between(&rich(&styled(CLOAK, "Ada"))),
        ),
    ]
}

/// Each body is run three ways: as it is, with controls that stay, and with
/// contents that use a prefix only their control declares.
const VARIANTS: [&str; 3] = ["one-time", "kept", "prefixed"];

fn vary(variant: &str, body: &str) -> String {
    match variant {
        "kept" => body.replace(ONE_TIME, ""),
        "prefixed" => {
            let start = body.find("<w:sdtContent>").unwrap();
            let end = body.rfind("</w:sdtContent>").unwrap();
            let mut inside = body[start..end].replace(
                "<w:sdtContent>",
                &format!(r#"<w:sdtContent xmlns:q="{W}">"#),
            );
            for text in ["Ada", "1999"] {
                let italic = run(text).replace("<w:r>", "<w:r><w:rPr><q:i/></w:rPr>");
                inside = inside.replace(&run(text), &italic);
            }
            format!("{}{inside}{}", &body[..start], &body[end..])
        }
        _ => body.to_string(),
    }
}
fn package(body: &str) -> Vec<u8> {
    let styles = part(&generated("simple-paragraphs"), "word/styles.xml").replace(
        "</w:styles>",
        r#"<w:style w:type="paragraph" w:styleId="Cloak"><w:name w:val="Cloak"/><w:rPr><w:vanish/></w:rPr></w:style></w:styles>"#,
    );
    rewrite(&with_body(body), "word/styles.xml", Some(styles.as_bytes()))
}

fn nodes(doc: &Document, wanted: fn(&NodeKind) -> bool) -> Vec<NodeId> {
    doc.stories()
        .flat_map(|s| doc.descendants(s.id))
        .filter(|&n| wanted(&doc.node(n).unwrap().kind))
        .collect()
}
fn all_paragraphs(doc: &Document) -> Vec<NodeId> {
    nodes(doc, |k| matches!(k, NodeKind::Paragraph(_)))
}
fn all_texts(doc: &Document) -> Vec<NodeId> {
    nodes(doc, |k| matches!(k, NodeKind::Text { .. }))
}

/// Mostly a place in text that a control, field or join is likely to touch.
fn point(doc: &Document, rng: &mut Rng) -> Point {
    let mut texts = all_texts(doc);
    if rng.below(6) != 0 {
        let far = ["B1", "A2", "B2", "Name: ", " today."];
        texts.retain(|&n| !far.contains(&doc.text(n).unwrap().as_str()));
    }
    if texts.is_empty() || rng.below(12) == 0 {
        let paragraph = rng.pick(&all_paragraphs(doc)).unwrap();
        return match rng.below(2) {
            0 => Point::Start { start: paragraph },
            _ => Point::End { end: paragraph },
        };
    }
    let node = rng.pick(&texts).unwrap();
    // Every text here is ASCII.
    let offset = rng.below(doc.text(node).unwrap().len() + 1);
    Point::Text { node, offset }
}

/// Where a place that `point` gives comes in the document.
fn order(doc: &Document, at: Point) -> (usize, usize) {
    let all = nodes(doc, |_| true);
    let index = |node| all.iter().position(|&n| n == node).unwrap();
    match at {
        Point::Text { node, offset } => (index(node), offset),
        Point::End { end } => (index(end) + doc.descendants(end).len(), usize::MAX),
        Point::Start { start: n } | Point::Before { before: n } | Point::After { after: n } => {
            (index(n), 0)
        }
    }
}

/// The next command, or `None` for an undo, a redo or a sync.
fn command(doc: &Document, rng: &mut Rng, author: &str) -> Option<Command> {
    let (mut from, mut to) = (point(doc, rng), point(doc, rng));
    if order(doc, to) < order(doc, from) {
        (from, to) = (to, from);
    }
    let paragraphs = all_paragraphs(doc);
    let tables = nodes(doc, |k| matches!(k, NodeKind::Table(_)));
    let rows = nodes(doc, |k| matches!(k, NodeKind::Row(_)));
    let track = (rng.below(3) == 0).then(|| Track {
        author: author.into(),
        date: "2026-12-21T10:00:00Z".into(),
    });
    let bold = |bold| Format {
        bold: Some(bold),
        ..Default::default()
    };
    Some(match rng.below(38) {
        0 | 1 => Command::InsertText {
            at: from,
            text: "xy".into(),
        },
        2 | 3 => Command::SplitParagraph { at: from },
        4 | 5 => Command::ReplaceRange {
            from,
            to,
            text: ["", "z"][rng.below(2)].into(),
            track,
        },
        6 | 7 => Command::MergeParagraphs {
            paragraph: rng.pick(&paragraphs)?,
        },
        8 | 9 => {
            let i = rng.below(paragraphs.len());
            Command::ReplaceRange {
                from: Point::End { end: paragraphs[i] },
                to: Point::Start {
                    start: *paragraphs.get(i + 1)?,
                },
                text: "".into(),
                track,
            }
        }
        10 => Command::SetLink {
            from,
            to,
            target: Some("https://example.org".into()),
        },
        11 => Command::InsertBreak { at: from, to: None },
        12 | 13 => Command::FormatRange {
            from,
            to,
            format: bold(rng.below(3) != 0),
        },
        14 => {
            let node = rng.pick(&all_texts(doc))?;
            let end = doc.text(node).unwrap().len();
            Command::FormatRange {
                from: Point::Text { node, offset: 0 },
                to: Point::Text { node, offset: end },
                format: bold(true),
            }
        }
        15 | 16 => Command::SetList {
            from,
            to: from,
            kind: Some(ListKind::Bullet),
        },
        17 => Command::InsertRow {
            row: rng.pick(&rows)?,
            below: rng.below(2) == 0,
            like: None,
        },
        18 => Command::RemoveNode {
            node: rng.pick(&rows)?,
        },
        19 => Command::InsertColumn {
            table: rng.pick(&tables)?,
            index: rng.below(3),
            like: rng.below(2),
        },
        20 => Command::RemoveColumn {
            table: rng.pick(&tables)?,
            index: rng.below(2),
        },
        21 => Command::UpdateFields {
            now: ["2026-12-21T09:00:00", "2027-12-21T09:00:00"][rng.below(2)].into(),
            pages: None,
        },
        22 => Command::RemoveNode {
            node: rng.pick(&nodes(doc, |k| matches!(k, NodeKind::Marker { .. })))?,
        },
        23..=26 => Command::FillContentControl {
            control: rng.pick(&nodes(doc, |k| {
                matches!(k, NodeKind::ContentControl { .. })
            }))?,
            fill: Fill::Item(["r", "b"][rng.below(2)].into()),
        },
        _ => return None,
    })
}

/// What a reader sees: each paragraph's look, and its text with the format of
/// each letter. How the text is divided into runs does not count.
fn look(package: &[u8]) -> Vec<String> {
    let xml = part(package, DOCUMENT);
    let xml = roxmltree::Document::parse(&xml).unwrap();
    let is = |n: &roxmltree::Node, name: &str| n.has_tag_name((W, name));
    let format = |n: roxmltree::Node| -> String {
        (n.children().filter(|n| is(n, "rPr")))
            .flat_map(|props| props.children())
            .filter(|n| ["b", "i", "vanish"].iter().any(|name| is(n, name)))
            .filter(|n| n.attribute((W, "val")) != Some("0"))
            .map(|n| n.tag_name().name())
            .collect()
    };
    (xml.descendants().filter(|n| is(n, "p")))
        .map(|p| {
            let mut out = String::new();
            if let Some(props) = p.children().find(|n| is(n, "pPr")) {
                for n in props.children().filter(|n| is(n, "jc") || is(n, "pStyle")) {
                    out += n.attribute((W, "val")).unwrap();
                }
                out += &format(props);
            }
            out += ": ";
            for n in p.descendants() {
                if is(&n, "br") {
                    out.push('|');
                } else if is(&n, "t") {
                    let format = format(n.parent().unwrap());
                    for c in n.text().unwrap_or("").chars() {
                        out += &format!("{c}{format} ");
                    }
                }
            }
            out
        })
        .collect()
}

/// Once no control and no tracked change is left, an edit must do what it does
/// in the same file reopened: `Some(None)` when it is refused there.
fn reopened(r: &mut Replica, command: &Command) -> Option<Option<Vec<String>>> {
    let package = r.export().unwrap();
    let xml = part(&package, DOCUMENT);
    if ["<w:sdt>", "<w:ins ", "<w:del "]
        .iter()
        .any(|tag| xml.contains(tag))
    {
        return None;
    }
    let mut again = Replica::seed(9, &package).unwrap();
    let places = |doc: &Document| -> Vec<(NodeId, String)> {
        nodes(doc, |k| {
            matches!(k, NodeKind::Paragraph(_) | NodeKind::Text { .. })
        })
        .into_iter()
        .map(|n| (n, doc.text(n).unwrap()))
        .collect()
    };
    let (here, there) = (places(r.view().unwrap()), places(again.view().unwrap()));
    if !here.iter().map(|p| &p.1).eq(there.iter().map(|p| &p.1)) {
        return None;
    }
    let node = |n: NodeId| Some(there[here.iter().position(|p| p.0 == n)?].0);
    let at = |p: &Point| {
        Some(match *p {
            Point::Text { node: n, offset } => Point::Text {
                node: node(n)?,
                offset,
            },
            Point::Start { start } => Point::Start {
                start: node(start)?,
            },
            Point::End { end } => Point::End { end: node(end)? },
            _ => return None,
        })
    };
    let mut command = command.clone();
    match &mut command {
        Command::InsertText { at: p, .. } | Command::SplitParagraph { at: p } => *p = at(p)?,
        Command::ReplaceRange { from, to, .. } | Command::FormatRange { from, to, .. } => {
            (*from, *to) = (at(from)?, at(to)?)
        }
        Command::MergeParagraphs { paragraph } => *paragraph = node(*paragraph)?,
        _ => return None,
    }
    let applied = again.apply(&command).is_ok();
    Some(applied.then(|| look(&again.export().unwrap())))
}

/// A caret as another person's editor holds it, and where it stands: the
/// paragraph's number, and the characters before the caret in it.
struct Caret {
    key: String,
    token: Vec<u8>,
    place: (usize, usize),
}
fn caret(r: &mut Replica, rng: &mut Rng) -> Option<Caret> {
    let at = point(r.view().unwrap(), rng);
    let (key, token) = r.sticky(&at).unwrap()?;
    let place = place(r, &key, &token)?;
    Some(Caret { key, token, place })
}
fn place(r: &mut Replica, key: &str, token: &[u8]) -> Option<(usize, usize)> {
    let (paragraph, at) = r.resolve(key, token).unwrap()?;
    let doc = r.view().unwrap();
    let number = all_paragraphs(doc).iter().position(|&p| p == paragraph)?;
    let (node, past, offset) = match at {
        Point::Text { node, offset } => (node, false, offset),
        Point::Before { before: node } | Point::Start { start: node } => (node, false, 0),
        Point::After { after: node } | Point::End { end: node } => (node, true, 0),
    };
    let mut order = vec![paragraph];
    order.extend(doc.descendants(paragraph));
    let mut end = order.iter().position(|&n| n == node)?;
    if past {
        end += 1 + doc.descendants(node).len();
    }
    let before = order[..end]
        .iter()
        .map(|&n| match &doc.node(n).unwrap().kind {
            NodeKind::Text { text } | NodeKind::DeletedText { text } => text.chars().count(),
            _ => 0,
        });
    Some((number, before.sum::<usize>() + offset))
}

/// The document part without its namespace declarations, whose place may differ.
fn undeclared(package: &[u8]) -> String {
    let xml = part(package, DOCUMENT);
    let mut parts = xml.split(" xmlns:");
    let mut out = parts.next().unwrap().to_string();
    for rest in parts {
        out += rest.splitn(3, '"').nth(2).unwrap();
    }
    out
}

/// What the page draws is what the file exports, and a plain-text control
/// holds one paragraph of text in one format.
fn check(r: &mut Replica) -> Vec<u8> {
    let shown = r.view().unwrap().export().unwrap();
    let exported = r.export().unwrap();
    assert!(
        shown == exported || undeclared(&shown) == undeclared(&exported),
        "the page is not what the file exports"
    );
    let xml = part(&exported, DOCUMENT);
    let xml = roxmltree::Document::parse(&xml).unwrap();
    let is = |n: &roxmltree::Node, name: &str| n.has_tag_name((W, name));
    for control in xml.descendants().filter(|n| is(n, "sdt")) {
        let child = |name: &str| control.children().find(|n| is(n, name));
        if !child("sdtPr").is_some_and(|props| props.children().any(|n| is(&n, "text"))) {
            continue;
        }
        let content = child("sdtContent").unwrap();
        let count = |name: &str| content.descendants().filter(|n| is(n, name)).count();
        assert!(
            count("p") <= 1 && count("hyperlink") == 0 && count("br") == 0,
            "a plain-text control holds more than text"
        );
        let mut bold = (content.descendants().filter(|n| is(n, "t")))
            .map(|t| t.parent().unwrap().descendants().any(|n| is(&n, "b")));
        let first = bold.next();
        assert!(
            bold.all(|b| Some(b) == first),
            "a plain-text control holds two formats"
        );
    }
    exported
}

fn sync(replicas: &mut [Replica; 2]) {
    let [a, b] = replicas;
    let from_a = a.update_since(&b.state_vector()).unwrap();
    let from_b = b.update_since(&a.state_vector()).unwrap();
    a.apply_update(&from_b).unwrap();
    b.apply_update(&from_a).unwrap();
    let export = a.export().unwrap();
    assert!(export == b.export().unwrap(), "the replicas differ");
    assert_valid("the synced document", &export);
}

/// Both replicas join the same paragraphs, one of them having emptied the first.
fn join_on_both(replicas: &mut [Replica; 2], rng: &mut Rng, log: &mut String) {
    sync(replicas);
    let doc = replicas[0].view().unwrap();
    let paragraph = rng.pick(&all_paragraphs(doc)).unwrap();
    *log += &format!("\nboth join {paragraph}");
    let texts: Vec<NodeId> = (doc.descendants(paragraph).into_iter())
        .filter(|&n| matches!(doc.node(n).unwrap().kind, NodeKind::Text { .. }))
        .collect();
    if let (Some(&first), Some(&last)) = (texts.first(), texts.last()) {
        let end = doc.text(last).unwrap().len();
        // The engine may refuse any of these edits.
        let _ = replicas[0].apply(&Command::ReplaceRange {
            from: Point::Text {
                node: first,
                offset: 0,
            },
            to: Point::Text {
                node: last,
                offset: end,
            },
            text: "".into(),
            track: None,
        });
    }
    for r in replicas.iter_mut() {
        let _ = r.apply(&Command::MergeParagraphs { paragraph });
    }
    sync(replicas);
}

/// Applies the command, then undoes and redoes it.
fn edit(r: &mut Replica, command: &Command, rng: &mut Rng, log: &mut String) {
    let depth = r.history().0;
    let before = caret(r, rng);
    let expected = reopened(r, command);
    let applied = r.apply(command);
    if let Err(e) = &applied {
        *log += &format!(" -> {e}");
    }
    if let Some(expected) = expected {
        let got = applied.is_ok().then(|| look(&r.export().unwrap()));
        assert_eq!(got, expected, "the reopened file (right) edits differently");
    }
    if r.history().0 == depth {
        return;
    }
    let after = caret(r, rng);
    for (caret, step) in [(before, "undo"), (after, "redo")] {
        let done = if step == "undo" { r.undo() } else { r.redo() };
        assert!(done.unwrap(), "no {step}");
        if let Some(caret) = caret {
            let now = place(r, &caret.key, &caret.token);
            assert_eq!(now, Some(caret.place), "the caret moved after {step}");
        }
    }
    assert_eq!(r.history(), (depth + 1, 0));
}

fn session(package: &[u8], rng: &mut Rng, log: &mut String, trace: &mut Option<String>) {
    let a = Replica::seed(1, package).unwrap();
    let b = Replica::join(2, package, &a.save()).unwrap();
    let mut replicas = [a, b];
    for step in 0..STEPS {
        let who = rng.below(2);
        let r = &mut replicas[who];
        let line = log.len();
        if rng.below(20) == 0 {
            join_on_both(&mut replicas, rng, log);
        } else if let Some(command) = command(r.view().unwrap(), rng, ["Al", "Bo"][who]) {
            *log += &format!("\n{who}: {command:?}");
            edit(r, &command, rng, log);
        } else {
            match rng.below(5) {
                0 | 1 => {
                    *log += &format!("\n{who}: undo");
                    r.undo().unwrap();
                }
                2 => {
                    *log += &format!("\n{who}: redo");
                    r.redo().unwrap();
                }
                _ => {
                    *log += "\nsync";
                    sync(&mut replicas);
                }
            }
        }
        let exported = check(&mut replicas[who]);
        if let Some(trace) = trace {
            let mut hash = DefaultHasher::new();
            part(&exported, DOCUMENT).hash(&mut hash);
            *trace += &format!(
                "{step} {:016x}{}\n",
                hash.finish(),
                log[line..].replace('\n', " ")
            );
        }
    }
    sync(&mut replicas);
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let trace = args.iter().any(|a| a == "--trace");
    let seeds = args.iter().find_map(|a| a.parse().ok()).unwrap_or(100);
    // Each thread runs its own seeds, and they are printed in order.
    let threads = std::thread::available_parallelism().map_or(1, |n| n.get().div_ceil(2)) as u64;
    let bodies = bodies();
    let mut failures = 0;
    for variant in VARIANTS {
        for (name, body) in &bodies {
            let package = package(&vary(variant, body));
            let one = |seed: u64| {
                let mut log = format!("{variant} / {name} / seed {seed}");
                let mut lines = trace.then(|| format!("{log}\n"));
                let mut rng = Rng(seed * 7919 + 13);
                let session =
                    AssertUnwindSafe(|| session(&package, &mut rng, &mut log, &mut lines));
                let failed = catch_unwind(session).is_err();
                if failed {
                    eprintln!("FAILED {log}\n");
                }
                (seed, lines, failed)
            };
            let mut results: Vec<_> = std::thread::scope(|scope| {
                let workers: Vec<_> = (0..threads)
                    .map(|t| {
                        let one = &one;
                        scope.spawn(move || {
                            (1..=seeds)
                                .filter(|s| s % threads == t)
                                .map(one)
                                .collect::<Vec<_>>()
                        })
                    })
                    .collect();
                workers
                    .into_iter()
                    .flat_map(|w| w.join().unwrap())
                    .collect()
            });
            results.sort_by_key(|r| r.0);
            for (_, lines, failed) in results {
                print!("{}", lines.unwrap_or_default());
                failures += u32::from(failed);
            }
        }
    }
    let run = seeds * (VARIANTS.len() * bodies.len()) as u64;
    eprintln!("{run} sessions, {failures} failed");
    if failures > 0 {
        std::process::exit(1);
    }
}
