//! Draws the sample pages: flat panels and a large page number.

/// Which segments of a seven segment digit are lit (a, b, c, d, e, f, g).
const DIGITS: [u8; 10] = [
    0b0111111, 0b0000110, 0b1011011, 0b1001111, 0b1100110, 0b1101101, 0b1111101, 0b0000111,
    0b1111111, 0b1101111,
];

struct Canvas {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl Canvas {
    fn new(width: u32, height: u32, color: [u8; 3]) -> Self {
        Self {
            width,
            height,
            pixels: color.repeat((width * height) as usize),
        }
    }

    fn rect(&mut self, x: u32, y: u32, w: u32, h: u32, color: [u8; 3]) {
        for row in y..(y + h).min(self.height) {
            for column in x..(x + w).min(self.width) {
                let at = ((row * self.width + column) * 3) as usize;
                self.pixels[at..at + 3].copy_from_slice(&color);
            }
        }
    }

    fn digit(&mut self, digit: u32, x: u32, y: u32, size: u32, color: [u8; 3]) {
        let lit = DIGITS[(digit % 10) as usize];
        let thick = size / 6;
        let segments = [
            (0, 0, size, thick),
            (size - thick, 0, thick, size),
            (size - thick, size, thick, size),
            (0, 2 * size - thick, size, thick),
            (0, size, thick, size),
            (0, 0, thick, size),
            (0, size - thick / 2, size, thick),
        ];
        for (bit, (dx, dy, w, h)) in segments.into_iter().enumerate() {
            if lit & (1 << bit) != 0 {
                self.rect(x + dx, y + dy, w, h, color);
            }
        }
    }

    fn number(&mut self, value: u32, center_x: u32, y: u32, size: u32, color: [u8; 3]) {
        let digits: Vec<u32> = value
            .to_string()
            .bytes()
            .map(|b| u32::from(b - b'0'))
            .collect();
        let advance = size + size / 3;
        let total = advance * digits.len() as u32 - size / 3;
        let mut x = center_x.saturating_sub(total / 2);
        for digit in digits {
            self.digit(digit, x, y, size, color);
            x += advance;
        }
    }

    fn into_png(self) -> Result<Vec<u8>, png::EncodingError> {
        let mut out = Vec::new();
        let mut encoder = png::Encoder::new(&mut out, self.width, self.height);
        encoder.set_color(png::ColorType::Rgb);
        encoder.set_depth(png::BitDepth::Eight);
        let mut writer = encoder.write_header()?;
        writer.write_image_data(&self.pixels)?;
        writer.finish()?;
        Ok(out)
    }
}

/// A small deterministic hash so each title and page gets its own look.
fn mix(seed: &str) -> u32 {
    seed.bytes().fold(2_166_136_261, |h, b| {
        (h ^ u32::from(b)).wrapping_mul(16_777_619)
    })
}

pub(crate) fn page_png(
    seed: &str,
    number: u32,
    width: u32,
    height: u32,
) -> Result<Vec<u8>, png::EncodingError> {
    let title = seed.split('/').next().unwrap_or(seed);
    let base = mix(title).to_le_bytes();
    let paper = [235, 232, 224];
    let ink = [32, 30, 36];
    let accent = [60 + base[0] / 2, 60 + base[1] / 2, 60 + base[2] / 2];

    let mut canvas = Canvas::new(width, height, paper);
    let margin = width / 20;
    let inner = width - 2 * margin;
    let panel_height = (width * 2 / 5).max(1);
    let mut y = margin;
    let mut shape = mix(seed);
    while y + panel_height <= height - margin {
        canvas.rect(margin, y, inner, panel_height, ink);
        canvas.rect(margin + 6, y + 6, inner - 12, panel_height - 12, paper);
        let block_width = inner / 3 + shape % (inner / 3);
        let block_x = margin + 24 + (shape >> 8) % (inner - block_width - 48);
        canvas.rect(
            block_x,
            y + panel_height / 4,
            block_width,
            panel_height / 2,
            accent,
        );
        shape = shape.wrapping_mul(1_103_515_245).wrapping_add(12_345);
        y += panel_height + margin;
    }
    let size = width / 8;
    let top = height / 2 - size;
    canvas.rect(width / 4, top - size / 2, width / 2, 3 * size, paper);
    canvas.number(number, width / 2, top, size, ink);
    canvas.into_png()
}
