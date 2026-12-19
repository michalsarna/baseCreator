//! Groups inside groups. `Shape::group` is the outermost group of a shape (what moves and selects as one, and what a job makes as
//! one element); the groups inside it, down to the one that holds the shape itself, and the names of them all are in
//! `Shape::groups_in`. They are kept with the shape, so every copy of a drawing (undo, a tab, the other side of a job, the
//! clipboard) has them, and a program that knows only the outermost group still reads the file.
use crate::scene::{Scene, Shape};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// How many groups may lie one in another.
pub const MAX_DEPTH: usize = 30;

/// A group as one of its shapes knows it.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Level {
    pub id: u64,
    /// The name the user gave it; empty when it has none.
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
}

/// The groups of a shape beside the id of the outermost one: its name, and the groups inside it from the outside inwards.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupsIn {
    #[serde(default, skip_serializing_if = "String::is_empty")]
    pub name: String,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub inner: Vec<Level>,
}

impl GroupsIn {
    pub fn is_empty(&self) -> bool {
        self.name.is_empty() && self.inner.is_empty()
    }
}

impl Shape {
    /// The ids of the groups the shape is in, the outermost first.
    pub fn group_ids(&self) -> impl Iterator<Item = u64> + '_ {
        self.group.into_iter().chain(self.groups_in.inner.iter().filter(|_| self.group.is_some()).map(|l| l.id))
    }
    /// The groups the shape is in, the outermost first.
    pub fn group_path(&self) -> Vec<Level> {
        match self.group {
            Some(id) => std::iter::once(Level { id, name: self.groups_in.name.clone() }).chain(self.groups_in.inner.iter().cloned()).collect(),
            None => vec![],
        }
    }
    pub fn set_group_path(&mut self, mut path: Vec<Level>) {
        if path.is_empty() {
            self.group = None;
            self.groups_in = GroupsIn::default();
        } else {
            let top = path.remove(0);
            self.group = Some(top.id);
            self.groups_in = GroupsIn { name: top.name, inner: path };
        }
    }
}

/// One thing a command on the selection counts as one: a whole group, or a single shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Unit {
    /// The group, when all its shapes are selected (the outermost such group).
    pub group: Option<u64>,
    /// The selected shapes of the unit.
    pub ids: Vec<u64>,
}

/// Why shapes were not grouped.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroupError {
    /// There is nothing to put together: fewer than two shapes.
    TooFew,
    /// The selection is one whole group already.
    OneGroup,
    /// The groups would lie deeper than [`MAX_DEPTH`].
    TooDeep,
}

/// A line of the tree of groups.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// How deep the line lies: 0 for an outermost group.
    pub depth: usize,
    pub item: Item,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Item {
    Group { id: u64, name: String, open: bool },
    Shape(u64),
}

impl Scene {
    /// The shapes of group `g`, also those in the groups inside it.
    pub fn group_members(&self, g: u64) -> Vec<u64> {
        self.shapes.iter().filter(|s| s.group_ids().any(|x| x == g)).map(|s| s.id).collect()
    }

    /// What the selection is made of: the whole groups (the outermost ones that are selected completely) and the single shapes that
    /// are not in one, in the order they were selected. A shape that is `hidden` (on a layer not shown, so it cannot be selected)
    /// does not keep its group from being whole.
    pub fn units(&self, sel: &[u64], hidden: &dyn Fn(&Shape) -> bool) -> Vec<Unit> {
        let chosen: HashSet<u64> = sel.iter().copied().collect();
        let mut parted: HashSet<u64> = HashSet::new();
        for s in self.shapes.iter().filter(|s| s.group.is_some() && !chosen.contains(&s.id) && !hidden(s)) {
            parted.extend(s.group_ids());
        }
        let tops: HashMap<u64, Option<u64>> = self.shapes.iter().filter(|s| chosen.contains(&s.id)).map(|s| (s.id, s.group_ids().find(|g| !parted.contains(g)))).collect();
        let mut out: Vec<Unit> = vec![];
        let mut at: HashMap<u64, usize> = HashMap::new();
        let mut seen: HashSet<u64> = HashSet::new();
        for id in sel {
            let Some(top) = tops.get(id).filter(|_| seen.insert(*id)) else { continue };
            match top.and_then(|g| at.get(&g)) {
                Some(i) => out[*i].ids.push(*id),
                None => {
                    if let Some(g) = top {
                        at.insert(*g, out.len());
                    }
                    out.push(Unit { group: *top, ids: vec![*id] });
                }
            }
        }
        out
    }

