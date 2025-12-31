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

use std::{cell::Cell, collections::BTreeMap, io::Read, marker::PhantomData, rc::Rc, sync::Mutex};

use crate::instruction::{BytecodeInst, Verb};

#[derive(Clone)]
struct VarData(Vec<u8>);

impl VarData {
  fn new() -> Self {
    Self::from(Vec::new())
  }

  fn from(data: Vec<u8>) -> Self {
    Self(data)
  }

  fn flush(&mut self) {
    self.0.truncate(0);
  }

  fn push(&mut self, elem: u8) {
    self.0.push(elem);
  }

  fn pop(&mut self) -> u8 {
    self.0.pop().unwrap_or(0)
  }

  fn set(&mut self, value: &Self) {
    self.0 = value.0.clone();
  }

  fn is_numeric(&self) -> bool {
    self.0.len() == 1
  }

  fn number(&self) -> Option<&u8> {
    if self.is_numeric() { Some(&self.0[0]) } else { None }
  }

  fn number_mut(&mut self) -> Option<&mut u8> {
    if self.is_numeric() { Some(&mut self.0[0]) } else { None }
  }
}

type ExecResult<'a> = Result<&'a mut State, &'a str>;

#[derive(Clone, Copy)]
struct CompareState {
  eq: bool,
  lt: bool
}

impl CompareState {
  fn new() -> Self {
    Self {
      eq: false,
      lt: false
    }
  }

  fn set_eq(&mut self, eq: bool) {
    self.eq = eq;
  }

  fn set_lt(&mut self, lt: bool) {
    self.lt = lt;
  }

  fn equal(&self) -> bool {
    self.eq
  }

  fn less_than(&self) -> bool {
    self.lt
  }
}

#[derive(Clone)]
pub struct State {
  b: VarData,
  vars: [VarData; 256],
  instructions: Vec<BytecodeInst>,
  comparison: CompareState,
  pc: usize,
}

impl State {
  pub fn new() -> Self {
    Self {
      b: VarData(Vec::new()),
      vars: [const { VarData(Vec::new()) }; 256],
      instructions: Vec::new(),
      comparison: CompareState::new(),
      pc: 0
    }
  }

