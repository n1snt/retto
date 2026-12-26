use schemars::JsonSchema;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumString, VariantNames};

#[derive(Debug, Copy, Clone, Default, PartialEq, Serialize)]
#[repr(C)]
pub struct Frame {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}
impl Frame {
    pub fn changes(self, previous: Self, last: bool) -> (bool, bool) {
        // AX receives whole points. Always reconcile both dimensions at rest.
        let resize =
            last || self.w.round() != previous.w.round() || self.h.round() != previous.h.round();
        let reposition =
            last || self.x.round() != previous.x.round() || self.y.round() != previous.y.round();
        (resize, reposition)
    }
    pub fn close(self, r: Self) -> bool {
        [self.x - r.x, self.y - r.y, self.w - r.w, self.h - r.h]
            .iter()
            .all(|d| d.abs() < 2.)
    }
    fn resized(self, area: Self, scale: f64) -> Self {
        let w = (self.w + area.w * scale).max(1.).min(area.w);
        let h = (self.h + area.h * scale).max(1.).min(area.h);
        Self {
            x: (self.x + (self.w - w) / 2.)
                .max(area.x)
                .min(area.x + area.w - w),
            y: (self.y + (self.h - h) / 2.)
                .max(area.y)
                .min(area.y + area.h - h),
            w,
            h,
        }
    }
    pub fn transfer(self, src: Self, dst: Self) -> Self {
        let w = (self.w / src.w).min(1.);
        let h = (self.h / src.h).min(1.);
        Self {
            x: dst.x + dst.w * ((self.x - src.x) / src.w).clamp(0., 1. - w),
            y: dst.y + dst.h * ((self.y - src.y) / src.h).clamp(0., 1. - h),
            w: dst.w * w,
            h: dst.h * h,
        }
    }
}
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
pub enum Position {
    TopLeft,
    Top,
    TopRight,
    Left,
    Center,
    Right,
    BottomLeft,
    Bottom,
    BottomRight,
}
#[derive(Debug, Copy, Clone, PartialEq, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Layout {
    pub width: f64,
    pub height: f64,
    pub position: Position,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, EnumString, Display, VariantNames)]
