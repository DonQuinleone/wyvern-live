//! Changes to a show, each of which can be undone.

use std::collections::{HashMap, HashSet};

use serde::Deserialize;

use crate::model::*;

/// A place among cues: before one of them, or at the end of a group or list.
#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Spot {
    pub list: Id,
    pub group: Option<Id>,
    pub before: Option<Id>,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(tag = "do", rename_all = "snake_case")]
pub enum Edit {
    /// Replaces cues by their ids. What is inside a group stays as it is.
    Cues {
        cues: Vec<Cue>,
    },
    Add {
        cues: Vec<Kind>,
        to: Spot,
    },
    Delete {
        cues: Vec<Id>,
    },
    /// Copies cues to just after the last of them.
    Duplicate {
        cues: Vec<Id>,
    },
    Move {
        cues: Vec<Id>,
        to: Spot,
    },
    Group {
        cues: Vec<Id>,
        mode: GroupMode,
    },
    Ungroup {
        cue: Id,
    },
    Renumber {
        cues: Vec<Id>,
        from: f64,
        step: f64,
    },
    AddList {
        name: String,
    },
    RenameList {
        list: Id,
        name: String,
    },
    DeleteList {
        list: Id,
    },
    Settings(Box<Settings>),
    /// Cues know outputs by their place, so the rest move up in every cue too.
    RemoveOutput {
        output: u16,
    },
}

/// Everything in a show but its cues.
#[derive(Clone, Debug, Deserialize)]
pub struct Settings {
    pub audio: Audio,
    pub video: VideoOutput,
    pub stop_time: f64,
    pub go_guard: f64,
    pub osc: Osc,
    pub midi: Vec<MidiControl>,
}

