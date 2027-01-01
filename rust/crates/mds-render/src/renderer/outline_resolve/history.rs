//! Empirically calibrated compatibility model for tile write ordering.
//! These constants describe this approximation, not a GPU specification.

const REGION_WIDTH: usize = 256;
const REGION_HEIGHT: usize = 128;
const GROUPS: usize = 7;
const HISTORY_SPAN: usize = 64;

#[derive(Default)]
struct Block {
    pending: u64,
    last: usize,
    seen: u64,
    repeated: u64,
    prior_seen: u64,
    prior_repeated: u64,
    first_material: Option<usize>,
    multiple_materials: bool,
}

impl Block {
    fn write(&mut self, sequence: usize, material: usize) {
        let samples = std::mem::take(&mut self.pending);
        if sequence - self.last > HISTORY_SPAN {
            self.seen = 0;
            self.repeated = 0;
        }
        self.last = sequence;
        self.repeated |= self.seen & samples;
        self.seen |= samples;
        self.prior_repeated |= self.prior_seen & samples;
        self.prior_seen |= samples;
        if let Some(first) = self.first_material {
            self.multiple_materials |= first != material;
        } else {
            self.first_material = Some(material);
        }
    }

    fn is_complete(&self) -> bool {
        (self.seen == u64::MAX && self.repeated == 0)
            || (self.prior_seen == u64::MAX && self.prior_repeated == 0 && !self.multiple_materials)
    }
}

pub(super) struct History {
    width: usize,
    across: usize,
    down: usize,
    regions_across: usize,
    blocks: Vec<Block>,
    touched: Vec<usize>,
    sequence: Vec<usize>,
}

impl History {
    pub(super) fn new(width: u32, height: u32) -> Self {
        let (width, height) = (width as usize, height as usize);
        let (across, down) = (width / 2, height / 4);
        let regions_across = width.div_ceil(REGION_WIDTH);
        Self {
            width,
            across,
            down,
            regions_across,
            blocks: std::iter::repeat_with(Block::default)
                .take(across * down)
                .collect(),
            touched: Vec::new(),
            sequence: vec![0; regions_across * height.div_ceil(REGION_HEIGHT) * GROUPS],
        }
    }

    pub(super) fn record(&mut self, pixel: usize, sample: usize) {
        let (x, y) = (pixel % self.width, pixel / self.width);
        let (bx, by) = (x / 2, y / 4);
        if bx >= self.across || by >= self.down {
            return;
        }
        let index = by * self.across + bx;
        let block = &mut self.blocks[index];
        if block.pending == 0 {
            self.touched.push(index);
        }
        let offset = (y % 4) * 2 + x % 2;
        block.pending |= 1u64 << (offset * 8 + sample);
    }

    pub(super) fn finish_primitive(&mut self, material: usize) {
        self.touched.sort_unstable();
        for index in self.touched.drain(..) {
            let (x, y) = (index % self.across * 2, index / self.across * 4);
            let region = x / REGION_WIDTH + (y / REGION_HEIGHT) * self.regions_across;
            let stripe =
                ((x / 8) as isize - (y / 16) as isize).rem_euclid(GROUPS as isize) as usize;
            let sequence = &mut self.sequence[region * GROUPS + stripe];
            *sequence += 1;
            self.blocks[index].write(*sequence, material);
        }
    }

    pub(super) fn complete_blocks(&self) -> impl Iterator<Item = (usize, usize)> + '_ {
        self.blocks
            .iter()
            .enumerate()
            .filter(|(_, block)| block.is_complete())
            .map(|(i, _)| (i % self.across * 2, i / self.across * 4))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_block_needs_complete_coverage_without_repeat_writes() {
        let mut history = History::new(3, 5);
        for y in 0..4 {
            for x in 0..2 {
                for sample in 0..8 {
                    history.record(y * 3 + x, sample);
                }
            }
        }
        history.record(2, 0);
        history.record(12, 0);
        history.finish_primitive(1);
        assert_eq!(history.complete_blocks().collect::<Vec<_>>(), [(0, 0)]);

        history.record(0, 0);
        history.finish_primitive(2);
        assert!(history.complete_blocks().next().is_none());
    }

    #[test]
    fn history_expires_after_the_calibrated_span() {
        let mut block = Block {
            pending: u64::MAX,
            ..Block::default()
        };
        block.write(1, 1);
        block.pending = u64::MAX;
        block.write(1 + HISTORY_SPAN, 2);
        assert!(!block.is_complete());
        block.pending = u64::MAX;
        block.write(2 + 2 * HISTORY_SPAN, 2);
        assert!(block.is_complete());
    }
}
