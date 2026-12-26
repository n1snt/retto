use crate::{
    animation::Motion,
    config::Config,
    keys::Shortcut,
    layout::{Action, Frame, History, Tile},
};
use strum::VariantNames;
const SCREEN: Frame = Frame {
    x: -1441.,
    y: -42.,
    w: 1441.,
    h: 901.,
};
fn config(s: &str) -> Config {
    Config::parse(s).unwrap()
}
#[test]
fn keymap() {
    let c = config("");
    let keys = [
        ("q", 12),
        ("w", 13),
        ("e", 14),
        ("a", 0),
        ("s", 1),
        ("d", 2),
        ("z", 6),
        ("x", 7),
        ("c", 8),
        ("f", 3),
    ];
    assert_eq!(c.keybindings.len(), 10);
    for (k, code) in keys {
        let key = format!("ctrl+alt+{k}");
        assert!(c.keybindings.contains_key(&key));
        let actual = Shortcut::parse(&key).unwrap();
        assert_eq!(
            actual,
            Shortcut::parse(&format!("OPTION+control+{k}")).unwrap()
        );
        assert_eq!(
            actual,
            Shortcut {
                key: code,
                mods: 6144
            }
        );
    }
}
#[test]
fn invalid_config() {
    for s in [
        "typo=true",
        "[gaps]\ninner=-1",
        "[gaps]\nouter=65536",
        "[cycling]\nratios=[]",
        "[cycling]\nratios=[nan]",
        "[animation.spring]\nmass=0",
        "[animation.easing]\nduration_ms=5001",
        "[animation]\ntype='elastic'",
        "[layouts.a]\nwidth=1.1\nheight=1\nposition='left'",
        "[keybindings]\n'a'='maximize'",
        "[keybindings]\n'cmd+a'='layout:nope'",
        "[keybindings]\n'alt+a'='restore'\n'option+a'='maximize'",
        "[keybindings]\n'alt+alt+a'='center'",
    ] {
        assert!(Config::parse(s).is_err(), "{s}");
    }
}
#[test]
fn rounding_never_doubles_or_loses_a_point() {
    let c = config("");
    for width in 1000..1010 {
        let s = Frame {
            w: f64::from(width),
            ..SCREEN
        };
        let at = |tile| Action::Standard(tile).frame(&c, "", s, s, 0).unwrap();
        let l = at(Tile::LeftHalf);
        assert_eq!(at(Tile::RightHalf).x - l.x - l.w, 8.);
    }
}
#[test]
fn right_cycle_keeps_minimum_width_on_screen() {
    let c = config("[gaps]\nright=17");
    let action = Action::Standard(Tile::RightHalf);
    let mut history = History::default();
    let mut frame = SCREEN;
    for index in 0..4 {
        assert_eq!(history.next(&action, frame, false), index);
        let target = action.frame(&c, "", SCREEN, frame, index).unwrap();
        let actual = Frame {
            w: target.w.max(800.),
            ..target
        };
        let aligned = action.alignment(SCREEN).unwrap().fit(target, actual);
        assert_eq!(aligned.x + aligned.w, SCREEN.x + SCREEN.w - 17.);
        assert_eq!(aligned.w, actual.w);
        history.record(action.clone(), frame, aligned, index);
        frame = aligned;
    }
    assert_eq!(history.original, Some(SCREEN));
}

#[test]
fn short_window_gets_room_to_expand_before_final_resize() {
    let screen = Frame {
        x: 0.,
        y: 0.,
        w: 2056.,
        h: 1290.,
    };
    let c = config("[gaps]\ninner=0\nouter=0\n[animation]\nenabled=false");
    for tile in [Tile::LeftHalf, Tile::RightHalf] {
        let action = Action::Standard(tile);
        let target = action.frame(&c, "", screen, screen, 0).unwrap();
        let anchor = action.alignment(screen).unwrap();
        let capped = Frame { h: 742., ..target };
        let destination = anchor.destination(target, capped);
        assert_eq!(destination.y, 0.);
        assert_eq!(destination.h, 1290.);
        assert_eq!(anchor.fit(target, destination), target);
        // A genuine fixed height still centers after the retry.
        assert_eq!(anchor.fit(target, capped).y, 274.);
        let wide = anchor.destination(target, Frame { w: 1100., ..capped });
        assert_eq!(wide.y, 0.);
        assert!(wide.x + wide.w <= screen.w);
    }
}

