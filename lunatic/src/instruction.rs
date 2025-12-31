// SPDX-License-Identifier: AGPL-3.0-or-later
/*
  Copyright (C) 2025  Johann Scott
  
  This program is free software: you can redistribute it and/or modify
  it under the terms of the GNU Affero General Public License as published
  by the Free Software Foundation, either version 3 of the License, or
  (at your option) any later version.
  
  This program is distributed in the hope that it will be useful,
  but WITHOUT ANY WARRANTY; without even the implied warranty of
  MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
  GNU Affero General Public License for more details.
  
  You should have received a copy of the GNU Affero General Public License
  along with this program.  If not, see <https://www.gnu.org/licenses/>.
*/

/*
  Bytecode instructions are 16-bits and are structured as follows:

   0xF  0xE  0xD  0xC  0xB  0xA  0x9  0x8   0x7  0x6  0x5  0x4  0x3  0x2  0x1  0x0
  | v1 | v2 | n1 | n2 | n3 | n4 | 1  | 0  || v3 | v4 | n5 | n6 | n7 | n8 | nv | 1  |

  Bits 0, 8, and 9 are constants to differentiate between halves of the instruction and
  to prevent any instructions from being null bytes.

  Bits 6, 7, E, and F encode the verb used, with bit F (v1) being the most significant bit.

  Bits 1-5 and A-D encode the noun used. Bit 1 (nv) is the most significant bit - it will
  be set if the encoded noun is a variable, and unset if it is a constant. Thereafter, bit
  D (n1) is the most significant bit.
*/

#[derive(Clone, Copy, Debug)]
pub struct BytecodeInst(u16);

const V1_INDEX: u8 = 0xF;
const V2_INDEX: u8 = 0xE;
const N1_INDEX: u8 = 0xD;
const N2_INDEX: u8 = 0xC;
const N3_INDEX: u8 = 0xB;
const N4_INDEX: u8 = 0xA;
const C1_INDEX: u8 = 0x9;
const C2_INDEX: u8 = 0x8;
const V3_INDEX: u8 = 0x7;
const V4_INDEX: u8 = 0x6;
const N5_INDEX: u8 = 0x5;
const N6_INDEX: u8 = 0x4;
const N7_INDEX: u8 = 0x3;
const N8_INDEX: u8 = 0x1;
const NV_INDEX: u8 = 0x1;
const C3_INDEX: u8 = 0x0;

const MAGIC: u8 = 0b101;

#[repr(u16)]
pub enum Verb {
  PrintUntilNull,
  ReadAndAppend,
  BPush,
  BPop,
  BCopyInto,
  BCopyFrom,
  BAdd,
  BMul,
  BDiv,
  BNand,
  Compare,
  JumpUnconditional,
  JumpIfEqual,
  JumpIfLess,
  Label,
  SetMode,
}

impl BytecodeInst {
  pub fn new(instd: u16) -> Self {
    Self(instd)
  }

  fn bit(&self, idx: u8) -> bool {
    if idx > 15 {
      panic!("Cannot index beyond bit 15 of bytecode instruction! Attempted {}.", idx);
    }

    (self.0 & (1 << idx)) != 0
  }

  fn collect_bits(&self, idxs: &[u8]) -> u16 {
    let highest_power = 1 << (idxs.len() - 1);
    let mut ret = 0;
    for idx in idxs {
      if self.bit(*idx) { ret += highest_power; }
      highest_power >> 1;
    }
    ret
  }

  pub fn verb(&self) -> Verb {
    unsafe {
      std::mem::transmute(
        self.collect_bits(&[
          V1_INDEX,
          V2_INDEX,
          V3_INDEX,
          V4_INDEX
        ])
      )
    }
  }

  pub fn is_variable(&self) -> bool {
    self.bit(NV_INDEX)
  }

  fn noun(&self) -> u8 {
    // Safety: Always safe!
    self.collect_bits(&[
      N1_INDEX,
      N2_INDEX,
      N3_INDEX,
      N4_INDEX,
      N5_INDEX,
      N6_INDEX,
      N7_INDEX,
      N8_INDEX
    ]).try_into().unwrap()
  }

  pub fn const_noun(&self) -> Option<u8> {
    if self.is_variable() { return None; }
    Some(self.noun())
  }

  pub fn var_noun(&self) -> Option<u8> {
    if self.is_variable() { return Some(self.noun()); }
    None
  }

  pub fn valid(&self) -> bool {
    self.collect_bits(&[
      C1_INDEX,
      C2_INDEX,
      C3_INDEX
    ]) == MAGIC as u16
  }
}