use {
  super::{
    CRYPT_MAX_PASSPHASE_SIZE,
    FORBIDDEN_SALT_CHARS,
    base64::PosixBase64
  },
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  core::{fmt::Write, str},
  sha_crypt::Params,
  zeroize::Zeroize
};

const ROUNDS_DEFAULT_STR: &str = "rounds=5000";

const SHA256_BASE64_STR_LEN: usize = 43;
const SHA256_IDENT_STR: &[u8] = b"$5$";

const SHA256_DIGEST_ORDER: [(usize, usize, usize); 11] = [
  (0, 10, 20),
  (21, 1, 11),
  (12, 22, 2),
  (3, 13, 23),
  (24, 4, 14),
  (15, 25, 5),
  (6, 16, 26),
  (27, 7, 17),
  (18, 28, 8),
  (9, 19, 29),
  (0, 31, 30)
];

const SHA512_BASE64_STR_LEN: usize = 86;
const SHA512_IDENT_STR: &[u8] = b"$6$";

const SHA512_DIGEST_ORDER: [(usize, usize, usize); 22] = [
  (0, 21, 42),
  (22, 43, 1),
  (44, 2, 23),
  (3, 24, 45),
  (25, 46, 4),
  (47, 5, 26),
  (6, 27, 48),
  (28, 49, 7),
  (50, 8, 29),
  (9, 30, 51),
  (31, 52, 10),
  (53, 11, 32),
  (12, 33, 54),
  (34, 55, 13),
  (56, 14, 35),
  (15, 36, 57),
  (37, 58, 16),
  (59, 17, 38),
  (18, 39, 60),
  (40, 61, 19),
  (62, 20, 41),
  (0, 0, 63)
];

#[inline]
pub fn sha256crypt_rn<'a>(
  phrase: &[u8],
  setting: &[u8],
  output: &'a mut [u8]
) -> Result<&'a mut [u8], c_int> {
  if phrase.len() > CRYPT_MAX_PASSPHASE_SIZE ||
    !setting.starts_with(SHA256_IDENT_STR)
  {
    return Err(errno::EINVAL);
  }

  let setting = &setting[SHA256_IDENT_STR.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');
  let mut need_rounds_str = true;

  let (salt, rounds): (&str, &str) = match (parts.next(), parts.next()) {
    | (Some(r), Some(s)) if r.starts_with("rounds=") => (s, r),
    | (Some(s), _) => {
      need_rounds_str = false;
      (s, ROUNDS_DEFAULT_STR)
    },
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

  for (c, &(b2, b1, b0)) in
    hashed[..40].chunks_exact_mut(4).zip(SHA256_DIGEST_ORDER.iter())
  {
    let v =
      ((block[b2] as u32) << 16) | ((block[b1] as u32) << 8) | block[b0] as u32;

    PosixBase64::encode(c, v)?;
  }

  let v = ((block[31] as u32) << 8) | block[30] as u32;

  PosixBase64::encode(&mut hashed[40..43], v)?;

  let mut reqsz: usize = 3 + salt.len() + 1 + hashed.len() + 1;
  if need_rounds_str {
    reqsz += rounds.len() + 1;
  }

  if output.len() < reqsz {
    block.zeroize();
    hashed.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  let res = if need_rounds_str {
    write!(&mut writer, "$5${rounds}${salt}${}\0", hashed.escape_ascii())
  } else {
    write!(&mut writer, "$5${salt}${}\0", hashed.escape_ascii())
  };

  if res.is_err() {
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
) -> Result<&'a mut [u8], c_int> {
  if phrase.len() > CRYPT_MAX_PASSPHASE_SIZE ||
    !setting.starts_with(SHA512_IDENT_STR)
  {
    return Err(errno::EINVAL);
  }

  let setting = &setting[SHA512_IDENT_STR.len()..];

  let Ok(setting) = str::from_utf8(setting) else {
    return Err(errno::EINVAL);
  };

  let mut parts = setting.split('$');
  let mut need_rounds_str = true;

  let (salt, rounds): (&str, &str) = match (parts.next(), parts.next()) {
    | (Some(r), Some(s)) if r.starts_with("rounds=") => (s, r),
    | (Some(s), _) => {
      need_rounds_str = false;
      (s, ROUNDS_DEFAULT_STR)
    },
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

  for (c, &(b2, b1, b0)) in
    hashed[..84].chunks_exact_mut(4).zip(SHA512_DIGEST_ORDER.iter())
  {
    let v =
      ((block[b2] as u32) << 16) | ((block[b1] as u32) << 8) | block[b0] as u32;

    PosixBase64::encode(c, v)?;
  }

  PosixBase64::encode(&mut hashed[84..86], block[63] as u32)?;

  let mut reqsz: usize = 3 + salt.len() + 1 + hashed.len() + 1;
  if need_rounds_str {
    reqsz += rounds.len() + 1;
  }

  if output.len() < reqsz {
    block.zeroize();
    hashed.zeroize();
    return Err(errno::ERANGE);
  }

  let mut writer = CBufWriter::new(output);

  let res = if need_rounds_str {
    write!(&mut writer, "$6${rounds}${salt}${}\0", hashed.escape_ascii())
  } else {
    write!(&mut writer, "$6${salt}${}\0", hashed.escape_ascii())
  };

  if res.is_err() {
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
