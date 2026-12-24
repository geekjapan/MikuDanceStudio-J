//! Several pictures as one, each with the number of its frame.

use super::Shot;
use mds_render::Image;

/// 5 x 7 dots, a row in each byte.
const DIGITS: [[u8; 7]; 10] = [
    [14, 17, 19, 21, 25, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [31, 2, 4, 2, 1, 17, 14],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 30, 1, 1, 17, 14],
    [6, 8, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 2, 12],
];

pub struct Sheet {
    pub size: [u32; 2],
    pub columns: u32,
    /// The size of each picture.
    pub tile: [u32; 2],
    rgba: Vec<u8>,
}

pub fn columns(pictures: usize) -> u32 {
    match pictures {
        0 | 1 => 1,
        2..=4 => 2,
        _ => 3,
    }
}

/// [`sheet`] as a JPEG of up to `most` bytes. When the worst quality has more than that, the
/// pictures come smaller than `tile`.
pub fn fitted(shots: &[Shot], tile: [u32; 2], most: usize) -> Result<(Sheet, Vec<u8>), String> {
    let mut whole = sheet(shots, tile);
    let mut bytes = whole.jpeg(most)?;
    while bytes.len() > most {
        // The bytes go with the pixels, or a little slower.
        let by = (most as f64 / bytes.len() as f64).sqrt() * 0.95;
        let small = whole
            .tile
            .map(|side| ((f64::from(side) * by) as u32).max(1));
        let shots = shots.iter().map(|shot| Shot {
            frame: shot.frame,
            rgba: Image::new(tile[0], tile[1], shot.rgba.clone())
                .resized(small[0], small[1])
                .rgba,
            points: Vec::new(),
        });
        whole = sheet(&shots.collect::<Vec<_>>(), small);
        bytes = whole.jpeg(most)?;
    }
    Ok((whole, bytes))
}

/// `shots`, each of the size `tile`, row by row. A single one has no number on it.
fn sheet(shots: &[Shot], tile: [u32; 2]) -> Sheet {
    let columns = columns(shots.len());
    let rows = (shots.len() as u32).div_ceil(columns);
    let size = [tile[0] * columns, tile[1] * rows];
    let mut sheet = Sheet {
        size,
        columns,
        tile,
        rgba: [40, 40, 40, 255].repeat(size[0] as usize * size[1] as usize),
    };
    let row = tile[0] as usize * 4;
    for (i, shot) in shots.iter().enumerate() {
        let [left, top] = sheet.place(i);
        for (y, pixels) in shot.rgba.chunks_exact(row).enumerate() {
            let to = ((top as usize + y) * size[0] as usize + left as usize) * 4;
            sheet.rgba[to..to + row].copy_from_slice(pixels);
        }
        if shots.len() > 1 {
            sheet.number(shot.frame, [left, top]);
        }
    }
    sheet
}

impl Sheet {
    /// The top left corner of picture `i`.
    pub fn place(&self, i: usize) -> [u32; 2] {
        let i = i as u32;
        let [width, height] = self.tile;
        [i % self.columns * width, i / self.columns * height]
    }

    /// White on black in the corner of the picture at `left` and `top`.
    fn number(&mut self, number: u32, [left, top]: [u32; 2]) {
        let scale = (self.tile[1] / 144).max(2);
        let text = number.to_string();
        let digits: Vec<_> = text
            .bytes()
            .map(|b| DIGITS[usize::from(b - b'0')])
            .collect();
        let (width, height) = ((digits.len() as u32 * 6 + 1) * scale, 9 * scale);
        for y in 0..height.min(self.tile[1]) {
            for x in 0..width.min(self.tile[0]) {
                let (column, row) = (x / scale, y / scale);
                let on = (1..8).contains(&row)
                    && column % 6 != 0
                    && digits[(column / 6) as usize][row as usize - 1] >> (5 - column % 6) & 1 == 1;
                let at = ((top + y) as usize * self.size[0] as usize + (left + x) as usize) * 4;
                self.rgba[at..at + 3].fill(if on { 255 } else { 0 });
            }
        }
    }

    /// A JPEG as good as `most` bytes allow, or the worst.
    fn jpeg(&self, most: usize) -> Result<Vec<u8>, String> {
        let [width, height] = self.size;
        let mut bytes = Vec::new();
        for quality in [85, 70, 50, 30] {
            bytes = mds_render::still::jpeg(width, height, &self.rgba, quality)?;
            if bytes.len() <= most {
                break;
            }
        }
        Ok(bytes)
    }
}

/// A line of one pixel. The part outside the picture is left out.
pub fn line(rgba: &mut [u8], size: [u32; 2], from: [i32; 2], to: [i32; 2], color: [u8; 3]) {
    let [dx, dy] = [0, 1].map(|i| f64::from(to[i]) - f64::from(from[i]));
    let length = dx.abs().max(dy.abs()).max(1.0);
    // The span of the line that can be inside, so that one far outside costs nothing.
    let (mut first, mut last) = (0.0_f64, 1.0_f64);
    for (start, d, side) in [(from[0], dx, size[0]), (from[1], dy, size[1])] {
        let (start, side) = (f64::from(start), f64::from(side) - 1.0);
        if d == 0.0 {
            if !(0.0..=side).contains(&start) {
                return;
            }
            continue;
        }
        let ends = [-start / d, (side - start) / d];
        first = first.max(ends[0].min(ends[1]));
        last = last.min(ends[0].max(ends[1]));
    }
    if first > last {
        return;
    }
    for i in (first * length).ceil() as i64..=(last * length).floor() as i64 {
        let t = i as f64 / length;
        let x = (f64::from(from[0]) + dx * t).round() as usize;
        let y = (f64::from(from[1]) + dy * t).round() as usize;
        let at = (y * size[0] as usize + x) * 4;
        rgba[at..at + 3].copy_from_slice(&color);
    }
}
