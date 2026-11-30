use crate::{std::errno, types::c_int};

pub struct StandardBase64;

impl StandardBase64 {
  const ALPHABET: &[u8] =
    b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";

  #[inline]
  pub fn encode(
    buffer: &mut [u8],
    v: u32
  ) -> Result<(), c_int> {
    if buffer.len() == 0 || buffer.len() > 6 {
      return Err(errno::ERANGE);
    }

    let mut v = v;
    let mut index = 0usize;
    let mut counter = buffer.len();

    while counter != 0 {
      let k = (v & 0x3f) as usize;
      buffer[index] = Self::ALPHABET[k];
      v >>= 6;
      counter -= 1;
      index += 1;
    }

    Ok(())
  }
}

pub struct PosixBase64;

impl PosixBase64 {
  const ALPHABET: &[u8] =
    b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

  #[inline]
  pub fn encode(
    buffer: &mut [u8],
    v: u32
  ) -> Result<(), c_int> {
    if buffer.len() == 0 || buffer.len() > 6 {
      return Err(errno::ERANGE);
    }

    let mut v = v;
    let mut index = 0usize;
    let mut counter = buffer.len();

    while counter != 0 {
      let k = (v & 0x3f) as usize;
      buffer[index] = Self::ALPHABET[k];
      v >>= 6;
      counter -= 1;
      index += 1;
    }

    Ok(())
  }
}
