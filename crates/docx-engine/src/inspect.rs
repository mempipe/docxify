//! A JSON-compatible diagnostic view of the IR.
//!
//! This is for looking at a document, not for storing one: it omits the raw
//! OOXML the engine preserves, so it cannot rebuild the DOCX.

use std::cmp::Reverse;
use std::collections::BTreeMap;

use serde::Serialize;

use crate::comments::Mark;
use crate::diagnostics::Diagnostic;
use crate::import::{Level, Settings, Style};
use crate::ir::{
    Border, Edges, Look, NodeId, NodeKind, ParaProps, Part, PartProps, RunInfo, RunProps,
    StoryKind, TableBorders, TableInfo, TableProps,
};
use crate::tables::CellSlot;
use crate::Document;

pub const INSPECT_FORMAT: &str = "docx-engine.inspect/2";

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct Inspection<'a> {
    pub format: &'static str,
    pub package: PackageView<'a>,
    pub commands: &'static [&'static str],
    pub stories: Vec<NodeView<'a>>,
    /// The comments story, which [`Document::inspect_node`] reads. A
    /// document without comments has one the engine made, which is among
    /// `stories` only while it holds a comment.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub comments_story: Option<NodeId>,
    pub settings: &'a Settings,
    pub styles: Vec<&'a Style>,
    pub unsupported: Vec<UnsupportedSummary>,
    pub diagnostics: &'a [Diagnostic],
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct PackageView<'a> {
    pub main_part: &'a str,
    pub parts: Vec<PartView<'a>>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct PartView<'a> {
    pub name: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub content_type: Option<&'a str>,
    /// `parsed` parts are modelled as stories or tables; `preserved` parts are
    /// carried byte for byte.
    pub handling: &'static str,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct NodeView<'a> {
    pub id: NodeId,
    #[serde(flatten)]
    pub kind: &'a NodeKind,
    pub support: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    /// This node displays part of an editable control's source placeholder.
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub placeholder_content: bool,
    /// A paragraph's text with tracked insertions shown and deletions hidden.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub paragraph_text: Option<String>,
    /// A text node's offset, in Unicode scalar values, within its paragraph's text.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub offset: Option<usize>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub heading_level: Option<u8>,
    /// The paragraph style in effect: the one the paragraph names when the
    /// document defines it as a paragraph style, else the default.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub effective_style: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub list: Option<ListView<'a>>,
    /// The instruction of the innermost field whose result a text node is.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub field: Option<&'a str>,
    /// The page number a layout draws in place of a text node, when it is
    /// the result of a page field the file does not lock.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub page_field: Option<crate::fields::PageField>,
    /// The comments whose ranges hold a run, by ID, in the order they open.
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub comments: Vec<&'a str>,
    #[serde(flatten)]
    pub resolved: Option<Resolved>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub children: Vec<NodeView<'a>>,
}

/// A node's formatting with its styles, its context and Word's defaults
/// applied: what a layout needs and the source leaves implicit.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
#[serde(untagged)]
pub enum Resolved {
    Paragraph {
        effective: EffectiveParagraph,
        /// The paragraph mark's run properties.
        mark: RunProps,
    },
    Run {
        effective: RunProps,
    },
    Table {
        cells: BTreeMap<NodeId, CellPlacement>,
        /// None when neither the table nor its style states one, which Word
        /// does not treat as zero.
        #[serde(skip_serializing_if = "Option::is_none")]
        indent_twips: Option<i32>,
        alignment: &'static str,
    },
    Cell {
        /// The borders drawn around the cell. Where it meets one neighbour, the
        /// stronger of the two cells' borders is on both.
        borders: Edges<Border>,
        /// The borders the cell itself states, whatever its neighbours state.
        own_borders: Box<Edges<Border>>,
        /// The top and bottom borders the cell has where a page break cuts its
        /// table there: the ones it would state in the table's first or last row.
        break_borders: Box<Edges<Border>>,
        /// The border on the cell's top where its table continues on a new page
        /// with its header rows repeated above the cell: the stronger of the
        /// header's and its own.
        #[serde(skip_serializing_if = "Option::is_none")]
        header_border: Option<Box<Border>>,
        /// Only on a cell merged over several rows.
        #[serde(skip_serializing_if = "Option::is_none")]
        middle_borders: Option<Box<MiddleBorders>>,
        #[serde(skip_serializing_if = "Option::is_none")]
        shading: Option<String>,
        /// All four sides.
        margins_twips: Edges<i32>,
        vertical_align: &'static str,
    },
}

/// The borders a merged cell has where a page break cuts it between its own
/// top and bottom. Word states a merged cell's top border on its first part
/// and its bottom border on its last, so these take neither.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct MiddleBorders {
    /// Above the part that goes on at the top of a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub top: Option<Border>,
    /// Below the part that ends at the foot of a page.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bottom: Option<Border>,
    /// Above the part that goes on below repeated header rows.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub header: Option<Border>,
}

