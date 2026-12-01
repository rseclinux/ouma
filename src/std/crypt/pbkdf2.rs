use {
  super::{
    CRYPT_MAX_PASSPHASE_SIZE,
    FORBIDDEN_SALT_CHARS,
    base64::StandardBase64
  },
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  core::{fmt::Write, str},
  pbkdf2::{
    pbkdf2_hmac,
    sha2::{Sha256, Sha512}
  },
  zeroize::Zeroize
};

#[derive(Debug, Clone, Copy)]
pub enum Pbkdf2Mode {
  SHA256,
  SHA512
}

impl AsRef<[u8]> for Pbkdf2Mode {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    match self {
      | Self::SHA256 => b"$pbkdf2-sha256$",
      | Self::SHA512 => b"$pbkdf2-sha512$"
    }
  }
}

impl AsRef<str> for Pbkdf2Mode {
  #[inline]
  fn as_ref(&self) -> &str {
    match self {
      | Self::SHA256 => "pbkdf2-sha256",
      | Self::SHA512 => "pbkdf2-sha512"
    }
  }
}

trait PbkdfCrypt {
  const BLOCK_SIZE_IN_BYTES: usize;
  const BASE64_STRING_SIZE: usize;
  const MODE: Pbkdf2Mode;

  fn crypt(
    password: &[u8],
    salt: &[u8],
    rounds: u32,
    res: &mut [u8]
  );

  #[inline]
  fn get_byte_ident<'a>() -> &'a [u8] {
    Self::MODE.as_ref()
  }

  #[inline]
  fn get_pretty_name<'a>() -> &'a str {
    Self::MODE.as_ref()
  }
}

#[inline]
fn inner_pbkdf2crypt_rn<'a, P: PbkdfCrypt>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  let mode_bytestr = P::get_byte_ident();

  if phrase.len() > CRYPT_MAX_PASSPHASE_SIZE ||
    !setting.starts_with(mode_bytestr)
  {
    return Err(errno::EINVAL);
  }

  let setting = &setting[mode_bytestr.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');

  let iterations = parts.next().ok_or(errno::EINVAL)?;
  let salt = parts.next().ok_or(errno::EINVAL)?;

  if salt.is_empty() || salt.contains(FORBIDDEN_SALT_CHARS) {
    return Err(errno::EINVAL);
  }

  let Some(("i", r)) = iterations.split_once('=') else {
    return Err(errno::EINVAL);
  };

  let rounds: u32 = r.parse().map_err(|_| errno::EINVAL)?;

  if rounds < 1000 {
    return Err(errno::EINVAL);
  }

  let mut block = [0u8; 128];
  let hash = &mut block[..P::BLOCK_SIZE_IN_BYTES];

  P::crypt(phrase, salt.as_bytes(), rounds, hash);

  let mut pw = [0u8; 128];
  let hashed = &mut pw[..P::BASE64_STRING_SIZE];

  for (c, b) in
    hashed.chunks_mut(4).zip(hash[..P::BASE64_STRING_SIZE * 6 / 8].chunks(3))
  {
    let mut v = 0u32;
    for &x in b {
      v = (v << 8) | x as u32;
    }
    v <<= (3 - b.len()) * 2;
    StandardBase64::encode(c, v)?;
    c.reverse();
  }

  let m = P::get_pretty_name();

  let reqsz: usize = 1 +
    m.len() +
    1 +
    iterations.len() +
    1 +
    salt.len() +
    1 +
    P::BASE64_STRING_SIZE +
    1;
  if output.len() < reqsz {
    block.zeroize();
    pw.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  if write!(&mut writer, "${m}${iterations}${salt}${}\0", hashed.escape_ascii())
    .is_err()
  {
    output.zeroize();
    block.zeroize();
    pw.zeroize();
    return Err(errno::EINVAL);
  }

  block.zeroize();
  pw.zeroize();

  let written = writer.get_written();

  Ok(&mut output[..written])
}

struct Pbkdf2SHA256;

impl PbkdfCrypt for Pbkdf2SHA256 {
  #[inline]
  fn crypt(
    password: &[u8],
    salt: &[u8],
    rounds: u32,
    res: &mut [u8]
  ) {
    pbkdf2_hmac::<Sha256>(password, salt, rounds, res);
  }

  const MODE: Pbkdf2Mode = Pbkdf2Mode::SHA256;
  const BLOCK_SIZE_IN_BYTES: usize = 64;
  const BASE64_STRING_SIZE: usize = 43;
}

struct Pbkdf2SHA512;

impl PbkdfCrypt for Pbkdf2SHA512 {
  #[inline]
  fn crypt(
    password: &[u8],
    salt: &[u8],
    rounds: u32,
    res: &mut [u8]
  ) {
    pbkdf2_hmac::<Sha512>(password, salt, rounds, res);
  }

  const MODE: Pbkdf2Mode = Pbkdf2Mode::SHA512;
  const BLOCK_SIZE_IN_BYTES: usize = 128;
  const BASE64_STRING_SIZE: usize = 86;
}

#[inline]
pub fn pbkdf2sha256crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_pbkdf2crypt_rn::<Pbkdf2SHA256>(phrase, setting, output)
}

#[inline]
pub fn pbkdf2sha512crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_pbkdf2crypt_rn::<Pbkdf2SHA512>(phrase, setting, output)
}
