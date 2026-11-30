use {
  super::{FORBIDDEN_SALT_CHARS, MAX_PASSWORD_LEN, base64::PosixBase64},
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  core::{fmt::Write, str},
  sha_crypt::Params,
  zeroize::Zeroize
};

const SHA256_BASE64_STR_LEN: usize = 43;
const SHA256_IDENT_STR: &[u8] = b"$5$";

const SHA512_BASE64_STR_LEN: usize = 86;
const SHA512_IDENT_STR: &[u8] = b"$6$";

const ROUNDS_DEFAULT_STR: &str = "rounds=12000";

#[inline]
pub fn sha256crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a [u8], c_int> {
  if phrase.len() > MAX_PASSWORD_LEN || !setting.starts_with(SHA256_IDENT_STR) {
    return Err(errno::EINVAL);
  }

  let setting = &setting[SHA256_IDENT_STR.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');

  let (salt, rounds): (&str, &str) = match (parts.next(), parts.next()) {
    | (Some(r), Some(s)) => (s, r),
    | (Some(s), None) => (s, ROUNDS_DEFAULT_STR),
    | _ => return Err(errno::EINVAL)
  };

  if salt.is_empty() || salt.contains(FORBIDDEN_SALT_CHARS) {
    return Err(errno::EINVAL);
  }

  let Some(("rounds", r)) = rounds.split_once('=') else {
    return Err(errno::EINVAL);
  };

  let r: u32 = r.parse().map_err(|_| errno::EINVAL)?;

  let Ok(p) = Params::new(r) else {
    return Err(errno::EINVAL);
  };

  let mut block = sha_crypt::sha256_crypt(phrase, salt.as_bytes(), p);

  let mut hashed = [0u8; SHA256_BASE64_STR_LEN];

  for (c, b) in hashed.chunks_mut(6).zip(block.chunks_exact(4)) {
    let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    PosixBase64::encode(c, v)?;
  }

  let reqsz: usize = 3 + rounds.len() + 1 + salt.len() + 1 + hashed.len() + 1;
  if output.len() < reqsz {
    block.zeroize();
    hashed.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  if write!(&mut writer, "$5${rounds}${salt}${}\0", hashed.escape_ascii())
    .is_err()
  {
    output.zeroize();
    block.zeroize();
    hashed.zeroize();
    return Err(errno::EINVAL);
  }

  block.zeroize();
  hashed.zeroize();

  let written = writer.get_written();

  Ok(&mut output[..written])
}

#[inline]
pub fn sha512crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a [u8], c_int> {
  if phrase.len() > MAX_PASSWORD_LEN || !setting.starts_with(SHA512_IDENT_STR) {
    return Err(errno::EINVAL);
  }

  let setting = &setting[SHA512_IDENT_STR.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');

  let (salt, rounds): (&str, &str) = match (parts.next(), parts.next()) {
    | (Some(r), Some(s)) => (s, r),
    | (Some(s), None) => (s, ROUNDS_DEFAULT_STR),
    | _ => return Err(errno::EINVAL)
  };

  if salt.is_empty() || salt.contains(FORBIDDEN_SALT_CHARS) {
    return Err(errno::EINVAL);
  }

  let Some(("rounds", r)) = rounds.split_once('=') else {
    return Err(errno::EINVAL);
  };

  let r: u32 = r.parse().map_err(|_| errno::EINVAL)?;

  let Ok(p) = Params::new(r) else {
    return Err(errno::EINVAL);
  };

  let mut block = sha_crypt::sha512_crypt(phrase, salt.as_bytes(), p);

  let mut hashed = [0u8; SHA512_BASE64_STR_LEN];

  for (c, b) in hashed.chunks_mut(6).zip(block.chunks_exact(4)) {
    let v = u32::from_le_bytes([b[0], b[1], b[2], b[3]]);
    PosixBase64::encode(c, v)?;
  }

  let reqsz: usize = 3 + rounds.len() + 1 + salt.len() + 1 + hashed.len() + 1;
  if output.len() < reqsz {
    block.zeroize();
    hashed.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  if write!(&mut writer, "$6${rounds}${salt}${}\0", hashed.escape_ascii())
    .is_err()
  {
    output.zeroize();
    block.zeroize();
    hashed.zeroize();
    return Err(errno::EINVAL);
  }

  block.zeroize();
  hashed.zeroize();

  let written = writer.get_written();

  Ok(&mut output[..written])
}