/// Position on the displayed grid. Zero rows means a continuation covered by a visible start.
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct CellPlacement {
    pub column: usize,
    pub rows: usize,
    #[serde(skip)]
    span: usize,
    /// The index of the cell's row in its table.
    #[serde(skip)]
    row: usize,
    /// Cell (or preserving wrapper) at the bottom of this placement.
    #[serde(skip)]
    terminal: NodeId,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct EffectiveParagraph {
    pub alignment: &'static str,
    pub indent: Indent,
    pub spacing: Spacing,
    pub contextual_spacing: bool,
    pub keep_next: bool,
    pub keep_lines: bool,
    pub widow_control: bool,
    pub page_break_before: bool,
    /// Custom stops in position order.
    pub tabs: Vec<TabStop>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct Indent {
    pub left_twips: i32,
    pub right_twips: i32,
    /// Negative for a hanging indent.
    pub first_line_twips: i32,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct Spacing {
    pub before_twips: i32,
    pub after_twips: i32,
    /// With `auto`, 240ths of a line; otherwise twips.
    pub line: i32,
    pub line_rule: &'static str,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct TabStop {
    pub pos_twips: i32,
    pub align: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub leader: Option<&'static str>,
}

/// Word's spacing for `beforeAutospacing` and `afterAutospacing`: 14 points.
const AUTOSPACING: i32 = 280;

impl EffectiveParagraph {
    fn of(props: ParaProps) -> Self {
        let autospaced = |auto: Option<bool>, twips: Option<i32>| match auto {
            Some(true) => AUTOSPACING,
            _ => twips.unwrap_or(0),
        };
        let mut tabs: Vec<TabStop> = props
            .tabs
            .iter()
            .map(|t| TabStop {
                pos_twips: t.pos,
                align: match t.align.as_str() {
                    "center" => "center",
                    "right" | "end" => "right",
                    "decimal" => "decimal",
                    "bar" => "bar",
                    _ => "left",
                },
                leader: match t.leader.as_deref() {
                    Some("dot") => Some("dot"),
                    Some("hyphen") => Some("hyphen"),
                    Some("underscore") => Some("underscore"),
                    Some("heavy") => Some("heavy"),
                    Some("middleDot") => Some("middle_dot"),
                    _ => None,
                },
            })
            .collect();
        tabs.sort_by_key(|t| t.pos_twips);
        EffectiveParagraph {
            alignment: match props.alignment.as_deref() {
                None | Some("left" | "start") => "left",
                Some("right" | "end") => "right",
                Some("center") => "center",
                Some(_) => "justify",
            },
            indent: Indent {
                left_twips: props.indent_left.unwrap_or(0),
                right_twips: props.indent_right.unwrap_or(0),
                first_line_twips: props.indent_first_line.unwrap_or(0),
            },
            spacing: Spacing {
                before_twips: autospaced(props.before_autospacing, props.spacing_before),
                after_twips: autospaced(props.after_autospacing, props.spacing_after),
                line: props.line.unwrap_or(240),
                line_rule: match props.line_rule.as_deref() {
                    Some("exact") => "exact",
                    Some("atLeast") => "at_least",
                    _ => "auto",
                },
            },
            contextual_spacing: props.contextual_spacing.unwrap_or(false),
            keep_next: props.keep_next.unwrap_or(false),
            keep_lines: props.keep_lines.unwrap_or(false),
            widow_control: props.widow_control.unwrap_or(true),
            page_break_before: props.page_break_before.unwrap_or(false),
            tabs,
        }
    }
}

/// The formatting a paragraph and its runs take from styles: the paragraph
/// style's chain, with the table style it sits in, and the parts of it its
/// cell takes, before or after it.
struct Layers<'a> {
    before: Vec<Layer<'a>>,
    chain: Vec<Layer<'a>>,
    after: Vec<Layer<'a>>,
}

#[derive(Clone, Copy)]
struct Layer<'a> {
    run: &'a RunProps,
    paragraph: &'a ParaProps,
}

impl<'a> From<&'a Style> for Layer<'a> {
    fn from(style: &'a Style) -> Self {
        Layer {
            run: &style.run,
            paragraph: &style.paragraph,
        }
    }
}

/// The rows and grid columns a part of a table style covers, ends exclusive.
#[derive(Debug, Clone, Copy)]
struct Area {
    top: usize,
    bottom: usize,
    start: usize,
    end: usize,
}

/// A table's style chain and options, and how its rows divide into parts.
struct TableStyle<'a> {
    chain: Vec<&'a Style>,
    look: Look,
    rows: usize,
    /// The header rows at the top, at least one.
    header: usize,
    /// The rows at the top that repeat on each page, if any.
    repeated: usize,
    row_band: usize,
    column_band: usize,
}

impl<'a> TableStyle<'a> {
    /// The parts a cell takes, in the order they apply, each with the area it
    /// covers. The cell is in `row` and covers grid columns `start..end` of a
    /// row `columns` wide.
    fn parts(&self, row: usize, start: usize, end: usize, columns: usize) -> Vec<(Part, Area)> {
        let (look, rows) = (self.look, self.rows);
        let across = |top: usize, bottom: usize| Area {
            top,
            bottom,
            start: 0,
            end: columns,
        };
        let down = |start: usize, end: usize| Area {
            top: 0,
            bottom: rows,
            start,
            end,
        };
        // Word takes a header row that is also the last row as a header row
        // only, and a first column that is also the last as the first only.
        let first_row = look.first_row && row < self.header;
        let last_row = look.last_row && row + 1 == rows && !first_row;
        let first_column = look.first_column && start == 0;
        let last_column = look.last_column && end >= columns && !first_column;
        let mut parts = Vec::new();
        if look.row_bands && !first_row && !last_row {
            let from = if look.first_row { self.header } else { 0 };
            let to = if look.last_row { rows - 1 } else { rows };
            let band = (row - from) / self.row_band;
            let top = from + band * self.row_band;
            let part = [Part::Band1Horz, Part::Band2Horz][band % 2];
            parts.push((part, across(top, (top + self.row_band).min(to))));
        }
        if look.column_bands && !first_column && !last_column {
            let from = usize::from(look.first_column);
            let to = if look.last_column {
                columns - 1
            } else {
                columns
            };
            let band = (start - from) / self.column_band;
            let left = from + band * self.column_band;
            let part = [Part::Band1Vert, Part::Band2Vert][band % 2];
            parts.push((part, down(left, (left + self.column_band).min(to))));
        }
        if first_column {
            parts.push((Part::FirstCol, down(start, end)));
        }
        if last_column {
            parts.push((Part::LastCol, down(start, end)));
        }
        if first_row {
            parts.push((Part::FirstRow, across(0, self.header)));
        }
        if last_row {
            parts.push((Part::LastRow, across(rows - 1, rows)));
        }
        let cell = Area {
            top: row,
            bottom: row + 1,
            start,
            end,
        };
        let corners = [
            (Part::NwCell, first_row, first_column),
            (Part::NeCell, first_row, last_column),
            (Part::SwCell, last_row, first_column),
            (Part::SeCell, last_row, last_column),
        ];
        for (part, in_row, in_column) in corners {
            if in_row && in_column {
                parts.push((part, cell));
            }
        }
        parts
    }

    /// What each style in the chain gives `part`, base style first.
    fn props(&self, part: Part) -> impl Iterator<Item = &'a PartProps> + '_ {
        self.chain.iter().filter_map(move |s| s.parts.get(&part))
    }

    /// The formatting a cell's paragraphs take from the style: the chain's
    /// own, then each part the cell takes.
    fn layers(&self, row: usize, start: usize, end: usize, columns: usize) -> Vec<Layer<'a>> {
        let mut layers: Vec<Layer> = self.chain.iter().map(|&s| Layer::from(s)).collect();
        for (part, _) in self.parts(row, start, end, columns) {
            layers.extend(self.props(part).map(|p| Layer {
                run: &p.run,
                paragraph: &p.paragraph,
            }));
        }
        layers
    }
}

