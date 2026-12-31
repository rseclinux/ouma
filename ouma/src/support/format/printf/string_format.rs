use {
  super::{Emitter, FormatError, PrintfArgument, values::CString},
  crate::{std::stdlib, support::locale::ctype::CtypeObject},
  core::{ascii, mem}
};

#[inline]
pub(super) fn format_narrow_string<E: Emitter>(
  emitter: &mut E,
  value: &[u8],
  arg: &PrintfArgument
) -> Result<(), FormatError> {
  let str_len = match arg.precision {
    | Some(prec) => value.len().min(prec as usize),
    | None => value.len()
  };

  if !arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, str_len)?;
  }

  emitter.emit_u8_slice(&value[..str_len])?;

  if arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, str_len)?;
  }

  Ok(())
}

#[inline]
pub(super) fn format_wide_string<E: Emitter>(
  emitter: &mut E,
  value: &[u32],
  arg: &PrintfArgument,
  ctype: &CtypeObject
) -> Result<(), FormatError> {
  let str_len = match arg.precision {
    | Some(prec) => value.len().min(prec as usize),
    | None => value.len()
  };

  if mem::size_of::<E::FormatChar>() == mem::size_of::<u8>() {
    let mut adj = 0usize;

    for &ch in value[..str_len].iter() {
      let mut buf = [0u8; stdlib::constants::MB_LEN_MAX];
      let l = (ctype.converter.c32tomb)(&mut buf, ch);
      if l < 0 {
        return Err(FormatError::InvalidSequence);
      }

      adj += l as usize;
    }

    if !arg.flags.left_align {
      emitter.pad_to(arg, ascii::Char::Space, adj)?;
    }

    for &ch in value[..str_len].iter() {
      let mut buf = [0u8; stdlib::constants::MB_LEN_MAX];
      let l = (ctype.converter.c32tomb)(&mut buf, ch);
      if l < 0 {
        return Err(FormatError::InvalidSequence);
      }

      emitter.emit_u8_slice(&buf[..l as usize])?;
    }

    if arg.flags.left_align {
      emitter.pad_to(arg, ascii::Char::Space, adj)?;
    }

    return Ok(());
  }

  if !arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, str_len)?;
  }

  emitter.emit_u32_slice(&value[..str_len])?;

  if arg.flags.left_align {
    emitter.pad_to(arg, ascii::Char::Space, str_len)?;
  }

  Ok(())
}

#[inline]
pub fn format_string<E: Emitter>(
  emitter: &mut E,
  value: &CString,
  arg: &PrintfArgument,
  ctype: &CtypeObject
) -> Result<(), FormatError> {
  match value {
    | CString::Narrow(v) => format_narrow_string(emitter, v, arg),
    | CString::Wide(v) => format_wide_string(emitter, v, arg, ctype)
  }
}
