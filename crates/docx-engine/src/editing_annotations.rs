//! Comment payloads have logical identities; Word numbers are export choices.
//! The paired range activates a comment. Payloads are immutable, so a reply
//! retains its parent even if that parent's author undoes the original add.
use super::*;
use crate::flow::Slot;
use crate::ids;
#[derive(Clone, serde::Serialize, serde::Deserialize)]
struct Value {
    text: String,
    by: Track,
    initials: Option<String>,
    wanted: Option<u32>,
    parent: Option<Parent>,
    /// Made on selected text in a content control. Such a comment goes
    /// when none of that text is left, as in Word, so the emptied control
    /// reads as the file has it and shows its placeholder.
    control_text: bool,
}
#[derive(Clone, serde::Serialize, serde::Deserialize)]
enum Parent {
    Source(String),
    Created(String),
}
#[derive(Clone, Default)]
pub(super) struct Comments {
    pub edges: BTreeMap<usize, Vec<(u32, bool)>>,
    pub names: HashMap<String, String>,
    originals: HashMap<u32, [NodeId; 3]>,
    file_marks: HashMap<NodeId, Vec<(usize, NodeId)>>,
    // A retained root takes the range of its first active reply.
    retained: HashMap<String, String>,
}
/// The source nodes remain the authority for marker XML and comment threads.
#[derive(Default)]
pub(super) struct SourceRanges {
    originals: HashMap<u32, [NodeId; 3]>,
    file_marks: HashMap<NodeId, Vec<(usize, NodeId)>>,
    pub stretches: HashMap<NodeId, Vec<(usize, usize, String)>>,
    value_comments: HashSet<u32>,
}

impl SourceRanges {
    pub fn read(doc: &Document, paragraphs: &mut [(NodeId, Vec<Run>)]) -> Self {
        use crate::comments::Mark;
        let mut result = Self::default();
        if doc.source_ids.comments.is_empty() {
            return result;
        }
        let mut markers = BTreeMap::<u32, Vec<(Mark, usize, usize, NodeId)>>::new();
        let mut fields = Vec::new();
        for (p, (_, runs)) in paragraphs.iter().enumerate() {
            for (i, run) in runs.iter().enumerate() {
                if matches!(run.text.first(), Some(Inline::FieldEdge { .. })) {
                    fields.push((p, i));
                }
                let [Inline::Source { node, .. }] = run.text.as_slice() else {
                    continue;
                };
                let Some((kind, number)) = doc.comment_mark(*node) else {
                    continue;
                };
                let Ok(id) = number.parse() else { continue };
                if kind == Mark::Reference && doc.n(run.id).children.as_slice() != [*node] {
                    continue;
                }
                markers.entry(id).or_default().push((kind, p, i, run.id));
            }
        }
        if fields.is_empty() {
            return result;
        }
        let mut omit = HashSet::new();
        let mut ranges = Vec::new();
        for (id, marks) in markers {
            let pick = |kind| {
                marks
                    .iter()
                    .find(|m| m.0 == kind)
                    .map(|m| ((m.1, m.2), m.3))
            };
            let (Some((a, start)), Some((b, end)), Some((r, reference))) =
                (pick(Mark::Start), pick(Mark::End), pick(Mark::Reference))
            else {
                continue;
            };
            if marks.len() != 3
                || r.0 != b.0
                || a > b
                || doc.n(start).story != doc.n(end).story
                || doc.find_comment(&id.to_string()).is_none()
            {
                continue;
            }
            let field = |node| {
                doc.ancestor(node, |k| matches!(k, NodeKind::ContentControl { .. }))
                    .filter(|id| doc.paragraph_of(*id).is_some())
            };
            let first = field(start);
            if first.is_none()
                && field(end).is_none()
                && !fields
                    .get(fields.partition_point(|edge| *edge < a))
                    .is_some_and(|edge| *edge <= b)
            {
                continue;
            }
            result.originals.insert(id, [start, end, reference]);
            omit.extend([start, end, reference]);
            ranges.push((id, a, b, r, first.is_some() && first == field(end)));
        }
        if ranges.is_empty() {
            return result;
        }
        let offsets: Vec<Vec<usize>> = paragraphs
            .iter()
            .map(|(_, runs)| {
                let mut at = 1;
                let mut offsets = Vec::with_capacity(runs.len() + 1);
                for r in runs {
                    offsets.push(at);
                    if !omit.contains(&r.id) {
                        at += r.text.len();
                    }
                }
                offsets.push(at);
                offsets
            })
            .collect();
        for (id, (a, i), (b, j), r, in_field) in ranges {
            for ((p, k), node) in [(a, i), (b, j), r].into_iter().zip(result.originals[&id]) {
                result
                    .file_marks
                    .entry(paragraphs[p].0)
                    .or_default()
                    .push((offsets[p][k] - 1, node));
            }
            for p in a..=b {
                let first = if p == a { offsets[p][i] } else { 1 };
                let end = if p == b {
                    offsets[p][j]
                } else {
                    *offsets[p].last().unwrap()
                };
                result.stretches.entry(paragraphs[p].0).or_default().push((
                    first,
                    end - first,
                    format!("source/{id}"),
                ));
                if in_field && end > first {
                    result.value_comments.insert(id);
                }
            }
        }
        for (_, runs) in paragraphs {
            runs.retain(|r| !omit.contains(&r.id));
        }
        result
    }
}

