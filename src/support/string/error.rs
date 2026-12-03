use {
  super::cbuf::CBufWriter,
  crate::{
    std::errno,
    support::locale::messages::MessagesObject,
    types::c_int
  },
  core::fmt::Write
};

#[inline]
pub fn get_error_string<'a>(
  buffer: &'a mut [u8],
  num: c_int,
  messages: &MessagesObject
) -> Result<&'a mut [u8], c_int> {
  let misc = messages.misc_messages;
  let unknown = misc[0];
  let errors = messages.strerror;

  if buffer.is_empty() {
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(buffer);

  if let Some(e) = errors.get(num as usize) {
    if write!(&mut writer, "{}\0", e).is_err() {
      buffer[writer.get_written()] = b'\0';
      Err(errno::ERANGE)
    } else {
      Ok(buffer)
    }
  } else {
    if write!(&mut writer, "{} {num}\0", unknown).is_err() {
      buffer[writer.get_written()] = b'\0';
    }
    Err(errno::EINVAL)
  }
}

#[inline]
pub fn get_unknown_error_for_printf<'a>(
  buffer: &'a mut [u8],
  num: c_int,
  unknown: &str
) -> Result<&'a mut [u8], c_int> {
  let mut writer = CBufWriter::new(buffer);
  if write!(&mut writer, "{unknown} {num}").is_err() {
    return Err(errno::ERANGE);
  }
  let size = writer.get_written();
  Ok(&mut buffer[..size])
}