#[test]
fn constrained_corner_respects_both_edges_and_visible_origin() {
    let action = Action::Standard(Tile::BottomRight);
    let target = action
        .frame(&config("[gaps]\nouter=9"), "", SCREEN, SCREEN, 0)
        .unwrap();
    let actual = Frame {
        w: 900.,
        h: 650.,
        ..target
    };
    let anchor = action.alignment(SCREEN).unwrap();
    let aligned = anchor.fit(target, actual);
    assert_eq!(aligned.x + aligned.w, SCREEN.x + SCREEN.w - 9.);
    assert_eq!(aligned.y + aligned.h, SCREEN.y + SCREEN.h - 9.);
    let oversized = Frame {
        w: SCREEN.w + 1.,
        h: SCREEN.h,
        ..target
    };
    let aligned = anchor.fit(target, oversized);
    assert_eq!((aligned.x, aligned.y), (SCREEN.x, SCREEN.y));
    assert_eq!(anchor.fit(target, target), target);
}

#[test]
fn split_odd_width_has_one_gap() {
    let c = config("[gaps]\nleft=11\nright=17\nhorizontal=7\nvertical=5");
    let f = |tile| {
        Action::Standard(tile)
            .frame(&c, "", SCREEN, SCREEN, 0)
            .unwrap()
    };
    let l = f(Tile::TopLeft);
    let r = f(Tile::BottomRight);
    assert_eq!(l.x, SCREEN.x + 11.);
    assert_eq!(r.x + r.w, SCREEN.x + SCREEN.w - 17.);
    assert_eq!(r.x - l.x - l.w, 7.);
    assert_eq!(r.y - l.y - l.h, 5.);
    assert_eq!(
        f(Tile::LastThird).x - f(Tile::LeftTwoThirds).x - f(Tile::LeftTwoThirds).w,
        7.
    );
}
#[test]
fn overrides_and_custom() {
    let c = config(
        "[keybindings]\n'ctrl+1'='layout:work'\n[layouts.work]\nwidth=0.7\nheight=1\nposition='left'\n[gaps]\nleft=21\n[displays.external.gaps]\nouter=6",
    );
    assert_eq!(c.keybindings.len(), 1);
    let a = Action::parse("layout:work", &c).unwrap();
    let r = a.frame(&c, "external", SCREEN, SCREEN, 0).unwrap();
    assert_eq!(r.x, SCREEN.x + 6.);
    assert_eq!(r.h, SCREEN.h - 12.);
    assert_eq!(r.w, 998.);
    let c = config("[gaps]\nouter=1500");
    assert!(
        Action::Standard(Tile::LeftHalf)
            .frame(&c, "", SCREEN, SCREEN, 0)
            .is_err()
    );
}
#[test]
fn all_grid_actions_fit() {
    let c = config("");
    for name in Tile::VARIANTS {
        let a = Action::parse(name, &c).unwrap();
        if matches!(
            a,
            Action::Standard(Tile::Restore | Tile::NextDisplay | Tile::PreviousDisplay)
        ) {
            continue;
        }
        for index in 0..4 {
            let r = a.frame(&c, "", SCREEN, SCREEN, index).unwrap();
            assert!(
                r.x >= SCREEN.x && r.y >= SCREEN.y && r.x + r.w <= 0. && r.y + r.h <= 859.,
                "{name}"
            );
        }
    }
}
#[test]
fn history_resets_after_manual_move_not_interruption() {
    let c = config("");
    let a = Action::Standard(Tile::LeftHalf);
    let mut history = History {
        original: Some(SCREEN),
        last: Some((a.clone(), SCREEN, 0)),
    };
    let moved = Frame { x: 100., ..SCREEN };
    assert_eq!(history.next(&a, moved, true), 1);
    assert_eq!(
        history.next(&Action::Standard(Tile::RightHalf), SCREEN, false),
        0
    );
    let frames = (0..4)
        .map(|i| a.frame(&c, "", SCREEN, SCREEN, i).unwrap())
        .collect::<Vec<_>>();
    assert!(frames[2].w < frames[0].w && frames[0].w < frames[1].w);
    assert_eq!(frames[3], frames[0]);
    assert_eq!(history.next(&a, moved, false), 0);
    assert!(history.original.is_none());
}
#[test]
fn independent_histories_restore_the_original_not_previous_tile() {
    let mut first = History::default();
    let mut second = History::default();
    let original = Frame {
        x: -600.,
        w: 570.,
        ..SCREEN
    };
    let right = Frame {
        x: -720.,
        w: 710.,
        ..SCREEN
    };
    let tile = Action::Standard(Tile::RightHalf);
    first.record(tile.clone(), original, right, 0);
    second.record(tile.clone(), SCREEN, right, 0);
    first.record(Action::Standard(Tile::Maximize), right, SCREEN, 0);
    assert_eq!(first.original, Some(original));
    assert_eq!(second.original, Some(SCREEN));
    first.record(Action::Standard(Tile::Restore), SCREEN, original, 0);
    assert!(first.original.is_none());
    assert_eq!(second.next(&tile, right, false), 1);
}

