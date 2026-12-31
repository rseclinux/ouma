use {
  super::grouping::NumericGrouping,
  crate::{
    std::errno,
    support::{
      float::rounding_mode::get_rounding,
      locale::monetary::MonetaryObject,
      string::conversion::ryu,
      traits::char::{CharToAscii, get_ascii_char, get_ascii_char_with_index}
    },
    types::{c_char, c_double, c_int}
  },
  core::{ascii::Char, ffi::VaList, mem, str},
  num_traits::ConstZero
};

pub trait MonetaryEmitter {
  type FormatChar: Copy + Into<CharToAscii> + num_traits::ConstZero;

  fn emit_format_char(
    &mut self,
    c: Self::FormatChar
  ) -> Result<(), c_int>;

  fn emit_unicode_char(
    &mut self,
    c: char
  ) -> Result<(), c_int>;

  fn emit_ascii_char(
    &mut self,
    c: Char
  ) -> Result<(), c_int>;

  fn emit_str(
    &mut self,
    s: &str
  ) -> Result<(), c_int>;

  fn unicode_char_len(c: char) -> usize;

  fn get_written(&self) -> usize;
}

#[inline]
fn generate_prefix(
  buffer: &mut [char],
  currency_symbol: &str,
  sign: Option<char>,
  is_negative: bool,
  separator: char,
  sign_posn: c_char,
  cs_precedes: c_char,
  sep_by_space: c_char
) -> Result<usize, c_int> {
  let mut written = 0usize;

  if sign_posn == 0 && is_negative {
    buffer[written] = '(';
    written += 1;
  }

  if cs_precedes == 1 {
    if sign_posn == 1 || sign_posn == 3 {
      if let Some(s) = sign {
        buffer[written] = s;
        written += 1;
      }

      if sep_by_space == 2 {
        buffer[written] = ' ';
        written += 1;
      }
    }

    if !currency_symbol.is_empty() {
      for c in currency_symbol.chars() {
        buffer[written] = c;
        written += 1;
      }

      if sign_posn == 4 {
        if sep_by_space == 2 {
          buffer[written] = separator;
          written += 1;
        }

        if let Some(s) = sign {
          buffer[written] = s;
          written += 1;
        }

        if sep_by_space == 1 {
          buffer[written] = ' ';
          written += 1;
        }
      } else if sep_by_space == 1 {
        buffer[written] = separator;
        written += 1;
      }
    }
  } else if sign_posn == 1 {
    if let Some(s) = sign {
      buffer[written] = s;
      written += 1;
    }

    if sep_by_space == 2 {
      buffer[written] = ' ';
      written += 1;
    }
  }

  Ok(written)
}

#[inline]
fn generate_suffix(
  buffer: &mut [char],
  currency_symbol: &str,
  sign: Option<char>,
  is_negative: bool,
  separator: char,
  sign_posn: c_char,
  cs_precedes: c_char,
  sep_by_space: c_char
) -> Result<usize, c_int> {
  let mut written = 0usize;

  if cs_precedes == 0 {
    if sign_posn == 3 {
      if sep_by_space == 1 {
        buffer[written] = ' ';
        written += 1;
      }

      if let Some(s) = sign {
        buffer[written] = s;
        written += 1;
      }
    }

    if !currency_symbol.is_empty() {
      if (sign_posn == 3 && sep_by_space == 2) ||
        (sep_by_space == 1 &&
          (sign_posn == 0 ||
            sign_posn == 1 ||
            sign_posn == 2 ||
            sign_posn == 4))
      {
        buffer[written] = separator;
        written += 1;
      }

      for c in currency_symbol.chars() {
        buffer[written] = c;
        written += 1;
      }

      if sign_posn == 2 || sign_posn == 4 {
        if sep_by_space == 2 {
          buffer[written] = ' ';
          written += 1;
        }

        if let Some(s) = sign {
          buffer[written] = s;
          written += 1;
        }
      }
    }
  } else if sign_posn == 2 {
    if sep_by_space == 2 {
      buffer[written] = ' ';
      written += 1;
    }

    if let Some(s) = sign {
      buffer[written] = s;
      written += 1;
    }
  }

  if sign_posn == 0 && is_negative {
    buffer[written] = ')';
    written += 1;
  }

  Ok(written)
}

