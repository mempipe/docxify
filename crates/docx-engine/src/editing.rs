//! Semantic command preparation and projection, independent of Yrs.
//! Text edits write directly to strands. Table commands record structural
//! facts, and the table reader computes the visible grid from those facts.
//!
//! The flow holds, for each paragraph, a mark and then its text. A mark
//! names the paragraph of the file it is, or the one a paragraph a replica
//! added is like. Text states its *basis*: the run of the file it came
//! with, whose properties are the file's own bytes, known to the engine or
//! not. Bold, italic, underline and hidden are ranges over text.
//!
//! A document is built from a reading with the engine's building calls
//! (`Document::arrange` and the makers of loose nodes). A paragraph that
//! reads as the file has it is not touched, so export copies its bytes.
//! Runs are an output: a changed paragraph gets a run for each stretch of
//! text that reads alike.
//!
//! In `docx-engine.yrs/22`, a basis names the source run or paragraph, or
//! the content control whose properties typed text takes.
//! Source text uses `run/leaf` to carry the original XML leaf as well.
//! `BARE` (the empty string) requests bare properties. A missing basis is damage. A new paragraph mark is `+` followed by its
//! source node ID (empty for bare properties), then `@client.clock`, a
//! logical identity carried through undo and distinct for independent Enters.
//!
//! A command is written to the flow as what it means there. It names nodes
//! of the view, and the view says where each node's content is in the flow.
//!
//! Editable regions cover every story and table cell, and each content
//! control people type in around blocks or a cell. Rich inline objects,
//! paragraph properties and annotations are shared facts; immutable source
//! containers preserve the content this editing model does not enter.

#[path = "editing_annotations.rs"]
mod annotations;
#[path = "editing_incremental.rs"]
mod incremental;
#[path = "editing_inlines.rs"]
mod inlines;
#[path = "editing_tables.rs"]
mod tables;
use crate::{Change, Fill, ListKind, NumRef, Track};
use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::sync::Arc;

use crate::{check_text, Command, Document, Format, NodeId, NodeKind, Point, Support, TextRange};

use crate::flow::{Content, Flow, Insert, Seeded, Slot, Stated, Unit};
use crate::state::{Reading, State, StateUndo, Strand};

/// A visible table constraint that holds a stored edit inactive.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Resolution {
    LastRow,
    LastColumn,
    MergeStartRow,
    MergeStartWrapper,
    SourceGrid,
}

#[path = "editing_keys.rs"]
pub(crate) mod keys;
use keys::*;
pub use keys::{BASIS, BIRTH, CELL, FORMAT, MARK};

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
enum ListBasis {
    Source(String),
    Created { identity: String, kind: ListKind },
}
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
struct ListState {
    basis: ListBasis,
    level: u8,
}
fn list_state(value: &str) -> Result<Option<ListState>, SessionError> {
    serde_json::from_str(value).map_err(|_| corrupt("invalid paragraph numbering".into()))
}
/// A deletion is a range over generations already known to its author.
/// Later/concurrent insertions in that range remain independent content.
/// Birth pairs are immutable and outside undo, so restored content keeps
/// its generation even though Yrs gives the restored text new item IDs.
#[derive(serde::Serialize, serde::Deserialize)]
struct Deletion {
    by: Track,
    before: BTreeMap<u64, u32>,
}

fn birth(value: &str) -> Result<(u64, u32), SessionError> {
    value
        .split_once('.')
        .and_then(|(client, clock)| Some((client.parse().ok()?, clock.parse().ok()?)))
        .ok_or_else(|| corrupt("invalid insertion generation".into()))
}

fn deletion_of(unit: &Unit) -> Result<Option<Track>, SessionError> {
    let born = unit.one(BIRTH).map(birth).transpose()?;
    for (_, value) in unit.over.iter().rev().filter(|(key, _)| key == DELETION) {
        let Some(value) = value else { continue };
        let deletion: Deletion =
            serde_json::from_str(value).map_err(|_| corrupt("invalid tracked deletion".into()))?;
        if born.is_none_or(|(client, clock)| {
            deletion
                .before
                .get(&client)
                .is_some_and(|seen| clock <= *seen)
        }) {
            return Ok(Some(deletion.by));
        }
    }
    Ok(None)
}
/// A deletion the file records. The writer keeps it whole, so deleting it
/// again has nothing to mark.
fn recorded_deletion(kind: &NodeKind) -> bool {
    matches!(kind, NodeKind::Revision(revision) if revision.change == "del")
}
/// What starts a paragraph.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Mark {
    /// The mark of a paragraph of the file.
    Base(NodeId),
    /// A mark a replica added, with a source template or bare properties.
    Made {
        like: Option<NodeId>,
        identity: (u64, u32),
    },
    /// No mark: text before the first one. One person joined the first
    /// paragraph away while another typed in it.
    Lost,
    Cell {
        key: String,
        like: Option<NodeId>,
    },
}

/// One character as the flow gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Char {
    pub c: char,
    pub source_text: Option<NodeId>,
    /// None explicitly means a bare run, as in an empty derived paragraph.
    pub basis: Option<NodeId>,
    /// Bold, italic and underline as replicas set them, over the basis.
    pub format: Format,
    pub revision: Option<Track>,
    pub deletion: Option<Track>,
    pub link: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum NewInline {
    Break,
    Picture {
        media: String,
        width_emu: u64,
        height_emu: u64,
        description: Option<String>,
        id: Option<u32>,
    },
}
impl NewInline {
    fn refusal_in_plain_text(&self, multi_line: bool) -> Option<(&'static str, &'static str)> {
        match self {
            NewInline::Break if !multi_line => Some((
                "insert_break",
                "a single-line text control cannot contain a line break",
            )),
            NewInline::Break => None,
            NewInline::Picture { .. } => Some((
                "insert_picture",
                "a plain-text content control holds only text",
            )),
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct InlineObject {
    pub identity: String,
    pub kind: NewInline,
}

/// Text or one preserved inline node, with explicit source properties.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Inline {
    /// A hidden unit retains its position so undo can reveal it in place.
    /// Control-owned units can be redrawn with their source paragraph.
    HiddenBoundary {
        owner: Option<NodeId>,
    },
    ControlEdge {
        id: NodeId,
        end: bool,
    },
    Char(Char),
    Object {
        object: InlineObject,
        basis: Option<NodeId>,
        format: Format,
        revision: Option<Track>,
        deletion: Option<Track>,
        link: Option<String>,
    },
    Source {
        node: NodeId,
        basis: NodeId,
        format: Format,
        revision: Option<Track>,
        deletion: Option<Track>,
        link: Option<String>,
    },
}
impl Inline {
    /// An imported paragraph child is written whole, even beside a character
    /// that inherits formatting from the same paragraph.
    fn paragraph_child(&self, base: &Document) -> Option<NodeId> {
        match self {
            Self::Source { node, basis, .. }
                if matches!(base.node(*basis)?.kind, NodeKind::Paragraph(_)) =>
            {
                Some(*node)
            }
            _ => None,
        }
    }

    /// Plain text is formatted uniformly, but text typed at a hidden run's
    /// edge stays visible inside it.
    fn plain_text(&mut self, uniform: Format) {
        let format = match self {
            Self::Char(c) => &mut c.format,
            Self::Object { format, .. } | Self::Source { format, .. } => format,
            _ => return,
        };
        *format = Format {
            hidden: format.hidden,
            ..uniform
        };
    }

    /// A removed plain-text control's whole-value format stays on its
    /// content, under the formatting later edits give each character.
    fn plain_default(&mut self, uniform: Format) {
        let format = match self {
            Self::Char(c) => &mut c.format,
            Self::Object { format, .. } | Self::Source { format, .. } => format,
            _ => return,
        };
        format.bold = format.bold.or(uniform.bold);
        format.italic = format.italic.or(uniform.italic);
        format.underline = format.underline.or(uniform.underline);
    }

    fn basis(&self) -> Option<NodeId> {
        match self {
            Self::ControlEdge { .. } | Self::HiddenBoundary { .. } => None,
            Self::Char(c) => c.basis,
            Self::Source { basis, .. } => Some(*basis),
            Self::Object { basis, .. } => *basis,
        }
    }
    fn format(&self) -> Format {
        match self {
            Self::ControlEdge { .. } | Self::HiddenBoundary { .. } => Format::default(),
            Self::Char(c) => c.format,
            Self::Source { format, .. } | Self::Object { format, .. } => *format,
        }
    }
    fn revision(&self) -> Option<&Track> {
        match self {
            Self::ControlEdge { .. } | Self::HiddenBoundary { .. } => None,
            Self::Char(c) => c.revision.as_ref(),
            Self::Source { revision, .. } | Self::Object { revision, .. } => revision.as_ref(),
        }
    }
    fn link(&self) -> Option<&str> {
        match self {
            Self::ControlEdge { .. } | Self::HiddenBoundary { .. } => None,
            Self::Char(c) => c.link.as_deref(),
            Self::Source { link, .. } | Self::Object { link, .. } => link.as_deref(),
        }
    }
    fn deletion(&self) -> Option<&Track> {
        match self {
            Self::ControlEdge { .. } | Self::HiddenBoundary { .. } => None,
            Self::Char(c) => c.deletion.as_ref(),
            Self::Source { deletion, .. } | Self::Object { deletion, .. } => deletion.as_ref(),
        }
    }
}

/// One paragraph as the flow gives it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Paragraph {
    pub mark: Mark,
    pub revision: Option<Track>,
    pub deletion: Option<Track>,
    pub text: Vec<Inline>,
}

fn corrupt(reason: String) -> SessionError {
    let flow = "body".to_string();
    SessionError::Corrupt { flow, reason }
}

fn unbuilt(reason: impl ToString) -> SessionError {
    SessionError::Unbuilt {
        flow: "body".to_string(),
        reason: reason.to_string(),
    }
}

/// A run of the file: its text, and its text nodes with how many
/// characters each holds.
struct Run {
    id: NodeId,
    text: Vec<Inline>,
    nodes: Vec<(NodeId, usize)>,
}

/// A maximal consecutive set of editable paragraphs under one container.
/// Tables and other blocks remain in place between regions; no text edit
/// can cross their boundary. A cell and a note are containers of their own.
///
/// A form around paragraphs is one too. Its strand holds what a fill leaves
/// in its place, and is hidden while the form is shown.
struct Region {
    parent: NodeId,
    /// The blocks the region's paragraphs take the place of.
    blocks: Vec<NodeId>,
    /// The paragraph of the file that names it.
    name: NodeId,
}
fn regions(document: &Document) -> Vec<Region> {
    fn visit(doc: &Document, parent: NodeId, out: &mut Vec<Region>) {
        let mut paragraphs = Vec::new();
        for &id in &doc.node(parent).expect("source container").children {
            let node = doc.node(id).expect("source child");
            if matches!(node.kind, NodeKind::Paragraph(_)) && node.support == Support::Editable {
                paragraphs.push(id);
                continue;
            }
            if !paragraphs.is_empty() {
                out.push(Region {
                    parent,
                    name: paragraphs[0],
                    blocks: std::mem::take(&mut paragraphs),
                });
            }
            if let Some(name) = form_paragraph(doc, id) {
                out.push(Region {
                    parent,
                    name,
                    blocks: vec![id],
                });
            }
            let entered = match node.kind {
                NodeKind::Table(_)
                | NodeKind::Row(_)
                | NodeKind::Cell(_)
                | NodeKind::Note { .. } => true,
                NodeKind::ContentControl { .. } => node.support == Support::Editable,
                _ => false,
            };
            if entered {
                visit(doc, id, out);
            }
        }
        if !paragraphs.is_empty() {
            out.push(Region {
                parent,
                name: paragraphs[0],
                blocks: paragraphs,
            });
        }
    }
    let mut out = Vec::new();
    for story in document.stories() {
        visit(document, story.id, &mut out);
    }
    out
}

/// A one-time control that is filled and not typed in. A fill removes it, so
/// its value is written as text in its place. A field keeps its own result.
fn is_form(doc: &Document, id: NodeId) -> bool {
    is_one_time(doc, id) && doc.n(id).support != Support::Editable && doc.check_form(id).is_ok()
}

/// The first paragraph of a form around paragraphs, which what it leaves is like.
fn form_paragraph(doc: &Document, id: NodeId) -> Option<NodeId> {
    let paragraph = |id: &NodeId| matches!(doc.n(*id).kind, NodeKind::Paragraph(_));
    let mut children = doc.node(id)?.children.iter().copied();
    children.find(paragraph).filter(|_| is_form(doc, id))
}

/// The source runs and atomic containers of one paragraph. Each editable
/// inline control has two permanent edges. A shown prompt contributes no text.
fn collect(doc: &Document, parent: NodeId, paragraph: NodeId, runs: &mut Vec<Run>) {
    for &id in &doc.node(parent).expect("source parent").children {
        let node = doc.node(id).expect("source child");
        if node.support.is_placeholder_content() {
            continue;
        }
        if node.support == Support::Editable && matches!(node.kind, NodeKind::ContentControl { .. })
        {
            runs.push(control_edge(id, false));
            if !node.kind.showing_placeholder() {
                collect(doc, id, paragraph, runs);
            }
            runs.push(control_edge(id, true));
        } else if matches!(node.kind, NodeKind::Hyperlink(_))
            && node.support == Support::Editable
            && !node.children.is_empty()
        {
            collect(doc, id, paragraph, runs);
        } else if matches!(node.kind, NodeKind::Run(_))
            && node.support == Support::Editable
            && !node.children.is_empty()
            && node.children.iter().all(|c| {
                !matches!(
                    doc.node(*c).unwrap().kind,
                    NodeKind::FieldCode { .. } | NodeKind::DeletedText { .. }
                )
            })
        {
            let (mut text, mut nodes) = (Vec::new(), Vec::new());
            for &child in &node.children {
                match &doc.node(child).expect("source inline").kind {
                    NodeKind::Text { text: more }
                        if doc.node(child).unwrap().support == Support::Editable
                            && !more.is_empty() =>
                    {
                        text.extend(more.chars().map(|c| {
                            Inline::Char(Char {
                                c,
                                source_text: Some(child),
                                basis: Some(id),
                                format: Format::default(),
                                revision: None,
                                deletion: None,
                                link: None,
                            })
                        }));
                        nodes.push((child, more.chars().count()));
                    }
                    _ => {
                        text.push(Inline::Source {
                            node: child,
                            basis: id,
                            format: Format::default(),
                            revision: None,
                            deletion: None,
                            link: None,
                        });
                        nodes.push((child, 1));
                    }
                }
            }
            runs.push(Run { id, text, nodes });
        } else {
            runs.push(source_item(id, paragraph));
        }
    }
}

fn control_edge(id: NodeId, end: bool) -> Run {
    Run {
        id,
        text: vec![Inline::ControlEdge { id, end }],
        nodes: Vec::new(),
    }
}

fn source_item(id: NodeId, paragraph: NodeId) -> Run {
    Run {
        id,
        text: vec![Inline::Source {
            node: id,
            basis: paragraph,
            format: Format::default(),
            revision: None,
            deletion: None,
            link: None,
        }],
        nodes: vec![(id, 1)],
    }
}

/// Source runs and atomic containers. A read-only container is carried as
/// one source item, never flattened into editable characters.
fn body(document: &Document) -> Result<Vec<(NodeId, Vec<Run>)>, SessionError> {
    let mut result = Vec::new();
    for region in regions(document) {
        if region.blocks[0] != region.name {
            result.push((region.name, Vec::new()));
            continue;
        }
        for paragraph in region.blocks {
            result.push((paragraph, runs_of(document, paragraph)));
        }
    }
    Ok(result)
}

/// The source runs of the strand a paragraph names. A form's holds none.
fn runs_of(document: &Document, paragraph: NodeId) -> Vec<Run> {
    let mut runs = Vec::new();
    if document.n(paragraph).support == Support::Editable {
        collect(document, paragraph, paragraph, &mut runs);
    }
    runs
}

/// Seeds a flow from the body of `document`. Source inline entries name
/// their node and basis as `node/run`; both are immutable references.
pub fn seed(client: u64, document: &Document) -> Result<State, SessionError> {
    let body = body(document)?;
    // Keep owned seed strings alive while the store borrows them.
    let mut strands = Vec::new();
    let mut clock = 0;
    let boundaries: HashSet<_> = regions(document)
        .into_iter()
        .skip(1)
        .map(|r| r.name)
        .collect();
    for (index, (paragraph, runs)) in body.iter().enumerate() {
        let mut parts: Vec<(String, String, Option<String>)> = Vec::new();
        let prefix = boundaries.contains(paragraph).then(|| {
            Slot::Unit(Content::Item {
                kind: SCOPE.into(),
                name: paragraph.to_string(),
            })
        });
        let mark = match document.n(*paragraph).support {
            Support::Editable => paragraph.to_string(),
            _ => made(Some(*paragraph), (SEEDED, paragraph.index() as u32)),
        };
        parts.push((MARK.into(), mark, None));
        for run in runs {
            if let [Inline::ControlEdge { id, end }] = run.text.as_slice() {
                parts.push((
                    (if *end { CONTROL_END } else { CONTROL_START }).into(),
                    id.to_string(),
                    None,
                ));
            }
            for (node, _) in &run.nodes {
                if let NodeKind::Text { text } = &document.n(*node).kind {
                    if document.n(*node).support == Support::Editable && !text.is_empty() {
                        parts.push((
                            BASIS.into(),
                            text.clone(),
                            Some(format!("{}/{node}", run.id)),
                        ));
                        continue;
                    }
                }
                let basis = if run.id == *node { *paragraph } else { run.id };
                parts.push((INLINE.into(), format!("{node}/{basis}"), None));
            }
        }
        let content: Vec<_> = parts
            .iter()
            .map(|(kind, value, basis)| match basis {
                Some(basis) => Seeded::Text {
                    text: value,
                    stated: vec![(BASIS, Some(basis))],
                },
                None if kind == CONTROL_START || kind == CONTROL_END => Seeded::ControlEdge {
                    id: value,
                    end: kind == CONTROL_END,
                },
                None => Seeded::Item { kind, name: value },
            })
            .collect();
        let mut flow = Flow::seeded(client, &content);
        clock += flow.next_identity().1;
        flow.set_clock(clock);
        strands.push(Strand {
            key: paragraph.to_string(),
            order: index as u64,
            prefix,
            flow: Arc::new(flow),
            declared: true,
        });
    }
    Ok(State::new(client, clock, strands, BTreeMap::new()))
}

/// Register immutable image data outside undo. Content names are checked by
/// the same package codec headless and collaborative callers use.
fn add_media(base: &Document, flow: &mut State, bytes: &[u8]) -> Result<String, SessionError> {
    let name = base.media_name(bytes)?;
    flow.set_fact(format!("{MEDIA}{name}"), bytes.to_vec(), true)?;
    Ok(name)
}

fn node(name: &str) -> Result<NodeId, SessionError> {
    let parsed = name.parse::<NodeId>();
    parsed.map_err(|_| corrupt(format!("{name} is not a node")))
}

/// The mark an item is. A mark a replica added names what it is like after
/// a `+`.
fn mark_of(unit: &Unit) -> Result<Option<Mark>, SessionError> {
    match &unit.content {
        Content::Char(_) => Ok(None),
        Content::Item { kind, .. }
            if matches!(
                kind.as_str(),
                INLINE | SCOPE | NEW_INLINE | CONTROL_START | CONTROL_END
            ) =>
        {
            Ok(None)
        }
        Content::Item { kind, name } if kind == MARK && name.starts_with('=') => {
            let (key, like) = serde_json::from_str(&name[1..])
                .map_err(|_| corrupt("invalid cell boundary".into()))?;
            Ok(Some(Mark::Cell { key, like }))
        }
        Content::Item { kind, name } if kind == MARK => Ok(Some(match name.strip_prefix('+') {
            Some(made) => {
                let (like, id) = made
                    .split_once('@')
                    .ok_or_else(|| corrupt("boundary has no identity".into()))?;
                let (client, clock) = id
                    .split_once('.')
                    .ok_or_else(|| corrupt("invalid boundary identity".into()))?;
                let identity = (
                    client
                        .parse()
                        .map_err(|_| corrupt("invalid boundary client".into()))?,
                    clock
                        .parse()
                        .map_err(|_| corrupt("invalid boundary clock".into()))?,
                );
                Mark::Made {
                    like: optional_node(like)?,
                    identity,
                }
            }
            None => Mark::Base(node(name)?),
        })),
        Content::Item { kind, .. } => Err(corrupt(format!("unknown item {kind}"))),
    }
}

fn optional_node(name: &str) -> Result<Option<NodeId>, SessionError> {
    if name == BARE {
        Ok(None)
    } else {
        node(name).map(Some)
    }
}

fn made(like: Option<NodeId>, identity: (u64, u32)) -> String {
    format!(
        "+{}@{}.{}",
        like.map(|id| id.to_string())
            .unwrap_or_else(|| BARE.to_owned()),
        identity.0,
        identity.1
    )
}

impl Mark {
    /// The paragraph of the file whose properties the paragraph has.
    fn like(&self) -> Option<NodeId> {
        match self {
            Mark::Base(id) => Some(*id),
            Mark::Made { like, .. } | Mark::Cell { like, .. } => *like,
            Mark::Lost => None,
        }
    }
}

/// What a character states and what is over it, or nothing for an item.
/// A missing basis is damage. An explicitly empty basis is a bare run.
fn insertion_of(unit: &Unit) -> Result<Option<Track>, SessionError> {
    unit.one(INSERTION)
        .map(|value| {
            serde_json::from_str(value).map_err(|_| corrupt("invalid tracked insertion".into()))
        })
        .transpose()
}

fn inline_of(unit: &Unit) -> Result<Option<Inline>, SessionError> {
    let set = |key| unit.one(key).map(|value| value == "1");
    let format = Format {
        bold: set(BOLD),
        italic: set(ITALIC),
        underline: set(UNDERLINE),
        hidden: set(HIDDEN),
    };
    match &unit.content {
        Content::Char(c) => {
            let basis = unit
                .one(BASIS)
                .ok_or_else(|| corrupt(format!("{c} has no basis")))?;
            let (basis, leaf) = basis
                .split_once('/')
                .map_or((basis, None), |(run, leaf)| (run, Some(leaf)));
            Ok(Some(Inline::Char(Char {
                source_text: leaf.map(node).transpose()?,
                c: *c,
                basis: optional_node(basis)?,
                format,
                revision: insertion_of(unit)?,
                deletion: deletion_of(unit)?,
                link: unit.one(LINK).map(str::to_string),
            })))
        }
        Content::Item { kind, name } if kind == CONTROL_START || kind == CONTROL_END => {
            Ok(Some(Inline::ControlEdge {
                id: node(name)?,
                end: kind == CONTROL_END,
            }))
        }
        Content::Item { kind, name } if kind == NEW_INLINE => {
            let basis = unit
                .one(BASIS)
                .ok_or_else(|| corrupt("new inline has no basis".into()))?;
            let object =
                serde_json::from_str(name).map_err(|_| corrupt("invalid new inline".into()))?;
            Ok(Some(Inline::Object {
                object,
                basis: optional_node(basis)?,
                format,
                revision: insertion_of(unit)?,
                deletion: deletion_of(unit)?,
                link: unit.one(LINK).map(str::to_string),
            }))
        }
        Content::Item { kind, name } if kind == INLINE => {
            let (id, basis) = name
                .split_once('/')
                .ok_or_else(|| corrupt("inline has no source and basis".into()))?;
            Ok(Some(Inline::Source {
                node: node(id)?,
                basis: node(basis)?,
                format,
                revision: insertion_of(unit)?,
                deletion: deletion_of(unit)?,
                link: unit.one(LINK).map(str::to_string),
            }))
        }
        _ => Ok(None),
    }
}

struct Located {
    inline_controls: Vec<(NodeId, Format)>,
    /// The block or cell control around the paragraph was removed.
    in_removed: bool,
    /// The whole-value format of the plain-text control around the paragraph.
    plain: Format,
    first: usize,
    /// The first paragraph of its region, which names it.
    scope: String,
    /// No boundary stands between it and the paragraph before it.
    continues: bool,
    paragraph: Paragraph,
}
fn is_mark(unit: &Unit) -> bool {
    matches!(&unit.content, Content::Item { kind, .. } if kind == MARK)
}

/// The block or cell control around a region, which its strands' keys and its
/// scope name by a paragraph of the file. Joins made at once can delete every
/// paragraph mark of a region, so the marks do not tell.
fn control_around(base: &Document, key: &str) -> Option<NodeId> {
    let paragraph = key.parse().ok().filter(|&id| base.node(id).is_some())?;
    base.ancestor(paragraph, |k| matches!(k, NodeKind::ContentControl { .. }))
}

/// Whether a unit is what a removed control left where it was, which draws
/// nothing in `document`.
fn is_gone(base: &Document, document: &Document, unit: &Unit) -> Result<bool, SessionError> {
    Ok(match inline_of(unit)? {
        Some(Inline::Source { node: id, .. }) => {
            is_form(base, id) && document.attached(id).is_err()
        }
        Some(Inline::ControlEdge { id, .. }) => document.attached(id).is_err(),
        _ => false,
    })
}

/// The mark of the paragraph at a position. Joins made at once can leave its
/// region without one, and a mark of the region before is not a template.
fn mark_before(units: &Reading, at: usize) -> Option<&Unit> {
    (units.range(..at).rev())
        .take_while(|u| !matches!(&u.content, Content::Item { kind, .. } if kind == SCOPE))
        .find(|u| is_mark(u))
}

/// Every control a removal fact names.
fn removal_facts(state: &State) -> Result<BTreeSet<NodeId>, SessionError> {
    (state.facts().range(REMOVED_CONTROL.to_string()..))
        .map_while(|(key, _)| key.strip_prefix(REMOVED_CONTROL))
        .map(|key| node(key.split('/').next().unwrap_or_default()))
        .collect()
}

/// The controls that are not shown: the `removed` ones a fact names, and
/// plain-text ones around content they cannot hold. Undo can expose a control
/// around content added while it was removed. Only units a session states
/// count, so a control stays around whatever the file has in it.
fn removed_controls<'a>(
    base: &Document,
    strands: impl Iterator<Item = &'a Strand>,
    mut removed: BTreeSet<NodeId>,
) -> Result<BTreeSet<NodeId>, SessionError> {
    let mut in_paragraph = false;
    for strand in strands {
        in_paragraph &= strand.prefix.is_none();
        let around = control_around(base, &strand.key);
        add_removed(base, strand, around, &mut in_paragraph, &mut removed)?;
    }
    Ok(removed)
}