#[strum(serialize_all = "kebab-case")]
pub enum Tile {
    TopLeft,
    TopHalf,
    TopRight,
    LeftHalf,
    CenterHalf,
    RightHalf,
    BottomLeft,
    BottomHalf,
    BottomRight,
    FirstThird,
    CenterThird,
    LastThird,
    LeftTwoThirds,
    RightTwoThirds,
    CenterTwoThirds,
    Maximize,
    AlmostMaximize,
    IncreaseSize,
    DecreaseSize,
    MaximizeVertically,
    MaximizeHorizontally,
    Center,
    Restore,
    NextDisplay,
    PreviousDisplay,
}
#[derive(Debug, Clone, PartialEq)]
pub enum Action {
    Standard(Tile),
    Custom(Layout),
}
impl Action {
    pub fn alignment(&self, screen: Frame) -> Option<Alignment> {
        use Tile::*;
        let position = match self {
            Self::Custom(layout) => layout.position,
            Self::Standard(Center) => Position::Center,
            Self::Standard(
                Maximize | IncreaseSize | DecreaseSize | MaximizeVertically | MaximizeHorizontally
                | Restore | NextDisplay | PreviousDisplay,
            ) => return None,
            Self::Standard(tile) => tile.layout(0.5).position,
        };
        let (dx, dy) = position.anchors();
        (dx != 0. || dy != 0.).then_some(Alignment { screen, dx, dy })
    }
    pub fn cycles(&self) -> bool {
        use Tile::*;
        matches!(
            self,
            Self::Standard(TopHalf | LeftHalf | CenterHalf | RightHalf | BottomHalf)
        )
    }
    pub fn place(
        &self,
        screen: Frame,
        old: Frame,
        gaps: [f64; 6],
        ratio: f64,
        maximize_gaps: bool,
    ) -> Result<Frame, String> {
        use Tile::*;
        let [l, t, r, b, h, v] = gaps;
        let area = Frame {
            x: screen.x + l,
            y: screen.y + t,
            w: screen.w - l - r,
            h: screen.h - t - b,
        };
        let result = match self {
            Self::Custom(layout) => layout.place(area, h, v),
            Self::Standard(a) => match a {
                Maximize if !maximize_gaps => screen,
                Maximize => area,
                IncreaseSize => old.resized(area, 0.1),
                DecreaseSize => old.resized(area, -0.1),
                Center => Frame {
                    x: area.x + (area.w - old.w) / 2.,
                    y: area.y + (area.h - old.h) / 2.,
                    ..old
                },
                MaximizeHorizontally => Frame {
                    x: area.x,
                    w: area.w,
                    ..old
                },
                MaximizeVertically => Frame {
                    y: area.y,
                    h: area.h,
                    ..old
                },
                Restore | NextDisplay | PreviousDisplay => {
                    return Err("requires a live window".into());
                }
                _ => a.layout(ratio).place(area, h, v),
            },
        };
        if result.w < 1. || result.h < 1. {
            return Err("gaps or ratios leave no room for window".into());
        }
        Ok(result)
    }
}
impl Tile {
    fn layout(self, q: f64) -> Layout {
        use Position as P;
        use Tile::*;
        let (width, height, position) = match self {
            TopLeft => (0.5, 0.5, P::TopLeft),
            TopRight => (0.5, 0.5, P::TopRight),
            BottomLeft => (0.5, 0.5, P::BottomLeft),
            BottomRight => (0.5, 0.5, P::BottomRight),
            TopHalf => (1., q, P::Top),
            BottomHalf => (1., q, P::Bottom),
            LeftHalf => (q, 1., P::Left),
            CenterHalf => (q, 1., P::Center),
            RightHalf => (q, 1., P::Right),
            FirstThird => (1. / 3., 1., P::Left),
            CenterThird => (1. / 3., 1., P::Center),
            LastThird => (1. / 3., 1., P::Right),
            LeftTwoThirds => (2. / 3., 1., P::Left),
            RightTwoThirds => (2. / 3., 1., P::Right),
            CenterTwoThirds => (2. / 3., 1., P::Center),
            AlmostMaximize => (0.9, 0.9, P::Center),
            _ => unreachable!("non-grid action"),
        };
        Layout {
            width,
            height,
            position,
        }
    }
}
#[derive(Clone, Copy)]
pub struct Alignment {
    screen: Frame,
    dx: f64,
    dy: f64,
}
impl Alignment {
    // macOS can cap growth at the old origin. Move with enough room for
    // the requested size, while respecting any larger minimum dimensions.
    pub fn destination(self, target: Frame, accepted: Frame) -> Frame {
        self.fit(
            target,
            Frame {
                w: accepted.w.max(target.w),
                h: accepted.h.max(target.h),
                ..accepted
            },
        )
    }
    // Keep the requested edge when an app enforces a different size.
    pub fn fit(self, target: Frame, actual: Frame) -> Frame {
        let axis = |origin: f64, delta: f64, anchor: f64, start: f64, available: f64| {
            (origin + anchor * delta)
                .round()
                .clamp(start, start + available.max(0.))
        };
        let s = self.screen;
        Frame {
            x: axis(target.x, target.w - actual.w, self.dx, s.x, s.w - actual.w),
            y: axis(target.y, target.h - actual.h, self.dy, s.y, s.h - actual.h),
            ..actual
        }
    }
}
impl Position {
    fn anchors(self) -> (f64, f64) {
        use Position::*;
        let dx = match self {
            TopLeft | Left | BottomLeft => 0.,
            TopRight | Right | BottomRight => 1.,
            _ => 0.5,
        };
        let dy = match self {
            TopLeft | Top | TopRight => 0.,
            BottomLeft | Bottom | BottomRight => 1.,
            _ => 0.5,
        };
        (dx, dy)
    }
}
impl Layout {
    fn place(self, a: Frame, h: f64, v: f64) -> Frame {
        let (dx, dy) = self.position.anchors();
        // Round shared boundaries, never two independent tile widths.
        let axis = |length: f64, gap: f64, fraction: f64, anchor: f64| {
            let start = (1. - fraction) * anchor;
            let lo = ((length + gap) * start).round();
            let hi = ((length + gap) * (start + fraction)).round();
            (lo, hi - lo - gap)
        };
        let (x, w) = axis(a.w, h, self.width, dx);
        let (y, h) = axis(a.h, v, self.height, dy);
        Frame {
            x: a.x + x,
            y: a.y + y,
            w,
            h,
        }
    }
}

#[derive(Default)]
pub struct History {
    pub original: Option<Frame>,
    pub last: Option<(Action, Frame, usize)>,
}
impl History {
    pub fn record(&mut self, action: Action, original: Frame, target: Frame, index: usize) {
        if action == Action::Standard(Tile::Restore) {
            *self = Self::default();
        } else {
            self.original.get_or_insert(original);
            self.last = Some((action, target, index));
        }
    }
    pub fn next(&mut self, a: &Action, now: Frame, running: bool) -> usize {
        if let Some((previous, expected, index)) = &self.last {
            if !running && !expected.close(now) && *a != Action::Standard(Tile::Restore) {
                *self = Self::default();
            } else if previous == a && a.cycles() {
                return index + 1;
            }
        }
        0
    }
}