/// Returns the cues to select afterwards.
pub fn apply(show: &mut Show, edit: Edit) -> Vec<Id> {
    match edit {
        Edit::Cues { cues } => {
            let ids = cues.iter().map(|c| c.id).collect();
            for mut cue in cues {
                let Some(old) = cue_mut(show, cue.id) else {
                    continue;
                };
                if let (Some(new), Some(kept)) = (cue.children_mut(), old.children_mut()) {
                    *new = std::mem::take(kept);
                }
                *old = cue;
            }
            ids
        }
        Edit::Add { cues, to } => {
            let mut cues: Vec<_> = cues
                .into_iter()
                .map(|kind| Cue::new(show.new_id(), kind))
                .collect();
            number(show, to, &mut cues);
            insert(show, to, cues)
        }
        Edit::Delete { cues } => {
            take(show, &cues);
            Vec::new()
        }
        Edit::Duplicate { cues } => {
            let cues = outermost(show, &cues);
            let Some(to) = cues.last().and_then(|&id| after(show, id)) else {
                return Vec::new();
            };
            let mut copies: Vec<_> = cues
                .iter()
                .filter_map(|&id| show.cue(id).cloned())
                .collect();
            let mut renamed = HashMap::new();
            for copy in &mut copies {
                copy.walk_mut(&mut |cue| {
                    let id = show.new_id();
                    renamed.insert(cue.id, id);
                    cue.id = id;
                    cue.number.clear();
                    cue.triggers.clear();
                });
            }
            // A copied fade follows the copy of its target, when that was copied too.
            for copy in &mut copies {
                copy.walk_mut(&mut |cue| {
                    if let Some(target) = cue.target_mut() {
                        *target = renamed.get(target).copied().unwrap_or(*target);
                    }
                });
            }
            number(show, to, &mut copies);
            insert(show, to, copies)
        }
        Edit::Move { cues, mut to } => {
            let cues = outermost(show, &cues);
            let inside: HashSet<Id> = ids_within(show, &cues);
            if to.group.is_some_and(|g| inside.contains(&g)) {
                return cues;
            }
            // The spot may be beside a cue that is itself moving.
            while let Some(place) = to
                .before
                .filter(|b| cues.contains(b))
                .and_then(|b| show.place(b))
            {
                to.before = place.next().map(|n| n.cue().id);
            }
            let moved = take(show, &cues);
            insert(show, to, moved)
        }
        Edit::Group { cues, mode } => {
            let cues = outermost(show, &cues);
            let Some(place) = cues.first().and_then(|&id| show.place(id)) else {
                return Vec::new();
            };
            let start = place.cue().start;
            let to = Spot {
                list: place.list,
                group: place.parent.map(|p| p.id),
                before: place.siblings[place.index..]
                    .iter()
                    .map(|c| c.id)
                    .find(|id| !cues.contains(id)),
            };
            let used = numbers(show);
            let number = number_after(&place.cue().number, &used);
            let mut inside = take(show, &cues);
            inside[0].start = StartOn::Go;
            let kind = Kind::Group(GroupCue {
                mode,
                cues: inside,
                ..GroupCue::default()
            });
            let mut group = Cue::new(show.new_id(), kind);
            (group.start, group.number) = (start, number);
            insert(show, to, vec![group])
        }
        Edit::Ungroup { cue } => {
            let Some(to) = after(show, cue) else {
                return Vec::new();
            };
            let inside = cue_mut(show, cue).and_then(|c| c.children_mut().map(std::mem::take));
            let Some(inside) = inside else {
                return Vec::new();
            };
            take(show, &[cue]);
            insert(show, to, inside)
        }
        Edit::Renumber { cues, from, step } => {
            let mut next = from;
            for id in in_order(show, &cues) {
                if let Some(cue) = cue_mut(show, id) {
                    // Steps such as 0.1 add up to 0.30000000000000004.
                    cue.number = ((next * 1e6).round() / 1e6).to_string();
                    next += step;
                }
            }
            cues
        }
        Edit::AddList { name } => {
            let id = show.new_id();
            show.lists.push(CueList {
                id,
                name,
                cues: Vec::new(),
            });
            vec![id]
        }
        Edit::RenameList { list, name } => {
            if let Some(list) = show.lists.iter_mut().find(|l| l.id == list) {
                list.name = name;
            }
            Vec::new()
        }
        Edit::DeleteList { list } => {
            if show.lists.len() > 1 {
                show.lists.retain(|l| l.id != list);
            }
            Vec::new()
        }
        Edit::Settings(new) => {
            show.audio = new.audio;
            show.video = new.video;
            show.stop_time = new.stop_time;
            show.go_guard = new.go_guard;
            show.osc = new.osc;
            show.midi = new.midi;
            Vec::new()
        }
        Edit::RemoveOutput { output } => {
            if usize::from(output) < show.audio.outputs.len() {
                show.audio.outputs.remove(output.into());
                for cue in show.lists.iter_mut().flat_map(|l| &mut l.cues) {
                    cue.walk_mut(&mut |c| {
                        if let Some(routes) = c.routes_mut() {
                            routes.retain(|r| r.output != output);
                            for route in routes.iter_mut().filter(|r| r.output > output) {
                                route.output -= 1;
                            }
                        }
                    });
                }
            }
            Vec::new()
        }
    }
}

fn cue_mut(show: &mut Show, id: Id) -> Option<&mut Cue> {
    fn find(cues: &mut [Cue], id: Id) -> Option<&mut Cue> {
        cues.iter_mut().find_map(|cue| {
            if cue.id == id {
                return Some(cue);
            }
            find(cue.children_mut()?, id)
        })
    }
    show.lists.iter_mut().find_map(|l| find(&mut l.cues, id))
}

fn siblings_mut(show: &mut Show, to: Spot) -> Option<&mut Vec<Cue>> {
    match to.group {
        Some(group) => cue_mut(show, group)?.children_mut(),
        None => {
            let list = show.lists.iter_mut().find(|l| l.id == to.list)?;
            Some(&mut list.cues)
        }
    }
}

