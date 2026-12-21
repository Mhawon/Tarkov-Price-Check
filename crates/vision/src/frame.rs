//! Vue sur une image de l'écran, sans copie.

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PixelFormat {
    /// Format des captures Windows.
    Bgra,
    Rgba,
}

#[derive(Clone, Copy)]
pub struct Frame<'a> {
    data: &'a [u8],
    width: usize,
    height: usize,
    /// Octets par ligne, remplissage compris.
    stride: usize,
    format: PixelFormat,
}

impl<'a> Frame<'a> {
    /// Renvoie `None` si le tampon est trop petit pour les dimensions annoncées.
    pub fn new(
        data: &'a [u8],
        width: usize,
        height: usize,
        stride: usize,
        format: PixelFormat,
    ) -> Option<Self> {
        let row = width.checked_mul(4)?;
        let needed = stride
            .checked_mul(height.checked_sub(1)?)?
            .checked_add(row)?;
        (width > 0 && stride >= row && data.len() >= needed).then_some(Self {
            data,
            width,
            height,
            stride,
            format,
        })
    }

    pub fn width(&self) -> usize {
        self.width
    }

    pub fn height(&self) -> usize {
        self.height
    }

    /// Couleur `[r, g, b]`.
    #[inline]
    pub(crate) fn rgb(&self, x: usize, y: usize) -> [u8; 3] {
        let i = y * self.stride + x * 4;
        let p = &self.data[i..i + 3];
        match self.format {
            PixelFormat::Bgra => [p[2], p[1], p[0]],
            PixelFormat::Rgba => [p[0], p[1], p[2]],
        }
    }

    /// Copie une zone, ramenée aux limites de l'image.
    pub fn crop(&self, x: usize, y: usize, width: usize, height: usize) -> TitleImage {
        let (x, y) = (x.min(self.width), y.min(self.height));
        let width = width.min(self.width - x);
        let height = height.min(self.height - y);
        let rgb = (y..y + height)
            .flat_map(|py| (x..x + width).flat_map(move |px| self.rgb(px, py)))
            .collect();
        TitleImage { width, height, rgb }
    }
}

/// Image du titre. Comparable, pour ne relancer l'OCR que si le titre a changé.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TitleImage {
    pub width: usize,
    pub height: usize,
    /// Trois octets par pixel, sans remplissage.
    pub rgb: Vec<u8>,
}