    /// The shapes a unit stands for: the whole group with its hidden shapes, or the single shape.
    pub fn unit_members(&self, u: &Unit) -> Vec<u64> {
        match u.group {
            Some(g) => self.group_members(g),
            None => u.ids.clone(),
        }
    }

    /// Can the units be put into a new group, and how: the groups round it, and for every shape the groups it keeps inside it.
    fn plan_group(&self, units: &[Unit]) -> Result<(Vec<Level>, HashMap<u64, Vec<Level>>), GroupError> {
        match units {
            [] | [Unit { group: None, .. }] => return Err(GroupError::TooFew),
            [_] => return Err(GroupError::OneGroup),
            _ => {}
        }
        // Where each unit begins in the path of its shapes: what is before it are groups that hold more than the selection.
        let start = |s: &Shape, u: &Unit| u.group.and_then(|g| s.group_ids().position(|x| x == g)).unwrap_or_else(|| s.group_ids().count());
        let mut common: Option<Vec<Level>> = None;
        for u in units {
            let Some(s) = u.ids.first().and_then(|id| self.shape(*id)) else { continue };
            let mut around = s.group_path();
            around.truncate(start(s, u));
            common = Some(match common {
                None => around,
                Some(c) => c.into_iter().zip(around).take_while(|(a, b)| a.id == b.id).map(|(a, _)| a).collect(),
            });
        }
        let common = common.unwrap_or_default();
        let mut work: HashMap<u64, Vec<Level>> = HashMap::new();
        for u in units {
            for id in self.unit_members(u) {
                let Some(s) = self.shape(id) else { continue };
                work.insert(id, s.group_path().split_off(start(s, u)));
            }
        }
        if work.values().any(|inside| common.len() + 1 + inside.len() > MAX_DEPTH) {
            return Err(GroupError::TooDeep);
        }
        Ok((common, work))
    }

    /// Why the units cannot be put into a new group, if they cannot.
    pub fn can_group(&self, units: &[Unit]) -> Result<(), GroupError> {
        self.plan_group(units).map(|_| ())
    }

    /// Put the units into a new group. It goes into the innermost group that holds them all; the groups among the units stay whole
    /// inside it. A single shape taken from a group that is not among them leaves that group. Nothing changes on an error.
    pub fn group_units(&mut self, units: &[Unit]) -> Result<u64, GroupError> {
        let (common, mut work) = self.plan_group(units)?;
        let new = self.new_group_id();
        for s in &mut self.shapes {
            if let Some(inside) = work.remove(&s.id) {
                s.set_group_path(common.iter().cloned().chain([Level { id: new, name: String::new() }]).chain(inside).collect());
            }
        }
        Ok(new)
    }

    /// Undo the grouping of the units by one step: a whole group is taken apart into what it was made of (the groups inside it
    /// stay groups), and a single shape of a group leaves the group it lies in. False when there was nothing to take apart.
    pub fn ungroup_units(&mut self, units: &[Unit]) -> bool {
        let groups: HashSet<u64> = units.iter().filter_map(|u| u.group).collect();
        let single: HashSet<u64> = units.iter().filter(|u| u.group.is_none()).flat_map(|u| u.ids.iter().copied()).collect();
        let mut changed = false;
        for s in self.shapes.iter_mut().filter(|s| s.group.is_some()) {
            let out = single.contains(&s.id);
            if !out && !s.group_ids().any(|g| groups.contains(&g)) {
                continue;
            }
            let mut path = s.group_path();
            if out {
                path.pop();
            } else {
                path.retain(|l| !groups.contains(&l.id));
            }
            s.set_group_path(path);
            changed = true;
        }
        changed
    }

    /// Copies of the units' shapes for the clipboard: a whole group keeps its groups inside, what was only a part of a group is in
    /// none of those it was taken from.
    pub fn copy_units(&self, units: &[Unit]) -> Vec<Shape> {
        let group: HashMap<u64, Option<u64>> = units.iter().flat_map(|u| u.ids.iter().map(|id| (*id, u.group))).collect();
        self.shapes
            .iter()
            .filter_map(|s| {
                let g = group.get(&s.id)?;
                let mut s = s.clone();
                let path = s.group_path();
                let from = g.and_then(|g| path.iter().position(|l| l.id == g)).unwrap_or(path.len());
                s.set_group_path(path[from..].to_vec());
                Some(s)
            })
            .collect()
    }