fn add_removed(
    base: &Document,
    strand: &Strand,
    around: Option<NodeId>,
    in_paragraph: &mut bool,
    removed: &mut BTreeSet<NodeId>,
) -> Result<(), SessionError> {
    let form = around.filter(|&id| is_form(base, id));
    let units = strand.flow.read_shared()?;
    if let Some(form) = form {
        // A form is shown while its strand holds the seeded mark alone.
        let mark = units.first().map(mark_of).transpose()?.flatten();
        let seeded = matches!(mark, Some(Mark::Made { identity, .. }) if identity.0 == SEEDED);
        if !seeded || units.len() > 1 {
            removed.insert(form);
        }
    }
    for unit in units.iter() {
        let after = std::mem::replace(in_paragraph, true);
        let object = matches!(&unit.content, Content::Item { kind, .. } if kind == NEW_INLINE);
        let linked = unit.one(LINK).is_some_and(|target| target != UNLINKED)
            && match &unit.content {
                Content::Char(_) => true,
                Content::Item { kind, .. } => kind == INLINE || object,
            };
        // A mark can also be made for a first paragraph that has lost its own.
        let split = after && matches!(mark_of(unit)?, Some(Mark::Made { .. }));
        if !object && !linked && !split {
            continue;
        }
        let block = around.filter(|&id| is_one_time(base, id));
        let owner = unit.one(CONTROL_OWNER).filter(|_| !split);
        let Some(id) = owner.map(node).transpose()?.or(block) else {
            continue;
        };
        let Some(multi_line) = base.node(id).and_then(|n| n.kind.plain_text_multiline()) else {
            continue;
        };
        if linked
            || split
            || matches!(inline_of(unit)?, Some(Inline::Object {object, ..})
            if object.kind.refusal_in_plain_text(multi_line).is_some())
        {
            removed.insert(id);
        }
    }
    Ok(())
}

fn control_removed(state: &State, id: NodeId) -> bool {
    let prefix = format!("{REMOVED_CONTROL}{id}/");
    (state.facts().range(prefix.clone()..).next()).is_some_and(|(key, _)| key.starts_with(&prefix))
}

/// The bold, italic and underline of a plain-text control's whole value.
fn plain_format<'a>(one: impl Fn(&str) -> Option<&'a str>) -> Format {
    let property = |key| one(key).map(|value| value == "1");
    Format {
        bold: property(PLAIN_BOLD),
        italic: property(PLAIN_ITALIC),
        underline: property(PLAIN_UNDERLINE),
        hidden: None,
    }
}

/// The whole-value formats of the `removed` plain-text controls in these
/// strands, by what holds the value: an inline control, or a paragraph of the
/// file in a block or cell control.
fn removed_formats<'a>(
    base: &Document,
    strands: impl Iterator<Item = &'a Strand>,
    removed: &BTreeSet<NodeId>,
) -> Result<HashMap<NodeId, Format>, SessionError> {
    let mut formats = HashMap::new();
    let plain =
        |id: &NodeId| removed.contains(id) && base.n(*id).kind.plain_text_multiline().is_some();
    if !removed.iter().any(plain) {
        return Ok(formats);
    }
    for strand in strands {
        if control_around(base, &strand.key).is_some_and(|id| plain(&id)) {
            let format = plain_format(|key| strand.flow.latest(key));
            formats.insert(node(&strand.key)?, format);
            continue;
        }
        for unit in strand.flow.read_shared()?.iter() {
            if let Some(Inline::ControlEdge { id, end: false }) = inline_of(unit)? {
                if plain(&id) {
                    formats.insert(id, plain_format(|key| unit.one(key)));
                }
            }
        }
    }
    Ok(formats)
}

/// The value that text like `basis` is part of, as `removed_formats` names it.
fn value_of(base: &Document, basis: NodeId) -> Option<NodeId> {
    let kind = |id: NodeId| &base.n(id).kind;
    let up = |id| std::iter::successors(Some(id), |&id| base.n(id).parent);
    let control = up(basis).find(|&id| matches!(kind(id), NodeKind::ContentControl { .. }))?;
    if base.paragraph_of(control).is_some() {
        return Some(control);
    }
    let is_paragraph = |id: &NodeId| matches!(kind(*id), NodeKind::Paragraph(_));
    (up(basis).take_while(|&id| id != control).find(is_paragraph))
        .or_else(|| base.descendant_ids(control).find(is_paragraph))
}

/// Where a strand is: its first unit, the region it is in, which the region's
/// first paragraph names, and the block or cell control around it. A region
/// keeps its own name and control where it joins the one before.
struct Place {
    start: usize,
    scope: String,
    around: Option<NodeId>,
    /// The whole-value format, if that control is a plain-text one. A range
    /// over a deleted mark stays, so this follows its undo and redo.
    format: Option<Format>,
}

/// The place of each strand, given with whether its boundary is shown.
fn places_of<'a>(base: &Document, strands: impl Iterator<Item = (&'a Strand, bool)>) -> Vec<Place> {
    let mut places: Vec<Place> = Vec::new();
    let mut start = 0;
    for (strand, bounded) in strands {
        let scope = (places.last().filter(|_| strand.prefix.is_none()))
            .map_or(&strand.key, |last| &last.scope);
        let around = control_around(base, &strand.key);
        let plain = around.is_some_and(|id| base.n(id).kind.plain_text_multiline().is_some());
        places.push(Place {
            start,
            scope: scope.clone(),
            around,
            format: plain.then(|| plain_format(|key| strand.flow.latest(key))),
        });
        start += usize::from(bounded) + strand.flow.len();
    }
    places
}

