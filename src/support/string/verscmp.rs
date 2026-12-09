use {
  crate::support::traits::char::{CharToAscii, get_ascii_char},
  core::ascii::Char
};

const S_N: u8 = 0x0;
const S_I: u8 = 0x3;
const S_F: u8 = 0x6;
const S_Z: u8 = 0x9;

const CMP: i8 = 2;
const LEN: i8 = 3;

const NEXT_STATE: [u8; 12] =
  [S_N, S_I, S_Z, S_N, S_I, S_I, S_N, S_F, S_F, S_N, S_F, S_Z];

const RESULT_TYPE: [i8; 36] = [
  CMP, CMP, CMP, CMP, LEN, CMP, CMP, CMP, CMP, CMP, -1, -1, 1, LEN, LEN, 1,
  LEN, LEN, CMP, CMP, CMP, CMP, CMP, CMP, CMP, CMP, CMP, CMP, 1, 1, -1, CMP,
  CMP, -1, CMP, CMP
];

#[inline]
fn class(c1: Char) -> u8 {
  (c1 == Char::Digit0) as u8 + c1.is_digit() as u8
}

#[inline]
pub(crate) fn verscmp<T: Into<CharToAscii> + num_traits::ConstZero + Copy>(
  s1: &[T],
  s2: &[T]
) -> i32 {
  let mut s1idx = 0usize;
  let mut s2idx = 0usize;

  let mut c1 = get_ascii_char(s1.get(s1idx).copied().unwrap_or(T::ZERO));
  let mut c2 = get_ascii_char(s2.get(s2idx).copied().unwrap_or(T::ZERO));

  s1idx += 1;
  s2idx += 1;

  let mut state = S_N + class(c1);

  let mut diff;
  loop {
    diff = (c1.to_u8() as i32) - (c2.to_u8() as i32);

    if diff != 0 {
      break;
    }
    if c1 == Char::Null {
      return diff;
    }

    state = NEXT_STATE[state as usize];

    c1 = get_ascii_char(s1.get(s1idx).copied().unwrap_or(T::ZERO));
    c2 = get_ascii_char(s2.get(s2idx).copied().unwrap_or(T::ZERO));

    s1idx += 1;
    s2idx += 1;

    state += class(c1);
  }

  let res = RESULT_TYPE[(state * 3 + class(c2)) as usize];

  match res {
    | CMP => diff,
    | LEN => {
      while get_ascii_char(s1.get(s1idx).copied().unwrap_or(T::ZERO)).is_digit()
      {
        let tryme = get_ascii_char(s2.get(s2idx).copied().unwrap_or(T::ZERO));
        s2idx += 1;

        if !tryme.is_digit() {
          return 1;
        }

        s1idx += 1;
      }
      if get_ascii_char(s2.get(s2idx).copied().unwrap_or(T::ZERO)).is_digit() {
        -1
      } else {
        diff
      }
    },
    | _ => res as i32
  }
}
