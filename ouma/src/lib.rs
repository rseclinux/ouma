//
//    A slow-burn, bone-chilling, spine-tingling, genre-redefining hardened
//    libc implementation for GNU/Linux opeating systems.
//
//    Copyright (C) 2023-2027 rsec GNU+Linux
//
//    This program is free software: you can redistribute it and/or modify
//    it under the terms of the GNU Lesser General Public License as published by
//    the Free Software Foundation, either version 3 of the License, or
//    (at your option) any later version.
//
//    This program is distributed in the hope that it will be useful,
//    but WITHOUT ANY WARRANTY; without even the implied warranty of
//    MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the
//    GNU Lesser General Public License for more details.
//
//    You should have received a copy of the GNU Lesser General Public License
//    along with this program.  If not, see <https://www.gnu.org/licenses/>.
//

#![no_std]
#![allow(nonstandard_style, internal_features, dead_code)]
#![feature(
  thread_local,
  ascii_char,
  ascii_char_variants,
  f128,
  sync_unsafe_cell,
  iter_order_by,
  abort_immediate,
  allocator_ext
)]
#![cfg_attr(any(target_arch = "x86", target_arch = "x86_64"), feature(x87_f80))]

#[macro_use]
mod macros;

extern crate alloc as allocation;

mod alloc;
mod arch;
mod panic;
mod std;
mod support;
mod types;

cfg_if! {
    if #[cfg(not(any(feature = "shared", feature = "static")))] {
        compile_error!("Please choose the type of C library");
    }
}
