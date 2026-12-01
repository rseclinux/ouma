use {
  super::{
    CRYPT_MAX_PASSPHASE_SIZE,
    FORBIDDEN_SALT_CHARS,
    base64::StandardBase64
  },
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  argon2::{Algorithm, Argon2, Params, Version},
  core::{fmt::Write, str},
  zeroize::Zeroize
};

const ARGON2_PASSWORD_BLOCK_LEN: usize = 128; // for 1024-bit password block
const ARGON2_HASHED_PASSWORD_LEN: usize = 171; // let's use 1024-bit password for output

#[derive(Debug, Clone, Copy)]
pub enum Argon2Mode {
  Argon2,
  Argon2I,
  Argon2D,
  Argon2ID
}

impl Default for Argon2Mode {
  #[inline]
  fn default() -> Self {
    Self::Argon2ID
  }
}

impl AsRef<[u8]> for Argon2Mode {
  #[inline]
  fn as_ref(&self) -> &[u8] {
    match self {
      | Self::Argon2 => b"$argon2$",
      | Self::Argon2I => b"$argon2i$",
      | Self::Argon2D => b"$argon2d$",
      | Self::Argon2ID => b"$argon2id$"
    }
  }
}

impl AsRef<str> for Argon2Mode {
  #[inline]
  fn as_ref(&self) -> &str {
    match self {
      | Self::Argon2 => "argon2",
      | Self::Argon2I => "argon2i",
      | Self::Argon2D => "argon2d",
      | Self::Argon2ID => "argon2id"
    }
  }
}

#[derive(Debug)]
pub struct Argon2Opts {
  pub version: Version,
  pub memory: u32,
  pub threads: u32,
  pub lanes: u32
}

impl Default for Argon2Opts {
  #[inline]
  fn default() -> Self {
    Self { version: Version::V0x13, memory: 19 * 4096, threads: 2, lanes: 1 }
  }
}

impl Argon2Opts {
  #[inline]
  pub fn from_str(
    version: &str,
    params: &str
  ) -> Option<Self> {
    let Some(("v", v)) = version.split_once('=') else {
      return None;
    };

    let v: u32 = v.parse().ok()?;

    let version = match v {
      | 16 => Version::V0x10,
      | 19 => Version::V0x13,
      | _ => return None
    };

    let params_parts = params.split(',');

    let mut t = 0u32;
    let mut m = 0u32;
    let mut p = 0u32;

    for i in params_parts {
      let s = i.split_once('=');

      if let Some((k, v)) = s {
        match k {
          | "t" => t = v.parse().ok()?,
          | "m" => m = v.parse().ok()?,
          | "p" => p = v.parse().ok()?,
          | _ => return None
        };
      } else {
        return None;
      }
    }

    if t == 0 || m == 0 || p == 0 {
      return None;
    }

    Some(Self { version, memory: m, threads: t, lanes: p })
  }
}

#[inline]
fn inner_argon2crypt_rn<'a>(
  mode: &Argon2Mode,
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  let mode_bytestr: &[u8] = mode.as_ref();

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

  let first = parts.next().ok_or(errno::EINVAL)?;
  let (version, params) = if first.starts_with("v=") {
    (first, parts.next().ok_or(errno::EINVAL)?)
  } else {
    ("v=19", first)
  };

  let salt = parts.next().ok_or(errno::EINVAL)?;

  if salt.is_empty() || salt.contains(FORBIDDEN_SALT_CHARS) {
    return Err(errno::EINVAL);
  }

  let opts = Argon2Opts::from_str(version, params).ok_or(errno::EINVAL)?;

  let Ok(param) = Params::new(
    opts.memory,
    opts.threads,
    opts.lanes,
    Some(ARGON2_PASSWORD_BLOCK_LEN)
  ) else {
    return Err(errno::EINVAL);
  };

  let algo = match mode {
    | Argon2Mode::Argon2 | Argon2Mode::Argon2ID => Algorithm::Argon2id,
    | Argon2Mode::Argon2D => Algorithm::Argon2d,
    | Argon2Mode::Argon2I => Algorithm::Argon2i
  };

  let hasher = Argon2::new(algo, opts.version, param);
  let mut hash = [0u8; ARGON2_PASSWORD_BLOCK_LEN];

  if hasher.hash_password_into(phrase, salt.as_bytes(), &mut hash).is_err() {
    hash.zeroize();
    return Err(errno::EINVAL);
  }

  let mut hashed = [0u8; ARGON2_HASHED_PASSWORD_LEN];

  for (c, b) in hashed.chunks_mut(4).zip(hash.chunks(3)) {
    let mut v = 0u32;
    for &x in b {
      v = (v << 8) | x as u32;
    }
    v <<= (3 - b.len()) * 2;
    StandardBase64::encode(c, v)?;
    c.reverse();
  }

  let m: &str = mode.as_ref();

  let reqsz: usize = 1 +
    m.len() +
    1 +
    version.len() +
    1 +
    params.len() +
    1 +
    salt.len() +
    1 +
    hashed.len() +
    1;
  if output.len() < reqsz {
    hash.zeroize();
    hashed.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  if write!(
    &mut writer,
    "${m}${version}${params}${salt}${}\0",
    hashed.escape_ascii()
  )
  .is_err()
  {
    output.zeroize();
    hash.zeroize();
    hashed.zeroize();
    return Err(errno::EINVAL);
  }

  hash.zeroize();
  hashed.zeroize();

  let written = writer.get_written();

  Ok(&mut output[..written])
}

#[inline]
pub fn argon2crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_argon2crypt_rn(&Argon2Mode::Argon2, phrase, setting, output)
}

#[inline]
pub fn argon2icrypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_argon2crypt_rn(&Argon2Mode::Argon2I, phrase, setting, output)
}

#[inline]
pub fn argon2dcrypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_argon2crypt_rn(&Argon2Mode::Argon2D, phrase, setting, output)
}

#[inline]
pub fn argon2idcrypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  inner_argon2crypt_rn(&Argon2Mode::Argon2ID, phrase, setting, output)
}