/// These cues as the list shows them, from the top.
fn in_order(show: &Show, cues: &[Id]) -> Vec<Id> {
    let all = show.cues().into_iter().map(|c| c.id);
    all.filter(|id| cues.contains(id)).collect()
}

fn ids_within(show: &Show, cues: &[Id]) -> HashSet<Id> {
    let mut ids = HashSet::new();
    for cue in cues.iter().filter_map(|&id| show.cue(id)) {
        cue.walk(&mut |c| {
            ids.insert(c.id);
        });
    }
    ids
}

/// Leaves out cues that are inside others in the list.
fn outermost(show: &Show, cues: &[Id]) -> Vec<Id> {
    let mut inside = HashSet::new();
    for cue in cues.iter().filter_map(|&id| show.cue(id)) {
        for child in cue.children() {
            child.walk(&mut |c| {
                inside.insert(c.id);
            });
        }
    }
    let mut outer = in_order(show, cues);
    outer.retain(|id| !inside.contains(id));
    outer
}

fn take(show: &mut Show, cues: &[Id]) -> Vec<Cue> {
    fn sweep(from: &mut Vec<Cue>, cues: &[Id], taken: &mut Vec<Cue>) {
        for mut cue in std::mem::take(from) {
            if cues.contains(&cue.id) {
                taken.push(cue);
                continue;
            }
            if let Some(children) = cue.children_mut() {
                sweep(children, cues, taken);
            }
            from.push(cue);
        }
    }
    let mut taken = Vec::new();
    for list in &mut show.lists {
        sweep(&mut list.cues, cues, &mut taken);
    }
    taken
}

fn insert(show: &mut Show, to: Spot, cues: Vec<Cue>) -> Vec<Id> {
    let ids = cues.iter().map(|c| c.id).collect();
    let Some(siblings) = siblings_mut(show, to) else {
        return Vec::new();
    };
    let index = to
        .before
        .and_then(|b| siblings.iter().position(|c| c.id == b));
    let index = index.unwrap_or(siblings.len());
    siblings.splice(index..index, cues);
    ids
}

fn after(show: &Show, id: Id) -> Option<Spot> {
    let place = show.place(id)?;
    Some(Spot {
        list: place.list,
        group: place.parent.map(|p| p.id),
        before: place.next().map(|n| n.cue().id),
    })
}

fn numbers(show: &Show) -> HashSet<String> {
    show.cues().into_iter().map(|c| c.number.clone()).collect()
}

fn number(show: &Show, to: Spot, cues: &mut [Cue]) {
    let mut used = numbers(show);
    let mut last = before_spot(show, to);
    for cue in cues {
        cue.number = number_after(&last, &used);
        used.insert(cue.number.clone());
        last.clone_from(&cue.number);
    }
}

/// The number of the cue a new one will follow.
fn before_spot(show: &Show, to: Spot) -> String {
    let parent = to.group.and_then(|g| show.cue(g));
    let siblings = match parent {
        Some(group) => group.children(),
        None => show.list(to.list).map_or(&[][..], |l| &l.cues),
    };
    let index = to
        .before
        .and_then(|b| siblings.iter().position(|c| c.id == b));
    let index = index.unwrap_or(siblings.len());
    let previous = index.checked_sub(1).map(|i| &siblings[i]).or(parent);
    previous.map(|c| c.number.clone()).unwrap_or_default()
}

/// The next whole number, or a step between when that is taken: 5, then 5.1, then 5.2.
fn number_after(last: &str, used: &HashSet<String>) -> String {
    let free = |n: &String| !used.contains(n);
    let whole = last.split('.').next().and_then(|n| n.parse::<u32>().ok());
    let Some(whole) = whole.or(last.is_empty().then_some(0)) else {
        return String::new();
    };
    let next = Some((whole + 1).to_string()).filter(free);
    let between = || (1..).map(|n| format!("{whole}.{n}")).find(free);
    next.or_else(between).unwrap_or_default()
}
