// Based off FreeBSD code:
//
// https://github.com/freebsd/freebsd-src/blob/13bcc9a882603da216c7c38c086fcb501bd9d0ec/lib/libc/stdio/vfwscanf.c#L846
//

use {
  super::{Consumer, ScanfArgument, utils::write_floating_point_value},
  crate::support::{
    format::error::FormatError,
    locale::{ctype::CtypeObject, numeric::NumericObject}
  },
  allocation::vec::Vec,
  fallible_collections::FallibleVec
};

const INF_STR: &[u32] = u32str_from_ascii!(b"infinity");

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum FloatParserState {
  Start,
  AfterSign,
  Inf,
  Nan,
  Mantissa,
  MayHex,
  Fract,
  Exp,
  ExpDigits
}

#[inline]
pub fn format_float<C: Consumer>(
  consumer: &mut C,
  ptr: *mut u8,
  arg: &ScanfArgument,
  ctype: &CtypeObject,
  numeric: &NumericObject
) -> Result<(), FormatError> {
  if arg.allocate {
    return Err(FormatError::BadMatch);
  }
  if ptr.is_null() && !arg.suppress {
    return Err(FormatError::InvalidArg);
  }

  let width = if arg.width == 0 { usize::MAX } else { arg.width };
  let decimal_point = numeric.get_decimal_point().unwrap_or('.');

  let mut buf: Vec<u32> = Vec::new();

  loop {
    let c = consumer.consume_u32()?;
    if !(ctype.casemap.isspace)(c) {
      consumer.vomit_u32(c)?;
      break;
    }
  }

  let mut k = 0usize;
  let mut commits = 0usize;
  let mut specialpos = 0usize;
  let mut state = FloatParserState::Start;
  let mut got_digits = false;
  let mut is_hex = false;
  let mut nan_payload_closed = false;

  while k < width {
    let c_cur = match consumer.consume_u32() {
      | Err(FormatError::EndOfFile) => break,
      | Err(e) => return Err(e),
      | Ok(c) => c
    };

    if (ctype.casemap.isspace)(c_cur) {
      consumer.vomit_u32(c_cur)?;
      break;
    }

    let ch = char::from_u32(c_cur).unwrap_or('\0');

    let mut reprocess = true;
    let mut invalid = false;
    let mut commited = false;

    while reprocess && !invalid {
      reprocess = false;

      match state {
        | FloatParserState::Start => {
          state = FloatParserState::AfterSign;

          if ch != '-' && ch != '+' {
            reprocess = true;
          }
        },
        | FloatParserState::AfterSign => match ch {
          | '0' => {
            state = FloatParserState::MayHex;
            commited = true;
          },
          | 'i' | 'I' => {
            state = FloatParserState::Inf;
            specialpos = 1;
          },
          | 'n' | 'N' => {
            state = FloatParserState::Nan;
            specialpos = 0;
          },
          | _ => {
            state = FloatParserState::Mantissa;
            reprocess = true;
          }
        },
        | FloatParserState::Inf => {
          if specialpos >= INF_STR.len() ||
            INF_STR[specialpos] != (ctype.casemap.tolower)(c_cur)
          {
            invalid = true;
          } else {
            if specialpos == 2 || specialpos == 7 {
              commited = true;
            }

            specialpos += 1;
          }
        },
        | FloatParserState::Nan => {
          match specialpos {
            | 0 => {
              if ch.to_ascii_lowercase() != 'a' {
                invalid = true;
              }
            },
            | 1 => {
              if ch.to_ascii_lowercase() != 'n' {
                invalid = true;
              } else {
                commited = true;
              }
            },
            | 2 => {
              if ch != '(' {
                invalid = true;
              }
            },
            | _ if nan_payload_closed => {
              invalid = true;
            },
            | _ => {
              if ch == ')' {
                commited = true;
                nan_payload_closed = true;
              } else if !ch.is_ascii_alphanumeric() && ch != '_' {
                invalid = true;
              }
            }
          };

          if !invalid {
            specialpos += 1;
          }
        },
        | FloatParserState::MayHex => {
          state = FloatParserState::Mantissa;

          if ch == 'X' || ch == 'x' {
            is_hex = true;
          } else {
            got_digits = true;
            reprocess = true;
          }
        },
        | FloatParserState::Mantissa => {
          if (is_hex && ch.is_ascii_hexdigit()) ||
            (!is_hex && ch.is_ascii_digit())
          {
            got_digits = true;
            commited = true;
          } else {
            state = FloatParserState::Fract;

            if ch != decimal_point {
              reprocess = true;
            } else if got_digits {
              commited = true;
            }
          }
        },
        | FloatParserState::Fract => {
          if (ch.to_ascii_lowercase() == 'e' && !is_hex) ||
            (ch.to_ascii_lowercase() == 'p' && is_hex)
          {
            if !got_digits {
              invalid = true;
            } else {
              state = FloatParserState::Exp;
            }
          } else if (is_hex && ch.is_ascii_hexdigit()) ||
            (!is_hex && ch.is_ascii_digit())
          {
            commited = true;
            got_digits = true;
          } else {
            invalid = true;
          }
        },
        | FloatParserState::Exp => {
          state = FloatParserState::ExpDigits;

          if ch != '-' && ch != '+' {
            reprocess = true;
          }
        },
        | FloatParserState::ExpDigits => {
          if ch.is_ascii_digit() {
            commited = true;
          } else {
            invalid = true;
          }
        }
      }
    }

    if invalid {
      consumer.vomit_u32(c_cur)?;
      break;
    }

    buf.try_push(c_cur).map_err(|_| FormatError::Allocation)?;
    k += 1;

    if commited {
      commits = buf.len();
    }
  }

  // WG14 N2310 — ISO C draft, §7.21.6.2.
  if commits != buf.len() {
    return Err(FormatError::BadMatch);
  }

  write_floating_point_value(consumer, &buf, ptr, arg, ctype, numeric)
}