impl View {
    /// Maps the current Word numbers to stable draft targets.
    pub fn comment_identities(&self) -> HashMap<String, String> {
        self.document
            .comments()
            .map(|node| {
                let number = self.document.comment_id(node);
                let identity = self
                    .comments
                    .names
                    .get(number)
                    .cloned()
                    .unwrap_or_else(|| format!("source/{number}"));
                (number.to_owned(), identity)
            })
            .collect()
    }
}

impl View {
    /// The selected part of each paragraph between two points, in the order
    /// the paragraphs are shown. A selection that holds no text keeps its ends.
    fn comment_stretches(
        &self,
        from: &Point,
        to: &Point,
        paragraphs: &[NodeId],
        command: &'static str,
    ) -> Result<Vec<(usize, usize)>, SessionError> {
        let unsupported = |reason| SessionError::Unsupported { command, reason };
        let from = self.position(from).map_err(unsupported)?;
        let to = self.position(to).map_err(unsupported)?;
        let stretches = self
            .paragraph_stretches(from, to, paragraphs)
            .ok_or_else(|| unsupported("the selection is outside its paragraph"))?;
        if stretches.is_empty() {
            let mut ends = vec![(from, from)];
            if to != from {
                ends.push((to, to));
            }
            return Ok(ends);
        }
        Ok(stretches.into_iter().map(|r| (r.start, r.end)).collect())
    }

    /// A range on a field value expires with its text, as does a range on block control text.
    fn on_control_text(&self, stretches: &[(usize, usize)]) -> bool {
        stretches.iter().any(|&(from, to)| {
            from < to
                && (self
                    .field_at(from)
                    .is_some_and(|id| self.field_at(to) == Some(id))
                    || self.point_at(from).is_some_and(|(paragraph, _)| {
                        self.document
                            .ancestor(paragraph, |kind| {
                                matches!(kind, NodeKind::ContentControl { .. })
                            })
                            .is_some()
                    }))
        })
    }
}

/// Paired anchors in storage order. Replies read them only when submitted.
fn comment_pairs<'a>(
    slots: impl Iterator<Item = &'a Slot>,
) -> Result<BTreeMap<String, Vec<(usize, usize)>>, SessionError> {
    let mut parts = BTreeMap::<String, Vec<(usize, usize)>>::new();
    let mut open = HashMap::new();
    let mut at = 0;
    for slot in slots {
        match slot {
            s if s.occupies_position() => at += 1,
            Slot::Open(pair, span) if span.key == COMMENT => {
                let id = span
                    .value
                    .as_ref()
                    .ok_or_else(|| corrupt("comment pair has no identity".into()))?;
                open.insert(pair, (id, at));
            }
            Slot::Close(pair) => {
                if let Some((id, start)) = open.remove(pair) {
                    parts.entry(id.clone()).or_default().push((start, at));
                }
            }
            _ => {}
        }
    }
    Ok(parts)
}

