use {
  super::{error::FormatError, length::LengthModifier},
  crate::support::{
    format::length,
    locale,
    traits::char::{
      CharToAscii,
      CharToUnicode,
      get_ascii_char,
      get_ascii_char_with_index
    }
  },
  core::{ascii, ffi::VaList},
  num_traits::ConstZero,
  numbered_args::{NUMBERED_ARG_MAX, NumArgType},
  values::ArgumentValues
};

pub mod char_format;
pub mod error_format;
pub mod file_emitter;
pub mod float_format;
pub mod integer_format;
pub mod numbered_args;
pub mod pointer_format;
pub mod strfrom;
pub mod string_emitter;
pub mod string_format;
pub mod values;

pub trait Emitter {
  type FormatChar: Copy
    + Into<CharToAscii>
    + CharToUnicode
    + num_traits::ConstZero;

  fn get_written(&self) -> usize;
  fn emit_u8_slice(
    &mut self,
    s: &[u8]
  ) -> Result<(), FormatError>;
  fn emit_ascii_slice(
    &mut self,
    s: &[ascii::Char]
  ) -> Result<(), FormatError>;
  fn emit_u32_slice(
    &mut self,
    s: &[u32]
  ) -> Result<(), FormatError>;
  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), FormatError>;
  fn get_unicode_char_len(c: char) -> usize;

  #[inline]
  fn emit_ascii_char(
    &mut self,
    c: ascii::Char
  ) -> Result<(), FormatError> {
    self.emit_ascii_slice(&[c])
  }

  #[inline]
  fn emit_unicode_char(
    &mut self,
    c: char
  ) -> Result<(), FormatError> {
    self.emit_u32_slice(&[c as u32])
  }

  #[inline]
  fn emit_format_string(
    &mut self,
    s: &[Self::FormatChar]
  ) -> Result<(), FormatError> {
    for i in s {
      self.emit_format_char(*i)?;
    }
    Ok(())
  }

  #[inline]
  fn pad_to(
    &mut self,
    arg: &PrintfArgument,
    c: ascii::Char,
    n: usize
  ) -> Result<(), FormatError> {
    let mut width = arg.width;
    while width > n {
      self.emit_ascii_char(c)?;
      width -= 1;
    }
    Ok(())
  }
}

pub trait PChar: From<ascii::Char> + ConstZero + Copy {}
impl<T: From<ascii::Char> + ConstZero + Copy> PChar for T {}

#[derive(Debug, Default, Clone, Copy)]
pub struct PrintfFlags {
  pub alternate_form: bool,
  pub leading_zeroes: bool,
  pub left_align: bool,
  pub space_prefix: bool,
  pub prepend_plus: bool,
  pub group_decimals: bool
}

#[derive(Debug, Default, Clone)]
pub struct PrintfArgument {
  pub flags: PrintfFlags,
  pub width: usize,
  pub precision: Option<u32>,
  pub modifier: LengthModifier,
  pub specifier: char
}

#[inline]
fn parse_flags<T: Copy + Into<CharToAscii>>(
  fmt: &[T],
  index: &mut usize
) -> PrintfFlags {
  let mut result = PrintfFlags::default();
  while let Some(c) = get_ascii_char_with_index(fmt, *index) {
    match c.into() {
      | '#' => result.alternate_form = true,
      | '0' => result.leading_zeroes = true,
      | '+' => result.prepend_plus = true,
      | '-' => result.left_align = true,
      | '\'' => result.group_decimals = true,
      | ' ' => result.space_prefix = true,
      | _ => break
    }
    *index += 1;
  }
  result
}

