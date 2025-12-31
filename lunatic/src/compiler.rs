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

use std::{cell::LazyCell, num::ParseIntError};

use const_format::concatcp;
use regex::Regex;

use crate::instruction::BytecodeInst;

const WHITESP: &'static str = r"[ \t]";
const NUM_DEC: &'static str = r"[0-9]+";
const NUM_BIN: &'static str = r"0b[01]+";
const NUM_OCT: &'static str = r"0o[0-7]+";
const NUM_HEX: &'static str = r"0x[0-9A-Fa-f]+";
const LITERAL: &'static str = r"'\\?.'";
const KW_VERB: &'static str = r"(?<kw_verb>[Vv][Ee][Rr][Bb])";
const KW_NOUN: &'static str = r"(?<kw_noun>[Nn][Oo][Uu][Nn])";
const ID_VERB: &'static str = concatcp!(r"(?<id_verb>{}|{}|{}|{})", NUM_DEC, NUM_BIN, NUM_OCT, NUM_HEX);
const ID_NOUN: &'static str = concatcp!(r"(?<id_noun>{}|{}|{}|{}|{})", NUM_DEC, NUM_BIN, NUM_OCT, NUM_HEX, LITERAL);
const COMMAND: &'static str = concatcp!(r"(?<command>{}{}+{}{}+{}{}+{})", KW_VERB, WHITESP, ID_VERB, WHITESP, KW_NOUN, WHITESP, ID_NOUN);
const COMMENT: &'static str = r"(?<comment>#.*)";

const SLOC_REGEX: LazyCell<Regex> = LazyCell::new(|| {
  Regex::new(concatcp!(r"^{}?{}*{}?$", COMMAND, WHITESP, COMMENT)).unwrap()
});

#[derive(Debug)]
pub struct OutputToken<'a> {
  pub instruction: Option<BytecodeInst>,
  pub source: &'a str,
  pub line: usize
}

pub fn compile<'a>(inst: &'a str, line_number: usize) -> Result<OutputToken<'a>, OutputToken<'a>> {
  let inst_trimmed = inst.trim();

  macro_rules! no_op {
    () => {
      return Ok(OutputToken {
        instruction: None,
        source: inst,
        line: line_number
      })
    };
  }

  let err_token = OutputToken {
    instruction: None,
    source: inst,
    line: line_number
  };

  if inst_trimmed == "" { no_op!() };
  let captures = SLOC_REGEX.captures(inst_trimmed);
  if captures.is_none() { return Err(err_token); }
  if captures.as_ref().unwrap().name("command").is_none() { no_op!() };

  let id_verb = captures.as_ref().unwrap().name("id_verb").unwrap().as_str().as_bytes();
  let id_noun = captures.as_ref().unwrap().name("id_noun").unwrap().as_str().as_bytes();

  let verb;
       if id_verb.starts_with(b"0b")  { verb = u16::from_ascii_radix(id_verb, 2)  }
  else if id_verb.starts_with(b"0o")  { verb = u16::from_ascii_radix(id_verb, 8)  }
  else if id_verb.starts_with(b"0x")  { verb = u16::from_ascii_radix(id_verb, 16) }
  else                                { verb = u16::from_ascii(id_verb)           }
  if verb.is_err() { return Err(err_token); }

  let noun;
       if id_noun.starts_with(b"0b")  { noun = u16::from_ascii_radix(id_noun, 2)  }
  else if id_noun.starts_with(b"0o")  { noun = u16::from_ascii_radix(id_noun, 8)  }
  else if id_noun.starts_with(b"0x")  { noun = u16::from_ascii_radix(id_noun, 16) }
  else if id_noun.starts_with(b"'")   { noun = char_lit_to_u16(id_noun)           }
  else                                { noun = u16::from_ascii(id_noun)           }
  if noun.is_err() { return Err(err_token); }

  let instb_high =
    ((verb.as_ref().unwrap() & 0b1100) << 4) |  // Higher verb half
    ((noun.as_ref().unwrap() & 0xF0) >> 2)   |  // Higher noun half (bar NV bit)
    0b10;                     // Higher half magic
  let instb_low =
    ((verb.as_ref().unwrap() & 0b0011) << 6) |  // Lower verb half
    ((noun.as_ref().unwrap() & 0x0F) << 2)   |  // Lower verb half
    ((noun.as_ref().unwrap() & 0x100) >> 8)  |  // NV bit
    0b1;                      // Lower half magic
  let instd = (instb_high << 8) | instb_low;

  Ok(OutputToken {
    instruction: Some(BytecodeInst::new(instd)),
    source: inst,
    line: line_number
  })
}

pub fn char_lit_to_u16(id_noun: &[u8]) -> Result<u16, ParseIntError> {
  let mut lit_chars = str::from_utf8(id_noun).unwrap().chars();
  lit_chars.next();
  lit_chars.next_back();
  match lit_chars.next().unwrap() {
    '\\' => {
      match lit_chars.next().unwrap() {
        'n'   => Ok('\n' as u8 as u16),
        'r'   => Ok('\r' as u8 as u16),
        't'   => Ok('\t' as u8 as u16),
        '\\'  => Ok('\\' as u8 as u16),
        '0'   => Ok('\0' as u8 as u16),
        '\''  => Ok('\'' as u8 as u16),
        '"'   => Ok('\"' as u8 as u16),
        a     => u16::from_ascii(&[a as u8]) // Will fail
      }
    }
    a => Ok(a as u8 as u16)
  }
}