impl Comments {
    /// A range spanning source paragraphs can move its original XML into
    /// another strand. Only the full writer owns both sets of source nodes.
    pub fn prepare_paragraph(&self, base: &Document, owner: NodeId, runs: &mut Vec<Run>) -> bool {
        let Some(marks) = self.file_marks.get(&owner) else {
            return true;
        };
        let mut omitted = HashSet::new();
        for &(_, node) in marks {
            if let Some((_, number)) = base.comment_mark(node) {
                let id = number.parse::<u32>().expect("paired source ID");
                if self.originals[&id]
                    .iter()
                    .any(|node| base.paragraph_of(*node) != Some(owner))
                {
                    return false;
                }
            }
            omitted.insert(node);
        }
        runs.retain(|r| !omitted.contains(&r.id));
        true
    }
    /// Move the projected edges with the stored pairs of an edited strand.
    /// Outside this contiguous group of paragraphs only absolute offsets change.
    /// Activation or an anchor snapped from a missing paragraph needs the global reader.
    pub(super) fn relocate(
        &mut self,
        start: usize,
        end: usize,
        old: &[Strand],
        new: &[Strand],
        before: &[Located],
        after: &[Located],
    ) -> Result<bool, SessionError> {
        let old_pairs = comment_pairs(old.iter().flat_map(|s| s.flow.slots()))?;
        let new_pairs = comment_pairs(new.iter().flat_map(|s| s.flow.slots()))?;
        let on_caret = |at: usize, paragraphs: &[Located]| {
            let next = paragraphs.partition_point(|p| p.first <= at);
            next.checked_sub(1)
                .is_some_and(|i| at <= paragraphs[i].first + paragraphs[i].paragraph.text.len())
        };
        if old_pairs.keys().ne(new_pairs.keys())
            || old_pairs.iter().any(|(id, parts)| {
                let next = &new_pairs[id];
                parts.len() != next.len()
                    || parts.iter().all(|(a, b)| a == b) != next.iter().all(|(a, b)| a == b)
                    || [(parts, before), (next, after)]
                        .into_iter()
                        .any(|(ranges, ps)| {
                            ranges
                                .iter()
                                .any(|&(a, b)| !on_caret(a, ps) || !on_caret(b, ps))
                        })
            })
        {
            return Ok(false);
        }
        let delta =
            new.iter().map(|s| s.flow.len() as isize).sum::<isize>() - (end - start) as isize;
        let mut edges = BTreeMap::<usize, Vec<_>>::new();
        for (&at, marks) in &self.edges {
            for &(number, last) in marks {
                let next = if at <= start {
                    at
                } else if at > end {
                    at.saturating_add_signed(delta)
                } else {
                    let identity = &self.names[&number.to_string()];
                    let source = self.retained.get(identity).unwrap_or(identity);
                    let Some(parts) = old_pairs.get(source) else {
                        return Ok(false);
                    };
                    let extreme = |parts: &[(usize, usize)]| {
                        if last {
                            parts.iter().map(|p| p.1).max()
                        } else {
                            parts.iter().map(|p| p.0).min()
                        }
                    };
                    if extreme(parts) != Some(at - start) {
                        return Ok(false);
                    }
                    start + extreme(&new_pairs[source]).expect("active pair")
                };
                edges.entry(next).or_default().push((number, last));
            }
        }
        // Edges meeting after deletion use the same identity order as a full read.
        for marks in edges.values_mut().filter(|marks| marks.len() > 1) {
            marks.sort_by(|(a, ae), (b, be)| {
                self.names[&a.to_string()]
                    .cmp(&self.names[&b.to_string()])
                    .then(ae.cmp(be))
            });
        }
        self.edges = edges;
        Ok(true)
    }