#[inline]
pub fn inner_printf<'a, E: Emitter>(
  locale: &locale::Locale,
  emitter: &mut E,
  format: &[E::FormatChar],
  args: VaList<'a>
) -> Result<usize, FormatError> {
  get_slot!(ctype, locale.ctype, locale::ctype::CtypeObject);
  get_slot!(messages, locale.messages, locale::messages::MessagesObject);
  get_slot!(numeric, locale.numeric, locale::numeric::NumericObject);

  let mut index = 0usize;

  let mut start_args = args.clone();
  let mut type_buffer = [NumArgType::default(); NUMBERED_ARG_MAX];
  let mut value_buffer = [ArgumentValues::NotSpecified; NUMBERED_ARG_MAX];

  let numarg_len = match numbered_args::get_numarg_length(format, ctype) {
    | Some(l) => l,
    | None => return Err(FormatError::InvalidArg)
  };
  let numarg_types = numbered_args::get_numarg_types(
    format,
    numarg_len,
    &mut type_buffer,
    ctype
  );
  let numarg_values_len = unsafe {
    numbered_args::get_numarg_values(
      numarg_len,
      numarg_types,
      &mut value_buffer,
      &mut start_args
    )
  };
  let use_numbered_args = numarg_values_len > 0;

  if use_numbered_args && numarg_values_len > numbered_args::NUMBERED_ARG_MAX {
    panic!("a");
  }

  let mut args_cache = numbered_args::VaListCache::new(args.clone());
  if use_numbered_args {
    args_cache.set_numered_args(&value_buffer[..numarg_values_len]);
  }

  while index < format.len() {
    let ch = format.get(index).copied().unwrap_or(E::FormatChar::ZERO);
    index += 1;

    if get_ascii_char(ch).to_char() == '%' {
      let pos_idx = if !use_numbered_args {
        0
      } else {
        super::get_numbered_arg(format, &mut index, ctype)
          .checked_sub(1)
          .unwrap_or(usize::MAX)
      };

      let mut flags = parse_flags(format, &mut index);
      if flags.left_align {
        flags.leading_zeroes = false;
      }

      let width = if get_ascii_char_with_index(format, index) == Some('*') {
        index += 1;

        let arg_field_width = if !use_numbered_args {
          0
        } else {
          super::get_numbered_arg(format, &mut index, ctype)
            .checked_sub(1)
            .unwrap_or(usize::MAX)
        };

        let arg = unsafe {
          args_cache.get_signed(LengthModifier::Default, arg_field_width)?
        };
        match arg {
          | values::Signed::Int(v) if v < 0 => {
            flags.left_align = true;
            flags.leading_zeroes = false;
            (v as isize).unsigned_abs() as usize
          },
          | values::Signed::Int(v) => v as usize,
          | _ => 0
        }
      } else {
        super::get_number(format, &mut index, ctype)
      };

      let mut precision: Option<u32> = None;
      if get_ascii_char_with_index(format, index) == Some('.') {
        index += 1;

        if get_ascii_char_with_index(format, index) == Some('*') {
          index += 1;

          let arg_precision = if !use_numbered_args {
            0
          } else {
            super::get_numbered_arg(format, &mut index, ctype)
              .checked_sub(1)
              .unwrap_or(usize::MAX)
          };

          let arg = unsafe {
            args_cache.get_signed(LengthModifier::Default, arg_precision)?
          };
          precision = match arg {
            | values::Signed::Int(v) if v >= 0 => Some(v as u32),
            | _ => None
          };
        } else {
          precision = Some(super::get_number(format, &mut index, ctype) as u32);
        }
      }

      let lm = length::parse_length_modifier(format, &mut index, ctype);

      let specifier = get_ascii_char_with_index(format, index).unwrap_or('\0');

      let mut arg =
        PrintfArgument { flags, width, precision, modifier: lm, specifier };

      match arg.specifier {
        | '%' => emitter.emit_ascii_char(ascii::Char::PercentSign)?,
        | 'd' | 'i' => {
          let value = unsafe { args_cache.get_signed(arg.modifier, pos_idx)? };
          integer_format::format_signed(emitter, value, &arg, ctype, numeric)?;
        },
        | 'b' | 'B' | 'o' | 'u' | 'x' | 'X' => {
          let value =
            unsafe { args_cache.get_unsigned(arg.modifier, pos_idx)? };
          integer_format::format_unsigned(
            emitter, value, &arg, ctype, numeric
          )?;
        },
        | 'a' | 'A' => {
          let value = unsafe { args_cache.get_float(arg.modifier, pos_idx)? };
          float_format::format_float_hexadecimal(
            emitter, value, &arg, ctype, numeric
          )?;
        },
        | 'e' | 'E' => {
          let value = unsafe { args_cache.get_float(arg.modifier, pos_idx)? };
          float_format::format_float_decimal(
            emitter,
            value,
            float_format::FloatConv::Scientific,
            &arg,
            ctype,
            numeric
          )?;
        },
        | 'f' | 'F' => {
          let value = unsafe { args_cache.get_float(arg.modifier, pos_idx)? };
          float_format::format_float_decimal(
            emitter,
            value,
            float_format::FloatConv::Fixed,
            &arg,
            ctype,
            numeric
          )?;
        },
        | 'g' | 'G' => {
          let value = unsafe { args_cache.get_float(arg.modifier, pos_idx)? };
          float_format::format_float_decimal(
            emitter,
            value,
            float_format::FloatConv::Automatic,
            &arg,
            ctype,
            numeric
          )?;
        },
        | 'c' => {
          let value = unsafe { args_cache.get_char(arg.modifier, pos_idx)? };
          char_format::format_char(emitter, &value, &arg, ctype)?;
        },
        | 'C' => {
          arg.modifier = LengthModifier::Long;
          let value = unsafe { args_cache.get_char(arg.modifier, pos_idx)? };
          char_format::format_char(emitter, &value, &arg, ctype)?;
        },
        | 's' => {
          let value = unsafe { args_cache.get_string(arg.modifier, pos_idx)? };
          string_format::format_string(emitter, &value, &arg, ctype)?;
        },
        | 'S' => {
          arg.modifier = LengthModifier::Long;
          let value = unsafe { args_cache.get_string(arg.modifier, pos_idx)? };
          string_format::format_string(emitter, &value, &arg, ctype)?;
        },
        | 'p' => {
          let value = unsafe { args_cache.get_pointer(pos_idx)? };
          pointer_format::format_pointer(
            emitter, &value, &arg, ctype, numeric
          )?;
        },
        | 'm' => {
          error_format::format_error(emitter, &arg, messages, ctype, numeric)?;
        },
        | 'n' => {
          return Err(FormatError::InvalidArg);
        },
        | _ => {
          if let Some(c) = format.get(index).copied() {
            emitter.emit_format_char(c)?;
          }
        }
      }

      index += 1;
    } else {
      emitter.emit_format_char(ch)?;
    }
  }

  Ok(emitter.get_written())
}