fn group(
    base: &Document,
    formats: &HashMap<NodeId, Format>,
    units: &Reading,
    places: &[Place],
    removed: &BTreeSet<NodeId>,
) -> Result<Vec<Located>, SessionError> {
    if places.is_empty() {
        return Ok(Vec::new());
    }
    let mut inline_controls = Vec::new();
    let mut control = None;
    // Text keeps the format of the removed control it takes after, wherever
    // the text is now.
    let kept_format = |inline: &Inline| {
        let basis = inline.basis().filter(|_| !formats.is_empty())?;
        formats.get(&value_of(base, basis)?)
    };
    let (mut in_removed, mut paragraph_format) = (false, Format::default());
    let lost = || Paragraph {
        mark: Mark::Lost,
        revision: None,
        deletion: None,
        text: Vec::new(),
    };
    let mut current = None;
    let mut located = Vec::new();
    let mut first = 0;
    let mut seen = HashSet::new();
    let is_removed = |around: Option<NodeId>| around.is_some_and(|id| removed.contains(&id));
    // The strand of this unit, and the one that holds the paragraph's mark.
    let (mut strand, mut holder) = (0, &places[0]);
    let mut continues = false;
    for (at, unit) in units.range(..).enumerate() {
        while places.get(strand + 1).is_some_and(|next| next.start <= at) {
            strand += 1;
        }
        let around = places[strand].around;
        if matches!(&unit.content, Content::Item { kind, .. } if kind == SCOPE) {
            // The first boundary ends nothing, unless it follows an empty region.
            if at > 0 || strand > 0 {
                located.push(Located {
                    inline_controls: std::mem::take(&mut inline_controls),
                    in_removed: std::mem::take(&mut in_removed),
                    plain: std::mem::take(&mut paragraph_format),
                    first,
                    scope: holder.scope.clone(),
                    continues,
                    paragraph: current.take().unwrap_or_else(lost),
                });
            }
            holder = &places[strand];
            continues = false;
            first = at + 1;
            continue;
        }
        if let Some(mark) = mark_of(unit)? {
            let identity = match &mark {
                Mark::Base(id) => Some(format!("base:{id}")),
                Mark::Made {
                    identity: (client, clock),
                    ..
                } => Some(format!("made:{client}.{clock}")),
                Mark::Cell { key, .. } => Some(key.clone()),
                _ => None,
            };
            // A split made while the control was removed can survive undo of
            // the removal. The restored inline control keeps its text together.
            // Removing it again reveals the paragraph at its original position.
            if identity.is_some_and(|id| !seen.insert(id)) || control.is_some() {
                current
                    .get_or_insert_with(lost)
                    .text
                    .push(Inline::HiddenBoundary { owner: None });
                continue;
            }
            if let Some(paragraph) = current.take() {
                located.push(Located {
                    inline_controls: std::mem::take(&mut inline_controls),
                    in_removed,
                    plain: paragraph_format,
                    first,
                    scope: holder.scope.clone(),
                    continues,
                    paragraph,
                });
                continues = true;
            }
            holder = &places[strand];
            first = at + 1;
            // A paragraph is formatted as the one of the file it is like, which
            // a join can leave in another strand.
            let like = mark.like();
            in_removed = is_removed(like.and_then(|id| control_around(base, &id.to_string())));
            paragraph_format = (holder.format.filter(|_| !is_removed(holder.around)))
                .or_else(|| formats.get(&like?).copied())
                .unwrap_or_default();
            current = Some(Paragraph {
                mark,
                text: Vec::new(),
                revision: insertion_of(unit)?,
                deletion: deletion_of(unit)?,
            });
        } else if let Some(mut inline) = inline_of(unit)? {
            if let Inline::Source { node, .. } = inline {
                if removed.contains(&node) && is_form(base, node) {
                    inline = Inline::HiddenBoundary { owner: Some(node) };
                }
            }
            if let Inline::ControlEdge { id, end } = inline {
                if removed.contains(&id) {
                    inline = Inline::HiddenBoundary { owner: Some(id) };
                } else if end {
                    if control.take().map(|(id, _)| id) != Some(id) {
                        return Err(corrupt("unmatched inline control end".into()));
                    }
                } else if control.is_some() {
                    return Err(corrupt("nested editable inline controls".into()));
                } else {
                    let format = base
                        .node(id)
                        .and_then(|node| node.kind.plain_text_multiline())
                        .map(|_| plain_format(|key| unit.one(key)));
                    control = Some((id, format));
                    inline_controls.push((id, format.unwrap_or_default()));
                }
            } else if let Some((_, Some(format))) = control {
                inline.plain_text(format);
            } else if (around.filter(|id| !removed.contains(id)))
                .is_some_and(|id| base.n(id).kind.plain_text_multiline().is_some())
            {
                inline.plain_text(paragraph_format);
            } else if let Some(format) = kept_format(&inline) {
                inline.plain_default(*format);
            }
            // What a removed control left needs no paragraph of its own.
            if current.is_none() && matches!(inline, Inline::HiddenBoundary { .. }) {
                first = at + 1;
                continue;
            }
            current.get_or_insert_with(lost).text.push(inline);
        }
    }
    if control.is_some() {
        return Err(corrupt("unclosed inline control".into()));
    }
    located.push(Located {
        inline_controls,
        in_removed,
        plain: paragraph_format,
        first,
        scope: holder.scope.clone(),
        continues,
        paragraph: current.unwrap_or_else(lost),
    });
    Ok(located)
}

/// Reads a flow as paragraphs. Every flow that edits here can leave has a
/// reading.
pub fn paragraphs(base: &Document, raw: &State) -> Result<Vec<Paragraph>, SessionError> {
    let mut shape = tables::Shape::build(base, raw)?;
    let removed = shape.settle(base, raw)?;
    let store = PositionState::new(raw.clone(), Arc::new(shape));
    Ok(group(
        base,
        &removed_formats(base, store.strands().iter(), &removed)?,
        &store.reading()?,
        &store.places(base),
        &removed,
    )?
    .into_iter()
    .map(|p| p.paragraph)
    .collect())
}

/// Where the content of a view's nodes is in the flow. A range is the unit
/// its first character is, and how many characters it holds.
#[derive(Clone, Default)]
struct Places {
    controls: HashMap<NodeId, (usize, usize)>,
    texts: HashMap<NodeId, (usize, usize)>,
    runs: HashMap<NodeId, (usize, usize)>,
    /// Runs of text marked as deleted, which no point names.
    deleted: HashMap<NodeId, (usize, usize)>,
    items: HashMap<NodeId, (usize, usize)>,
    /// A paragraph's text, which follows its mark.
    paragraphs: HashMap<NodeId, (usize, usize)>,
}

impl Places {
    fn control_value(&self, id: &NodeId) -> Option<(usize, usize)> {
        self.controls
            .get(id)
            .map(|&(open, len)| (open + 1, len - 2))
    }
    fn span(&self, id: &NodeId) -> Option<(usize, usize)> {
        self.controls
            .get(id)
            .or(self.texts.get(id))
            .or(self.items.get(id))
            .or(self.runs.get(id))
            .copied()
    }
}

/// The document a flow reads as, and where its content is in the flow.
#[derive(Clone)]
pub struct View {
    pub document: Document,
    places: Places,
    lists: HashMap<String, ListBasis>,
    comments: annotations::Comments,
    state: PositionState,
    /// The formats that text in any strand can take from a removed control.
    formats: HashMap<NodeId, Format>,
    pub changes: Option<Vec<crate::Splice>>,
    pub resolutions: Vec<Resolution>,
}

/// A state read on a table shape, which says which strands are shown. A
/// position is a count of shown units, so only this type answers for one.
#[derive(Clone)]
pub struct PositionState {
    state: State,
    shape: Arc<tables::Shape>,
}

impl std::ops::Deref for PositionState {
    type Target = State;
    fn deref(&self) -> &State {
        &self.state
    }
}

type ParagraphRange = (NodeId, std::ops::Range<usize>);

type Flowed<T> = Result<T, crate::flow::FlowError>;

impl PositionState {
    fn new(state: State, shape: Arc<tables::Shape>) -> Self {
        let mut positions = PositionState { state, shape };
        positions.shape.place_cells(&mut positions.state);
        positions
    }
    /// Reads the same state on the shape of a view built from it.
    fn reshape(&mut self, shape: &Arc<tables::Shape>) {
        self.shape = shape.clone();
        self.shape.place_cells(&mut self.state);
    }
    pub fn raw_at(&self, at: usize) -> Flowed<(String, u32)> {
        self.state.raw_at(&*self.shape, at)
    }
    pub fn unit_at(&self, key: &str, raw: u32) -> Option<usize> {
        self.state.unit_at(&*self.shape, key, raw)
    }
    fn visible(&self, strand: &Strand) -> bool {
        self.state.visible(&*self.shape, strand)
    }
    fn prefix<'a>(&self, strand: &'a Strand) -> Option<&'a Slot> {
        self.state.prefix(&*self.shape, strand)
    }
    fn strand_len(&self, strand: &Strand) -> usize {
        self.state.strand_len(&*self.shape, strand)
    }
    fn slots(&self) -> impl Iterator<Item = &Slot> {
        self.state.slots(&*self.shape)
    }
    fn reading(&self) -> Flowed<Reading> {
        self.state.reading(&*self.shape)
    }
    fn places(&self, base: &Document) -> Vec<Place> {
        let shown = self.strands().iter().filter(|s| self.visible(s));
        places_of(base, shown.map(|s| (s, self.prefix(s).is_some())))
    }
    fn anchor(&self, at: usize) -> Flowed<(String, usize)> {
        self.state.anchor(&*self.shape, at)
    }
    fn position(&self, key: &str, local: usize) -> Flowed<usize> {
        self.state.position(&*self.shape, key, local)
    }
    fn insert(&mut self, at: usize, text: &str, stated: &[Stated]) -> Flowed<()> {
        self.state.insert(&*self.shape, at, text, stated, BIRTH)
    }
    fn item_stated(&mut self, at: usize, kind: &str, name: &str, stated: &[Stated]) -> Flowed<()> {
        self.state
            .insert_at(&*self.shape, at, Insert::Item { kind, name }, stated, BIRTH)
    }
    fn delete(&mut self, at: usize, len: usize) -> Flowed<()> {
        self.state.delete(&*self.shape, at, len)
    }
    fn range(&mut self, at: usize, len: usize, stated: Stated) -> Flowed<()> {
        self.state.range(&*self.shape, at, len, stated)
    }
}

impl View {
    pub fn position_state(&self) -> &PositionState {
        &self.state
    }
    fn shape(&self) -> &Arc<tables::Shape> {
        &self.state.shape
    }
    /// Where a point of the view is in the flow: the unit content put
    /// there would come before.
    pub fn position(&self, point: &Point) -> Result<usize, &'static str> {
        let places = &self.places;
        let found = match point {
            Point::Text { node, offset } => (places.texts.get(node).copied())
                .filter(|(_, len)| offset <= len)
                .map(|(first, _)| first + offset),
            Point::Before { before } => places
                .span(before)
                .map(|(first, _)| first)
                // Before a paragraph is before its mark.
                .or_else(|| {
                    places
                        .paragraphs
                        .get(before)
                        .map(|(first, _)| first.saturating_sub(1))
                }),
            Point::After { after } => places
                .span(after)
                .or(places.paragraphs.get(after).copied())
                .map(|(first, len)| first + len),
            Point::Start { start } => places
                .control_value(start)
                .or_else(|| {
                    places
                        .runs
                        .get(start)
                        .or(places.paragraphs.get(start))
                        .copied()
                })
                .map(|(first, _)| first),
            Point::End { end } => places
                .control_value(end)
                .or_else(|| places.runs.get(end).or(places.paragraphs.get(end)).copied())
                .map(|(first, len)| first + len),
        };
        found.ok_or("needs a position in editable content. Place the caret or both ends of the selection inside paragraphs")
    }

    fn selected_ranges(
        &self,
        from: &Point,
        to: &Point,
        paragraphs: &[NodeId],
        command: &'static str,
    ) -> Result<Vec<ParagraphRange>, SessionError> {
        let unsupported = |reason| SessionError::Unsupported { command, reason };
        for point in [from, to] {
            let loc = self.document.locate(*point)?;
            self.document
                .check_end(loc, self.document.paragraph_at(loc)?)?;
        }
        let from = self.position(from).map_err(unsupported)?;
        let to = self.position(to).map_err(unsupported)?;
        self.paragraph_stretches(from, to, paragraphs)
            .ok_or_else(|| unsupported("the selection is outside its paragraph"))
    }

    /// The part of each listed paragraph that lies between two positions.
    /// The paragraphs are in the order they are shown, which storage order
    /// does not always follow. None if a position is outside its paragraph.
    fn paragraph_stretches(
        &self,
        from: usize,
        to: usize,
        paragraphs: &[NodeId],
    ) -> Option<Vec<ParagraphRange>> {
        let mut ranges = Vec::new();
        for (i, paragraph) in paragraphs.iter().enumerate() {
            let Some(&(at, len)) = self.places.paragraphs.get(paragraph) else {
                continue;
            };
            let start = if i == 0 { from } else { at };
            let end = if i + 1 == paragraphs.len() {
                to
            } else {
                at + len
            };
            if start > end || start < at || end > at + len {
                return None;
            }
            if start < end {
                ranges.push((*paragraph, start..end));
            }
        }
        Some(ranges)
    }

    /// Whether a command gives any selected run another value than it has;
    /// `changes` says so for one run. A run with a tracked formatting change
    /// changes whole or not at all: part of it cannot carry the change.
    fn changes_runs(
        &self,
        selection: &[ParagraphRange],
        changes: impl Fn(NodeId) -> bool,
    ) -> Result<bool, SessionError> {
        let mut any = false;
        for (paragraph, range) in selection {
            for run in self.document.descendants(*paragraph) {
                let NodeKind::Run(info) = &self.document.n(run).kind else {
                    continue;
                };
                let Some(&(at, len)) = self.places.runs.get(&run) else {
                    continue;
                };
                let part = at.max(range.start)..(at + len).min(range.end);
                if part.is_empty() || !changes(run) {
                    continue;
                }
                if info.format_revision && (part.start != at || part.len() != len) {
                    let reason = "the range starts or ends inside text with a tracked formatting change; select all of it or none of it";
                    return Err(crate::EditError::Refused { node: run, reason }.into());
                }
                any = true;
            }
        }
        Ok(any)
    }

    /// Runs inside preserved XML have no editable span of their own.
    fn protected_value_runs(&self, owner: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        self.document.descendant_ids(owner).filter(|&id| {
            let node = self.document.n(id);
            matches!(node.kind, NodeKind::Run(_))
                && !self.places.runs.contains_key(&id)
                && node.children.iter().any(|&child| {
                    matches!(&self.document.n(child).kind, NodeKind::Text { text } if !text.is_empty())
                })
        })
    }

    fn in_plain_block(&self, paragraph: NodeId) -> bool {
        self.document
            .ancestor(paragraph, |kind| kind.plain_text_multiline().is_some())
            .is_some()
    }

    fn plain_inline_spans(
        &self,
        paragraph: NodeId,
    ) -> impl Iterator<Item = (NodeId, usize, usize)> + '_ {
        self.document
            .n(paragraph)
            .children
            .iter()
            .filter_map(|&id| {
                self.document.n(id).kind.plain_text_multiline()?;
                let &(open, size) = self.places.controls.get(&id)?;
                Some((id, open, open + size))
            })
    }

    /// Character formatting in a plain-text control belongs to its opening
    /// edge (or paragraph mark). Text inserted concurrently reads that same property.
    /// The resulting ranges cover the runs the edit will change, including a saved formatting revision.
    fn formatting_targets(
        &self,
        ranges: &mut [ParagraphRange],
    ) -> (Vec<std::ops::Range<usize>>, Vec<(NodeId, usize)>) {
        let mut ordinary = Vec::new();
        let mut marks = Vec::new();
        for (paragraph, range) in ranges {
            if self.in_plain_block(*paragraph) {
                let (first, len) = self.places.paragraphs[paragraph];
                if let Some(mark) = first.checked_sub(1) {
                    marks.push((*paragraph, mark));
                    *range = first..first + len;
                }
                continue;
            }
            let mut start = range.start;
            for (id, open, after) in self.plain_inline_spans(*paragraph) {
                let (at, end) = (open + 1, after - 1);
                if at == end || at >= range.end || end <= start {
                    continue;
                }
                if start < at {
                    ordinary.push(start..at);
                }
                marks.push((id, open));
                range.start = range.start.min(at);
                range.end = range.end.max(end);
                start = end.min(range.end);
            }
            if start < range.end {
                ordinary.push(start..range.end);
            }
        }
        (ordinary, marks)
    }

    /// The units of a range that show hidden text.
    fn hidden(&self, range: std::ops::Range<usize>) -> HashSet<usize> {
        let mut hidden = HashSet::new();
        let Places {
            runs,
            deleted,
            items,
            ..
        } = &self.places;
        // A run kept whole, such as a field's instruction, is an item.
        for (&id, &(first, len)) in runs.iter().chain(deleted).chain(items) {
            let units = first.max(range.start)..(first + len).min(range.end);
            if !units.is_empty()
                && matches!(self.document.n(id).kind, NodeKind::Run(_))
                && self.document.effective_run_props(id).hidden == Some(true)
            {
                hidden.extend(units);
            }
        }
        hidden
    }

    fn control_at(&self, at: usize) -> Option<NodeId> {
        self.places
            .controls
            .iter()
            .find_map(|(&id, &(open, len))| (open < at && at < open + len).then_some(id))
    }

    /// Empty runs and range markers supply formatting and anchors, but give
    /// an inline control no value to select separately from the control itself.
    fn empty_inline_control(&self, id: NodeId) -> bool {
        let doc = &self.document;
        let Some(node) = doc.node(id) else {
            return false;
        };
        node.support == Support::Editable
            && matches!(node.kind, NodeKind::ContentControl { .. })
            && doc.paragraph_of(id).is_some()
            && (node.kind.showing_placeholder()
                || doc.descendant_ids(id).all(|id| draws_nothing(doc, id)))
    }

    /// The control value or sequence of block paragraphs replaced by a text fill.
    fn content_span(&self, control: NodeId) -> Option<(usize, usize)> {
        if let Some(span) = self.places.control_value(&control) {
            return Some(span);
        }
        let mut paragraphs = self
            .document
            .descendant_ids(control)
            .filter_map(|id| self.places.paragraphs.get(&id));
        let &(first, len) = paragraphs.next()?;
        let &(last, last_len) = paragraphs.last().unwrap_or(&(first, len));
        Some((first, last + last_len - first))
    }

    /// A position in the flow as a visible caret. Boundary facts that the
    /// resolver ignores still occupy raw positions; fall back to the
    /// containing paragraph when there is no displayed leaf at that unit.
    pub fn point_at(&self, at: usize) -> Option<(NodeId, Point)> {
        let (&paragraph, &(first, len)) = self
            .places
            .paragraphs
            .iter()
            .filter(|(_, (first, len))| *first <= at && at <= *first + *len)
            .max_by_key(|(id, (first, _))| (*first, **id))
            .or_else(|| {
                self.places
                    .paragraphs
                    .iter()
                    .filter(|(_, (first, _))| at < *first)
                    .min_by_key(|(id, (first, _))| (*first, **id))
            })?;
        if let Some((_, point)) = self
            .places
            .controls
            .iter()
            .filter_map(|(&id, &(open, len))| {
                let edge = if at == open {
                    Point::Before { before: id }
                } else if at == open + 1 {
                    Point::Start { start: id }
                } else if at == open + len - 1 {
                    Point::End { end: id }
                } else if at == open + len {
                    Point::After { after: id }
                } else {
                    return None;
                };
                Some((id, edge))
            })
            .min_by_key(|(id, _)| *id)
        {
            return Some((paragraph, point));
        }
        if let Some((&node, &(start, _))) = self
            .places
            .texts
            .iter()
            .filter(|(_, (start, count))| {
                *start >= first && *start <= first + len && *start <= at && at <= *start + *count
            })
            .max_by_key(|(id, (start, _))| (*start, **id))
        {
            return Some((
                paragraph,
                Point::Text {
                    node,
                    offset: at - start,
                },
            ));
        }
        if let Some((&node, &(start, _))) = self
            .places
            .items
            .iter()
            .filter(|(_, (start, count))| {
                *start >= first && *start < first + len && *start <= at && at <= *start + *count
            })
            .max_by_key(|(id, (start, _))| (*start, **id))
        {
            return Some((
                paragraph,
                if at < start + self.places.items[&node].1 {
                    Point::Before { before: node }
                } else {
                    Point::After { after: node }
                },
            ));
        }
        if first < at && at < first + len {
            // Between the hidden edges of a removed control.
            return self.point_at(at - 1);
        }
        Some((
            paragraph,
            if at <= first {
                Point::Start { start: paragraph }
            } else {
                Point::End { end: paragraph }
            },
        ))
    }
}