    /// `shown` ranks each located paragraph by its place in the document,
    /// or gives none for a paragraph that is not shown.
    pub fn build(
        document: &mut Document,
        store: &PositionState,
        located: &[Located],
        sources: SourceRanges,
        shown: &dyn Fn(&Document) -> Vec<Option<usize>>,
    ) -> Result<Self, SessionError> {
        let mut all = BTreeMap::<String, Value>::new();
        for (key, fact) in store.facts() {
            if let Some(id) = key.strip_prefix(COMMENT_PAYLOAD) {
                all.insert(
                    id.to_owned(),
                    serde_json::from_slice(&fact.bytes)
                        .map_err(|_| corrupt("invalid comment payload".into()))?,
                );
            }
        }
        let stretches = comment_pairs(store.slots())?;
        let source_number = |id: &str| {
            id.strip_prefix("source/")
                .and_then(|n| n.parse::<u32>().ok())
                .filter(|n| sources.originals.contains_key(n))
        };
        if stretches
            .keys()
            .any(|id| !all.contains_key(id) && source_number(id).is_none())
        {
            return Err(corrupt("comment pair has no payload".into()));
        }
        if stretches.is_empty() {
            return Ok(Self::default());
        }
        let shown = shown(document);
        // An anchor at a deleted mark lands at the nearest caret. The stored
        // pair is unchanged; this only chooses a valid output place. The
        // caret is ordered by where its paragraph is shown.
        let caret = |at: usize| {
            let next = located.partition_point(|p| p.first <= at);
            let (near, index) = [next.checked_sub(1), Some(next)]
                .into_iter()
                .flatten()
                .filter_map(|index| {
                    let p = located.get(index)?;
                    let near = at.clamp(p.first, p.first + p.paragraph.text.len());
                    Some((at.abs_diff(near), near, index))
                })
                .min()
                .map(|(_, near, index)| (near, index))?;
            Some(((shown[index]?, near), near))
        };
        // A comment runs from its first shown anchor to its last. One with
        // no shown anchor is inactive, as one in a hidden strand is.
        let mut ranges = BTreeMap::new();
        for (id, parts) in &stretches {
            if source_number(id).map_or_else(
                || all[id].control_text,
                |n| sources.value_comments.contains(&n),
            ) && parts.iter().all(|(a, b)| a == b)
            {
                continue;
            }
            let from = parts.iter().filter_map(|(from, _)| caret(*from)).min();
            let to = parts.iter().filter_map(|(_, to)| caret(*to)).max();
            if let (Some(from), Some(to)) = (from, to) {
                ranges.insert(
                    id.clone(),
                    (from.1, if to.0 < from.0 { from.1 } else { to.1 }),
                );
            }
        }
        let mut retained = HashMap::new();
        // Retain a root while any reply is active. Its own range wins;
        // otherwise the first active reply supplies the retained anchor.
        for (id, range) in ranges.clone() {
            let parent = if let Some(number) = source_number(&id) {
                document
                    .find_comment(&number.to_string())
                    .and_then(|node| document.comment_parent(node))
                    .map(|n| format!("source/{n}"))
            } else {
                all[&id].parent.as_ref().map(|parent| match parent {
                    Parent::Created(id) => id.clone(),
                    Parent::Source(n) => format!("source/{n}"),
                })
            };
            if let Some(Parent::Created(root)) = all.get(&id).and_then(|v| v.parent.as_ref()) {
                if !all.contains_key(root) {
                    return Err(corrupt("reply has no parent payload".into()));
                }
            }
            if let Some(root) =
                parent.filter(|root| all.contains_key(root) || source_number(root).is_some())
            {
                if !ranges.contains_key(&root) {
                    ranges.insert(root.clone(), range);
                    retained.insert(root, id);
                }
            }
        }
        let mut numbers = HashMap::new();
        let mut names = HashMap::new();
        for &number in sources.originals.keys() {
            let id = format!("source/{number}");
            if ranges.contains_key(&id) {
                numbers.insert(id.clone(), number);
                names.insert(number.to_string(), id);
            } else if let Some(node) = document.find_comment(&number.to_string()) {
                let has_reply = document.comments().any(|c| {
                    document.comment_parent(c) == Some(&number.to_string())
                        && !sources
                            .originals
                            .contains_key(&document.comment_id(c).parse().unwrap_or(u32::MAX))
                });
                if !has_reply {
                    document.detach(node);
                }
            }
        }
        let mut order: Vec<_> = ranges
            .keys()
            .filter(|id| all.contains_key(*id))
            .cloned()
            .collect();
        // Assignment turns preserve causal posting order. A reply's parent
        // was observed first, so it is allocated before its replies.
        order.sort_by_key(|id| {
            (
                store.facts()[&format!("{COMMENT_PAYLOAD}{id}")].turn,
                id.clone(),
            )
        });
        let mut taken = document.source_ids.comments.clone();
        for id in &order {
            let v = &all[id];
            let accepted = 0..=ids::HIGHEST_NUMBER;
            let number = v
                .wanted
                .filter(|n| accepted.contains(n) && !taken.contains(n))
                .or_else(|| ids::next_free(&taken, accepted))
                .ok_or_else(|| {
                    unbuilt(crate::EditError::Comment {
                        comment: ids::HIGHEST_NUMBER.to_string(),
                        reason: "has no comment ID left to take",
                    })
                })?;
            taken.insert(number);
            let parent = match &v.parent {
                None => None,
                Some(Parent::Source(id)) => Some(id.clone()),
                Some(Parent::Created(id)) => Some(
                    numbers
                        .get(id)
                        .ok_or_else(|| corrupt("reply parent is not a root".into()))?
                        .to_string(),
                ),
            };
            document.compose_comment(
                number,
                &v.text,
                &v.by,
                v.initials.as_deref(),
                parent.as_deref(),
            );
            numbers.insert(id.clone(), number);
            names.insert(number.to_string(), id.clone());
        }
        let mut edges: BTreeMap<usize, Vec<(u32, bool)>> = BTreeMap::new();
        for (id, (from, to)) in &ranges {
            edges.entry(*from).or_default().push((numbers[id], false));
            edges.entry(*to).or_default().push((numbers[id], true));
        }
        Ok(Self {
            edges,
            names,
            retained,
            originals: sources.originals,
            file_marks: sources.file_marks,
        })
    }
    /// Keep the file's wrappers and reference placement while this paragraph
    /// and all its comment endpoints still match the source.
    pub fn keep_file_marks(
        &self,
        base: &Document,
        places: &mut Places,
        paragraph: NodeId,
        first: usize,
        len: usize,
    ) -> bool {
        let mut shown = self
            .edges
            .range(first..=first + len)
            .flat_map(|(&at, ends)| ends.iter().map(move |&(id, end)| (at - first, id, end)));
        let Some(marks) = self.file_marks.get(&paragraph) else {
            return shown.next().is_none();
        };
        let mut expected = Vec::new();
        for &(offset, node) in marks {
            if let Some((mark, id)) = base.comment_mark(node) {
                expected.push((
                    offset,
                    id.parse().expect("paired source ID"),
                    mark == crate::comments::Mark::End,
                ));
            }
        }
        expected.sort_unstable();
        let mut current: Vec<_> = shown.collect();
        current.sort_unstable();
        if expected != current {
            return false;
        }
        for &(offset, node) in marks {
            for id in std::iter::once(node).chain(base.descendants(node)) {
                places.items.insert(id, (first + offset, 0));
            }
        }
        true
    }
    pub fn marks(
        &self,
        document: &mut Document,
        places: &mut Places,
        paragraph: NodeId,
        range: std::ops::Range<usize>,
    ) -> Vec<NodeId> {
        let mut out = Vec::new();
        for (&at, edges) in self.edges.range(range) {
            for &(id, end) in edges {
                let nodes = match self.originals.get(&id) {
                    Some(&[start, last, reference]) => {
                        if end {
                            vec![last, reference]
                        } else {
                            vec![start]
                        }
                    }
                    None => document.loose_comment_marks(paragraph, id, end),
                };
                for &node in &nodes {
                    places.items.insert(node, (at, 0));
                    for child in document.descendants(node) {
                        places.items.insert(child, (at, 0));
                    }
                }
                out.extend(nodes);
            }
        }
        out
    }
}
impl Working {
    fn add_annotation(
        &mut self,
        stretches: &[(usize, usize)],
        value: Value,
    ) -> Result<(), SessionError> {
        crate::revisions::check_track(&value.by)?;
        crate::comments::check_comment_text(&value.text, value.initials.as_deref())?;
        let (client, clock) = self.positions.next_identity();
        let id = format!("{client}.{clock}");
        self.positions.state.set_fact(
            format!("{COMMENT_PAYLOAD}{id}"),
            serde_json::to_vec(&value).expect("comment serializes"),
            true,
        )?;
        for (from, to) in stretches {
            self.positions
                .range(*from, to - from, (COMMENT, Some(&id)))?;
        }
        Ok(())
    }
    pub(super) fn comment(&mut self, command: &Command) -> Result<(), SessionError> {
        match command {
            Command::AddComment {
                from,
                to,
                text,
                by,
                initials,
                id,
            } => {
                let view = self.built()?;
                let paragraphs = view.document.paragraph_range(*from, *to)?;
                view.document.mark_place(*from)?;
                view.document.mark_place(*to)?;
                let stretches = view.comment_stretches(from, to, &paragraphs, command.name())?;
                if stretches.iter().all(|(start, end)| start == end)
                    && paragraphs.iter().any(|p| {
                        view.document
                            .ancestor(*p, NodeKind::showing_placeholder)
                            .is_some()
                    })
                {
                    return Err(SessionError::Unsupported {
                        command: command.name(),
                        reason: "select text in the control before adding a comment",
                    });
                }
                let control_text = view.on_control_text(&stretches);
                self.add_annotation(
                    &stretches,
                    Value {
                        text: text.clone(),
                        by: by.clone(),
                        initials: initials.clone(),
                        wanted: *id,
                        parent: None,
                        control_text,
                    },
                )?;
            }
            Command::ReplyToComment {
                comment,
                text,
                by,
                initials,
                id,
            } => {
                let view = self.built()?;
                let doc = &view.document;
                let mut node = doc.find_comment(comment).ok_or(crate::EditError::Comment {
                    comment: comment.clone(),
                    reason: "is not a comment in the document",
                })?;
                let mut seen = HashSet::new();
                while let Some(parent) = doc.comment_parent(node).and_then(|p| doc.find_comment(p))
                {
                    if !seen.insert(node) {
                        return Err(crate::EditError::Comment {
                            comment: comment.clone(),
                            reason: "has a cyclic reply thread",
                        }
                        .into());
                    }
                    node = parent;
                }
                let root = doc.comment_id(node).to_owned();
                if doc.last_para_id(node).is_none() {
                    return Err(crate::EditError::Comment {
                        comment: root,
                        reason: "has no paragraph ID, so Word could not thread a reply to it",
                    }
                    .into());
                }
                let (parent, stretches) = if let Some(identity) = view.comments.names.get(&root) {
                    (
                        if identity.starts_with("source/") {
                            Parent::Source(root.clone())
                        } else {
                            Parent::Created(identity.clone())
                        },
                        comment_pairs(view.state.slots())?
                            .remove(view.comments.retained.get(identity).unwrap_or(identity))
                            .ok_or_else(|| corrupt("active comment has no range".into()))?,
                    )
                } else {
                    let range = doc.reply_places(&root)?;
                    let paragraphs = doc.paragraph_range(range.start, range.end)?;
                    let stretches = view.comment_stretches(
                        &range.start,
                        &range.end,
                        &paragraphs,
                        command.name(),
                    )?;
                    (Parent::Source(root), stretches)
                };
                let control_text = view.on_control_text(&stretches);
                self.add_annotation(
                    &stretches,
                    Value {
                        text: text.clone(),
                        by: by.clone(),
                        initials: initials.clone(),
                        wanted: *id,
                        parent: Some(parent),
                        control_text,
                    },
                )?;
            }
            _ => unreachable!("comment command"),
        }
        Ok(())
    }
}
