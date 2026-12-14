// todo: refactor this to use a HistoryTable trait maybe?
// or just a single function to update all histories

use crate::{mcts::search::to_cp, types::moves::Move};

// History Gravity
const fn scale_bonus(curr_score: i16, bonus: i16, limit: i16) -> i16 {
    bonus - curr_score * bonus.abs() / limit
}

pub struct ButterflyHistTable {
    // indexed [ctm][from][to]
    table: [[[i16; 64]; 64]; 2],
}

impl ButterflyHistTable {
    pub const CAP: i16 = 8192;

    pub fn load(&self, ctm: u8, mov: Move) -> i16 {
        self.table[ctm as usize][mov.from() as usize][mov.to() as usize]
    }

    pub fn load_mut(&mut self, ctm: u8, mov: Move) -> &mut i16 {
        &mut self.table[ctm as usize][mov.from() as usize][mov.to() as usize]
    }

    pub fn update(&mut self, ctm: u8, mov: Move, mut wdl: f32) {
        wdl = wdl.clamp(0.001, 0.999);
        let score = to_cp(wdl) as i16;

        *self.load_mut(ctm, mov) +=
            scale_bonus(self.load(ctm, mov), score, ButterflyHistTable::CAP);
    }

    pub fn clear(&mut self) {
        for i in 0..2 {
            for j in 0..64 {
                for k in 0..64 {
                    self.table[i][j][k] = 0;
                }
            }
        }
    }
}

impl Default for ButterflyHistTable {
    fn default() -> Self {
        Self {
            table: [[[0; 64]; 64]; 2],
        }
    }
}