  pub fn execute<'a>(&'a mut self, instructions: Vec<BytecodeInst>) -> Result<(), &'a str> {
    self.b.flush();
    self.vars.iter_mut().for_each(|t| t.flush());
    self.instructions = instructions.clone();
    self.comparison = CompareState::new();
    self.pc = 0;

    let state = Mutex::new(self.clone());
    let mut status;

    loop {
      let pc = state.lock().unwrap().pc.clone();
      let mut st = state.lock().unwrap();
      status = st.exec_instruction(self.instructions.get(pc).unwrap());
      if status.is_err() {
        return Err("shit!");
      }
      drop(st);
      if pc > state.lock().unwrap().instructions.len() { return Ok(()) }
    }
  }

  fn exec_instruction<'a>(&'a mut self, instruction: &BytecodeInst) -> ExecResult {
    match instruction.verb() {
      Verb::PrintUntilNull    => { self.print_until_null(&instruction) }
      Verb::ReadAndAppend     => { self.read_and_append(&instruction) }
      Verb::BPush             => { self.bpush(&instruction) }
      Verb::BPop              => { self.bpop(&instruction) }
      Verb::BCopyInto         => { self.bcopyinto(&instruction) }
      Verb::BCopyFrom         => { self.bcopyfrom(&instruction) }
      Verb::BAdd              => { self.badd(&instruction) }
      Verb::BMul              => { self.bmul(&instruction) }
      Verb::BDiv              => { self.bdiv(&instruction) }
      Verb::BNand             => { self.bnand(&instruction) }
      Verb::Compare           => { self.compare(&instruction) }
      Verb::JumpUnconditional => { self.jump_unconditional(&instruction) }
      Verb::JumpIfEqual       => { self.jump_if_equal(&instruction) }
      Verb::JumpIfLess        => { self.jump_if_less(&instruction) }
      Verb::Label             => { self.label(&instruction) }
      Verb::SetMode           => { self.set_mode(&instruction) }
    }
  }

  fn print_until_null(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if instruction.is_variable() {
      for chr in self.vars[instruction.var_noun().unwrap() as usize].0.iter() {
        print!("{}", chr);
      }
    }
    else {
      print!("{}", instruction.const_noun().unwrap() as char);
    }
    self.pc += 1;
    Ok(self)
  }

  fn read_and_append(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if instruction.is_variable() {
      return Err("Cannot read stdin input into constant");
    }
    
    let mut buf: [u8; 1] = [0];
    let mut read_status = std::io::stdin().read(&mut buf);
    while read_status.is_err() {
      read_status = std::io::stdin().read(&mut buf);
    }

    self.vars[instruction.var_noun().unwrap() as usize].push(buf[0]);
    self.pc += 1;
    Ok(self)
  }

  fn bpush(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if instruction.is_variable() {
      for byte in self.vars[instruction.var_noun().unwrap() as usize].0.iter() {
        self.b.push(*byte);
      }
    }
    else {
      self.b.push(instruction.const_noun().unwrap());
    }
    self.pc += 1;
    Ok(self)
  }

  fn bpop(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !instruction.is_variable() {
      return Err("Cannot pop B register into constant");
    }
    
    self.vars[instruction.var_noun().unwrap() as usize].push(self.b.pop());
    self.pc += 1;
    Ok(self)
  }

  fn bcopyinto(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !instruction.is_variable() {
      return Err("Cannot copy B register into constant");
    }
    
    self.vars[instruction.var_noun().unwrap() as usize].set(&self.b);
    self.pc += 1;
    Ok(self)
  }

  fn bcopyfrom(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !instruction.is_variable() {
      self.b.flush();
      self.b.push(instruction.const_noun().unwrap());
    }

    self.b.set(&self.vars[instruction.var_noun().unwrap() as usize]);
    self.pc += 1;
    Ok(self)
  }

  fn badd(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.b.is_numeric() {
      return Err("Cannot perform addition on non-numeric B register");
    }

    let operand;
    if instruction.is_variable() {
      let opvar = &self.vars[instruction.var_noun().unwrap() as usize];
      if opvar.is_numeric() {
        operand = *(opvar.number().unwrap());
      }
      else {
        return Err("Cannot perform addition on non-numeric variable");
      }
    }
    else {
      operand = instruction.const_noun().unwrap()
    }

    *self.b.number_mut().unwrap() = u8::wrapping_add(
      *self.b.number_mut().unwrap(),
      operand
    );
    self.pc += 1;
    Ok(self)
  }

  fn bmul(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.b.is_numeric() {
      return Err("Cannot perform multiplication on non-numeric B register");
    }

    let operand;
    if instruction.is_variable() {
      let opvar = &self.vars[instruction.var_noun().unwrap() as usize];
      if opvar.is_numeric() {
        operand = *(opvar.number().unwrap());
      }
      else {
        return Err("Cannot perform multiplication on non-numeric variable");
      }
    }
    else {
      operand = instruction.const_noun().unwrap()
    }

    *self.b.number_mut().unwrap() = u8::wrapping_mul(
      *self.b.number_mut().unwrap(),
      operand
    );
    self.pc += 1;
    Ok(self)
  }

  fn bdiv(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.b.is_numeric() {
      return Err("Cannot perform division on non-numeric B register");
    }

    let operand;
    if instruction.is_variable() {
      let opvar = &self.vars[instruction.var_noun().unwrap() as usize];
      if opvar.is_numeric() {
        operand = *(opvar.number().unwrap());
      }
      else {
        return Err("Cannot perform division on non-numeric variable");
      }
    }
    else {
      operand = instruction.const_noun().unwrap()
    }

    *self.b.number_mut().unwrap() = u8::wrapping_div(
      *self.b.number_mut().unwrap(),
      operand
    );
    self.pc += 1;
    Ok(self)
  }

  fn bnand(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.b.is_numeric() {
      return Err("Cannot perform NAND-logic on non-numeric B register");
    }

    let operand;
    if instruction.is_variable() {
      let opvar = &self.vars[instruction.var_noun().unwrap() as usize];
      if opvar.is_numeric() {
        operand = *(opvar.number().unwrap());
      }
      else {
        return Err("Cannot perform NAND-logic on non-numeric variable");
      }
    }
    else {
      operand = instruction.const_noun().unwrap()
    }

    *self.b.number_mut().unwrap() = !(*self.b.number_mut().unwrap() | operand);
    self.pc += 1;
    Ok(self)
  }

  fn compare(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.b.is_numeric() {
      return Err("Cannot perform comparision on non-numeric B register");
    }

    let operand;
    if instruction.is_variable() {
      let opvar = &self.vars[instruction.var_noun().unwrap() as usize];
      if opvar.is_numeric() {
        operand = *(opvar.number().unwrap());
      }
      else {
        return Err("Cannot perform comparision on non-numeric variable");
      }
    }
    else {
      operand = instruction.const_noun().unwrap()
    }

    self.comparison.set_eq(*self.b.number().unwrap() == operand);
    self.comparison.set_eq(*self.b.number().unwrap() <  operand);
    self.pc += 1;
    Ok(self)
  }

  fn jump_unconditional(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if instruction.is_variable() {
      let mut dest_bytes = self.vars[instruction.var_noun().unwrap() as usize].0.clone();
      if dest_bytes.len() > size_of::<usize>() {
        return Err("Cannot jump to out-of-bounds instruction.");
      }
      dest_bytes.reverse();
      dest_bytes.resize(size_of::<usize>(), 0);
      dest_bytes.reverse();
      self.pc = usize::from_ne_bytes(*dest_bytes.as_array().unwrap());

      Ok(self)
    }
    else {
      std::process::exit(instruction.const_noun().unwrap() as i32);
    }
  }

  fn jump_if_equal(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.comparison.eq {
      self.pc += 1;
      return Ok(self)
    }
    
    if instruction.is_variable() {
      let mut dest_bytes = self.vars[instruction.var_noun().unwrap() as usize].0.clone();
      if dest_bytes.len() > size_of::<usize>() {
        return Err("Cannot jump to out-of-bounds instruction.");
      }
      dest_bytes.reverse();
      dest_bytes.resize(size_of::<usize>(), 0);
      dest_bytes.reverse();
      self.pc = usize::from_ne_bytes(*dest_bytes.as_array().unwrap());

      Ok(self)
    }
    else {
      std::process::exit(instruction.const_noun().unwrap() as i32);
    }
  }

  fn jump_if_less(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !self.comparison.lt {
      self.pc += 1;
      return Ok(self)
    }
    
    if instruction.is_variable() {
      let mut dest_bytes = self.vars[instruction.var_noun().unwrap() as usize].0.clone();
      if dest_bytes.len() > size_of::<usize>() {
        return Err("Cannot jump to out-of-bounds instruction.");
      }
      dest_bytes.reverse();
      dest_bytes.resize(size_of::<usize>(), 0);
      dest_bytes.reverse();
      self.pc = usize::from_ne_bytes(*dest_bytes.as_array().unwrap());

      Ok(self)
    }
    else {
      std::process::exit(instruction.const_noun().unwrap() as i32);
    }
  }

  fn label(&mut self, instruction: &BytecodeInst) -> ExecResult {
    if !instruction.is_variable() {
      return Err("Cannot associate current PC with constant")
    }

    let addr = VarData::from(self.pc.to_ne_bytes().to_vec());
    self.vars[instruction.var_noun().unwrap() as usize].set(&addr);
    self.pc += 1;
    Ok(self)
  }

  fn set_mode(&mut self, instruction: &BytecodeInst) -> ExecResult {
    todo!()
  }
}