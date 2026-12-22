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

impl Rgb {
    /// Creates a new color from `0xFFFFFF` notation.
    pub const fn rgb(rgb: u32) -> Self {
        Self {
            r: (rgb >> 16) as u8,
            g: (rgb >> 8) as u8,
            b: rgb as u8,
        }
    }
}

#[cfg(feature = "color")]
impl AsRgb for color::Rgba8 {
    fn as_rgb(&self) -> Rgb {
        Rgb { r: self.r, g: self.g, b: self.b }
    }
}

#[cfg(feature = "color")]
impl AsRgb for color::PremulRgba8 {
    fn as_rgb(&self) -> Rgb {
        Rgb { r: self.r, g: self.g, b: self.b }
    }
}

#[cfg(feature = "color")]
impl<CS: color::ColorSpace> AsRgb for color::AlphaColor<CS> {
    fn as_rgb(&self) -> Rgb {
        self.to_rgba8().as_rgb()
    }
}

#[cfg(feature = "color")]
impl<CS: color::ColorSpace> AsRgb for color::OpaqueColor<CS> {
    fn as_rgb(&self) -> Rgb {
        self.to_rgba8().as_rgb()
    }
}

#[cfg(feature = "color")]
impl<CS: color::ColorSpace> AsRgb for color::PremulColor<CS> {
    fn as_rgb(&self) -> Rgb {
        self.to_rgba8().as_rgb()
    }
}

#[cfg(feature = "color")]
impl AsRgb for color::DynamicColor {
    fn as_rgb(&self) -> Rgb {
        self.to_alpha_color::<color::Srgb>().as_rgb()
    }
}
