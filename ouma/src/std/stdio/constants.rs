#![allow(dead_code)]

use crate::types::c_int;

pub const _IOFBF: c_int = 0;
pub const _IOLBF: c_int = 1;
pub const _IONBF: c_int = 2;

pub const EOF: c_int = -1;

pub const BUFSIZ: usize = 8192;
pub const FILENAME_MAX: usize = 4096;
pub const FOPEN_MAX: usize = 16;
pub const TMP_MAX: usize = 238328;

pub const SEEK_SET: c_int = 0;
pub const SEEK_CUR: c_int = 1;
pub const SEEK_END: c_int = 2;

pub const L_tmpnam: usize = 20;
pub const L_ctermid: usize = 9;
pub const L_cuserid: usize = 9;
pub const P_tmpdir: &[u8; 5] = b"/tmp\0";
