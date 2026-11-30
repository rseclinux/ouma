pub mod argon2;
pub mod base64;
pub mod pbkdf2;
pub mod sha;

pub const MAX_PASSWORD_LEN: usize = 256;
pub const FORBIDDEN_SALT_CHARS: &[char] =
  &['*', '!', ',', ':', ';', '\\', ' ', '\n', '\r'];
