use crate::{
  support::stdio::FileHandle,
  types::{mbstate_t, off_t}
};

pub mod constants;
pub mod global;
pub mod printf;
pub mod scanf;

#[derive(Clone, Copy)]
#[repr(C)]
pub struct FilePos {
  pub mbstate: mbstate_t,
  pub offset: off_t
}

pub type fpos_t = FilePos;

pub type FILE = FileHandle;
