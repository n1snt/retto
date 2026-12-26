#[derive(PartialEq, Eq, PartialOrd, Ord, Debug, Clone, Copy)]
#[repr(C)]
pub struct Shortcut {
    pub key: u32,
    pub mods: u32,
}

// Carbon virtual key codes in physical ANSI keyboard order.
const KEYS: &str = "a s d f h g z x c v - b q w e r y t 1 2 3 4 6 5 = 9 7 minus 8 0 ] o u [ i p return l j ' k ; backslash , / n m . tab space ` backspace";
impl Shortcut {
    pub fn parse(input: &str) -> Result<Self, String> {
        let err = || format!("invalid shortcut: {input}");
        let lower = input.to_ascii_lowercase();
        let mut parts = lower.split('+');
        let last = parts.next_back().ok_or_else(err)?;
        let key = match last {
            "escape" => 53,
            "left" => 123,
            "right" => 124,
            "down" => 125,
            "up" => 126,
            _ => u32::try_from(
                KEYS.split_whitespace()
                    .position(|k| k == last && k != "-")
                    .ok_or_else(err)?,
            )
            .map_err(|_| err())?,
        };
        let mut mods = 0;
        for m in parts {
            let bit = match m {
                "cmd" => 256,
                "shift" => 512,
                "alt" | "option" => 2048,
                "ctrl" | "control" => 4096,
                _ => return Err(err()),
            };
            if mods & bit != 0 {
                return Err(err());
            }
            mods |= bit;
        }
        if mods == 0 {
            return Err(err());
        }
        Ok(Self { key, mods })
    }
}