/// A table as its cells and their text see it, worked out once for the
/// whole table rather than for each cell, paragraph and run.
struct Grid<'a> {
    style: TableStyle<'a>,
    props: TableProps,
    rows: Vec<GridRow<'a>>,
    cells: BTreeMap<NodeId, CellPlacement>,
}

struct GridRow<'a> {
    /// The row's grid slots, each content control around cells replaced by
    /// the cell it holds there.
    slots: Vec<CellSlot<'a>>,
    /// The row's grid columns, as every table reader counts them.
    columns: usize,
}

impl<'a> Grid<'a> {
    /// The formatting a cell's paragraphs take from the table's style.
    fn layers(&self, cell: NodeId) -> Vec<Layer<'a>> {
        let at = &self.cells[&cell];
        let columns = self.rows[at.row].columns;
        self.style
            .layers(at.row, at.column, at.column + at.span, columns)
    }

    /// The border a cell in `row`, covering grid columns `start..end`, states
    /// on `side`: the table's outside or inside border there, then each style
    /// part's for the area it covers, then the cell's own.
    fn stated(
        &self,
        own: &Edges<Border>,
        row: usize,
        start: usize,
        end: usize,
        side: Side,
    ) -> Option<Border> {
        self.stated_within(own, 0..self.style.rows, row, start, end, side)
    }

    /// The border a cell states on `side`, as if the table were only `rows`.
    fn stated_within(
        &self,
        own: &Edges<Border>,
        rows: std::ops::Range<usize>,
        row: usize,
        start: usize,
        end: usize,
        side: Side,
    ) -> Option<Border> {
        let columns = self.rows[row].columns;
        let pick = |borders: &TableBorders, area: Area| match side {
            Side::Top if row == area.top => borders.outer.top.clone(),
            Side::Bottom if row + 1 == area.bottom => borders.outer.bottom.clone(),
            Side::Left if start == area.start => borders.outer.left.clone(),
            Side::Right if end >= area.end => borders.outer.right.clone(),
            Side::Top | Side::Bottom => borders.inside_h.clone(),
            Side::Left | Side::Right => borders.inside_v.clone(),
        };
        let whole = Area {
            top: rows.start,
            bottom: rows.end,
            start: 0,
            end: columns,
        };
        let mut stated = pick(&self.props.borders, whole);
        for (part, area) in self.style.parts(row, start, end, columns) {
            for props in self.style.props(part) {
                if let Some(border) = pick(&props.borders, area) {
                    stated = Some(border);
                }
            }
        }
        let own = match side {
            Side::Top => &own.top,
            Side::Bottom => &own.bottom,
            Side::Left => &own.left,
            Side::Right => &own.right,
        };
        own.clone().or(stated)
    }
}

/// What a node's view takes from the table it is in: the table, worked out
/// once, and the formatting the nearest cell's paragraphs take from it.
#[derive(Clone, Copy, Default)]
struct Around<'v, 'a> {
    grid: Option<&'v Grid<'a>>,
    layers: &'v [Layer<'a>],
}

/// A side of a cell, to find the border it states there.
#[derive(Clone, Copy)]
enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

/// The border Word draws where two cells' borders meet, `first` being the
/// border of the cell earlier in reading order: a drawn border over none,
/// then the one that ranks higher, then `first`.
fn settle(first: Option<Border>, second: Option<Border>) -> Option<Border> {
    match (first.filter(Border::drawn), second.filter(Border::drawn)) {
        (Some(first), Some(second)) if rank(&second) > rank(&first) => Some(second),
        (first, second) => first.or(second),
    }
}

/// How a border ranks against another where they meet, by Word's rules: its
/// weight, then its style's place in the list of border styles, later
/// winning, then the darkness of its colour by three measures in turn.
fn rank(border: &Border) -> (u32, usize, Reverse<u32>, Reverse<u32>, Reverse<u32>) {
    const STYLES: [&str; 25] = [
        "single",
        "thick",
        "double",
        "dotted",
        "dashed",
        "dotDash",
        "dotDotDash",
        "triple",
        "thinThickSmallGap",
        "thickThinSmallGap",
        "thinThickThinSmallGap",
        "thinThickMediumGap",
        "thickThinMediumGap",
        "thinThickThinMediumGap",
        "thinThickLargeGap",
        "thickThinLargeGap",
        "thinThickThinLargeGap",
        "wave",
        "doubleWave",
        "dashSmallGap",
        "dashDotStroked",
        "threeDEmboss",
        "threeDEngrave",
        "outset",
        "inset",
    ];
    let place = STYLES.iter().position(|s| *s == border.style);
    let size = border.size_eighths.max(1);
    // The width in eighths of a point times the style's number in the OOXML
    // list, which leaves out dotted and dashed: those weigh 1 at any width.
    let weight = match place {
        Some(3 | 4) => 1,
        Some(i @ 0..=2) => size * (i as u32 + 1),
        Some(i) => size * (i as u32 + 3),
        None => size,
    };
    // No colour, or `auto`, is black.
    let channel = |i: usize| {
        border
            .color
            .as_deref()
            .filter(|c| c.len() == 6)
            .and_then(|c| u32::from_str_radix(&c[i..i + 2], 16).ok())
            .unwrap_or(0)
    };
    let (r, g, b) = (channel(0), channel(2), channel(4));
    (
        weight,
        place.map_or(0, |i| i + 1),
        Reverse(r + b + 2 * g),
        Reverse(b + 2 * g),
        Reverse(g),
    )
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct ListView<'a> {
    pub marker: String,
    pub num_id: &'a str,
    pub level: u8,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub definition: Option<&'a Level>,
}

#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[derive(Debug, Serialize)]
pub struct UnsupportedSummary {
    pub element: String,
    pub support: &'static str,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub reason: Option<&'static str>,
    pub count: usize,
}

