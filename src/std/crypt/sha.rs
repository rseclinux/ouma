use {
  super::{CRYPT_MAX_PASSPHASE_SIZE, FORBIDDEN_SALT_CHARS},
  crate::{std::errno, support::string::cbuf::CBufWriter, types::c_int},
  core::{fmt::Write, str},
  sha_crypt::Params,
  zeroize::Zeroize
};

const ROUNDS_DEFAULT_STR: &str = "rounds=5000";

const SHA256_BASE64_STR_LEN: usize = 43;
const SHA256_IDENT_STR: &[u8] = b"$5$";

const SHA512_BASE64_STR_LEN: usize = 86;
const SHA512_IDENT_STR: &[u8] = b"$6$";

const B64T: &[u8] =
  b"./0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz";

#[inline]
fn d4clovetrain(
  b2: u8,
  b1: u8,
  b0: u8,
  n: usize,
  cp: &mut [u8],
  idx: &mut usize
) {
  let mut w: u32 = ((b2 as u32) << 16) | ((b1 as u32) << 8) | (b0 as u32);
  let mut n = n;

  while n != 0 {
    let key = B64T[(w & 0x3f) as usize];
    cp[*idx] = key;
    *idx += 1;
    w >>= 6;
    n -= 1;
  }
}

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
  let mut index = 0usize;

  d4clovetrain(block[0], block[10], block[20], 4, &mut hashed, &mut index);
  d4clovetrain(block[21], block[1], block[11], 4, &mut hashed, &mut index);
  d4clovetrain(block[12], block[22], block[2], 4, &mut hashed, &mut index);
  d4clovetrain(block[3], block[13], block[23], 4, &mut hashed, &mut index);
  d4clovetrain(block[24], block[4], block[14], 4, &mut hashed, &mut index);
  d4clovetrain(block[15], block[25], block[5], 4, &mut hashed, &mut index);
  d4clovetrain(block[6], block[16], block[26], 4, &mut hashed, &mut index);
  d4clovetrain(block[27], block[7], block[17], 4, &mut hashed, &mut index);
  d4clovetrain(block[18], block[28], block[8], 4, &mut hashed, &mut index);
  d4clovetrain(block[9], block[19], block[29], 4, &mut hashed, &mut index);
  d4clovetrain(0, block[31], block[30], 3, &mut hashed, &mut index);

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
  let mut index = 0usize;

  d4clovetrain(block[0], block[21], block[42], 4, &mut hashed, &mut index);
  d4clovetrain(block[22], block[43], block[1], 4, &mut hashed, &mut index);
  d4clovetrain(block[44], block[2], block[23], 4, &mut hashed, &mut index);
  d4clovetrain(block[3], block[24], block[45], 4, &mut hashed, &mut index);
  d4clovetrain(block[25], block[46], block[4], 4, &mut hashed, &mut index);
  d4clovetrain(block[47], block[5], block[26], 4, &mut hashed, &mut index);
  d4clovetrain(block[6], block[27], block[48], 4, &mut hashed, &mut index);
  d4clovetrain(block[28], block[49], block[7], 4, &mut hashed, &mut index);
  d4clovetrain(block[50], block[8], block[29], 4, &mut hashed, &mut index);
  d4clovetrain(block[9], block[30], block[51], 4, &mut hashed, &mut index);
  d4clovetrain(block[31], block[52], block[10], 4, &mut hashed, &mut index);
  d4clovetrain(block[53], block[11], block[32], 4, &mut hashed, &mut index);
  d4clovetrain(block[12], block[33], block[54], 4, &mut hashed, &mut index);
  d4clovetrain(block[34], block[55], block[13], 4, &mut hashed, &mut index);
  d4clovetrain(block[56], block[14], block[35], 4, &mut hashed, &mut index);
  d4clovetrain(block[15], block[36], block[57], 4, &mut hashed, &mut index);
  d4clovetrain(block[37], block[58], block[16], 4, &mut hashed, &mut index);
  d4clovetrain(block[59], block[17], block[38], 4, &mut hashed, &mut index);
  d4clovetrain(block[18], block[39], block[60], 4, &mut hashed, &mut index);
  d4clovetrain(block[40], block[61], block[19], 4, &mut hashed, &mut index);
  d4clovetrain(block[62], block[20], block[41], 4, &mut hashed, &mut index);
  d4clovetrain(0, 0, block[63], 2, &mut hashed, &mut index);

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