#[inline]
pub fn inner_strfmon<E: MonetaryEmitter>(
  emitter: &mut E,
  monetary: &MonetaryObject,
  format: &[E::FormatChar],
  args: &mut VaList
) -> Result<usize, c_int> {
  let mut index = 0usize;

  let decimal_point = match monetary.get_decimal_point() {
    | Some(c) if c != '\0' => c,
    | _ => '.'
  };
  let thousands_sep = monetary.get_thousands_sep().unwrap_or('\0');

  while index < format.len() {
    let ch = format.get(index).copied().unwrap_or(E::FormatChar::ZERO);
    index += 1;

    if get_ascii_char(ch).to_char() == '%' {
      let mut grouping: Option<&[u8]> = Some(&monetary.mon_grouping);
      let mut fill_char: Option<char> = Some(' ');

      let mut use_parents = false;
      let mut use_currency_symbol = true;
      let mut left_aligned = false;

      loop {
        match get_ascii_char_with_index(format, index) {
          | Some('=') => {
            index += 1;
            fill_char = get_ascii_char_with_index(format, index);
          },
          | Some('^') => {
            grouping = None;
          },
          | Some('+') => {
            use_parents = false;
          },
          | Some('(') => {
            use_parents = true;
          },
          | Some('!') => {
            use_currency_symbol = false;
          },
          | Some('-') => {
            left_aligned = true;
          },
          | Some(_) | None => break
        };

        index += 1;
      }

      let mut field_width = 0usize;
      while let Some(c) = get_ascii_char_with_index(format, index) &&
        c.is_ascii_digit()
      {
        field_width =
          (field_width as u32 * 10 + c as u32 - '0' as u32) as usize;
        index += 1;
      }

      let mut left_prec = 0u32;
      if get_ascii_char_with_index(format, index) == Some('#') {
        index += 1;
        while let Some(c) = get_ascii_char_with_index(format, index) &&
          c.is_ascii_digit()
        {
          left_prec = left_prec * 10 + c as u32 - '0' as u32;
          index += 1;
        }
      }

      let mut right_prec = 0u32;
      let mut has_right_prec = false;
      if get_ascii_char_with_index(format, index) == Some('.') {
        index += 1;
        while let Some(c) = get_ascii_char_with_index(format, index) &&
          c.is_ascii_digit()
        {
          right_prec = right_prec * 10 + c as u32 - '0' as u32;
          index += 1;
        }
        has_right_prec = true;
      }

      let specifier = get_ascii_char_with_index(format, index).unwrap_or('\0');
      index += 1;

      if specifier == 'i' || specifier == 'n' {
        let value = unsafe { args.next_arg::<c_double>() };
        let is_negative = value.is_sign_negative();
        let int_format = specifier == 'i';

        if !has_right_prec {
          let frac_digits = if int_format {
            monetary.int_frac_digits
          } else {
            monetary.frac_digits
          };
          right_prec =
            if frac_digits != c_char::MAX { frac_digits as u32 } else { 2 };
        }

        let mut separator: Option<char> = None;
        let currency_symbol: &str = if !use_currency_symbol {
          ""
        } else if int_format {
          if monetary.int_curr_symbol.iter().copied().all(|c| c == b'\0') {
            ""
          } else {
            if monetary.int_curr_symbol[3] != b'\0' {
              separator = Some(monetary.int_curr_symbol[3] as char);
            }
            let n = monetary.int_curr_symbol[..3]
              .iter()
              .position(|&c| c == b'\0')
              .unwrap_or(3);
            str::from_utf8(&monetary.int_curr_symbol[..n]).unwrap_or("")
          }
        } else {
          monetary.currency_symbol.to_str().unwrap_or("")
        };

        let neg_sign = monetary.get_negative_sign();
        let pos_sign = monetary.get_positive_sign();

        let n_cs_precedes = if int_format {
          monetary.int_n_cs_precedes
        } else {
          monetary.n_cs_precedes
        };
        let p_cs_precedes = if int_format {
          monetary.int_p_cs_precedes
        } else {
          monetary.p_cs_precedes
        };
        let n_sep_by_space = if int_format {
          monetary.int_n_sep_by_space
        } else {
          monetary.n_sep_by_space
        };
        let p_sep_by_space = if int_format {
          monetary.int_p_sep_by_space
        } else {
          monetary.p_sep_by_space
        };
        let mut n_sign_posn = if int_format {
          monetary.int_n_sign_posn
        } else {
          monetary.n_sign_posn
        };
        let mut p_sign_posn = if int_format {
          monetary.int_p_sign_posn
        } else {
          monetary.p_sign_posn
        };

        if use_parents {
          p_sign_posn = 0;
          n_sign_posn = 0;
        }

        let mut negprefix = ['\0'; 32];
        let mut negprefixlen = generate_prefix(
          &mut negprefix,
          currency_symbol,
          neg_sign,
          true,
          separator.unwrap_or(' '),
          n_sign_posn,
          n_cs_precedes,
          n_sep_by_space
        )?;

        let mut posprefix = ['\0'; 32];
        let mut posprefixlen = generate_prefix(
          &mut posprefix,
          currency_symbol,
          pos_sign,
          false,
          separator.unwrap_or(' '),
          p_sign_posn,
          p_cs_precedes,
          p_sep_by_space
        )?;

        let mut negsuffix = ['\0'; 32];
        let mut negsuffixlen = generate_suffix(
          &mut negsuffix,
          currency_symbol,
          neg_sign,
          true,
          separator.unwrap_or(' '),
          n_sign_posn,
          n_cs_precedes,
          n_sep_by_space
        )?;

        let mut possuffix = ['\0'; 32];
        let mut possuffixlen = generate_suffix(
          &mut possuffix,
          currency_symbol,
          pos_sign,
          false,
          separator.unwrap_or(' '),
          p_sign_posn,
          p_cs_precedes,
          p_sep_by_space
        )?;

        if !is_negative {
          mem::swap(&mut negprefix, &mut posprefix);
          mem::swap(&mut negprefixlen, &mut posprefixlen);
          mem::swap(&mut negsuffix, &mut possuffix);
          mem::swap(&mut negsuffixlen, &mut possuffixlen);
        }
        if left_prec == 0 {
          posprefixlen = 0;
          possuffixlen = 0;
        }

        let w = |a: &[char], n: usize| -> usize {
          a.iter().take(n).map(|&c| E::unicode_char_len(c)).sum()
        };
        let negprefix_w = w(&negprefix, negprefixlen);
        let mut posprefix_w = w(&posprefix, posprefixlen);
        let negsuffix_w = w(&negsuffix, negsuffixlen);
        let mut possuffix_w = w(&possuffix, possuffixlen);

        if (right_prec as usize) > ryu::RYU_BUFSIZ {
          return Err(errno::E2BIG);
        }

        let result = ryu::format_ryu(value, right_prec as i32, get_rounding());

        let digits = result.digits;
        let ndigits = result.ndigits;
        let exponent = result.exponenta;

        let int_digits: isize =
          if exponent >= 0 { exponent as isize + 1 } else { 1 };
        let mut left_digits_with_grouping: usize = int_digits as usize;

        let mut ng = NumericGrouping::new(
          grouping.unwrap_or(&[]),
          left_digits_with_grouping
        );

        left_digits_with_grouping +=
          ng.width * E::unicode_char_len(thousands_sep).max(1);

        let ng2 =
          NumericGrouping::new(grouping.unwrap_or(&[]), left_prec as usize);

        let mut left_precision_with_grouping = (left_prec as usize) +
          ng2.width * E::unicode_char_len(thousands_sep).max(1);

        let total_width: usize =
          if negprefix_w > posprefix_w { negprefix_w } else { posprefix_w } +
            if left_digits_with_grouping > left_precision_with_grouping {
              left_digits_with_grouping
            } else {
              left_precision_with_grouping
            } +
            if right_prec > 0 {
              (right_prec as usize) + E::unicode_char_len(decimal_point)
            } else {
              0
            } +
            if negsuffix_w > possuffix_w { negsuffix_w } else { possuffix_w };

        if !left_aligned {
          while field_width > total_width {
            emitter.emit_ascii_char(Char::Space)?;
            field_width -= 1;
          }
        }

        while posprefix_w > negprefix_w {
          emitter.emit_ascii_char(Char::Space)?;
          posprefix_w -= 1;
        }

        for i in 0..negprefixlen {
          emitter.emit_unicode_char(negprefix[i])?;
        }

        while left_precision_with_grouping > left_digits_with_grouping {
          if let Some(f) = fill_char {
            emitter.emit_unicode_char(f)?;
          }
          left_precision_with_grouping -= 1;
        }

        let mut pos: isize = -int_digits;
        let mut idx: isize = if exponent >= 0 { 0 } else { exponent as isize };

        while pos < (right_prec as isize) {
          let digit = if idx >= 0 && (idx as usize) < ndigits {
            digits[idx as usize]
          } else {
            Char::Digit0
          };

          if pos < 0 {
            if thousands_sep != '\0' && ng.step() {
              emitter.emit_unicode_char(thousands_sep)?;
            }
          } else if pos == 0 {
            if decimal_point == '\0' {
              emitter.emit_str("")?;
            } else {
              emitter.emit_unicode_char(decimal_point)?;
            }
          }

          emitter.emit_ascii_char(digit)?;

          pos += 1;
          idx += 1;
        }

        for i in 0..negsuffixlen {
          emitter.emit_unicode_char(negsuffix[i])?;
        }
        while possuffix_w > negsuffix_w {
          emitter.emit_ascii_char(Char::Space)?;
          possuffix_w -= 1;
        }
        while field_width > total_width {
          emitter.emit_ascii_char(Char::Space)?;
          field_width -= 1;
        }
      } else if specifier == '%' {
        emitter.emit_unicode_char(specifier)?;
      }
    } else {
      emitter.emit_format_char(ch)?;
    }
  }

  emitter.emit_format_char(E::FormatChar::ZERO)?;

  Ok(emitter.get_written())
}
