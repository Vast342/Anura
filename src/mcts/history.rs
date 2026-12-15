/*
    Anura
    Copyright (C) 2026 Joseph Pasfield

    This program is free software: you can redistribute it and/or modify
    it under the terms of the GNU General Public License as published by
    the Free Software Foundation, either version 3 of the License, or
    (at your option) any later version.

    This program is distributed in the hope that it will be useful,
    but WITHOUT ANY WARRANTY; without even the implied warranty of
    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
    GNU General Public License for more details.

    You should have received a copy of the GNU General Public License
    along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/
// todo: refactor this to use a HistoryTable trait maybe?
// or just a single function to update all histories

use crate::{mcts::search::to_cp, types::moves::Move};

// History Gravity
const fn scale_bonus(curr_score: i16, bonus: i16, limit: i16) -> i16 {
    bonus - ((curr_score as i32 * bonus.abs() as i32) / limit as i32) as i16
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