/// The document a flow reads as: a copy of `base`, with each paragraph that
/// reads otherwise than the file has it built anew.
pub fn rebuild(
    base: &Document,
    store: &State,
    previous: Option<&Arc<View>>,
) -> Result<Arc<View>, SessionError> {
    if let Some(previous) = previous {
        if let Some(view) = incremental::update(base, store, previous)? {
            return Ok(view);
        }
    }
    Ok(Arc::new(build(base, store)?))
}

fn apply_document_facts(document: &mut Document, store: &State) -> Result<(), SessionError> {
    for (key, fact) in store.facts() {
        if let Some(media) = key.strip_prefix(MEDIA) {
            let name = document.add_media(&fact.bytes).map_err(unbuilt)?;
            if name != media {
                return Err(corrupt("media content does not match its name".into()));
            }
        } else if key == UPDATE_FIELDS {
            document.settings.update_fields = serde_json::from_slice(&fact.bytes)
                .map_err(|_| corrupt("invalid field setting".into()))?;
        }
    }
    apply_node_facts(document, store, None)
}

/// A removed inline control people type in is never placed. Any other
/// removed control gives its place to its content, in the full build and in
/// the rebuild of one strand, which restores source nodes inside it.
///
/// A control goes before those inside it, as their ids do. The content then
/// takes the namespaces of both in the order one rebuilt paragraph does.
fn unwrap_controls(document: &mut Document, removed: &BTreeSet<NodeId>) {
    for &id in removed {
        if document.node(id).is_some_and(|n| n.parent.is_some()) {
            document.unwrap(id);
        }
    }
}

/// States what facts say of source nodes: of all of them, or of `only`.
fn apply_node_facts(
    document: &mut Document,
    store: &State,
    only: Option<&HashSet<NodeId>>,
) -> Result<(), SessionError> {
    let wanted = |id: NodeId| only.is_none_or(|only| only.contains(&id));
    for (key, fact) in store.facts() {
        if let Some(source) = key.strip_prefix(CONTROL) {
            let value = serde_json::from_slice(&fact.bytes)
                .map_err(|_| corrupt("invalid control value".into()))?;
            let control = node(source)?;
            // A fill of a removed control stays stored and shows again when
            // the removal is undone.
            if wanted(control) {
                document.compose_control(control, &value).map_err(unbuilt)?;
            }
        } else if let Some(source) = key.strip_prefix(FIELD) {
            let values: Vec<(NodeId, String)> = serde_json::from_slice(&fact.bytes)
                .map_err(|_| corrupt("invalid field result".into()))?;
            let _ = node(source)?;
            for (id, text) in values.into_iter().filter(|(id, _)| wanted(*id)) {
                document.compose_text(id, &text).map_err(unbuilt)?;
            }
        }
    }
    Ok(())
}

/// Applies what a paragraph's mark states about it, then writes its inline
/// content. The full build and the rebuild of one strand share this.
fn write_paragraph(
    inlines: &mut inlines::InlineWriter,
    target: &mut inlines::Target,
    list_numbers: &HashMap<String, String>,
    node: NodeId,
    located: &Located,
    mark: Option<&Unit>,
    next: Option<&Paragraph>,
) -> Result<(), SessionError> {
    let document = &mut *target.document;
    if let Some(mark) = mark {
        if let Some(style) = mark.one(STYLE) {
            let properties = document.styled(node, style).map_err(unbuilt)?;
            document
                .compose_paragraph_properties(node, &properties)
                .map_err(unbuilt)?;
        }
        if let Some(numbering) = mark.one(NUMBERING) {
            let state = list_state(numbering)?;
            let number = match state {
                None => None,
                Some(state) => Some(NumRef {
                    num_id: match state.basis {
                        ListBasis::Source(n) => n,
                        ListBasis::Created { identity, .. } => list_numbers
                            .get(&identity)
                            .ok_or_else(|| unbuilt("a list was not defined"))?
                            .clone(),
                    },
                    level: state.level,
                }),
            };
            let properties = document.numbered(node, number.as_ref()).map_err(unbuilt)?;
            document
                .compose_paragraph_properties(node, &properties)
                .map_err(unbuilt)?;
        }
    }
    target
        .places
        .paragraphs
        .insert(node, (located.first, located.paragraph.text.len()));
    inlines.write(target, node, located)?;
    target
        .document
        .settle_control_properties(
            inlines.base(),
            node,
            located.plain,
            located.in_removed,
            &located.inline_controls,
        )
        .map_err(unbuilt)?;
    // A placeholder takes no units: its nodes are where its paragraph's
    // text starts, so a caret beside one is in that paragraph.
    if located.paragraph.text.is_empty() {
        for id in target.document.descendants(node) {
            if target.document.n(id).support.is_placeholder_content() {
                target.places.items.insert(id, (located.first, 0));
            }
        }
    }
    // A stored mark starts the next paragraph. Word writes that revision
    // on the end mark of the preceding paragraph in the same region.
    if let Some(next) = next.filter(|p| p.revision.is_some() || p.deletion.is_some()) {
        target
            .document
            .revision_mark(node, next.revision.as_ref(), next.deletion.as_ref())
            .map_err(unbuilt)?;
    }
    Ok(())
}

/// What a created cell's first paragraph takes from the cell it copies,
/// if a fact states it.
fn stated_cell_basis(store: &State, key: &str) -> Result<Option<tables::CellBasis>, SessionError> {
    (store.facts().get(&format!("{CELL_BASIS}{key}")))
        .map(|fact| serde_json::from_slice(&fact.bytes))
        .transpose()
        .map_err(|_| corrupt("invalid cell basis".into()))
}

/// Gives a created cell's first paragraph the properties and the list its
/// basis states. The full build and the rebuild of one strand share this.
fn write_cell_basis(
    document: &mut Document,
    node: NodeId,
    basis: &tables::CellBasis,
    list_numbers: &HashMap<String, String>,
) -> Result<(), SessionError> {
    document
        .compose_paragraph_properties(node, &basis.properties)
        .map_err(unbuilt)?;
    if let Some(state) = &basis.numbering {
        let number = NumRef {
            num_id: match &state.basis {
                ListBasis::Source(n) => n.clone(),
                ListBasis::Created { identity, .. } => list_numbers[identity].clone(),
            },
            level: state.level,
        };
        let props = document.numbered(node, Some(&number)).map_err(unbuilt)?;
        document
            .compose_paragraph_properties(node, &props)
            .map_err(unbuilt)?;
    }
    Ok(())
}

fn defined_lists(
    units: &Reading,
    located: &[Located],
) -> Result<BTreeMap<String, ListKind>, SessionError> {
    let mut definitions = BTreeMap::new();
    for p in located {
        if let Some(value) = p
            .first
            .checked_sub(1)
            .and_then(|i| units.get(i))
            .and_then(|u| u.one(NUMBERING))
        {
            if let Some(ListState {
                basis: ListBasis::Created { identity, kind },
                ..
            }) = list_state(value)?
            {
                definitions.insert(identity, kind);
            }
        }
    }
    Ok(definitions)
}

pub fn build(base: &Document, store: &State) -> Result<View, SessionError> {
    let mut shape = tables::Shape::build(base, store)?;
    let removed = shape.settle(base, store)?;
    let mut document = shape.document.take().unwrap_or_else(|| base.clone());
    let shape = Arc::new(shape);
    let hydrated = PositionState::new(store.clone(), shape.clone());
    let store = &hydrated;
    let mut regions = regions(base);
    regions.retain(|r| {
        let hidden = crate::state::Layout::hides(&*shape, &r.name.to_string());
        !hidden && tables::attached(&document, r.parent)
    });
    for (p, _) in shape.cells.values() {
        regions.push(Region {
            parent: document.node(*p).unwrap().parent.unwrap(),
            blocks: vec![*p],
            name: *p,
        });
    }
    let cell_scopes: HashMap<_, _> = shape
        .cells
        .iter()
        .map(|(key, (p, _))| (*p, key.clone()))
        .collect();
    let scopes: HashMap<_, _> = regions
        .iter()
        .map(|r| {
            (
                cell_scopes
                    .get(&r.name)
                    .cloned()
                    .unwrap_or_else(|| r.name.to_string()),
                r,
            )
        })
        .collect();
    let seeded: HashMap<_, _> = body(base)?.into_iter().collect();
    let units = store.reading()?;
    let formats = removed_formats(base, store.strands().iter(), &removed)?;
    // A preserved-only document has no editable region. Do not invent a
    // paragraph for it; facts (such as control fills) still apply below.
    let located = if units.is_empty() && regions.is_empty() {
        Vec::new()
    } else {
        group(base, &formats, &units, &store.places(base), &removed)?
    };
    // A source run stays a node only where its own strand holds the text, so
    // that one strand can be rebuilt without reading the others.
    let mut owners = Vec::new();
    let mut at = 0;
    for strand in store.strands().iter().filter(|s| store.visible(s)) {
        let paragraph = strand.key.parse::<NodeId>().ok();
        owners.push((at, paragraph.filter(|id| seeded.contains_key(id))));
        at += store.strand_len(strand);
    }
    let mut inlines = inlines::InlineWriter::new(base, &seeded, &located, owners);
    apply_document_facts(&mut document, store)?;
    let mut definitions = defined_lists(&units, &located)?;
    let mut cell_basis = HashMap::new();
    for key in shape.cells.keys() {
        if let Some(basis) = stated_cell_basis(store, key)? {
            if let Some(ListState {
                basis: ListBasis::Created { identity, kind },
                ..
            }) = &basis.numbering
            {
                definitions.insert(identity.clone(), *kind);
            }
            cell_basis.insert(key.clone(), basis);
        }
    }
    let mut lists = HashMap::new();
    let mut list_numbers = HashMap::new();
    for (identity, kind) in definitions {
        let number = document.new_list(kind).map_err(unbuilt)?;
        lists.insert(
            number.clone(),
            ListBasis::Created {
                identity: identity.clone(),
                kind,
            },
        );
        list_numbers.insert(identity, number);
    }
    // The regions are already where they will be shown, so the order of
    // their first paragraphs is the order of everything placed in them.
    let shown = |document: &Document| -> Vec<Option<usize>> {
        let rank: HashMap<NodeId, usize> = document
            .stories
            .iter()
            .flat_map(|story| document.descendants(story.root))
            .enumerate()
            .map(|(rank, id)| (id, rank))
            .collect();
        located
            .iter()
            .map(|p| rank.get(&scopes.get(&p.scope)?.blocks[0]).copied())
            .collect()
    };
    let comments = annotations::Comments::build(&mut document, store, &located, &shown)?;
    let mut places = Places::default();
    let mut orders: BTreeMap<String, Vec<NodeId>> = BTreeMap::new();
    let mut blocks = Vec::with_capacity(located.len());
    for (index, p) in located.iter().enumerate() {
        let paragraph = &p.paragraph;
        let Some(region) = scopes.get(&p.scope) else {
            continue;
        }; // A deliberately removed container retains its facts.
        let like = paragraph.mark.like();
        // A copied cell can inherit a paragraph that was read-only in the file.
        if like.is_some_and(|id| {
            !matches!(base.node(id).map(|n| &n.kind), Some(NodeKind::Paragraph(_)))
        }) {
            return Err(unbuilt(format!("{like:?} is not a paragraph of the file")));
        }
        let node = match &paragraph.mark {
            Mark::Base(id) => *id,
            Mark::Cell { key, .. } => shape.cells[key].0,
            Mark::Made { .. } | Mark::Lost => {
                (document.loose_paragraph(region.parent, like)).map_err(unbuilt)?
            }
        };
        orders.entry(p.scope.clone()).or_default().push(node);
        blocks.push((index, node));
    }
    // Substitute each region in its source container, keeping intervening
    // tables and unknown blocks exactly where they were.
    let parents: BTreeMap<_, Vec<_>> = regions.iter().fold(BTreeMap::new(), |mut all, r| {
        all.entry(r.parent).or_default().push(r);
        all
    });
    for (parent, regions) in parents {
        let starts: HashMap<_, _> = regions.iter().map(|r| (r.blocks[0], r.name)).collect();
        let members: HashSet<_> = regions
            .iter()
            .flat_map(|r| r.blocks.iter().copied())
            .collect();
        let mut children = Vec::new();
        for &id in &document.n(parent).children {
            if let Some(name) = starts.get(&id) {
                let key = cell_scopes
                    .get(name)
                    .cloned()
                    .unwrap_or_else(|| name.to_string());
                children.extend(orders.remove(&key).unwrap_or_default());
            } else if !members.contains(&id) {
                children.push(id);
            }
        }
        document.arrange(parent, &children).map_err(unbuilt)?;
    }
    // Styles, revisions and other inline markup inherit the bindings of
    // the paragraph in its final container.
    for (index, node) in blocks {
        let p = &located[index];
        if let Mark::Cell { key, .. } = &p.paragraph.mark {
            if let Some(basis) = cell_basis.get(key) {
                write_cell_basis(&mut document, node, basis, &list_numbers)?;
            }
        }
        let mark = (p.paragraph.mark != Mark::Lost).then(|| &units[p.first - 1]);
        write_paragraph(
            &mut inlines,
            &mut inlines::Target {
                document: &mut document,
                places: &mut places,
                comments: &comments,
            },
            &list_numbers,
            node,
            p,
            mark,
            located
                .get(index + 1)
                .filter(|next| next.continues)
                .map(|next| &next.paragraph),
        )?;
    }
    unwrap_controls(&mut document, &removed);
    Ok(View {
        formats,
        document,
        places,
        lists,
        comments,
        resolutions: shape.ignored.clone(),
        state: hydrated,
        changes: None,
    })
}

