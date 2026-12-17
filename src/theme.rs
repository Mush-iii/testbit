//! Palette math lifted from wi-notch (Background::Black / Charcoal etc.)
fn mix(a: u32, b: u32, t: f32) -> u32 {
    let ch = |s: u32| {
        let x = ((a >> s) & 255) as f32;
        let y = ((b >> s) & 255) as f32;
        (x + (y - x) * t).round() as u32
    };
    ch(16) << 16 | ch(8) << 8 | ch(0)
}

#[derive(Clone, Copy)]
pub struct Theme {
    pub base: u32,
    pub accent: u32,
    pub ink: u32,
    pub muted: u32,
    pub card: u32,
    pub control: u32,
    pub hover: u32,
    pub border: u32,
    pub selected: u32,
    pub ok: u32,
    pub warn: u32,
}

impl Theme {
    pub fn new(base: u32, accent: u32) -> Self {
        let ink = 0xffffff;
        Self {
            base,
            accent,
            ink,
            muted: 0xb0b0b6,
            card: mix(base, 0xffffff, 0.075),
            control: mix(base, ink, 0.135),
            hover: mix(base, ink, 0.17),
            border: mix(base, ink, 0.23),
            selected: mix(base, accent, 0.32),
            ok: 0x82e5a1,
            warn: 0xffa569,
        }
    }
    /// wi-notch "Black" — default
    pub fn black() -> Self { Self::new(0x000000, 0x7568ff) }
    pub fn charcoal() -> Self { Self::new(0x29292e, 0x2ce0eb) }
}
