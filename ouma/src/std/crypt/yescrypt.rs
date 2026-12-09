use {
  super::{CRYPT_MAX_PASSPHASE_SIZE, FORBIDDEN_SALT_CHARS},
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  base64ct::{Base64ShaCrypt, Encoding},
  core::{
    fmt::Write,
    str::{self, FromStr}
  },
  yescrypt::Params,
  zeroize::Zeroize
};

const YESCRYPT_PASSWORD_BLOCK_LEN: usize = 32;
const YESCRYPT_HASHED_PASSWORD_LEN: usize = 43;
const YESCRYPT_MAX_SALT_LEN: usize = 64;
const YESCRYPT_IDENT_STR: &[u8] = b"$y$";

#[inline]
pub fn yescrypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  if phrase.len() > CRYPT_MAX_PASSPHASE_SIZE ||
    !setting.starts_with(YESCRYPT_IDENT_STR)
  {
    return Err(errno::EINVAL);
  }

  let setting = &setting[YESCRYPT_IDENT_STR.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');

  let params = parts.next().ok_or(errno::EINVAL)?;
  let salt = parts.next().ok_or(errno::EINVAL)?;

  if params.is_empty() || salt.is_empty() || salt.contains(FORBIDDEN_SALT_CHARS)
  {
    return Err(errno::EINVAL);
  }

  let Ok(p) = Params::from_str(params) else {
    return Err(errno::EINVAL);
  };

  let mut salt_storage = [0u8; YESCRYPT_MAX_SALT_LEN];

  let raw_salt = Base64ShaCrypt::decode(salt.as_bytes(), &mut salt_storage)
    .map_err(|_| errno::EINVAL)?;

  let mut block = [0u8; YESCRYPT_PASSWORD_BLOCK_LEN];

  if yescrypt::yescrypt(phrase, raw_salt, &p, &mut block).is_err() {
    block.zeroize();
    return Err(errno::EINVAL);
  }

  let mut buffer = [0u8; YESCRYPT_HASHED_PASSWORD_LEN];

  let Ok(hashed) = Base64ShaCrypt::encode(&block, &mut buffer) else {
    block.zeroize();
    buffer.zeroize();
    return Err(errno::EINVAL);
  };

  let reqsz: usize = 3 + params.len() + 1 + salt.len() + 1 + hashed.len() + 1;
  if output.len() < reqsz {
    block.zeroize();
    buffer.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  if write!(&mut writer, "$y${params}${salt}${hashed}\0").is_err() {
    output.zeroize();
    block.zeroize();
    buffer.zeroize();
    return Err(errno::EINVAL);
  }

  block.zeroize();
  buffer.zeroize();

  let written = writer.get_written();

  Ok(&mut output[..written])
}
