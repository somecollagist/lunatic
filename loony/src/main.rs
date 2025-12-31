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

mod options;

use lunatic::{self, compiler::OutputToken, instruction::BytecodeInst};

use std::{cell::LazyCell, env};

const OPTIONS: LazyCell<options::Options> = LazyCell::new(|| options::Options::get());

fn main() {
  if OPTIONS.has_version_flag() {
    println!("Lunatic version: {}", lunatic::version());
    println!("Loony version:   {}", version());
    std::process::exit(0);
  }

  let content_unchecked = std::fs::read_to_string(OPTIONS.nth(1).unwrap());
  let mut line_number: usize = 0;
  let content = content_unchecked.unwrap();
  let sloc =
    content
      .split("\n")
      .map(|t| { line_number += 1; lunatic::compiler::compile(t, line_number) } )
      .collect::<Vec<Result<OutputToken, OutputToken>>>();

  let errors = sloc
    .iter()
    .filter(|t| t.is_err())
    .map(|s| (s.as_ref().err().unwrap().source, s.as_ref().err().unwrap().line))
    .collect::<Vec<(&str, usize)>>();
  if errors.len() > 0 {
    for err in errors {
      println!("Error on line {}: `{}`", err.1, err.0);
    }
    panic!()
  }

  let mut state = lunatic::run::State::new();
  let status = state.execute(
    sloc
      .iter()
      .map(|t| t.as_ref().unwrap().instruction)
      .filter(|s| s.is_some())
      .map(|u| u.unwrap())
      .collect::<Vec<BytecodeInst>>()
  );

  return ();
}

fn version() -> &'static str {
  env!("CARGO_PKG_VERSION")
}
