use {
  super::{Emitter, FormatError, PrintfArgument, values::CChar},
  crate::{std::stdlib, support::locale::ctype::CtypeObject},
  core::{ascii, mem}
};

#[inline]
fn format_narrow_char<E: Emitter>(
  emitter: &mut E,
  value: &u8,
  arg: &PrintfArgument
) -> Result<(), FormatError> {
  if !arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, 1)?;
  }

  emitter.emit_u8_slice(&[*value])?;

  if arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, 1)?;
  }

  Ok(())
}

#[inline]
fn format_wide_char<E: Emitter>(
  emitter: &mut E,
  value: &u32,
  arg: &PrintfArgument,
  ctype: &CtypeObject
) -> Result<(), FormatError> {
  if !arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, 1)?;
  }

  if mem::size_of::<E::FormatChar>() == mem::size_of::<u8>() {
    let mut buf = [0u8; stdlib::constants::MB_LEN_MAX];
    let l = (ctype.converter.c32tomb)(&mut buf, *value);
    if l < 0 {
      return Err(FormatError::InvalidSequence);
    }

    emitter.emit_u8_slice(&buf[..l as usize])?;
  } else {
    emitter.emit_u32_slice(&[*value])?;
  }

  if arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, 1)?;
  }

  Ok(())
}

#[inline]
pub fn format_char<E: Emitter>(
  emitter: &mut E,
  value: &CChar,
  arg: &PrintfArgument,
  ctype: &CtypeObject
) -> Result<(), FormatError> {
  match value {
    | CChar::Narrow(v) => format_narrow_char(emitter, v, arg),
    | CChar::Wide(v) => format_wide_char(emitter, v, arg, ctype)
  }
}