#[derive(Debug, thiserror::Error)]
pub enum SessionError {
    #[error(transparent)]
    Open(#[from] crate::OpenError),
    #[error(transparent)]
    Edit(#[from] crate::EditError),
    #[error(transparent)]
    Export(#[from] crate::ExportError),
    #[error(transparent)]
    Flow(#[from] crate::flow::FlowError),
    #[error("{command} {reason}")]
    Unsupported {
        command: &'static str,
        reason: &'static str,
    },
    #[error("flow {flow}: {reason}")]
    Corrupt { flow: String, reason: String },
    #[error("flow {flow}: its paragraphs could not be built: {reason}")]
    Unbuilt { flow: String, reason: String },
}

#[derive(Clone, Copy)]
enum InsertionBasis {
    Unit(usize),
    Source { node: NodeId, leaf: Option<NodeId> },
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum LineFeed {
    Paragraph,
    Break,
}

struct Working {
    previous: Option<Arc<View>>,
    base: Arc<Document>,
    positions: PositionState,
    view: Option<Arc<View>>,
    /// How many views this batch has built after the caller's.
    rebuilds: usize,
}

/// A validated batch. The store adapter commits these exact positioned
/// writes; it does not run the commands or infer changes from the tree.
pub struct Prepared {
    pub state: State,
    pub view: Arc<View>,
}

pub fn prepare(
    base: Arc<Document>,
    state: State,
    view: Option<Arc<View>>,
    commands: &[Command],
    media: &[&[u8]],
) -> Result<Prepared, SessionError> {
    let mut view = match view {
        Some(view) => view,
        None => Arc::new(build(&base, &state)?),
    };
    let mut positions = PositionState::new(state, view.shape().clone());
    for bytes in media {
        let name = add_media(&base, &mut positions.state, bytes)?;
        if !commands.iter().any(
            |command| matches!(command, Command::InsertPicture { media, .. } if media == &name),
        ) {
            return Err(SessionError::Unsupported {
                command: "supply media",
                reason: "the batch has no picture insertion naming this media",
            });
        }
        // Commands name nodes in the caller's current view. Add media to
        // that address space privately; rebuilding here would renumber it.
        Arc::make_mut(&mut view).document.add_media(bytes)?;
    }
    let mut work = Working {
        previous: None,
        base,
        positions,
        view: Some(view),
        rebuilds: 0,
    };
    for command in commands {
        work.write(command)?;
    }
    work.built()?;
    let mut view = work.view.expect("built");
    // A view's changes are relative to the view it was built from. After a
    // second build that is no longer the view the caller drew.
    if work.rebuilds > 1 && view.changes.is_some() {
        Arc::make_mut(&mut view).changes = None;
    }
    Ok(Prepared {
        state: work.positions.state.into_stored(),
        view,
    })
}

/// Serialize from the base and final facts so all sessions use the same
/// materialization regardless of which paragraphs their views have cached.
pub fn export(base: &Document, state: &State) -> Result<Vec<u8>, SessionError> {
    Ok(build(base, state)?.document.export()?)
}

/// Headless editing through the same command preparation and builder as
/// collaboration. Its state and undo history have no Yrs dependency.
pub struct Editor {
    base: Arc<Document>,
    state: State,
    view: std::sync::OnceLock<Arc<View>>,
    past: Vec<StateUndo>,
    future: Vec<StateUndo>,
}

impl Editor {
    pub fn open(bytes: &[u8]) -> Result<Self, SessionError> {
        let base = Arc::new(Document::open(bytes)?);
        let state = seed(0, &base)?;
        Ok(Self {
            base,
            state,
            view: Default::default(),
            past: Vec::new(),
            future: Vec::new(),
        })
    }
    /// Validates image bytes and names them without changing editing state.
    pub fn media_name(&self, bytes: &[u8]) -> Result<String, SessionError> {
        Ok(self.base.media_name(bytes)?)
    }
    pub fn view(&self) -> Result<&Document, SessionError> {
        let view = match self.view.get() {
            Some(view) => view,
            None => {
                let view = Arc::new(build(&self.base, &self.state)?);
                self.view.get_or_init(|| view)
            }
        };
        Ok(&view.document)
    }
    pub fn export(&self) -> Result<Vec<u8>, SessionError> {
        export(&self.base, &self.state)
    }
    pub fn apply(&mut self, command: &Command) -> Result<(), SessionError> {
        self.apply_all(std::slice::from_ref(command))
    }
    pub fn apply_all(&mut self, commands: &[Command]) -> Result<(), SessionError> {
        self.apply_all_with_media(commands, &[])
    }
    /// Commits image bytes only if the entire command batch succeeds.
    pub fn apply_all_with_media(
        &mut self,
        commands: &[Command],
        media: &[&[u8]],
    ) -> Result<(), SessionError> {
        let mut prepared = prepare(
            self.base.clone(),
            self.state.clone(),
            self.view.get().cloned(),
            commands,
            media,
        )?;
        let writes = prepared.state.take_writes();
        if !writes.is_empty() {
            self.past
                .push(StateUndo::between(&self.state, &prepared.state, &writes));
            self.state = prepared.state;
            self.future.clear();
        }
        self.view = prepared.view.into();
        Ok(())
    }
    pub fn undo(&mut self) -> bool {
        let Some(mut previous) = self.past.pop() else {
            return false;
        };
        self.view.take();
        previous.swap(&mut self.state);
        self.future.push(previous);
        true
    }
    pub fn redo(&mut self) -> bool {
        let Some(mut next) = self.future.pop() else {
            return false;
        };
        self.view.take();
        next.swap(&mut self.state);
        self.past.push(next);
        true
    }
}

/// Empty runs and range markers supply formatting and anchors, but nothing a
/// reader sees.
fn draws_nothing(doc: &Document, id: NodeId) -> bool {
    match &doc.n(id).kind {
        NodeKind::Run(_) => doc.descendant_ids(id).all(|id| draws_nothing(doc, id)),
        NodeKind::Marker { .. } => true,
        NodeKind::Text { text } => text.is_empty(),
        _ => false,
    }
}

fn value(set: Option<bool>) -> Option<&'static str> {
    set.map(|on| if on { "1" } else { "0" })
}

/// A marker such as a bookmark, a permission range or a proofing mark is not
/// part of the contents of a control.
fn is_content(kind: &NodeKind) -> bool {
    !matches!(kind, NodeKind::Marker { .. })
}

fn is_one_time(doc: &Document, id: NodeId) -> bool {
    matches!(
        doc.node(id).map(|n| &n.kind),
        Some(NodeKind::ContentControl {
            temporary: true,
            ..
        })
    )
}

/// The control an edit of `node` changes, if it is a one-time one: `node`
/// itself or the nearest around it. As in Word, an edit in a control inside
/// another does not change the outer one.
fn one_time_around(doc: &Document, node: NodeId) -> Option<NodeId> {
    doc.node(node)?;
    doc.ancestor(node, |k| matches!(k, NodeKind::ContentControl { .. }))
        .filter(|&id| is_one_time(doc, id))
}

impl Working {
    /// The one-time controls whose contents change when `range` is deleted,
    /// with the inline controls in `removed`, and something is put at `insert`.
    fn one_time_at(
        &mut self,
        units: &Reading,
        range: std::ops::Range<usize>,
        tracked: bool,
        insert: Option<usize>,
        removed: &[NodeId],
    ) -> Result<HashSet<NodeId>, SessionError> {
        // One that is not shown is not around its former content. A record for
        // it would only make every later keystroke rebuild the whole document.
        self.built()?;
        let view = self.view.as_ref().unwrap();
        let inserted = insert.map(|at| view.control_at(at));
        let mut around: HashSet<_> = inserted.into_iter().collect();
        for unit in units.range(range.clone()) {
            if self.unit_is_content(unit, removed)? && !(tracked && self.outlasts_tracking(unit)?) {
                let owner = unit.one(CONTROL_OWNER).map(node).transpose()?;
                around.insert(owner.filter(|id| view.places.controls.contains_key(id)));
            }
        }
        // What is in no inline control is in the paragraph's.
        let paragraph = view.point_at(range.start).map(|(id, _)| id);
        Ok((around.into_iter())
            .filter_map(|inline| one_time_around(&view.document, inline.or(paragraph)?))
            .collect())
    }

    fn remove_controls(
        &mut self,
        ids: impl IntoIterator<Item = NodeId>,
    ) -> Result<(), SessionError> {
        ids.into_iter().try_for_each(|id| self.remove_control(id))
    }

    fn remove_control(&mut self, id: NodeId) -> Result<(), SessionError> {
        // One command can change a control in many places, such as its fields.
        if control_removed(&self.positions.state, id) {
            return Ok(());
        }
        self.record_removal(id)
    }

    fn record_removal(&mut self, id: NodeId) -> Result<(), SessionError> {
        let (client, clock) = self.positions.next_identity();
        self.positions.state.set_fact(
            format!("{REMOVED_CONTROL}{id}/{client}.{clock}"),
            vec![1],
            false,
        )?;
        Ok(())
    }

    /// Records the removal of the controls whose edges an edit of `range` joins
    /// paragraphs across.
    ///
    /// The text can join only while the control is removed. So the control does
    /// not come back around text without a paragraph of its own when someone
    /// undoes their edit in it.
    fn cross_edges(
        &mut self,
        units: &Reading,
        range: std::ops::Range<usize>,
        tracked: bool,
    ) -> Result<(), SessionError> {
        if !units.range(range.clone()).any(is_mark) {
            return Ok(());
        }
        self.built()?;
        let places = self.positions.places(&self.base);
        let mut crossed = BTreeSet::new();
        for region in places.chunk_by(|a, b| a.scope == b.scope) {
            let first = region[0].start;
            if range.contains(&first)
                && is_mark(&units[first])
                && !(tracked && self.outlasts_tracking(&units[first])?)
            {
                crossed.extend(self.positions.shape.crossed(&region[0].scope));
            }
        }
        crossed
            .into_iter()
            .try_for_each(|id| self.record_removal(id))
    }

    /// The units before and after a position, past what removed controls left.
    fn shown_beside(
        &mut self,
        units: &Reading,
        at: usize,
    ) -> Result<[Option<usize>; 2], SessionError> {
        self.built()?;
        let document = &self.view.as_ref().expect("just built").document;
        let (mut before, mut after) = (at, at);
        while before > 0 && is_gone(&self.base, document, &units[before - 1])? {
            before -= 1;
        }
        while after < units.len() && is_gone(&self.base, document, &units[after])? {
            after += 1;
        }
        Ok([before.checked_sub(1), Some(after)])
    }

    /// What is shown beside a position, in the order new content takes after
    /// it: what the command names, what is before it, and what is after it.
    fn beside(
        &mut self,
        units: &Reading,
        named: Option<usize>,
        at: usize,
    ) -> Result<Vec<(usize, Inline)>, SessionError> {
        let [before, after] = self.shown_beside(units, at)?;
        [named, before, after]
            .into_iter()
            .flatten()
            .filter_map(|i| {
                let inline = inline_of(units.get(i)?).transpose()?;
                Some(inline.map(|inline| (i, inline)))
            })
            .collect()
    }

    /// Writes a form's value as text in its place. The form around it, if
    /// any, keeps its own contents, as when any control inside it is edited.
    fn fill_form(&mut self, control: NodeId, fill: &Fill) -> Result<(), SessionError> {
        let view = self.built()?;
        let value = view.document.prepare_control_fill(control, fill.clone())?;
        let placeholder = view.document.n(control).kind.showing_placeholder();
        let basis = Some(view.document.control_run_source(control, placeholder));
        // After the form's own unit, so a comment that holds one holds both.
        let inline = view.places.items.get(&control).copied();
        self.remove_control(control)?;
        let mut at = match (inline, form_paragraph(&self.base, control)) {
            (None, Some(name)) => {
                self.previous = self.view.take();
                self.built()?;
                self.positions.position(&name.to_string(), 1)?
            }
            (Some((at, len)), _) => at + len,
            _ => return Err(unbuilt("the control has no place in the text")),
        };
        let basis_name = basis.map(|id| id.to_string());
        for (i, line) in value.text().split('\n').enumerate() {
            if i > 0 {
                self.write_object(at, NewInline::Break, basis, &Format::default(), None)?;
                at += 1;
            }
            if !line.is_empty() {
                let (client, clock) = self.positions.next_identity();
                let born = format!("{client}.{clock}");
                self.positions.insert(
                    at,
                    line,
                    &[
                        (BASIS, basis_name.as_deref()),
                        (LINK, None),
                        (BIRTH, Some(&born)),
                        (BOLD, None),
                        (ITALIC, None),
                        (UNDERLINE, None),
                        (HIDDEN, None),
                        (INSERTION, None),
                    ],
                )?;
                at += line.chars().count();
            }
        }
        // Left in the text, it would draw nothing but still be in the way of edits.
        if let Some((at, len)) = inline {
            self.positions.delete(at, len)?;
        }
        Ok(())
    }

    fn remove_node(&mut self, node: NodeId) -> Result<(), SessionError> {
        let view = self.built()?;
        if let Some(&(at, len)) = view.places.controls.get(&node) {
            return self.replace(
                "remove_node",
                at..at + len,
                "",
                LineFeed::Paragraph,
                None,
                None,
            );
        }
        let in_flow = view.places.items.contains_key(&node) || view.places.runs.contains_key(&node);
        // A marker inside a field stands for the whole field.
        let nodes = match in_flow {
            true => view.document.removal_nodes(node)?,
            false => vec![node],
        };
        let one_time: HashSet<_> = (nodes.iter())
            .filter_map(|&id| view.document.node(id))
            .filter(|n| is_content(&n.kind))
            .filter_map(|n| one_time_around(&view.document, n.parent?))
            .collect();
        if !in_flow {
            let view = self.view.as_ref().unwrap();
            view.shape().write(
                &self.base,
                &view.document,
                &mut self.positions.state,
                &Command::RemoveNode { node },
                &view.lists,
            )?;
        } else {
            let mut spans = Vec::new();
            for id in nodes {
                let Some((at, len)) = view.places.span(&id) else {
                    return Err(SessionError::Unsupported {
                        command: "remove_node",
                        reason: "names a block whose removal is not on this path yet",
                    });
                };
                spans.push((at, len));
            }
            spans.sort_unstable();
            spans.dedup();
            for (at, len) in spans.into_iter().rev() {
                self.positions.delete(at, len)?;
            }
        }
        self.remove_controls(one_time)
    }

    fn built(&mut self) -> Result<&View, SessionError> {
        if self.view.is_none() {
            let view = rebuild(&self.base, &self.positions, self.previous.as_ref())?;
            self.positions.reshape(view.shape());
            self.view = Some(view);
            self.previous = None;
            self.rebuilds += 1;
        }
        Ok(self.view.as_ref().expect("just built"))
    }

    fn position(&mut self, point: &Point) -> Result<usize, &'static str> {
        self.built()
            .map_err(|_| "names a view that cannot be built")?
            .position(point)
    }

    fn split_position(&mut self, at: &Point) -> Result<usize, SessionError> {
        let at = &self.outside_fields(at, true)?;
        let view = self.built()?;
        let document = &view.document;
        let loc = document.edge(document.locate(*at)?)?;
        let paragraph = document.paragraph_at(loc)?;
        document.check_source_mark(paragraph)?;
        let point = match document.split_edge(paragraph, loc) {
            crate::structure::Loc::Child(id, index) if id == paragraph && index == 0 => {
                Point::Start { start: id }
            }
            crate::structure::Loc::Child(id, index)
                if id == paragraph && index == document.n(id).children.len() =>
            {
                Point::End { end: id }
            }
            _ => *at,
        };
        view.position(&point)
            .map_err(|reason| SessionError::Unsupported {
                command: "split_paragraph",
                reason,
            })
    }

    /// The point outside every field, named as this view holds it. A field
    /// character in a run that holds more than field characters is part of
    /// an item that is its run.
    fn outside_fields(&mut self, point: &Point, forward: bool) -> Result<Point, SessionError> {
        let view = self.built()?;
        let document = &view.document;
        let outside = document.outside_fields(*point, forward)?;
        let (marker, first) = match outside {
            _ if outside == *point => return Ok(outside),
            Point::Before { before } => (before, true),
            Point::After { after } => (after, false),
            _ => return Ok(outside),
        };
        if view.places.items.contains_key(&marker) {
            return Ok(outside);
        }
        let run = document
            .n(marker)
            .parent
            .expect("a field character is in a run");
        let children = &document.n(run).children;
        let edge = if first {
            children.first()
        } else {
            children.last()
        };
        if edge != Some(&marker) {
            return Err(crate::EditError::Refused {
                node: run,
                reason: "inside a field result; the field regenerates it",
            }
            .into());
        }
        Ok(if first {
            Point::Before { before: run }
        } else {
            Point::After { after: run }
        })
    }

    /// The point's position and, when it names text or a run, the character
    /// supplying its insertion properties. At a run boundary the target
    /// still determines formatting; the preceding run does not take over.
    fn insertion(
        &mut self,
        point: &Point,
    ) -> Result<(usize, Option<InsertionBasis>), &'static str> {
        let at = self.position(point)?;
        let view = self
            .built()
            .map_err(|_| "names a view that cannot be built")?;
        let places = &view.places;
        let id = match point {
            Point::Text { node, .. } => node,
            Point::Before { before } => before,
            Point::After { after } => after,
            Point::Start { start } => start,
            Point::End { end } => end,
        };
        if matches!(point, Point::Before { .. } | Point::After { .. })
            && places.controls.contains_key(id)
        {
            return Ok((at, None));
        }
        if matches!(places.control_value(id), Some((_, 0))) {
            return Ok((
                at,
                Some(InsertionBasis::Source {
                    node: *id,
                    leaf: None,
                }),
            ));
        }
        let basis = places.control_value(id).or_else(|| places.span(id));
        let basis = match basis {
            Some((first, len)) if len > 0 => {
                Some(InsertionBasis::Unit(at.clamp(first, first + len - 1)))
            }
            Some(_) => {
                let leaf = matches!(point, Point::Text { .. }).then_some(*id);
                let node = (self.base.node(*id)).filter(|n| !n.support.is_placeholder_content());
                let run = node.and_then(|n| {
                    if matches!(n.kind, NodeKind::Run(_)) {
                        Some(n.id)
                    } else {
                        n.parent
                    }
                });
                run.map(|run| InsertionBasis::Source { node: run, leaf })
            }
            None => None,
        };
        Ok((at, basis))
    }

    /// Check the selection and return the controls whose two edges it crosses.
    fn check_replacement(
        &mut self,
        command: &'static str,
        units: &Reading,
        at: usize,
        len: usize,
        tracked: bool,
    ) -> Result<Vec<NodeId>, SessionError> {
        if at == 0 && matches!(units.first().map(mark_of), Some(Ok(Some(_)))) {
            let reason = "names a place before the first paragraph";
            return Err(SessionError::Unsupported { command, reason });
        }
        if units
            .range(at..at + len)
            .any(|u| matches!(&u.content, Content::Item { kind, .. } if kind == SCOPE))
        {
            return Err(SessionError::Unsupported {
                command,
                reason: "cannot replace across a table, block or story boundary",
            });
        }
        let mut opens = HashSet::new();
        let mut removed = Vec::new();
        let mut items = Vec::new();
        let range = at..at + len;
        let mut crosses_mark = false;
        for unit in units.range(range.clone()) {
            let inline = inline_of(unit)?;
            if let Some(Inline::ControlEdge { id, end }) = inline {
                if !self.built()?.places.controls.contains_key(&id) {
                    continue;
                }
                if !end {
                    opens.insert(id);
                } else if opens.contains(&id) {
                    if tracked && self.built()?.empty_inline_control(id) {
                        return Err(SessionError::Unsupported {
                            command,
                            reason: "cannot track deletion of an empty inline content control",
                        });
                    }
                    if !tracked {
                        removed.push(id);
                    }
                }
                continue;
            }
            if let Some(mark) = mark_of(unit)? {
                crosses_mark = true;
                if let Some(like) = mark.like() {
                    self.base.check_source_mark(like)?;
                }
            }
            if let Some(Inline::Source { node, .. }) = inline {
                self.built()?;
                let view = self.view.as_ref().expect("just built");
                if is_gone(&self.base, &view.document, unit)? {
                    continue;
                }
                let source = self.base.n(node);
                // Empty editable XML is carried whole for round-trip fidelity.
                // It contains no protected text to validate when replacing a range.
                if source.support == Support::Editable
                    && (matches!(&source.kind, NodeKind::Text { text } if text.is_empty())
                        || (matches!(source.kind, NodeKind::Run(_) | NodeKind::Hyperlink(_))
                            && source.children.is_empty()))
                {
                    continue;
                }
                // A preserved container is projected whole. Accepting a tracked
                // deletion over it would record a mark the writer cannot show.
                if tracked {
                    match &self.base.n(node).kind {
                        NodeKind::Tab
                        | NodeKind::Break { .. }
                        | NodeKind::Drawing(_)
                        | NodeKind::Marker { .. } => {}
                        kind if recorded_deletion(kind) => {}
                        _ => {
                            return Err(SessionError::Unsupported {
                                command,
                                reason: "cannot track deletion of a preserved source container",
                            })
                        }
                    }
                }
                items.push(node);
            }
        }
        if crosses_mark {
            // A flow mark starts the next paragraph. In Word it belongs to the
            // previous one. Check all affected paragraph ends in one pass.
            let view = self.built()?;
            for (&paragraph, &(first, length)) in &view.places.paragraphs {
                let end = first + length;
                if range.contains(&end)
                    && matches!(&units[end].content, Content::Item { kind, .. } if kind == MARK)
                {
                    view.document.check_source_mark(paragraph)?;
                }
            }
        }
        if !items.is_empty() {
            let document = &self.built()?.document;
            // Removing an intervening block also removes its paired bookmark
            // marker. The source entry can still occur in the selected flow.
            items.retain(|&id| {
                !matches!(
                    document.attached(id),
                    Err(crate::EditError::Detached { .. })
                )
            });
            document.check_range_items(&items)?;
        }
        Ok(removed)
    }

    /// Fills a control people type in as typing would: its content becomes
    /// `text`, in which a line feed is a line break, so a fill and typing
    /// at the same time are merged like any two edits of the same text.
    fn fill_typed(
        &mut self,
        command: &'static str,
        control: NodeId,
        text: &str,
    ) -> Result<(), SessionError> {
        let unsupported = |reason| SessionError::Unsupported { command, reason };
        let view = self.built()?;
        let Some((first, len)) = view.content_span(control) else {
            return Err(unsupported("the control holds no paragraph to fill"));
        };
        let basis = if len == 0 {
            (view.places.controls.contains_key(&control)
                || view.document.n(control).kind.showing_placeholder())
            .then_some(InsertionBasis::Source {
                node: control,
                leaf: None,
            })
        } else {
            Some(InsertionBasis::Unit(first))
        };
        self.replace(
            command,
            first..first + len,
            text,
            LineFeed::Break,
            basis,
            None,
        )
    }

    /// An empty run supplies its own formatting. A comment boundary in a
    /// control takes the control's formatting, including when no run remains.
    fn named_basis(
        &self,
        units: &Reading,
        at: usize,
        basis: Option<InsertionBasis>,
    ) -> Result<Option<InsertionBasis>, SessionError> {
        let Some(InsertionBasis::Unit(unit)) = basis else {
            return Ok(basis);
        };
        let Some(Inline::Source { node, .. }) =
            units.get(unit).map(inline_of).transpose()?.flatten()
        else {
            return Ok(basis);
        };
        let source = self.base.n(node);
        let basis_node = match &source.kind {
            NodeKind::Run(_)
                if source.children.is_empty() && source.support == Support::Editable =>
            {
                Some(node)
            }
            NodeKind::Marker { .. } if self.base.comment_mark(node).is_some() => source
                .parent
                .and_then(|parent| inlines::control_for_source(&self.base, parent)),
            kind if recorded_deletion(kind)
                && inlines::control_for_source(&self.base, node).is_some() =>
            {
                let mut runs = self.base.descendant_ids(node).filter(|&id| {
                    matches!(&self.base.n(id).kind, NodeKind::Run(info) if !info.format_revision)
                });
                if at > unit {
                    runs.last()
                } else {
                    runs.next()
                }
            }
            _ => None,
        };
        Ok(basis_node
            .map(|node| InsertionBasis::Source { node, leaf: None })
            .or(basis))
    }

    fn block_prompt_at(&mut self, at: usize, len: usize) -> Result<Option<NodeId>, SessionError> {
        let view = self.built()?;
        let Some((p, _)) = view.point_at(at) else {
            return Ok(None);
        };
        Ok(view
            .document
            .ancestor(p, NodeKind::showing_placeholder)
            .filter(|id| len == 0 && view.document.n(*id).support == Support::Editable))
    }

    /// The raw position for a paragraph split. An inline control stays in its
    /// paragraph, and a plain-text control holds one paragraph.
    fn paragraph_split_at(
        &mut self,
        command: &'static str,
        at: usize,
        len: usize,
    ) -> Result<usize, SessionError> {
        let view = self.built()?;
        let document = &view.document;
        let refuse = |reason| Err(SessionError::Unsupported { command, reason });
        let mut split_at = at;
        for &(open, size) in view.places.controls.values() {
            let first = open + 1;
            let end = open + size - 1;
            if len == 0 && at == first {
                split_at = open;
            } else if len == 0 && at == end {
                split_at = end + 1;
            } else if (first..=end).contains(&at)
                || (len > 0 && (first..=end).contains(&(at + len)))
            {
                return refuse("a paragraph cannot start inside an inline content control");
            }
        }
        let mut up = view.point_at(at).map(|(paragraph, _)| paragraph);
        while let Some(id) = up {
            let node = document.n(id);
            up = node.parent;
            if node.support == Support::Editable
                && matches!(
                    node.kind,
                    NodeKind::ContentControl {
                        control: crate::Control::Text { .. },
                        ..
                    }
                )
            {
                return refuse("a plain-text content control holds one paragraph");
            }
        }
        Ok(split_at)
    }

    /// Where a selection ends without what removed controls left at its end,
    /// which nobody sees in it.
    fn seen_end(&mut self, range: std::ops::Range<usize>) -> Result<usize, SessionError> {
        let units = self.positions.reading()?;
        self.built()?;
        let document = &self.view.as_ref().expect("just built").document;
        let mut end = range.end;
        while end > range.start && is_gone(&self.base, document, &units[end - 1])? {
            end -= 1;
        }
        Ok(end)
    }

    /// Word keeps hidden text at the start of a selection it deletes or types over.
    fn past_hidden(&mut self, range: std::ops::Range<usize>) -> Result<usize, SessionError> {
        if range.is_empty() {
            return Ok(range.start);
        }
        let units = self.positions.reading()?;
        let unit = |at: usize| {
            units
                .get(at)
                .map(inline_of)
                .transpose()
                .map(Option::flatten)
        };
        self.built()?;
        let view = self.view.as_ref().expect("just built");
        let gone = |at: usize| is_gone(&self.base, &view.document, &units[at]);
        let hidden = view.hidden(range.clone());
        // Units that draw nothing do not split the hidden text a reader sees as one.
        let mut kept = range.start;
        let mut at = range.start;
        while at < range.end {
            match unit(at)? {
                _ if gone(at)? => {}
                _ if hidden.contains(&at) => kept = at + 1,
                Some(Inline::Source { node, .. }) if draws_nothing(&self.base, node) => {}
                _ => break,
            }
            at += 1;
        }
        // An end marker closes a pair the kept text opened, or one the range
        // already splits; a start marker opens into what is deleted. Empty
        // runs before an end marker go with it.
        let mut at = kept;
        while kept > range.start && at < range.end {
            match unit(at)? {
                _ if gone(at)? => {}
                Some(Inline::Source { node, .. }) => match &self.base.n(node).kind {
                    NodeKind::Marker { element, .. } if element.ends_with("End") => kept = at + 1,
                    NodeKind::Marker { .. } => break,
                    _ if draws_nothing(&self.base, node) => {}
                    _ => break,
                },
                _ => break,
            }
            at += 1;
        }
        Ok(kept)
    }

    fn replace(
        &mut self,
        command: &'static str,
        range: std::ops::Range<usize>,
        text: &str,
        line_feed: LineFeed,
        basis_at: Option<InsertionBasis>,
        track: Option<&Track>,
    ) -> Result<(), SessionError> {
        // Refused before anything is written, by the engine's own rule, so
        // no replica is left with text a view cannot hold.
        if let Some(track) = track {
            crate::revisions::check_track(track)?;
        }
        let revision =
            track.map(|track| serde_json::to_string(track).expect("Track contains only strings"));
        let at = range.start;
        let len = range.len();
        let lines: Vec<&str> = text.split('\n').collect();
        let split = lines.len() > 1 && line_feed == LineFeed::Paragraph;
        lines.iter().try_for_each(|line| check_text(line))?;
        let units = self.positions.reading()?;
        let at = if split {
            self.paragraph_split_at(command, at, len)?
        } else {
            at
        };
        let basis_at = self.named_basis(&units, at, basis_at)?;
        let basis_at = if !text.is_empty() && len == 0 {
            self.block_prompt_at(at, len)?
                .map(|node| InsertionBasis::Source { node, leaf: None })
                .or(basis_at)
        } else {
            basis_at
        };
        let empty_leaf = match basis_at {
            Some(InsertionBasis::Source { leaf, .. }) => leaf,
            _ => None,
        };
        // Filling an empty source text replaces its placeholder with characters
        // carrying that leaf's XML attributes. Undo restores the original leaf.
        let len = if len == 0 && empty_leaf.is_some() && !text.is_empty() && track.is_none() {
            1
        } else {
            len
        };
        let removed = self.check_replacement(command, &units, at, len, track.is_some())?;
        self.remove_controls(removed.iter().copied())?;
        self.cross_edges(&units, at..at + len, track.is_some())?;
        // Use the named text/run's properties when there is a target.
        // Otherwise use the adjoining text, or the paragraph in an empty
        // paragraph. A derived paragraph with no template is explicitly bare.
        let named_source = match basis_at {
            Some(InsertionBasis::Source { node, .. }) => Some(node),
            _ => None,
        };
        let named_unit = match basis_at {
            Some(InsertionBasis::Unit(at)) => Some(at),
            _ => None,
        };
        let (char_at, char) = (self.beside(&units, named_unit, at)?.into_iter())
            .find(|(_, inline)| !matches!(inline, Inline::ControlEdge { .. }))
            .unzip();
        let insert_at = if track.is_some() { at + len } else { at };
        let insert = (!text.is_empty()).then_some(insert_at);
        let one_time = self.one_time_at(&units, at..at + len, track.is_some(), insert, &removed)?;
        let mark_unit = mark_before(&units, insert_at);
        let mark = mark_unit.map(mark_of).transpose()?.flatten();
        let like = mark.and_then(|m| m.like());
        let mut inherited_style = mark_unit.and_then(|u| u.one(STYLE)).map(str::to_string);
        let inherited_numbering = mark_unit.and_then(|u| u.one(NUMBERING)).map(str::to_string);
        if split {
            let view = self.built()?;
            if let Some((paragraph, _)) = view.point_at(insert_at) {
                let &(first, len) = &view.places.paragraphs[&paragraph];
                if insert_at == first + len {
                    if let Some(next) = view.document.next_style(paragraph) {
                        inherited_style = Some(next);
                    }
                }
            }
            if let Some(like) = like {
                self.base.check_source_mark(like)?;
            }
        }
        let link = if named_source.is_some() {
            None
        } else {
            char.as_ref().and_then(Inline::link).map(str::to_string)
        };
        let source_text = match &char {
            Some(Inline::Char(c)) if named_source.is_none() => c.source_text,
            _ => empty_leaf,
        };
        let shown = self.drops_hidden(&units, at, len, named_source, char_at)?;
        let (basis, mut format) = if let Some(node) = named_source {
            (Some(node), Format::default())
        } else {
            match (char, like) {
                (Some(inline), _) => (inline.basis(), inline.format()),
                (None, like) => (like, Format::default()),
            }
        };
        if shown {
            format.hidden = Some(false);
        }
        let text_basis = basis
            .map(|id| source_text.map_or_else(|| id.to_string(), |leaf| format!("{id}/{leaf}")))
            .unwrap_or_else(|| BARE.to_owned());
        let mut next = insert_at;
        if let Some(track) = track.filter(|_| len > 0) {
            let mut before = BTreeMap::new();
            for slot in self.positions.slots() {
                if let crate::flow::Slot::Open(_, span) = slot {
                    if span.key == BIRTH {
                        let (client, clock) = birth(
                            span.value
                                .as_deref()
                                .ok_or_else(|| corrupt("missing insertion generation".into()))?,
                        )?;
                        before
                            .entry(client)
                            .and_modify(|seen: &mut u32| *seen = (*seen).max(clock))
                            .or_insert(clock);
                    }
                }
            }
            // Stretches of adjoining units, as (first, length).
            let (mut cancel, mut mark) = (Vec::<(usize, usize)>::new(), Vec::new());
            for (offset, unit) in units.range(at..at + len).enumerate() {
                if self.outlasts_tracking(unit)? {
                    continue;
                }
                let own = insertion_of(unit)?.is_some_and(|by| by.author == track.author);
                let stretches = if own { &mut cancel } else { &mut mark };
                let at = at + offset;
                match stretches.last_mut() {
                    Some((first, len)) if *first + *len == at => *len += 1,
                    _ => stretches.push((at, 1)),
                }
            }
            if !mark.is_empty() {
                let value = serde_json::to_string(&Deletion {
                    by: track.clone(),
                    before,
                })
                .expect("deletion serializes");
                for (at, len) in mark {
                    self.positions.range(at, len, (DELETION, Some(&value)))?;
                }
            }
            next -= cancel.iter().map(|(_, len)| len).sum::<usize>();
            for (at, len) in cancel.into_iter().rev() {
                self.positions.delete(at, len)?;
            }
        }
        let (client, clock) = self.positions.next_identity();
        let born = format!("{client}.{clock}");
        let stated = [
            (BASIS, Some(text_basis.as_str())),
            (LINK, link.as_deref()),
            (BIRTH, Some(born.as_str())),
            (BOLD, value(format.bold)),
            (ITALIC, value(format.italic)),
            (UNDERLINE, value(format.underline)),
            (HIDDEN, value(format.hidden)),
            (INSERTION, revision.as_deref()),
        ];
        // The new content goes in before the old comes out, so it lands
        // where a text would hold it had each change been made in turn.
        for (i, line) in lines.iter().enumerate() {
            if i > 0 && line_feed == LineFeed::Break {
                self.write_object(next, NewInline::Break, basis, &format, link.as_deref())?;
                next += 1;
            } else if i > 0 {
                // A paragraph that Enter makes is like the one it was in.
                let name = made(like, self.positions.next_identity());
                self.positions.item_stated(
                    next,
                    MARK,
                    &name,
                    &[
                        (INSERTION, revision.as_deref()),
                        (BIRTH, Some(&born)),
                        (STYLE, inherited_style.as_deref()),
                        (NUMBERING, inherited_numbering.as_deref()),
                    ],
                )?;
                next += 1;
            }
            if !line.is_empty() {
                self.positions.insert(next, line, &stated)?;
                next += line.chars().count();
            }
        }
        if track.is_none() {
            self.positions.delete(next, len)?;
        }
        self.remove_controls(one_time)
    }

    /// Whether a tracked deletion leaves a unit as it is. The paragraph writer
    /// emits a paragraph-level source item whole. Once validated, a bookmark or
    /// imported deletion stays as it was.
    fn outlasts_tracking(&self, unit: &Unit) -> Result<bool, SessionError> {
        let inline = inline_of(unit)?;
        let preserved = matches!(&unit.content, Content::Item { kind, .. } if kind == INLINE)
            && (inline.as_ref()).is_some_and(|i| i.paragraph_child(&self.base).is_some());
        Ok(matches!(inline, Some(Inline::ControlEdge { .. }))
            || preserved
            || deletion_of(unit)?.is_some())
    }

    /// Whether deleting a unit changes the contents around it. The edge of a
    /// control stays, unless the edit removes the control.
    fn unit_is_content(&self, unit: &Unit, removed: &[NodeId]) -> Result<bool, SessionError> {
        Ok(match inline_of(unit)? {
            Some(Inline::ControlEdge { id, .. }) => removed.contains(&id),
            Some(Inline::Source { node, .. }) => is_content(&self.base.n(node).kind),
            _ => true,
        })
    }

    fn replace_object(
        &mut self,
        at: &Point,
        to: Option<&Point>,
        kind: NewInline,
    ) -> Result<(), SessionError> {
        let (start, end, named) = self.replacement_span(at, to.unwrap_or(at), false)?;
        let named = self
            .block_prompt_at(start, end - start)?
            .map(|node| InsertionBasis::Source { node, leaf: None })
            .or(named);
        let units = self.positions.reading()?;
        let removed = self.check_replacement("insert inline", &units, start, end - start, false)?;
        self.remove_controls(removed.iter().copied())?;
        let one_time = self.one_time_at(&units, start..end, false, Some(start), &removed)?;
        self.cross_edges(&units, start..end, false)?;
        self.insert_object_at(start, end - start, named, kind)?;
        self.positions.delete(start + 1, end - start)?;
        self.remove_controls(one_time)
    }

    /// Word shows what is inserted at a hidden run's edge, and keeps its other
    /// formatting. What is inserted between two hidden characters stays hidden,
    /// and a replacement or a named source keeps its formatting.
    fn drops_hidden(
        &mut self,
        units: &Reading,
        at: usize,
        len: usize,
        named_source: Option<NodeId>,
        beside: Option<usize>,
    ) -> Result<bool, SessionError> {
        if len > 0 || named_source.is_some() {
            return Ok(false);
        }
        let [before, after] = self.shown_beside(units, at)?;
        let view = self.view.as_ref().expect("just built");
        let hidden = |at: Option<usize>| at.is_some_and(|at| !view.hidden(at..at + 1).is_empty());
        Ok(hidden(beside) && !(hidden(before) && hidden(after)))
    }

    fn insert_object_at(
        &mut self,
        at: usize,
        len: usize,
        named: Option<InsertionBasis>,
        kind: NewInline,
    ) -> Result<(), SessionError> {
        let units = self.positions.reading()?;
        let named = self.named_basis(&units, at, named)?;
        let named_source = match named {
            Some(InsertionBasis::Source { node, .. }) => Some(node),
            _ => None,
        };
        let named_unit = match named {
            Some(InsertionBasis::Unit(i)) => Some(i),
            _ => None,
        };
        let (inline_at, inline) = (self.beside(&units, named_unit, at)?.into_iter().next()).unzip();
        let mark = mark_before(&units, at).map(mark_of).transpose()?.flatten();
        let like = mark.and_then(|m| m.like());
        let basis = named_source
            .or_else(|| inline.as_ref().and_then(Inline::basis))
            .or(like);
        let view = self.built()?;
        let owner = view
            .control_at(at)
            .or_else(|| view.point_at(at).map(|(paragraph, _)| paragraph));
        let refused =
            std::iter::successors(owner, |id| view.document.n(*id).parent).find_map(|id| {
                let NodeKind::ContentControl {
                    control: crate::Control::Text { multi_line },
                    ..
                } = view.document.n(id).kind
                else {
                    return None;
                };
                kind.refusal_in_plain_text(multi_line)
            });
        if let Some((command, reason)) = refused {
            return Err(SessionError::Unsupported { command, reason });
        }
        let mut format = if named_source.is_some() {
            Format::default()
        } else {
            inline.as_ref().map_or(Format::default(), Inline::format)
        };
        if self.drops_hidden(&units, at, len, named_source, inline_at)? {
            format.hidden = Some(false);
        }
        let link = if named_source.is_some() {
            None
        } else {
            inline.as_ref().and_then(Inline::link)
        };
        self.write_object(at, kind, basis, &format, link)
    }

    fn write_object(
        &mut self,
        at: usize,
        kind: NewInline,
        basis: Option<NodeId>,
        format: &Format,
        link: Option<&str>,
    ) -> Result<(), SessionError> {
        let basis = basis.map(|id| id.to_string()).unwrap_or_default();
        let (client, clock) = self.positions.next_identity();
        let identity = format!("{client}.{clock}");
        let object = serde_json::to_string(&InlineObject {
            identity: identity.clone(),
            kind,
        })
        .expect("inline serializes");
        self.positions.item_stated(
            at,
            NEW_INLINE,
            &object,
            &[
                (BASIS, Some(&basis)),
                (BIRTH, Some(&identity)),
                (INSERTION, None),
                (LINK, link),
                (BOLD, value(format.bold)),
                (ITALIC, value(format.italic)),
                (UNDERLINE, value(format.underline)),
                (HIDDEN, value(format.hidden)),
            ],
        )?;
        Ok(())
    }

    fn paragraph_values(
        &mut self,
        values: Vec<(NodeId, &'static str, String)>,
    ) -> Result<(), SessionError> {
        let units = self.positions.reading()?;
        let view = self.built()?;
        let mut writes = Vec::new();
        for (paragraph, key, value) in values {
            let (first, _) = view.places.paragraphs.get(&paragraph).copied().ok_or(
                SessionError::Unsupported {
                    command: "paragraph properties",
                    reason: "names a paragraph outside an editable region",
                },
            )?;
            let mark = first
                .checked_sub(1)
                .filter(|i| matches!(mark_of(&units[*i]), Ok(Some(_))));
            writes.push((first, mark, view.document.like(paragraph), key, value));
        }
        writes.sort_by_key(|(first, ..)| std::cmp::Reverse(*first));
        for (first, mark, like, key, value) in writes {
            let at = match mark {
                Some(at) => at,
                None => {
                    let name = made(like, self.positions.next_identity());
                    let (client, clock) = self.positions.next_identity();
                    let born = format!("{client}.{clock}");
                    self.positions
                        .item_stated(first, MARK, &name, &[(BIRTH, Some(&born))])?;
                    first
                }
            };
            self.positions.range(at, 1, (key, Some(&value)))?;
        }
        Ok(())
    }

    /// Removing complete intervening blocks is part of a range replacement.
    /// Keep the endpoint anchors while structural facts hide those blocks;
    /// then prepare the text edit in the resulting visible sequence.
    fn replacement_span(
        &mut self,
        from: &Point,
        to: &Point,
        tracked: bool,
    ) -> Result<(usize, usize, Option<InsertionBasis>), SessionError> {
        let unsupported = |reason| SessionError::Unsupported {
            command: "replace_range",
            reason,
        };
        // A caret beside a field looks past the field's end first. A range
        // that starts at a result's first character takes the field's start.
        let caret = from == to;
        let from = &self.outside_fields(from, caret)?;
        let (a, basis) = self.insertion(from).map_err(unsupported)?;
        if caret {
            return Ok((a, a, basis));
        }
        let to = &self.outside_fields(to, true)?;
        let b = self.position(to).map_err(unsupported)?;
        if a > b {
            return Err(unsupported("names a range that ends before it starts"));
        }
        let units = self.positions.reading()?;
        if !units
            .range(a..b)
            .any(|u| matches!(&u.content, Content::Item {kind, ..} if kind == SCOPE))
        {
            // Tracked text lands at the end of a replacement. When it crosses into
            // a plain-text control, that control supplies the run properties.
            let view = self.built()?;
            let basis = if tracked
                && view.control_at(b).is_some_and(|id| {
                    view.document.n(id).kind.plain_text_multiline().is_some()
                        && view.control_at(a) != Some(id)
                }) {
                let (_, destination) = self.insertion(to).map_err(unsupported)?;
                self.named_basis(&units, b, destination)?
            } else {
                basis
            };
            return Ok((a, b, basis));
        }
        if tracked {
            return Err(unsupported(
                "cannot track a replacement across a table or block",
            ));
        }
        let view = self.built()?;
        let da = view.document.edge(view.document.locate(*from)?)?;
        let db = view.document.edge(view.document.locate(*to)?)?;
        let pa = view.document.paragraph_at(da)?;
        let pb = view.document.paragraph_at(db)?;
        if view.document.node(pa).unwrap().parent != view.document.node(pb).unwrap().parent {
            return Err(unsupported("cannot replace across stories or table cells"));
        }
        let covered = view.document.check_range(da, db, pa, pb)?;
        let blocks: Vec<_> = covered
            .blocks
            .into_iter()
            .filter(|id| {
                !matches!(
                    view.document.node(*id).unwrap().kind,
                    NodeKind::Paragraph(_)
                )
            })
            .collect();
        if blocks.is_empty() {
            return Err(unsupported("cannot replace across this boundary"));
        }
        let from = self.positions.anchor(a)?;
        let to = self.positions.anchor(b)?;
        let basis_anchor = if let Some(InsertionBasis::Unit(at)) = basis {
            Some(self.positions.anchor(at)?)
        } else {
            None
        };
        for node in blocks {
            let view = self.view.as_ref().unwrap();
            view.shape().write(
                &self.base,
                &view.document,
                &mut self.positions.state,
                &Command::RemoveNode { node },
                &view.lists,
            )?;
        }
        self.previous = self.view.take();
        self.built()?;
        let basis = match basis_anchor {
            Some((key, at)) => Some(InsertionBasis::Unit(self.positions.position(&key, at)?)),
            None => basis,
        };
        Ok((
            self.positions.position(&from.0, from.1)?,
            self.positions.position(&to.0, to.1)?,
            basis,
        ))
    }

    fn field_value(&mut self, field: NodeId, text: &str) -> Result<(), SessionError> {
        if self.base.node(field).is_none() {
            return Err(unbuilt("the field has no source identity"));
        }
        let document = &self.built()?.document;
        let nodes = document.field_result_nodes(field, text)?;
        let one_time: HashSet<_> = (nodes.iter())
            .filter_map(|&node| one_time_around(document, node))
            .collect();
        let value: Vec<_> = nodes
            .into_iter()
            .enumerate()
            .map(|(i, node)| (node, if i == 0 { text } else { "" }))
            .collect();
        self.positions.state.set_fact(
            format!("{FIELD}{field}"),
            serde_json::to_vec(&value).expect("field serializes"),
            false,
        )?;
        self.remove_controls(one_time)
    }

    fn numbering_value(&mut self, number: &NumRef) -> Result<ListState, SessionError> {
        let basis = self
            .built()?
            .lists
            .get(&number.num_id)
            .cloned()
            .unwrap_or_else(|| ListBasis::Source(number.num_id.clone()));
        Ok(ListState {
            basis,
            level: number.level,
        })
    }

    /// Writes one command to the flow, without ending the change.
    fn write(&mut self, command: &Command) -> Result<(), SessionError> {
        let unsupported = |reason: &'static str| SessionError::Unsupported {
            command: command.name(),
            reason,
        };
        match command {
            Command::ReplaceText { node, range, text } => {
                let whole = Point::Text {
                    node: *node,
                    offset: 0,
                };
                let doc = &self.built()?.document;
                doc.attached(*node)?;
                doc.editable_text(*node)?;
                let first = self.position(&whole).map_err(unsupported)?;
                let len = self.built()?.places.texts[node].1;
                let range = range.unwrap_or(TextRange { start: 0, end: len });
                if range.start > range.end || range.end > len {
                    return Err(crate::EditError::Range {
                        node: *node,
                        start: range.start,
                        end: range.end,
                        len,
                    }
                    .into());
                }
                self.replace(
                    command.name(),
                    first + range.start..first + range.end,
                    text,
                    LineFeed::Paragraph,
                    if len > 0 {
                        Some(InsertionBasis::Unit(first + range.start.min(len - 1)))
                    } else {
                        self.base.node(*node).and_then(|n| n.parent).map(|run| {
                            InsertionBasis::Source {
                                node: run,
                                leaf: Some(*node),
                            }
                        })
                    },
                    None,
                )?;
            }
            Command::InsertText { at, text } => {
                let at = &self.outside_fields(at, true)?;
                let (at, basis) = self.insertion(at).map_err(unsupported)?;
                self.replace(
                    command.name(),
                    at..at,
                    text,
                    LineFeed::Paragraph,
                    basis,
                    None,
                )?;
            }
            Command::ReplaceRange {
                from,
                to,
                text,
                track,
            } => {
                let (from, to, basis) = if from == to && text == "\n" {
                    let pos = self.split_position(from)?;
                    (pos, pos, None)
                } else {
                    self.replacement_span(from, to, track.is_some())?
                };
                let to = self.seen_end(from..to)?;
                // Text typed over hidden text alone replaces it, as D5 records.
                let past = self.past_hidden(from..to)?;
                let from = if past == to && !text.is_empty() {
                    from
                } else {
                    past
                };
                self.replace(
                    command.name(),
                    from..to,
                    text,
                    LineFeed::Paragraph,
                    basis,
                    track.as_ref(),
                )?;
            }
            Command::AddComment { .. } | Command::ReplyToComment { .. } => self.comment(command)?,
            Command::InsertRow { row: changed, .. }
            | Command::InsertColumn { table: changed, .. }
            | Command::RemoveColumn { table: changed, .. } => {
                let one_time = one_time_around(&self.built()?.document, *changed);
                let view = self.view.as_ref().unwrap();
                view.shape().write(
                    &self.base,
                    &view.document,
                    &mut self.positions.state,
                    command,
                    &view.lists,
                )?;
                self.remove_controls(one_time)?;
            }
            Command::RemoveNode { node } => self.remove_node(*node)?,
            Command::FillContentControl { control, fill } => {
                if self.base.node(*control).is_none() {
                    return Err(unsupported("the control has no source identity"));
                }
                let form = is_form(&self.base, *control);
                let document = &self.built()?.document;
                let typed = (document.node(*control))
                    .is_some_and(|control| control.support == Support::Editable);
                if let (Fill::Text(text), true) = (fill, typed) {
                    document.check_typed_fill(*control, text)?;
                    self.fill_typed(command.name(), *control, text)?;
                } else if form {
                    self.fill_form(*control, fill)?;
                } else {
                    let value = document.prepare_control_fill(*control, fill.clone())?;
                    self.positions.state.set_fact(
                        format!("{CONTROL}{control}"),
                        serde_json::to_vec(&value).expect("control serializes"),
                        false,
                    )?;
                    let one_time = one_time_around(&self.built()?.document, *control);
                    self.remove_controls(one_time)?;
                }
            }
            Command::SetFieldResult { field, text } => self.field_value(*field, text)?,
            Command::UpdateFields { now, pages } => {
                let updates = self.built()?.document.field_updates(now, pages.as_ref())?;
                if updates.is_empty() {
                    return Err(crate::EditError::Fields {
                        reason: "have no newer results",
                    }
                    .into());
                }
                for update in updates {
                    self.field_value(update.field, &update.text)?;
                }
            }
            Command::SetUpdateFields { on } => {
                if self.built()?.document.settings.update_fields == *on {
                    return Err(crate::EditError::Setting {
                        setting: "updateFields",
                        reason: if *on {
                            "is on already"
                        } else {
                            "is off already"
                        },
                    }
                    .into());
                }
                self.positions.state.set_fact(
                    UPDATE_FIELDS.into(),
                    serde_json::to_vec(on).expect("bool serializes"),
                    false,
                )?;
            }
            Command::InsertBreak { at, to } => {
                self.replace_object(at, to.as_ref(), NewInline::Break)?
            }
            Command::InsertPicture {
                at,
                to,
                media,
                width_emu,
                height_emu,
                description,
                id,
            } => {
                // Validate the requested image before any shared write.
                let document = &self.built()?.document;
                document.picture_info(
                    media,
                    *width_emu,
                    *height_emu,
                    description.as_deref(),
                    *id,
                )?;
                for paragraph in document.paragraph_range(*at, *at)? {
                    document.check_picture_id(paragraph, media)?;
                }
                self.replace_object(
                    at,
                    to.as_ref(),
                    NewInline::Picture {
                        media: media.clone(),
                        width_emu: *width_emu,
                        height_emu: *height_emu,
                        description: description.clone(),
                        id: *id,
                    },
                )?;
            }
            Command::SplitParagraph { at } => {
                let at = self.split_position(at)?;
                self.replace(
                    command.name(),
                    at..at,
                    "\n",
                    LineFeed::Paragraph,
                    None,
                    None,
                )?;
            }
            Command::MergeParagraphs { paragraph } => {
                let units = self.positions.reading()?;
                // Keep the source paragraph that restores the control's placeholder.
                let prompt = (self.base.node(*paragraph))
                    .and_then(|_| (self.base).ancestor(*paragraph, NodeKind::showing_placeholder));
                self.built()?;
                let view = self.view.as_ref().expect("just built");
                let holds_placeholder = prompt.is_some_and(|id| view.document.attached(id).is_ok());
                let places = &view.places;
                let Some(&(first, len)) = places.paragraphs.get(paragraph) else {
                    return Err(unsupported("names a paragraph this path does not hold"));
                };
                view.document.check_mark(*paragraph)?;
                let shown = (units.range(first..first + len))
                    .map(|unit| is_gone(&self.base, &view.document, unit))
                    .find(|gone| !matches!(gone, Ok(true)))
                    .transpose()?;
                let remove_first = first > 0 && shown.is_none() && !holds_placeholder;
                if !remove_first {
                    if let Some((&next, _)) = places
                        .paragraphs
                        .iter()
                        .find(|(_, (at, _))| *at == first + len + 1)
                    {
                        view.document.check_mark(next)?;
                    }
                }
                let next = first + len;
                if !matches!(units.get(next).map(mark_of), Some(Ok(Some(_)))) {
                    return Err(unsupported("names the last paragraph"));
                }
                // An empty paragraph is removed, so the next keeps its own
                // properties. Otherwise the next one's mark goes.
                let mark = if remove_first { first - 1 } else { next };
                if let Some(like) = mark_of(&units[mark])?.and_then(|m| m.like()) {
                    self.base.check_source_mark(like)?;
                }
                // Either way the named paragraph loses its end, which changes
                // the contents of the controls around it, and only those.
                let one_time = self.one_time_at(&units, next..next + 1, false, None, &[])?;
                self.cross_edges(&units, next..next + 1, false)?;
                self.positions.delete(mark, 1)?;
                self.remove_controls(one_time)?;
            }
            Command::SetLink { from, to, target } => {
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                if let Some(target) = target {
                    check_text(target)?;
                    if target.trim().is_empty() || target == "#" {
                        return Err(unsupported("a link needs somewhere to point"));
                    }
                    for p in &paragraphs {
                        if !target.starts_with('#') {
                            view.document.check_link_id(*p, target)?;
                        }
                    }
                }
                let ranges = view.selected_ranges(from, to, &paragraphs, command.name())?;
                if ranges.is_empty() {
                    return Err(unsupported("the range is empty or ends before it starts"));
                }
                // A hyperlink across even one edge can cover text inserted concurrently.
                if target.is_some()
                    && ranges.iter().any(|(p, range)| {
                        view.in_plain_block(*p)
                            || view
                                .plain_inline_spans(*p)
                                .any(|(_, open, after)| open < range.end && range.start < after)
                    })
                {
                    return Err(unsupported(
                        "a plain-text content control cannot contain a hyperlink",
                    ));
                }
                let changes = view.changes_runs(&ranges, |run| {
                    let parent = view
                        .document
                        .n(run)
                        .parent
                        .map(|id| &view.document.n(id).kind);
                    let here = match parent {
                        Some(NodeKind::Hyperlink(link)) => crate::links::href(link),
                        _ => None,
                    };
                    here.as_deref() != target.as_deref()
                })?;
                let units = self.positions.reading()?;
                for (_, range) in &ranges {
                    for unit in units.range(range.clone()) {
                        if let Some(Inline::Source { node, .. }) = inline_of(unit)? {
                            if self.base.holds_field_char(node) {
                                return Err(unsupported(
                                    "the range holds part of a field; select text outside fields",
                                ));
                            }
                        }
                    }
                }
                // A command that changes something states its whole selection,
                // so it holds where another replica's link is later taken back.
                for (_, range) in ranges.into_iter().filter(|_| changes) {
                    self.positions.range(
                        range.start,
                        range.len(),
                        (LINK, Some(target.as_deref().unwrap_or(UNLINKED))),
                    )?;
                }
            }
            Command::SetParagraphStyle { from, to, style } => {
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                if view
                    .document
                    .styles
                    .styles
                    .get(style)
                    .is_none_or(|s| s.kind != "paragraph")
                {
                    return Err(unsupported(
                        "the document has no paragraph style with that ID",
                    ));
                }
                let has = |&p: &NodeId| view.document.paragraph_style(p) == Some(style.as_str());
                // As for a format: all of the selection, or nothing.
                let values = match paragraphs.iter().all(has) {
                    true => Vec::new(),
                    false => paragraphs
                        .into_iter()
                        .map(|p| (p, STYLE, style.clone()))
                        .collect(),
                };
                self.paragraph_values(values)?;
            }
            Command::SetNumbering {
                from,
                to,
                numbering,
            } => {
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                if let Some(n) = numbering {
                    if n.level > crate::MAX_LEVEL {
                        return Err(unsupported("a list level is from 0 to 8"));
                    }
                    if n.num_id != "0"
                        && !view.document.numbering.instances.contains_key(&n.num_id)
                        && !view.document.numbering.num_ids.contains(&n.num_id)
                        && !view.document.named_lists().any(|id| id == n.num_id)
                    {
                        return Err(unsupported("the document has no list with that number"));
                    }
                }
                if paragraphs.iter().all(|p| {
                    view.places.paragraphs.contains_key(p)
                        && view.document.direct_numbering(*p) == numbering.as_ref()
                }) {
                    return Ok(());
                }
                let state = numbering
                    .as_ref()
                    .map(|n| self.numbering_value(n))
                    .transpose()?;
                let value = serde_json::to_string(&state).expect("numbering serializes");
                self.paragraph_values(
                    paragraphs
                        .into_iter()
                        .map(|p| (p, NUMBERING, value.clone()))
                        .collect(),
                )?;
            }
            Command::ChangeListLevel { from, to, by } => {
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                let numbers: Vec<_> = paragraphs
                    .into_iter()
                    .filter_map(|p| {
                        let n = view.document.list_ref(p)?;
                        let level = (n.level as i16 + *by as i16)
                            .clamp(0, view.document.deepest(&n.num_id) as i16)
                            as u8;
                        (level != n.level).then(|| {
                            (
                                p,
                                NumRef {
                                    num_id: n.num_id.clone(),
                                    level,
                                },
                            )
                        })
                    })
                    .collect();
                let mut values = Vec::new();
                for (p, number) in numbers {
                    let state = self.numbering_value(&number)?;
                    values.push((
                        p,
                        NUMBERING,
                        serde_json::to_string(&Some(state)).expect("numbering serializes"),
                    ));
                }
                self.paragraph_values(values)?;
            }
            Command::SetList { from, to, kind } => {
                let identity = self.positions.next_identity();
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                let near = kind
                    .and_then(|kind| view.document.continuing_list(&paragraphs, kind))
                    .cloned();
                let deepest = near
                    .as_ref()
                    .map_or(crate::MAX_LEVEL, |n| view.document.deepest(&n.num_id));
                if paragraphs.iter().all(|p| {
                    view.places.paragraphs.contains_key(p)
                        && match view.document.list_ref(*p) {
                            Some(n) => near.as_ref().is_some_and(|target| {
                                n.num_id == target.num_id && n.level <= deepest
                            }),
                            None => kind.is_none(),
                        }
                }) {
                    return Ok(());
                }
                let rows: Vec<_> = paragraphs
                    .into_iter()
                    .map(|p| {
                        let level = view.document.list_ref(p).map_or(0, |n| n.level);
                        let styled = view
                            .document
                            .style_numbering(p)
                            .is_some_and(|n| n.num_id != "0");
                        (p, level, styled)
                    })
                    .collect();
                let basis = if let Some(number) = near {
                    Some(self.numbering_value(&number)?.basis)
                } else {
                    kind.map(|kind| ListBasis::Created {
                        identity: format!("{}.{}", identity.0, identity.1),
                        kind,
                    })
                };
                let mut values = Vec::new();
                for (p, level, styled) in rows {
                    let state = basis
                        .clone()
                        .map(|basis| ListState {
                            basis,
                            level: level.min(deepest),
                        })
                        .or_else(|| {
                            styled.then(|| ListState {
                                basis: ListBasis::Source("0".into()),
                                level: 0,
                            })
                        });
                    values.push((
                        p,
                        NUMBERING,
                        serde_json::to_string(&state).expect("numbering serializes"),
                    ));
                }
                self.paragraph_values(values)?;
            }
            Command::FormatRange { from, to, format } => {
                if format.hidden.is_some() {
                    return Err(unsupported("cannot show or hide text"));
                }
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                let mut ranges = view.selected_ranges(from, to, &paragraphs, command.name())?;
                let (ordinary, plain) = view.formatting_targets(&mut ranges);
                let mut writes = Vec::new();
                for (key, plain_key, wanted) in [
                    (BOLD, PLAIN_BOLD, format.bold),
                    (ITALIC, PLAIN_ITALIC, format.italic),
                    (UNDERLINE, PLAIN_UNDERLINE, format.underline),
                ] {
                    let Some(wanted) = wanted else { continue };
                    let changes = |run| {
                        let props = view.document.effective_run_props(run);
                        let current = match key {
                            BOLD => props.bold.unwrap_or(false),
                            ITALIC => props.italic.unwrap_or(false),
                            _ => props.underline.as_deref().is_some_and(|u| u != "none"),
                        };
                        current != wanted
                    };
                    if plain
                        .iter()
                        .any(|&(owner, _)| view.protected_value_runs(owner).any(changes))
                    {
                        return Err(unsupported(
                            "formatting the whole plain-text control would change protected text",
                        ));
                    }
                    let changes = view.changes_runs(&ranges, changes)?;
                    // A command that changes something states its whole
                    // selection, so it holds where another replica's format
                    // is later taken back.
                    if changes {
                        writes.extend(ordinary.iter().map(|r| (r.clone(), key, wanted)));
                        writes.extend(plain.iter().map(|&(_, at)| (at..at + 1, plain_key, wanted)));
                    }
                }
                for (range, key, wanted) in writes {
                    self.positions
                        .range(range.start, range.len(), (key, value(Some(wanted))))?;
                }
            }
        }
        self.previous = self.view.take();
        Ok(())
    }
}
