/// Color in RGB space, each channel taking one byte.
#[derive(Default, Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Rgb {
    /// Red channel.
    pub r: u8,
    /// Green channel.
    pub g: u8,
    /// Blue channel.
    pub b: u8,
}

/// Colors that can be represented as [bytewise RGB](Rgb).
pub trait AsRgb {
    /// Converts this color into a [bytewise RGB representation](Rgb).
    fn as_rgb(&self) -> Rgb;
}

impl AsRgb for Rgb {
    fn as_rgb(&self) -> Rgb {
        *self
    }
}
