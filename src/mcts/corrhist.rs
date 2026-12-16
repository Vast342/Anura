use crate::{tunable::Tunables, types::moves::Move};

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
// this is pretty much clarity's implementation lol
pub struct Corrhist {
    // [hash][stm][from][to]
    table: [[[[f32; 64]; 64]; 2]; Corrhist::SIZE],
}

impl Corrhist {
    // can test other sizes, i fear too small of a size and it won't matter and too large of a size and it won't get enough data for each hash
    pub const SIZE: usize = 256;
    pub const MASK: usize = Corrhist::SIZE - 1;

    pub fn push(
        &mut self,
        hash: u64,
        mov: Move,
        ctm: u8,
        policy: f32,
        wdl: f32,
        tunables: &Tunables,
    ) {
        let error = policy - wdl;
        let index = hash as usize & Corrhist::MASK;
        // todo: try weighting this by depth

        let entry = &mut self.table[index][ctm as usize][mov.from() as usize][mov.to() as usize];
        *entry =
            (*entry * (tunables.corrhist_avgsize() - 1.0) + error) / tunables.corrhist_avgsize();
    }

    pub fn clear(&mut self) {
        for i in 0..Corrhist::SIZE {
            for j in 0..2 {
                for k in 0..64 {
                    for l in 0..64 {
                        self.table[i][j][k][l] = 0.0;
                    }
                }
            }
        }
    }

    pub fn correct(&self, logit: f32, mov: Move, ctm: u8, hash: u64, tunables: &Tunables) -> f32 {
        let correction = self.table[hash as usize & Corrhist::MASK][ctm as usize]
            [mov.from() as usize][mov.to() as usize]
            * tunables.corrhist_scale();
        logit + correction
    }
}

impl Default for Corrhist {
    fn default() -> Self {
        Self {
            table: [[[[0.0; 64]; 64]; 2]; Corrhist::SIZE],
        }
    }
}
