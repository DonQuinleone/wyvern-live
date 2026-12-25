use wyvern_live_show::edit::{Edit, Spot, apply};
use wyvern_live_show::*;

/// A list of memos, whose ids start at 2.
fn show(cues: usize) -> Show {
    let mut show = Show::default();
    let add = Edit::Add {
        cues: vec![Kind::Memo; cues],
        to: end(),
    };
    apply(&mut show, add);
    show
}

fn end() -> Spot {
    Spot {
        list: 1,
        group: None,
        before: None,
    }
}

fn before(cue: Id) -> Spot {
    Spot {
        before: Some(cue),
        ..end()
    }
}

/// The list in one line, such as `2 5[3 4]`.
fn outline(show: &Show) -> String {
    fn write(cues: &[Cue]) -> String {
        let cues: Vec<_> = cues
            .iter()
            .map(|c| match &c.kind {
                Kind::Group(g) => format!("{}[{}]", c.id, write(&g.cues)),
                _ => c.id.to_string(),
            })
            .collect();
        cues.join(" ")
    }
    write(&show.lists[0].cues)
}

fn numbers(show: &Show) -> Vec<String> {
    show.cues().iter().map(|c| c.number.clone()).collect()
}

#[test]
fn new_cues_are_numbered_to_fit_where_they_go() {
    let mut show = show(3);
    assert_eq!(numbers(&show), ["1", "2", "3"]);
    let add = |to| Edit::Add {
        cues: vec![Kind::Memo, Kind::Memo],
        to,
    };
    apply(&mut show, add(before(4)));
    assert_eq!(numbers(&show), ["1", "2", "2.1", "2.2", "3"]);
    apply(&mut show, add(end()));
    assert_eq!(numbers(&show)[5..], ["4", "5"]);
}

#[test]
fn cues_move_together_and_keep_their_order() {
    let mut s = show(5);
    let cues = vec![6, 3];
    apply(
        &mut s,
        Edit::Move {
            cues,
            to: before(2),
        },
    );
    assert_eq!(outline(&s), "3 6 2 4 5");
    // A spot beside a cue that is moving means beside the next one that is not.
    let cues = vec![6, 2];
    apply(
        &mut s,
        Edit::Move {
            cues,
            to: before(6),
        },
    );
    assert_eq!(outline(&s), "3 6 2 4 5");
}

#[test]
fn grouping_and_ungrouping_undo_each_other() {
    let mut s = show(5);
    let mode = GroupMode::Timeline;
    let group = apply(
        &mut s,
        Edit::Group {
            cues: vec![3, 5],
            mode,
        },
    );
    assert_eq!(group, [7]);
    assert_eq!(outline(&s), "2 7[3 5] 4 6");
    apply(
        &mut s,
        Edit::Move {
            cues: vec![7],
            to: Spot {
                group: Some(7),
                ..end()
            },
        },
    );
    assert_eq!(
        outline(&s),
        "2 7[3 5] 4 6",
        "a group cannot go inside itself"
    );
    apply(
        &mut s,
        Edit::Move {
            cues: vec![4],
            to: Spot {
                group: Some(7),
                ..before(5)
            },
        },
    );
    assert_eq!(outline(&s), "2 7[3 4 5] 6");
    assert_eq!(apply(&mut s, Edit::Ungroup { cue: 7 }), [3, 4, 5]);
    assert_eq!(outline(&s), "2 3 4 5 6");
}

#[test]
fn a_group_and_what_is_in_it_are_taken_once() {
    let mut s = show(4);
    let mode = GroupMode::Playlist;
    apply(
        &mut s,
        Edit::Group {
            cues: vec![3, 4],
            mode,
        },
    );
    apply(
        &mut s,
        Edit::Move {
            cues: vec![6, 3, 2],
            to: end(),
        },
    );
    assert_eq!(outline(&s), "5 2 6[3 4]");
    apply(&mut s, Edit::Delete { cues: vec![6, 3] });
    assert_eq!(outline(&s), "5 2");
}

#[test]
fn copies_point_at_each_other() {
    let mut s = show(1);
    let fade = |target| {
        Kind::Fade(FadeCue {
            target: Some(target),
            ..FadeCue::default()
        })
    };
    apply(
        &mut s,
        Edit::Add {
            cues: vec![fade(2), fade(3)],
            to: end(),
        },
    );
    let copies = apply(&mut s, Edit::Duplicate { cues: vec![3, 4] });
    let targets: Vec<_> = copies
        .iter()
        .map(|&id| s.cue(id).unwrap().target())
        .collect();
    assert_eq!(targets, [Some(2), Some(copies[0])]);
    assert_eq!(numbers(&s), ["1", "2", "3", "4", "5"]);
}

#[test]
fn changing_a_group_keeps_what_is_inside_it() {
    let mut s = show(3);
    let mode = GroupMode::Timeline;
    apply(
        &mut s,
        Edit::Group {
            cues: vec![2, 3],
            mode,
        },
    );
    let mut group = s.cue(5).unwrap().clone();
    group.name = "Storm".into();
    group.children_mut().unwrap().clear();
    apply(&mut s, Edit::Cues { cues: vec![group] });
    assert_eq!(outline(&s), "5[2 3] 4");
    assert_eq!(s.cue(5).unwrap().name, "Storm");
}

#[test]
fn renumbering_follows_the_list_and_avoids_rounding() {
    let mut s = show(4);
    let renumber = Edit::Renumber {
        cues: vec![5, 4, 3, 2],
        from: 0.1,
        step: 0.1,
    };
    apply(&mut s, renumber);
    assert_eq!(numbers(&s), ["0.1", "0.2", "0.3", "0.4"]);
}

#[test]
fn removing_an_output_keeps_the_others_in_every_cue() {
    let mut show = Show::default();
    show.audio.outputs.push(show.audio.outputs[0].clone());
    let route = |output, db| Route {
        input: 0,
        output,
        db,
    };
    let levels = Levels {
        main: 0.0,
        routes: vec![route(0, -1.0), route(1, -2.0), route(2, -3.0)],
    };
    let sound = Kind::Audio(AudioCue {
        levels,
        ..AudioCue::default()
    });
    show.lists[0].cues.push(Cue::new(9, sound));
    apply(&mut show, Edit::RemoveOutput { output: 1 });
    assert_eq!(show.audio.outputs.len(), 2);
    let routes = show.lists[0].cues[0].routes_mut().unwrap();
    assert_eq!(*routes, [route(0, -1.0), route(1, -3.0)]);
}
