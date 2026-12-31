use {
  super::{
    Emitter,
    FormatError,
    PrintfArgument,
    string_format::format_narrow_string,
    values::CChar
  },
  crate::support::{
    format::printf::string_format::format_wide_string,
    locale::ctype::CtypeObject
  }
};

#[inline]
pub fn format_char<E: Emitter>(
  emitter: &mut E,
  value: &CChar,
  arg: &PrintfArgument,
  ctype: &CtypeObject
) -> Result<(), FormatError> {
  match value {
    | CChar::Narrow(v) => format_narrow_string(emitter, &[*v], arg),
    | CChar::Wide(v) => format_wide_string(emitter, &[*v], arg, ctype)
  }
}
