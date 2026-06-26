use gmp_mpfr_sys::gmp;
use gmp_mpfr_sys::gmp::{mpz_t, MpzT};
use core::mem::MaybeUninit;

fn main() {
    // You can import and use the standard mpz_ functions
    use gmp_mpfr_sys::gmp::mpz_add;

    // You can also import and use the __gmpz_ aliases
    use gmp_mpfr_sys::gmp::__gmpz_add;

    unsafe {
        let mut a = MaybeUninit::<mpz_t>::uninit();
        let mut b = MaybeUninit::<MpzT>::uninit(); // Using the new alias
        let mut res = MaybeUninit::<mpz_t>::uninit();

        gmp::mpz_init(a.as_mut_ptr());
        gmp::mpz_init(b.as_mut_ptr());
        gmp::mpz_init(res.as_mut_ptr());

        let mut a = a.assume_init();
        let mut b = b.assume_init();
        let mut res = res.assume_init();

        gmp::mpz_set_ui(&mut a, 10);
        gmp::mpz_set_ui(&mut b, 20);

        // Using standard function
        mpz_add(&mut res, &a, &b);
        assert_eq!(gmp::mpz_get_ui(&res) as u64, 30);

        // Using the __gmpz_ alias
        __gmpz_add(&mut res, &a, &b);
        assert_eq!(gmp::mpz_get_ui(&res) as u64, 30);

        // Using mpz_sgn_impl
        assert_eq!(gmp::mpz_sgn_impl(&res), 1);

        gmp::mpz_clear(&mut a);
        gmp::mpz_clear(&mut b);
        gmp::mpz_clear(&mut res);
    }

    println!("Usage example ran successfully!");
}
