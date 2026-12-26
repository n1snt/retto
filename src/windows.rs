use crate::{
    animation::Motion,
    config::Config,
    layout::{Action, Alignment, Frame, History, Tile},
    mac::{self, Screen, Window},
};
use std::{collections::VecDeque, time::Instant};

struct Entry {
    window: Window,
    history: History,
    motion: Option<Motion>,
    alignment: Option<Alignment>,
    time: Instant,
}
#[derive(Default)]
pub struct Windows(VecDeque<Entry>);

fn display_for(screens: &[Screen], window: Frame) -> Result<usize, String> {
    let overlap = |s: &Screen| {
        let f = s.area;
        let w = (f.x + f.w).min(window.x + window.w) - f.x.max(window.x);
        let h = (f.y + f.h).min(window.y + window.h) - f.y.max(window.y);
        w.max(0.) * h.max(0.)
    };
    screens
        .iter()
        .enumerate()
        .max_by(|(_, a), (_, b)| overlap(a).total_cmp(&overlap(b)))
        .map(|(i, _)| i)
        .ok_or_else(|| "no usable display".into())
}
impl Windows {
    pub fn run(&mut self, action: Action, c: &Config) -> Result<(), String> {
        let window = Window::current()?;
        let frame = window.frame()?;
        let mut entry = self
            .0
            .iter()
            .position(|e| e.window == window)
            .and_then(|i| self.0.remove(i))
            .unwrap_or(Entry {
                window,
                history: History::default(),
                motion: None,
                alignment: None,
                time: Instant::now(),
            });
        let result = entry.run(action, c, frame);
        self.0.push_front(entry);
        self.0.truncate(128);
        result
    }
    pub fn tick(&mut self) -> bool {
        let mut active = false;
        for e in &mut self.0 {
            if let Some(m) = &mut e.motion {
                let now = Instant::now();
                let previous = m.current;
                let (frame, last) = m.step((now - e.time).as_secs_f64());
                e.time = now;
                match e.window.apply(previous, frame, last, e.alignment) {
                    Err(err) => {
                        eprintln!("{err}");
                        e.motion = None;
                    }
                    Ok(()) if last => {
                        e.motion = None;
                        e.record_actual();
                    }
                    Ok(()) => active = true,
                }
            }
        }
        active
    }
}
impl Entry {
    fn record_actual(&mut self) {
        if let Some((_, frame, _)) = &mut self.history.last
            && let Ok(actual) = self.window.frame()
        {
            *frame = actual;
        }
    }
    fn run(&mut self, a: Action, c: &Config, frame: Frame) -> Result<(), String> {
        let screens = mac::screens();
        let i = display_for(&screens, frame)?;
        let s = &screens[i];
        let idx = self.history.next(&a, frame, self.motion.is_some());
        let transfer = matches!(
            a,
            Action::Standard(Tile::NextDisplay | Tile::PreviousDisplay)
        );
        let restore = a == Action::Standard(Tile::Restore);
        let target = if restore {
            self.history
                .original
                .ok_or("no saved frame for this window")?
        } else if transfer {
            let n = screens.len();
            if n < 2 {
                return Err("connect another display".into());
            }
            let offset = if a == Action::Standard(Tile::NextDisplay) {
                1
            } else {
                n - 1
            };
            frame.transfer(s.area, screens[(i + offset) % n].area)
        } else {
            a.frame(c, &s.name, s.area, frame, idx)?
        };
        let alignment = a.alignment(s.area);
        self.move_to(frame, target, c, s.id, alignment)?;
        self.alignment = alignment;
        if transfer && c.behavior.follow_window_to_display {
            self.window.raise();
        }
        self.history.record(a, frame, target, idx);
        if self.motion.is_none() && !restore {
            self.record_actual();
        }
        Ok(())
    }
    fn move_to(
        &mut self,
        from: Frame,
        target: Frame,
        c: &Config,
        display: u32,
        alignment: Option<Alignment>,
    ) -> Result<(), String> {
        let settings = c.animation;
        if !settings.enabled
            || (settings.respect_reduce_motion && mac::reduce_motion())
            || from.close(target)
            || !mac::clock(display)
        {
            self.window.apply(from, target, true, alignment)?;
            self.motion = None;
        } else {
            let velocity = self.motion.as_ref().map(|m| m.velocity).unwrap_or_default();
            self.motion = Some(Motion::new(from, target, velocity, settings));
            self.time = Instant::now();
        }
        Ok(())
    }
}
