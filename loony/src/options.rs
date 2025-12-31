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

use std::env;

use paste::paste;

const VERSION_FLAG: &'static str = "-v";

macro_rules! has_flag {
  ($flag_name:ident,$flag_value:ident) => {
    paste! {
      pub fn [<has_ $flag_name _flag>](&self) -> bool {
        self.0.contains(&$flag_value.to_owned())
      }
    }
  };
}

pub struct Options(Vec<String>);

impl Options {
  pub fn get() -> Self {
    Self(env::args().collect::<Vec<String>>())
  }

  pub fn nth(&self, idx: usize) -> Option<&String> {
    self.0.get(idx)
  }

  has_flag!(version, VERSION_FLAG);
}