    /// Give all the groups of `s`, a shape that comes from elsewhere, ids of this scene. `map` keeps the ids already given to the
    /// groups of the shapes that come together.
    pub fn renew_groups(&mut self, s: &mut Shape, map: &mut HashMap<u64, u64>) {
        let Some(g) = &mut s.group else { return };
        *g = *map.entry(*g).or_insert_with(|| self.new_group_id());
        for l in &mut s.groups_in.inner {
            l.id = *map.entry(l.id).or_insert_with(|| self.new_group_id());
        }
    }

    /// Name a group (an empty name takes the name away).
    pub fn rename_group(&mut self, g: u64, name: &str) {
        for s in &mut self.shapes {
            if s.group == Some(g) {
                s.groups_in.name = name.to_string();
            } else if let Some(l) = s.groups_in.inner.iter_mut().find(|l| l.id == g) {
                l.name = name.to_string();
            }
        }
    }

    /// The tree of the outermost groups that hold any of the shapes in `sel`, line by line from the top; the groups in `closed`
    /// show only their own line. What lies in a group comes in the order it is drawn.
    pub fn group_rows(&self, sel: &[u64], closed: &HashSet<u64>) -> Vec<Row> {
        struct Node {
            level: Level,
            children: Vec<Child>,
        }
        enum Child {
            Node(usize),
            Shape(u64),
        }
        let chosen: HashSet<u64> = sel.iter().copied().collect();
        let roots: HashSet<u64> = self.shapes.iter().filter(|s| chosen.contains(&s.id)).filter_map(|s| s.group).collect();
        let mut nodes: Vec<Node> = vec![];
        let mut top: Vec<usize> = vec![];
        // A group is found by what holds it and its id, so a file with the same id in two places still makes a tree.
        let mut index: HashMap<(Option<usize>, u64), usize> = HashMap::new();
        for s in self.shapes.iter().filter(|s| s.group.is_some_and(|g| roots.contains(&g))) {
            let mut parent: Option<usize> = None;
            for (k, id) in s.group_ids().take(MAX_DEPTH).enumerate() {
                let n = *index.entry((parent, id)).or_insert_with(|| {
                    let name = if k == 0 { s.groups_in.name.clone() } else { s.groups_in.inner[k - 1].name.clone() };
                    nodes.push(Node { level: Level { id, name }, children: vec![] });
                    let n = nodes.len() - 1;
                    match parent {
                        Some(p) => nodes[p].children.push(Child::Node(n)),
                        None => top.push(n),
                    }
                    n
                });
                parent = Some(n);
            }
            if let Some(p) = parent {
                nodes[p].children.push(Child::Shape(s.id));
            }
        }
        fn walk(nodes: &[Node], n: usize, depth: usize, closed: &HashSet<u64>, out: &mut Vec<Row>) {
            let Level { id, name } = nodes[n].level.clone();
            let open = !closed.contains(&id);
            out.push(Row { depth, item: Item::Group { id, name, open } });
            if open {
                for c in &nodes[n].children {
                    match c {
                        Child::Node(c) => walk(nodes, *c, depth + 1, closed, out),
                        Child::Shape(id) => out.push(Row { depth: depth + 1, item: Item::Shape(*id) }),
                    }
                }
            }
        }
        let mut out = vec![];
        for n in top {
            walk(&nodes, n, 0, closed, &mut out);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::geom::Xf;
    use crate::scene::Kind;

    fn scene(n: usize) -> (Scene, Vec<u64>) {
        let mut s = Scene::default();
        let ids = (0..n).map(|i| s.add(0, Kind::Rect { w: 5.0, h: 5.0 }, Xf::translate(i as f64 * 10.0, 0.0))).collect();
        (s, ids)
    }
    fn shown(_: &Shape) -> bool {
        false
    }
    fn group(s: &mut Scene, sel: &[u64]) -> Result<u64, GroupError> {
        let u = s.units(sel, &shown);
        let r = s.group_units(&u);
        check(s);
        r
    }
    fn ungroup(s: &mut Scene, sel: &[u64]) -> bool {
        let u = s.units(sel, &shown);
        let r = s.ungroup_units(&u);
        check(s);
        r
    }
    fn path(s: &Scene, id: u64) -> Vec<u64> {
        s.shape(id).unwrap().group_ids().collect()
    }
    /// The groups are a tree: a group lies in the same groups for all its shapes, and is in a path once.
    fn check(s: &Scene) {
        let mut around: HashMap<u64, Vec<u64>> = HashMap::new();
        for sh in &s.shapes {
            let p: Vec<u64> = sh.group_ids().collect();
            assert!(p.len() <= MAX_DEPTH);
            for (k, g) in p.iter().enumerate() {
                assert_eq!(around.entry(*g).or_insert_with(|| p[..k].to_vec()), &p[..k], "group {g} lies in one place");
            }
        }
    }

    #[test]
    fn ungrouping_a_group_of_groups_gives_the_groups_back() {
        let (mut s, v) = scene(5);
        let g1 = group(&mut s, &v[0..2]).unwrap();
        let g2 = group(&mut s, &v[2..4]).unwrap();
        s.rename_group(g1, "Lid");
        let g3 = group(&mut s, &v[0..4]).unwrap();
        assert_eq!(path(&s, v[0]), vec![g3, g1]);
        assert_eq!(path(&s, v[3]), vec![g3, g2]);
        assert_eq!(s.group_of(v[0]), v[0..4], "a group of groups is selected as one");
        assert!(ungroup(&mut s, &v[0..4]));
        assert_eq!(path(&s, v[0]), vec![g1]);
        assert_eq!(path(&s, v[3]), vec![g2]);
        assert_eq!(s.shape(v[1]).unwrap().group_path()[0].name, "Lid", "the name comes back with the group");
        // Both are still selected: the next step takes both apart.
        assert!(ungroup(&mut s, &v[0..4]));
        assert!(s.shapes.iter().all(|x| x.group.is_none() && x.groups_in.is_empty()));
        assert!(!ungroup(&mut s, &v[0..4]));
    }

    #[test]
    fn an_inner_group_and_a_single_shape_are_taken_apart_where_they_lie() {
        let (mut s, v) = scene(5);
        let g1 = group(&mut s, &v[0..2]).unwrap();
        let g2 = group(&mut s, &v[2..4]).unwrap();
        let g3 = group(&mut s, &v).unwrap();
        assert!(ungroup(&mut s, &v[0..2]), "the inner group alone");
        assert_eq!((path(&s, v[0]), path(&s, v[2]), path(&s, v[4])), (vec![g3], vec![g3, g2], vec![g3]));
        assert!(ungroup(&mut s, &v[2..3]), "one shape leaves the group it lies in");
        assert_eq!((path(&s, v[2]), path(&s, v[3])), (vec![g3], vec![g3, g2]));
        let _ = g1;
    }

    #[test]
    fn grouping_inside_a_group_stays_inside_and_keeps_whole_groups() {
        let (mut s, v) = scene(6);
        let g1 = group(&mut s, &v[0..2]).unwrap();
        let top = group(&mut s, &v[0..5]).unwrap();
        // The inner group and a shape beside it, both in `top`: a new group in between.
        let mid = group(&mut s, &v[0..3]).unwrap();
        assert_eq!((path(&s, v[0]), path(&s, v[2]), path(&s, v[3])), (vec![top, mid, g1], vec![top, mid], vec![top]));
        // One shape of a group and one from outside: the shape leaves its groups, the rest stays as it was.
        let new = group(&mut s, &[v[0], v[5]]).unwrap();
        assert_eq!((path(&s, v[0]), path(&s, v[5]), path(&s, v[1])), (vec![new], vec![new], vec![top, mid, g1]));
        // A whole group again, or a single shape: nothing to do.
        assert_eq!(group(&mut s, &[v[0], v[5]]), Err(GroupError::OneGroup));
        assert_eq!(group(&mut s, &v[1..3]), Err(GroupError::OneGroup), "an inner group too");
        assert_eq!(group(&mut s, &v[3..4]), Err(GroupError::TooFew));
        assert_eq!(group(&mut s, &[]), Err(GroupError::TooFew));
    }

    #[test]
    fn thirty_groups_one_in_another_and_no_more() {
        let (mut s, v) = scene(MAX_DEPTH + 2);
        for k in 1..=MAX_DEPTH {
            group(&mut s, &v[0..=k]).unwrap();
        }
        assert_eq!(path(&s, v[0]).len(), 30);
        let before = s.shapes.clone();
        assert_eq!(group(&mut s, &v), Err(GroupError::TooDeep));
        assert_eq!(s.shapes, before, "nothing changed");
        // Every step back gives what was there before it.
        for k in (1..=MAX_DEPTH).rev() {
            assert_eq!(path(&s, v[0]).len(), k);
            assert!(ungroup(&mut s, &v[0..=k]));
            assert!(path(&s, v[k]).is_empty());
        }
        assert!(s.shapes.iter().all(|x| x.group.is_none()));
    }

    #[test]
    fn copies_get_groups_of_their_own_at_every_level() {
        let (mut s, v) = scene(4);
        let g1 = group(&mut s, &v[0..2]).unwrap();
        s.rename_group(g1, "Lid");
        let g2 = group(&mut s, &v[0..3]).unwrap();
        let mut other = Scene::default();
        other.new_group_id();
        let copy = s.copy_units(&s.units(&v[0..3], &shown));
        let mut map = HashMap::new();
        for mut c in copy {
            s.renew_groups(&mut c, &mut map);
            s.add_shape(c);
        }
        check(&s);
        let p = path(&s, s.shapes[4].id);
        assert!(p.len() == 2 && !p.contains(&g1) && !p.contains(&g2));
        assert_eq!(p, path(&s, s.shapes[5].id));
        assert_eq!(s.shapes[4].group_path()[1].name, "Lid");
        // A part of a group: the inner group whole, a single shape in none.
        let part = s.copy_units(&s.units(&v[0..2], &shown));
        assert_eq!(part[0].group, Some(g1));
        assert_eq!(s.copy_units(&s.units(&v[0..1], &shown))[0].group, None);
        // Into another drawing.
        let n = other.append(s.clone(), 9);
        check(&other);
        assert_eq!(path(&other, n[0]).len(), 2);
        assert_ne!(path(&other, n[0])[0], path(&other, n[4])[0]);
    }

    #[test]
    fn a_hidden_shape_goes_along_with_its_group() {
        let (mut s, v) = scene(4);
        s.shape_mut(v[1]).unwrap().layer = 3;
        let g1 = group(&mut s, &v[0..2]).unwrap();
        let hidden = |s: &Shape| s.layer == 3;
        let u = s.units(&[v[0], v[2]], &hidden);
        assert_eq!(u[0], Unit { group: Some(g1), ids: vec![v[0]] });
        let g = s.group_units(&u).unwrap();
        assert_eq!(path(&s, v[1]), vec![g, g1]);
        let u = s.units(&[v[0], v[2]], &hidden);
        s.ungroup_units(&u);
        assert_eq!(path(&s, v[1]), vec![g1]);
        check(&s);
    }

    #[test]
    fn the_tree_is_listed_and_groups_fold() {
        let (mut s, v) = scene(5);
        let g1 = group(&mut s, &v[0..2]).unwrap();
        let g2 = group(&mut s, &[v[0], v[1], v[2]]).unwrap();
        s.rename_group(g2, "Box");
        // Another order of drawing does not tear the tree.
        s.shapes.swap(1, 2);
        let rows = |s: &Scene, sel: &[u64], closed: &[u64]| -> Vec<(usize, String)> {
            s.group_rows(sel, &closed.iter().copied().collect())
                .into_iter()
                .map(|r| (r.depth, match r.item { Item::Group { id, name, open } => format!("g{id}{name}{}", if open { "" } else { "+" }), Item::Shape(id) => id.to_string() }))
                .collect()
        };
        let at = |d: usize, t: String| (d, t);
        assert_eq!(rows(&s, &v[1..2], &[]), vec![at(0, format!("g{g2}Box")), at(1, format!("g{g1}")), at(2, v[0].to_string()), at(2, v[1].to_string()), at(1, v[2].to_string())]);
        assert_eq!(rows(&s, &v[1..2], &[g1]), vec![at(0, format!("g{g2}Box")), at(1, format!("g{g1}+")), at(1, v[2].to_string())]);
        assert!(rows(&s, &v[3..5], &[]).is_empty(), "no group, no tree");
    }

    #[test]
    fn a_file_without_nested_groups_is_written_as_before_and_names_are_kept() {
        let (mut s, v) = scene(3);
        s.shapes[0].group = Some(7);
        let t = serde_json::to_string(&s.shapes[0]).unwrap();
        assert!(t.contains("\"group\":7") && !t.contains("groups_in"), "{t}");
        assert_eq!(serde_json::from_str::<Shape>(&t).unwrap(), s.shapes[0]);
        let g = group(&mut s, &v[1..3]).unwrap();
        s.rename_group(g, "Lid");
        group(&mut s, &v).unwrap();
        let t = serde_json::to_string(&s.shapes).unwrap();
        assert_eq!(serde_json::from_str::<Vec<Shape>>(&t).unwrap(), s.shapes);
    }
}