#[test]
fn no_cycle_and_maximize_without_margins() {
    let c =
        config("[behavior]\nmaximize_respects_gaps=false\n[cycling]\nenabled=false\nratios=[0.7]");
    let place = |a| {
        Action::Standard(a)
            .frame(&c, "", SCREEN, SCREEN, 2)
            .unwrap()
    };
    assert_eq!(place(Tile::Maximize), SCREEN);
    assert_eq!(place(Tile::LeftHalf).w, 709.);
}

#[test]
fn display_transfer() {
    let to = Frame {
        x: 0.,
        y: 40.,
        w: 1200.,
        h: 800.,
    };
    assert_eq!(SCREEN.transfer(SCREEN, to), to);
}
#[test]
fn only_changed_attributes_are_written_until_settled() {
    let from = Frame {
        x: 20.,
        y: 10.,
        w: 600.,
        h: 450.,
    };
    assert_eq!(
        Frame { x: 20.4, ..from }.changes(from, false),
        (false, false)
    );
    assert_eq!(Frame { x: 21., ..from }.changes(from, false), (false, true));
    assert_eq!(
        Frame { h: 449., ..from }.changes(from, false),
        (true, false)
    );
    assert_eq!(from.changes(from, true), (true, true));
}
#[test]
fn spring_retargets_and_settles() {
    for preset in ["snappy", "bouncy", "smooth", "custom"] {
        let settings = config(&format!("[animation.spring]\npreset='{preset}'")).animation;
        let target = Frame { x: 450., ..SCREEN };
        let mut m = Motion::new(SCREEN, target, Frame::default(), settings);
        let (mid, done) = m.step(0.025);
        assert!(!done && mid.x > SCREEN.x && mid.x < target.x);
        let mut next = Motion::new(mid, SCREEN, m.velocity, settings);
        assert!(next.step(0.001).0.x > mid.x);
        let last = (0..120).map(|_| next.step(1. / 60.)).find(|p| p.1).unwrap();
        assert_eq!(last.0, SCREEN);
    }
}
#[test]
fn easing_duration() {
    let settings =
        config("[animation]\ntype='easing'\n[animation.easing]\ncurve='linear'\nduration_ms=200")
            .animation;
    let target = Frame { x: 1., ..SCREEN };
    let mut m = Motion::new(SCREEN, target, Frame::default(), settings);
    assert_eq!(m.step(0.1).0.x, -720.);
    assert_eq!(m.step(0.1), (target, true));
}