impl Document {
    pub fn inspect(&self) -> Inspection<'_> {
        let parts = self
            .package
            .entries()
            .iter()
            .filter(|name| !name.ends_with('/'))
            .map(|name| PartView {
                name,
                content_type: self.package.content_type(name),
                handling: if self.parsed_parts.iter().any(|p| p == name) {
                    "parsed"
                } else {
                    "preserved"
                },
            })
            .collect();
        Inspection {
            format: INSPECT_FORMAT,
            package: PackageView {
                main_part: self.package.main_part(),
                parts,
            },
            commands: &crate::COMMANDS,
            stories: self
                .present_stories()
                .map(|s| {
                    self.view(
                        s.root,
                        None,
                        &mut Vec::new(),
                        &mut BTreeMap::new(),
                        Around::default(),
                    )
                })
                .collect(),
            comments_story: self.comments_story().map(|s| self.stories[s].root),
            settings: &self.settings,
            styles: {
                let unused = self.unused_added_style();
                self.styles
                    .styles
                    .values()
                    .filter(|s| Some(s.id.as_str()) != unused)
                    .collect()
            },
            unsupported: self.unsupported_summary(),
            diagnostics: &self.diagnostics,
        }
    }

    /// One node's view, such as a story's after an edit, if it is in the document.
    pub fn inspect_node(&self, id: NodeId) -> Option<NodeView<'_>> {
        self.attached(id).ok()?;
        self.sibling_views(id, &[]).next()
    }

    /// Consecutive children of an attached node, as they appear in the full inspection.
    pub fn inspect_children(
        &self,
        parent: NodeId,
        range: std::ops::Range<usize>,
    ) -> Option<Vec<NodeView<'_>>> {
        let children = self.attached(parent).ok()?.children.get(range)?;
        Some(match children.split_first() {
            Some((&first, rest)) => self.sibling_views(first, rest).collect(),
            None => Vec::new(),
        })
    }

    fn sibling_views<'d>(
        &'d self,
        first: NodeId,
        rest: &'d [NodeId],
    ) -> impl Iterator<Item = NodeView<'d>> + 'd {
        let siblings = std::iter::once(first).chain(rest.iter().copied());
        let mut counts = BTreeMap::new();
        let mut open = Vec::new();
        let story = &self.stories[self.n(first).story as usize];
        if first != story.root {
            let numbered = siblings.clone().any(|id| {
                std::iter::once(id)
                    .chain(self.descendant_ids(id))
                    .any(|n| self.list_ref(n).is_some())
            });
            if numbered || story.comments {
                for prior in self.descendant_ids(story.root).take_while(|&n| n != first) {
                    if story.comments {
                        self.pass_comment_mark(prior, &mut open);
                    }
                    if numbered {
                        if let Some(num) = self.list_ref(prior) {
                            self.advance_list(num, &mut counts);
                        }
                    }
                }
            }
        }
        // Rows and cells need their enclosing table, and text in a cell the
        // formatting it takes from that table. Inline nodes need offsets from
        // their enclosing paragraph. Siblings share all three.
        let parent = self.n(first).parent;
        let in_table = |p: &NodeId| {
            let parent = self.n(*p);
            matches!(parent.kind, NodeKind::Table(_) | NodeKind::Row(_))
                || parent.preserved_cells.is_some()
        };
        let grid = parent
            .filter(in_table)
            .and_then(|p| self.ancestor(p, |kind| matches!(kind, NodeKind::Table(_))))
            .map(|table| self.grid(table));
        let layers = parent.map(|p| self.table_layers(p)).unwrap_or_default();
        let offsets = parent
            .and_then(|p| self.paragraph_of(p))
            .map(|paragraph| self.paragraph_text_and_offsets(paragraph).1);
        siblings.map(move |id| {
            let around = Around {
                grid: grid.as_ref(),
                layers: &layers,
            };
            self.view(id, offsets.as_ref(), &mut open, &mut counts, around)
        })
    }

    pub fn inspect_json(&self) -> serde_json::Value {
        serde_json::to_value(self.inspect()).expect("inspection serializes")
    }

    /// Opens or closes a comment's range at its marker.
    fn pass_comment_mark<'d>(&'d self, id: NodeId, open: &mut Vec<&'d str>) {
        match self.comment_mark(id) {
            Some((Mark::Start, comment)) => open.push(comment),
            Some((Mark::End, comment)) => open.retain(|c| *c != comment),
            _ => {}
        }
    }

    /// A cell's row, past a content control around cells.
    fn cell_row(&self, cell: NodeId) -> NodeId {
        let parent = self.n(cell).parent.expect("a cell is in a row");
        match self.n(parent).kind {
            NodeKind::ContentControl { .. } => self
                .n(parent)
                .parent
                .expect("a control around cells is in a row"),
            _ => parent,
        }
    }

    /// A table's style, properties, rows and cell placements.
    fn grid(&self, table: NodeId) -> Grid<'_> {
        let rows: Vec<GridRow> = self
            .rows(table)
            .map(|row| {
                let slots = self.grid_cells(row);
                GridRow {
                    columns: self.row_columns(row, &slots),
                    slots,
                }
            })
            .collect();
        Grid {
            style: self.table_style(table),
            props: self.table_props(table),
            cells: self.cell_placements(&rows),
            rows,
        }
    }

    fn cell_placements(&self, rows: &[GridRow]) -> BTreeMap<NodeId, CellPlacement> {
        let mut cells = BTreeMap::<NodeId, CellPlacement>::new();
        let mut above = BTreeMap::new();
        for (index, row) in rows.iter().enumerate() {
            let mut ongoing = BTreeMap::new();
            for cell in &row.slots {
                let coverage = (cell.start, cell.span);
                let visible = matches!(self.n(cell.owner).kind, NodeKind::Cell(_));
                let mut rows = 1;
                match cell.merge {
                    Some("restart") if visible => {
                        ongoing.insert(coverage, cell.owner);
                    }
                    Some("continue") => {
                        if let Some(&head) = above.get(&coverage) {
                            let placement = cells.get_mut(&head).expect("visible merge start");
                            placement.rows += 1;
                            placement.terminal = cell.owner;
                            ongoing.insert(coverage, head);
                            rows = 0;
                        }
                    }
                    _ => {}
                }
                if visible {
                    cells.insert(
                        cell.owner,
                        CellPlacement {
                            column: cell.start,
                            rows,
                            span: cell.span,
                            row: index,
                            terminal: cell.owner,
                        },
                    );
                }
            }
            above = ongoing;
        }
        cells
    }

    fn advance_list<'counts, 'doc>(
        &'doc self,
        num: &'doc crate::NumRef,
        counts: &'counts mut BTreeMap<&'doc str, Vec<u32>>,
    ) -> Option<(&'doc Level, &'counts [u32])> {
        let level = self.numbering.level(num)?;
        let counters = counts.entry(&num.num_id).or_default();
        let i = usize::from(num.level);
        if let Some(n) = counters.get_mut(i) {
            *n = n.saturating_add(1);
            counters.truncate(i + 1);
        } else {
            for j in counters.len()..=i {
                let start = self
                    .numbering
                    .level(&crate::NumRef {
                        num_id: num.num_id.clone(),
                        level: j as u8,
                    })
                    .map_or(1, |d| d.start);
                counters.push(start);
            }
        }
        Some((level, counters))
    }

    fn list_marker<'d>(
        &'d self,
        num: &'d crate::NumRef,
        counts: &mut BTreeMap<&'d str, Vec<u32>>,
    ) -> String {
        let Some((level, counters)) = self.advance_list(num, counts) else {
            return "•".into();
        };
        if level.format == "bullet" {
            return if level.text.is_empty() {
                "•".into()
            } else {
                level.text.clone()
            };
        }
        let mut marker = String::new();
        let mut chars = level.text.chars().peekable();
        while let Some(c) = chars.next() {
            if c == '%' {
                if let Some(d @ '1'..='9') = chars.peek().copied() {
                    chars.next();
                    let j = (d as u8 - b'1') as usize;
                    if let Some(&value) = counters.get(j) {
                        let format = self
                            .numbering
                            .level(&crate::NumRef {
                                num_id: num.num_id.clone(),
                                level: j as u8,
                            })
                            .map_or("decimal", |d| d.format.as_str());
                        marker.push_str(&crate::format_number(value, format));
                    }
                    continue;
                }
            }
            marker.push(c);
        }
        marker
    }

    fn view<'d>(
        &'d self,
        id: NodeId,
        offsets: Option<&BTreeMap<NodeId, usize>>,
        open: &mut Vec<&'d str>,
        counts: &mut BTreeMap<&'d str, Vec<u32>>,
        around: Around<'_, 'd>,
    ) -> NodeView<'d> {
        let node = &self.nodes[id.index()];
        self.pass_comment_mark(id, open);
        let mut view = NodeView {
            id,
            kind: &node.kind,
            support: node.support.label(),
            reason: node.support.reason(),
            placeholder_content: node.support.is_placeholder_content(),
            paragraph_text: None,
            offset: offsets.and_then(|o| o.get(&id).copied()),
            heading_level: None,
            effective_style: None,
            list: None,
            field: None,
            page_field: None,
            comments: Vec::new(),
            resolved: None,
            children: Vec::new(),
        };
        let mut own_offsets = None;
        let mut grid = None;
        let mut cell_layers = None;
        match &node.kind {
            NodeKind::Paragraph(info) => {
                let (text, map) = self.paragraph_text_and_offsets(id);
                view.paragraph_text = Some(text);
                own_offsets = Some(map);
                view.heading_level = self.heading_level(id);
                view.effective_style = self.paragraph_style(id);
                view.list = self.list_ref(id).map(|num| ListView {
                    marker: self.list_marker(num, counts),
                    num_id: &num.num_id,
                    level: num.level,
                    definition: self.numbering.level(num),
                });
                view.resolved = Some(Resolved::Paragraph {
                    effective: self.effective_paragraph_in(id, around.layers),
                    mark: self.resolve_run_in(
                        Some(id),
                        around.layers,
                        info.mark_run.as_ref().map(|m| &m.info),
                    ),
                });
            }
            NodeKind::Run(info) => {
                view.comments = open.clone();
                let paragraph = self.ancestor(id, |k| matches!(k, NodeKind::Paragraph(_)));
                view.resolved = Some(Resolved::Run {
                    effective: self.resolve_run_in(paragraph, around.layers, Some(info)),
                })
            }
            NodeKind::Text { .. } => {
                let field = self.fields.results.get(&id);
                let info = field.and_then(|field| Some((*field, self.fields.fields.get(field)?)));
                if let Some((field, info)) = info {
                    view.field = Some(&info.instruction);
                    view.page_field = info.page_field(field);
                }
            }
            NodeKind::Table(_) => grid = Some(self.grid(id)),
            NodeKind::Cell(_) => {
                let grid = around.grid.expect("a cell is in a table");
                view.resolved = Some(self.resolve_cell(grid, id));
                cell_layers = Some(grid.layers(id));
            }
            _ => {}
        }
        let offsets = own_offsets.as_ref().or(offsets);
        let inner = Around {
            grid: grid.as_ref().or(around.grid),
            layers: cell_layers.as_deref().unwrap_or(around.layers),
        };
        view.children = node
            .children
            .iter()
            .map(|&c| self.view(c, offsets, open, counts, inner))
            .collect();
        if let Some(grid) = grid {
            view.resolved = Some(Resolved::Table {
                indent_twips: grid.props.indent,
                alignment: match grid.props.alignment.as_deref() {
                    Some("center") => "center",
                    Some("right" | "end") => "right",
                    _ => "left",
                },
                cells: grid.cells,
            });
        }
        view
    }

    /// The items in the document that commands edit only partly or not at
    /// all; removed ones, which undo can bring back, are not counted.
    fn unsupported_summary(&self) -> Vec<UnsupportedSummary> {
        let mut counts: BTreeMap<(String, &'static str, Option<&'static str>), usize> =
            BTreeMap::new();
        let nodes = self
            .present_stories()
            .flat_map(|s| self.descendants(s.root));
        for node in nodes.map(|id| &self.nodes[id.index()]) {
            let element = match &node.kind {
                NodeKind::Opaque { element, .. } => element.clone(),
                NodeKind::Marker { element, .. } => element.clone(),
                NodeKind::Revision(info) => format!("w:{}", info.change),
                NodeKind::ContentControl { .. } => "w:sdt".to_string(),
                NodeKind::Field { .. } => "w:fldSimple".to_string(),
                NodeKind::Drawing(_) => "w:drawing".to_string(),
                _ => continue,
            };
            *counts
                .entry((element, node.support.label(), node.support.reason()))
                .or_default() += 1;
        }
        counts
            .into_iter()
            .map(|((element, support, reason), count)| UnsupportedSummary {
                element,
                support,
                reason,
                count,
            })
            .collect()
    }

    /// The body story's top-level blocks.
    pub fn blocks(&self) -> &[NodeId] {
        self.stories
            .iter()
            .find(|s| {
                matches!(
                    self.nodes[s.root.index()].kind,
                    NodeKind::Story {
                        story: StoryKind::Body,
                        ..
                    }
                )
            })
            .map(|s| self.nodes[s.root.index()].children.as_slice())
            .unwrap_or(&[])
    }

    /// Every node below `id`, in document order, excluding `id`.
    pub fn descendants(&self, id: NodeId) -> Vec<NodeId> {
        self.descendant_ids(id).collect()
    }

    pub(crate) fn descendant_ids(&self, id: NodeId) -> impl Iterator<Item = NodeId> + '_ {
        let mut stack = vec![self.n(id).children.iter()];
        std::iter::from_fn(move || loop {
            if let Some(&next) = stack.last_mut()?.next() {
                let children = &self.n(next).children;
                if !children.is_empty() {
                    stack.push(children.iter());
                }
                return Some(next);
            }
            stack.pop();
        })
    }

    /// Every paragraph in every story, tables included, in document order.
    pub fn paragraphs(&self) -> Vec<NodeId> {
        self.stories
            .iter()
            .flat_map(|s| self.descendants(s.root))
            .filter(|id| matches!(self.nodes[id.index()].kind, NodeKind::Paragraph(_)))
            .collect()
    }

    /// A paragraph's text, a text-like node's text, or the paragraph texts of
    /// any other node joined by newlines.
    pub fn text(&self, id: NodeId) -> Option<String> {
        let node = self.nodes.get(id.index())?;
        Some(match &node.kind {
            NodeKind::Paragraph(_) => self.paragraph_text_and_offsets(id).0,
            NodeKind::Text { text }
            | NodeKind::DeletedText { text }
            | NodeKind::FieldCode { text } => text.clone(),
            _ => {
                let paragraphs: Vec<String> = self
                    .descendants(id)
                    .into_iter()
                    .filter(|d| matches!(self.nodes[d.index()].kind, NodeKind::Paragraph(_)))
                    .map(|p| self.paragraph_text_and_offsets(p).0)
                    .collect();
                paragraphs.join("\n")
            }
        })
    }

    fn paragraph_text_and_offsets(&self, id: NodeId) -> (String, BTreeMap<NodeId, usize>) {
        let mut text = String::new();
        let mut offsets = BTreeMap::new();
        self.collect_text(id, &mut text, &mut 0, &mut offsets);
        (text, offsets)
    }

    fn collect_text(
        &self,
        id: NodeId,
        text: &mut String,
        chars: &mut usize,
        offsets: &mut BTreeMap<NodeId, usize>,
    ) {
        for &c in &self.nodes[id.index()].children {
            match &self.nodes[c.index()].kind {
                NodeKind::Text { text: t } => {
                    offsets.insert(c, *chars);
                    *chars += t.chars().count();
                    text.push_str(t);
                }
                NodeKind::Tab => {
                    *chars += 1;
                    text.push('\t');
                }
                NodeKind::Break { .. } => {
                    *chars += 1;
                    text.push('\n');
                }
                // The source of a move reads as deleted once changes are accepted.
                NodeKind::Revision(r) if r.change == "moveFrom" || r.change == "del" => {}
                _ => self.collect_text(c, text, chars, offsets),
            }
        }
    }

    pub(crate) fn paragraph_style(&self, id: NodeId) -> Option<&str> {
        match &self.nodes[id.index()].kind {
            NodeKind::Paragraph(info) => info
                .style
                .as_deref()
                .filter(|id| {
                    self.styles
                        .styles
                        .get(*id)
                        .is_some_and(|s| s.kind == "paragraph")
                })
                .or_else(|| self.styles.default_paragraph_style().map(|s| s.id.as_str())),
            _ => None,
        }
    }

    pub fn heading_level(&self, id: NodeId) -> Option<u8> {
        let NodeKind::Paragraph(info) = &self.nodes[id.index()].kind else {
            return None;
        };
        let chain = self
            .paragraph_style(id)
            .map(|s| self.styles.chain(s))
            .unwrap_or_default();
        let outline = info
            .props
            .outline_level
            .or_else(|| chain.iter().rev().find_map(|s| s.paragraph.outline_level));
        if let Some(level) = outline {
            return (level < 9).then_some(level + 1);
        }
        let name = chain.last()?.name.as_deref()?.to_ascii_lowercase();
        if name == "title" {
            return Some(1);
        }
        name.strip_prefix("heading ")?
            .parse()
            .ok()
            .filter(|l| (1..=9).contains(l))
    }

    pub(crate) fn list_ref(&self, id: NodeId) -> Option<&crate::ir::NumRef> {
        let NodeKind::Paragraph(info) = &self.nodes[id.index()].kind else {
            return None;
        };
        let num = info
            .props
            .numbering
            .as_ref()
            .or_else(|| self.style_numbering(id))?;
        // numId 0 removes numbering a style would otherwise apply.
        (num.num_id != "0").then_some(num)
    }

    /// The nearest ancestor of a kind, `id` included.
    pub(crate) fn ancestor(&self, id: NodeId, kind: fn(&NodeKind) -> bool) -> Option<NodeId> {
        std::iter::successors(Some(id), |id| self.nodes[id.index()].parent)
            .find(|id| kind(&self.nodes[id.index()].kind))
    }

    fn layers<'d>(&'d self, paragraph: NodeId, table: &[Layer<'d>]) -> Layers<'d> {
        let style = self.paragraph_style(paragraph);
        let chain: Vec<Layer> = style
            .map(|s| self.styles.chain(s))
            .unwrap_or_default()
            .into_iter()
            .map(Layer::from)
            .collect();
        let table = table.to_vec();
        // A table style applies before the paragraph style, except that Word
        // lets it override the default paragraph style. Toggle properties
        // combine across the two levels in either order.
        let default = self.styles.default_paragraph_style().map(|s| s.id.as_str());
        if style.is_some() && style == default {
            Layers {
                before: Vec::new(),
                chain,
                after: table,
            }
        } else {
            Layers {
                before: table,
                chain,
                after: Vec::new(),
            }
        }
    }

    /// Paragraph formatting after document defaults, the table and paragraph
    /// styles, the numbering level and direct formatting, with Word's
    /// defaults where none of them states a property.
    pub fn effective_paragraph(&self, paragraph: NodeId) -> EffectiveParagraph {
        self.effective_paragraph_in(paragraph, &self.table_layers(paragraph))
    }

    /// A paragraph's formatting, given what it takes from its table.
    fn effective_paragraph_in<'d>(
        &'d self,
        paragraph: NodeId,
        table: &[Layer<'d>],
    ) -> EffectiveParagraph {
        let mut props = self.styles.default_paragraph.clone();
        if let NodeKind::Paragraph(info) = &self.nodes[paragraph.index()].kind {
            let layers = self.layers(paragraph, table);
            let level = self
                .list_ref(paragraph)
                .and_then(|num| self.numbering.level(num))
                .map(|l| &l.paragraph);
            // A list's level sits just below whatever applied the list: the
            // paragraph style, or the paragraph itself.
            let direct_list = info.props.numbering.is_some();
            for s in &layers.before {
                props.overlay(s.paragraph);
            }
            if let Some(level) = level.filter(|_| !direct_list) {
                props.overlay(level);
            }
            for s in layers.chain.iter().chain(&layers.after) {
                props.overlay(s.paragraph);
            }
            if let Some(level) = level.filter(|_| direct_list) {
                props.overlay(level);
            }
            props.overlay(&info.props);
        }
        EffectiveParagraph::of(props)
    }

    /// Run formatting after document defaults, the table and paragraph
    /// styles, the character style chain and direct formatting.
    pub fn effective_run_props(&self, run: NodeId) -> RunProps {
        let NodeKind::Run(info) = &self.nodes[run.index()].kind else {
            return self.resolve_run(None, None);
        };
        let paragraph = self.ancestor(run, |k| matches!(k, NodeKind::Paragraph(_)));
        self.resolve_run(paragraph, Some(info))
    }

    /// A run's formatting in a paragraph, with Word's font and size where
    /// nothing states one. The paragraph mark resolves as a run does.
    pub(crate) fn resolve_run(&self, paragraph: Option<NodeId>, run: Option<&RunInfo>) -> RunProps {
        let table = paragraph.map(|p| self.table_layers(p)).unwrap_or_default();
        self.resolve_run_in(paragraph, &table, run)
    }

    /// A run's formatting, given what its paragraph takes from its table.
    fn resolve_run_in<'d>(
        &'d self,
        paragraph: Option<NodeId>,
        table: &[Layer<'d>],
        run: Option<&RunInfo>,
    ) -> RunProps {
        let defaults = &self.styles.default_run;
        let mut props = defaults.clone();
        if let Some(layers) = paragraph.map(|p| self.layers(p, table)) {
            for level in [&layers.before, &layers.chain, &layers.after] {
                props.apply_style(defaults, level.iter().map(|s| s.run));
            }
        }
        if let Some(run) = run {
            if let Some(style) = &run.style {
                // Word applies nothing when a run names a style of another type.
                let chain = self.styles.chain(style);
                if chain.last().is_some_and(|s| s.kind == "character") {
                    props.apply_style(defaults, chain.into_iter().map(|s| &s.run));
                }
            }
            props.overlay(&run.props);
        }
        props
            .font
            .get_or_insert_with(|| "Times New Roman".to_string());
        props.size_half_points.get_or_insert(20);
        // Nearly every resolved run has the same family in both slots, and
        // repeating it on each run grows the inspection by about 5%.
        if props.high_ansi_font == props.font {
            props.high_ansi_font = None;
        }
        props
    }

    /// The chain of the style a table names. Word applies no table style when
    /// the table names a style of another type.
    fn named_table_style(&self, info: &TableInfo) -> Vec<&Style> {
        info.style
            .as_deref()
            .map(|style| self.styles.chain(style))
            .filter(|chain| chain.last().is_some_and(|s| s.kind == "table"))
            .unwrap_or_default()
    }

    /// A table's properties over its style chain's.
    fn table_props(&self, table: NodeId) -> TableProps {
        let mut props = TableProps::default();
        if let NodeKind::Table(info) = &self.nodes[table.index()].kind {
            let mut chain = self.named_table_style(info);
            for s in &chain {
                props.overlay(&s.table);
            }
            // Only the indent and margins take the implicit default table style here. The other
            // properties still use the explicit style chain.
            if chain.is_empty() {
                chain = self
                    .styles
                    .default_table_style()
                    .map(|style| self.styles.chain(&style.id))
                    .unwrap_or_default();
            }
            props.indent = None;
            props.cell_margins = Edges::default();
            for s in chain {
                if s.name
                    .as_deref()
                    .is_some_and(|name| name.eq_ignore_ascii_case("Normal Table"))
                {
                    // Word uses the built-in indent and margins even if its saved style
                    // definition differs.
                    props.indent = Some(0);
                    props.cell_margins = Edges {
                        top: Some(0),
                        left: Some(108),
                        bottom: Some(0),
                        right: Some(108),
                    };
                } else {
                    props.indent = s.table.indent.or(props.indent);
                    props.cell_margins.overlay(&s.table.cell_margins);
                }
            }
            props.overlay(&info.props);
        }
        props
    }

    /// A table's style chain and options, and how many rows head it.
    fn table_style(&self, table: NodeId) -> TableStyle<'_> {
        let NodeKind::Table(info) = &self.n(table).kind else {
            unreachable!("a table");
        };
        let chain = self.named_table_style(info);
        let header = self
            .rows(table)
            .take_while(|&r| matches!(&self.n(r).kind, NodeKind::Row(row) if row.header))
            .count();
        let band = |size: fn(&Style) -> Option<usize>| {
            chain.iter().rev().find_map(|s| size(s)).unwrap_or(1)
        };
        TableStyle {
            look: info.look,
            rows: self.rows(table).count(),
            header: header.max(1),
            repeated: header,
            row_band: band(|s| s.row_band),
            column_band: band(|s| s.column_band),
            chain,
        }
    }

    /// A row's grid slots, each content control around cells replaced by the
    /// cell it holds there.
    fn grid_cells(&self, row: NodeId) -> Vec<CellSlot<'_>> {
        let mut inside = BTreeMap::<NodeId, usize>::new();
        self.row_geometry(row)
            .into_iter()
            .map(|mut slot| {
                if matches!(self.n(slot.owner).kind, NodeKind::ContentControl { .. }) {
                    let at = inside.entry(slot.owner).or_default();
                    if let Some(&held) = self.n(slot.owner).children.get(*at) {
                        slot.owner = held;
                    }
                    *at += 1;
                }
                slot
            })
            .collect()
    }

    /// The grid columns of a row, as every table reader counts them.
    fn row_columns(&self, row: NodeId, slots: &[CellSlot]) -> usize {
        let columns = slots.last().map_or(0, |slot| slot.start + slot.span);
        match &self.n(row).kind {
            NodeKind::Row(info) => {
                columns.max(info.grid_before as usize) + info.grid_after as usize
            }
            _ => columns,
        }
    }

    /// The formatting the paragraphs of the cell around `node`, if any, take
    /// from its table's style, without working out the rest of the table.
    fn table_layers(&self, node: NodeId) -> Vec<Layer<'_>> {
        let Some(cell) = self.ancestor(node, |k| matches!(k, NodeKind::Cell(_))) else {
            return Vec::new();
        };
        let row = self.cell_row(cell);
        let table = self.n(row).parent.expect("a row is in a table");
        let slots = self.grid_cells(row);
        let slot = slots
            .iter()
            .find(|slot| slot.owner == cell)
            .expect("a cell has a slot in its row");
        let index = self.rows(table).position(|r| r == row).unwrap_or(0);
        let columns = self.row_columns(row, &slots);
        self.table_style(table)
            .layers(index, slot.start, slot.start + slot.span, columns)
    }

    /// A cell's borders, fill, margins and alignment from its table's style,
    /// the parts of the style it takes, its table and itself. A side the
    /// cell shares with one neighbour along all its length takes whichever of
    /// the two cells' borders Word draws there.
    fn resolve_cell(&self, grid: &Grid, cell: NodeId) -> Resolved {
        let NodeKind::Cell(info) = &self.nodes[cell.index()].kind else {
            unreachable!("a cell");
        };
        let at = &grid.cells[&cell];
        let (top, start, end) = (at.row, at.column, at.column + at.span);
        let bottom = top + at.rows.max(1) - 1;
        // A continuation inside an opaque wrapper supplies its row but has no
        // modelled cell borders.
        let mut own = info.props.borders.clone();
        if let NodeKind::Cell(last) = &self.n(at.terminal).kind {
            own.bottom.clone_from(&last.props.borders.bottom);
        }
        // The border that the cell `found` picks in `row` states on `side`.
        let neighbour = |row: usize, side: Side, found: &dyn Fn(&CellSlot) -> bool| {
            let slot = grid.rows.get(row)?.slots.iter().find(|s| found(s))?;
            let own = match &self.n(slot.owner).kind {
                NodeKind::Cell(info) => info.props.borders.clone(),
                _ => Edges::default(),
            };
            grid.stated(&own, row, slot.start, slot.start + slot.span, side)
        };
        let mine = |row: usize, side: Side| grid.stated(&own, row, start, end, side);
        let own_borders = Edges {
            top: mine(top, Side::Top),
            left: mine(top, Side::Left),
            bottom: mine(bottom, Side::Bottom),
            right: mine(top, Side::Right),
        };
        let at_break =
            |row: usize, side: Side| grid.stated_within(&own, row..row + 1, row, start, end, side);
        let break_borders = Edges {
            top: at_break(top, Side::Top),
            bottom: at_break(bottom, Side::Bottom),
            left: None,
            right: None,
        };
        let repeated = grid.style.repeated;
        let below_header = |own: Option<Border>| {
            (repeated > 0 && top >= repeated).then(|| {
                let header = neighbour(repeated - 1, Side::Bottom, &|s| {
                    s.start <= start && end <= s.start + s.span
                });
                settle(header, own)
            })
        };
        let header_border = below_header(own_borders.top.clone());
        let middle_borders = (bottom > top).then(|| {
            let row = top + 1;
            let none = Edges::default();
            let at_break =
                |side: Side| grid.stated_within(&none, row..row + 1, row, start, end, side);
            Box::new(MiddleBorders {
                top: at_break(Side::Top),
                bottom: at_break(Side::Bottom),
                header: below_header(grid.stated(&none, row, start, end, Side::Top)).flatten(),
            })
        });
        // A side across several cells keeps the cell's own border, and each of
        // those cells settles its part of the edge with it.
        let spans = |s: &CellSlot| s.start <= start && end <= s.start + s.span;
        let one_row = top == bottom;
        let borders = Edges {
            top: settle(
                top.checked_sub(1)
                    .and_then(|above| neighbour(above, Side::Bottom, &spans)),
                own_borders.top.clone(),
            ),
            bottom: settle(
                own_borders.bottom.clone(),
                neighbour(bottom + 1, Side::Top, &spans),
            ),
            left: settle(
                one_row
                    .then(|| neighbour(top, Side::Right, &|s| s.start + s.span == start))
                    .flatten(),
                own_borders.left.clone(),
            ),
            right: settle(
                own_borders.right.clone(),
                one_row
                    .then(|| neighbour(top, Side::Left, &|s| s.start == end))
                    .flatten(),
            ),
        };
        let columns = grid.rows[top].columns;
        let mut shading = grid.props.shading.clone();
        for (part, _) in grid.style.parts(top, start, end, columns) {
            for props in grid.style.props(part) {
                if props.shading.is_some() {
                    shading.clone_from(&props.shading);
                }
            }
        }
        if info.props.shading.is_some() {
            shading.clone_from(&info.props.shading);
        }
        let mut margins = Edges {
            top: Some(0),
            left: Some(0),
            bottom: Some(0),
            right: Some(0),
        };
        margins.overlay(&grid.props.cell_margins);
        margins.overlay(&info.props.margins);
        Resolved::Cell {
            borders,
            own_borders: Box::new(own_borders),
            break_borders: Box::new(break_borders),
            header_border: header_border.flatten().map(Box::new),
            middle_borders,
            shading: shading.filter(|fill| fill != "auto"),
            margins_twips: margins,
            vertical_align: match info.props.vertical_align.as_deref() {
                Some("center") => "center",
                Some("bottom") => "bottom",
                _ => "top",
            },
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn border(style: &str, size_eighths: u32, color: &str) -> Option<Border> {
        Some(Border {
            style: style.into(),
            size_eighths,
            color: Some(color.into()),
        })
    }

    #[test]
    fn dotted_and_dashed_borders_weigh_one_at_any_width() {
        let single = border("single", 8, "000000");
        assert_eq!(
            settle(border("dotted", 24, "000000"), single.clone()),
            single
        );
        assert_eq!(
            settle(border("dashed", 24, "000000"), single.clone()),
            single
        );
    }

    #[test]
    fn borders_of_equal_weight_settle_the_same_from_either_cell() {
        let later = |a: Option<Border>, b: Option<Border>| {
            assert_eq!(settle(a.clone(), b.clone()), b);
            assert_eq!(settle(b.clone(), a), b, "from either cell");
        };
        later(
            border("single", 12, "000000"),
            border("double", 4, "000000"),
        );
        later(border("single", 12, "000000"), border("thick", 6, "000000"));
        later(
            border("dotDotDash", 10, "000000"),
            border("triple", 9, "000000"),
        );
        later(
            border("single", 1, "000000"),
            border("dotted", 24, "000000"),
        );
        let red = border("single", 8, "FF0000");
        let blue = border("single", 8, "0000FF");
        assert_eq!(
            settle(red.clone(), blue.clone()),
            red,
            "red and blue tie on R + B + 2G, and red has less B + 2G"
        );
        assert_eq!(settle(blue, red.clone()), red);
    }

    #[test]
    fn a_border_that_draws_nothing_gives_way_to_the_other() {
        let thin = border("single", 4, "000000");
        assert_eq!(settle(border("nil", 0, "auto"), thin.clone()), thin);
        assert_eq!(settle(thin.clone(), border("none", 0, "auto")), thin);
    }
}
