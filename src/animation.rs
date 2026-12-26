use crate::layout::Frame;
use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Animation {
    pub enabled: bool,
    #[serde(rename = "type")]
    pub kind: Kind,
    pub respect_reduce_motion: bool,
    pub spring: Spring,
    pub easing: Easing,
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
pub enum Kind {
    Spring,
    Easing,
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Spring {
    preset: Preset,
    stiffness: f64,
    damping: f64,
    mass: f64,
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "lowercase")]
enum Preset {
    Snappy,
    Smooth,
    Bouncy,
    Custom,
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(deny_unknown_fields)]
pub struct Easing {
    duration_ms: u16,
    curve: Curve,
}
#[derive(Debug, Copy, Clone, Serialize, Deserialize, JsonSchema)]
#[serde(rename_all = "kebab-case")]
enum Curve {
    Linear,
    EaseIn,
    EaseOut,
    EaseInOut,
    EaseOutCubic,
    EaseOutQuint,
}
impl Animation {
    pub fn validate(&self) -> Result<(), String> {
        let s = self.spring;
        if !(1..=5000).contains(&self.easing.duration_ms) {
            return Err("duration_ms must be 1..5000".into());
        }
        if !(1.0..=2000.).contains(&s.stiffness)
            || !(0.1..=100.).contains(&s.damping)
            || !(0.1..=10.).contains(&s.mass)
        {
            return Err("spring: stiffness 1..2000, damping 0.1..100, mass 0.1..10".into());
        }
        Ok(())
    }
}
impl Curve {
    fn sample(self, t: f64) -> f64 {
        match self {
            Self::Linear => t,
            Self::EaseIn => t * t,
            Self::EaseOut => 1. - (1. - t).powi(2),
            Self::EaseInOut => t * t * (3. - 2. * t),
            Self::EaseOutCubic => 1. - (1. - t).powi(3),
            Self::EaseOutQuint => 1. - (1. - t).powi(5),
        }
    }
}
impl Spring {
    fn advance(self, x: &mut f64, v: &mut f64, target: f64, seconds: f64) {
        let (k, d, m) = match self.preset {
            Preset::Snappy => (900., 54., 1.),
            Preset::Smooth => (400., 40., 1.),
            Preset::Bouncy => (500., 27., 1.),
            Preset::Custom => (self.stiffness, self.damping, self.mass),
        };
        // Small semi-implicit steps stay stable across delayed AX calls.
        let mut left = seconds;
        while left > 0. {
            let dt = left.min(0.001);
            *v += ((target - *x) * k - d * *v) * dt / m;
            *x += *v * dt;
            left -= dt;
        }
    }
}
pub struct Motion {
    from: Frame,
    target: Frame,
    pub velocity: Frame,
    pub current: Frame,
    elapsed: f64,
    settings: Animation,
}
impl Motion {
    pub fn new(from: Frame, target: Frame, velocity: Frame, settings: Animation) -> Self {
        Self {
            from,
            target,
            velocity,
            current: from,
            elapsed: 0.,
            settings,
        }
    }
    pub fn step(&mut self, dt: f64) -> (Frame, bool) {
        self.elapsed += dt;
        let mut done = true;
        let mut axis = |from: f64, x: &mut f64, v: &mut f64, to: f64| match self.settings.kind {
            Kind::Spring => {
                self.settings.spring.advance(x, v, to, dt.min(0.1));
                done &= (*x - to).abs() < 0.4 && v.abs() < 5.;
            }
            Kind::Easing => {
                let e = self.settings.easing;
                let t = (self.elapsed * 1000. / f64::from(e.duration_ms)).min(1.);
                *x = from + (to - from) * e.curve.sample(t);
                done &= t >= 1.;
            }
        };
        let (a, b, c, d) = (
            self.from,
            &mut self.current,
            &mut self.velocity,
            self.target,
        );
        axis(a.x, &mut b.x, &mut c.x, d.x);
        axis(a.y, &mut b.y, &mut c.y, d.y);
        axis(a.w, &mut b.w, &mut c.w, d.w);
        axis(a.h, &mut b.h, &mut c.h, d.h);
        if done || self.elapsed >= 5. {
            return (self.target, true);
        }
        (
            Frame {
                w: b.w.max(1.),
                h: b.h.max(1.),
                ..*b
            },
            false,
        )
    }
}
