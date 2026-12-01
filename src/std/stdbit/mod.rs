use {
  crate::types::{c_uchar, c_uint, c_ulong, c_ulonglong, c_ushort},
  core::mem,
  paste::paste
};

macro_rules! stdbit_impl {
  ($type:ty, $suffix:ident) => {
    paste! {
        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_bit_ceil _ $suffix>](x: $type) -> $type {
            if x <= 1 {
                return 1;
            }
            if x > (<$type>::MAX / 2 + 1) {
                return 0;
            }
            let width: u32 = mem::size_of::<$type>() as u32 * 8;
            1 << (width - (x - 1).leading_zeros())
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_bit_floor _ $suffix>](x: $type) -> $type {
            if x == 0 {
                return 0;
            }
            let width: u32 = mem::size_of::<$type>() as u32 * 8;
            1 << (width - x.leading_zeros() - 1)
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_bit_width _ $suffix>](x: $type) -> c_uint {
            if x == 0 {
                return 0;
            }
            let width: u32 = mem::size_of::<$type>() as u32 * 8;
            width - x.leading_zeros()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_has_single_bit _ $suffix>](x: $type) -> bool {
            x != 0 && (x & (x - 1)) == 0
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_count_ones _ $suffix>](x: $type) -> c_uint {
            x.count_ones()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_count_zeros _ $suffix>](x: $type) -> c_uint {
            x.count_zeros()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_first_trailing_one _ $suffix>](x: $type) -> c_uint {
            if x == 0 {
                return 0;
            }
            x.trailing_zeros() + 1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_first_trailing_zero _ $suffix>](x: $type) -> c_uint {
            if x == <$type>::MAX {
                return 0;
            }
            (!x).trailing_zeros() + 1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_first_leading_one _ $suffix>](x: $type) -> c_uint {
            if x == 0 {
                return 0;
            }
            x.leading_zeros() + 1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_first_leading_zero _ $suffix>](x: $type) -> c_uint {
            if x == <$type>::MAX {
                return 0;
            }
            (!x).leading_zeros() + 1
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_trailing_ones _ $suffix>](x: $type) -> c_uint {
            (!x).trailing_zeros()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_trailing_zeros _ $suffix>](x: $type) -> c_uint {
            x.trailing_zeros()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_leading_ones _ $suffix>](x: $type) -> c_uint {
            (!x).leading_zeros()
        }

        #[unsafe(no_mangle)]
        pub extern "C" fn [<rs_stdc_leading_zeros _ $suffix>](x: $type) -> c_uint {
            x.leading_zeros()
        }
    }
  };
}

stdbit_impl!(c_uchar, uc);
stdbit_impl!(c_ushort, us);
stdbit_impl!(c_uint, ui);
stdbit_impl!(c_ulong, ul);
stdbit_impl!(c_ulonglong, ull);
