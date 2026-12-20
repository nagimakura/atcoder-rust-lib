// 整数の計算: 素因数分解・約数の列挙・エラトステネスの篩・gcd / lcm

/// 最大公約数。gcd(0, 0) は 0
pub fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

/// 最小公倍数。先に割ってからかけるので、途中であふれにくい
pub fn lcm(a: i64, b: i64) -> i64 {
    if a == 0 || b == 0 {
        0
    } else {
        (a / gcd(a, b) * b).abs()
    }
}

/// 素因数分解。(素数, 指数) を素数の小さい順に返す。O(√n)
/// 例: 360 → [(2, 3), (3, 2), (5, 1)]
pub fn prime_factorize(mut n: i64) -> Vec<(i64, usize)> {
    let mut res = Vec::new();
    let mut p = 2;
    while p * p <= n {
        if n % p == 0 {
            let mut e = 0;
            while n % p == 0 {
                n /= p;
                e += 1;
            }
            res.push((p, e));
        }
        p += 1;
    }
    if n > 1 {
        res.push((n, 1));
    }
    res
}

/// 約数を小さい順に返す。O(√n)
/// 例: 12 → [1, 2, 3, 4, 6, 12]
pub fn divisors(n: i64) -> Vec<i64> {
    let mut small = Vec::new();
    let mut large = Vec::new();
    let mut d = 1;
    while d * d <= n {
        if n % d == 0 {
            small.push(d);
            if d != n / d {
                large.push(n / d);
            }
        }
        d += 1;
    }
    small.extend(large.into_iter().rev());
    small
}

/// エラトステネスの篩。is_prime[i] が i は素数か（0..=n）。O(n log log n)
pub fn sieve(n: usize) -> Vec<bool> {
    let mut is_prime = vec![true; n + 1];
    is_prime[0] = false;
    if n >= 1 {
        is_prime[1] = false;
    }
    let mut i = 2;
    while i * i <= n {
        if is_prime[i] {
            let mut j = i * i;
            while j <= n {
                is_prime[j] = false;
                j += i;
            }
        }
        i += 1;
    }
    is_prime
}

/// n 以下の素数を小さい順に返す
pub fn primes(n: usize) -> Vec<usize> {
    sieve(n)
        .iter()
        .enumerate()
        .filter(|&(_, &p)| p)
        .map(|(i, _)| i)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_gcd_lcm() {
        assert_eq!(gcd(12, 18), 6);
        assert_eq!(gcd(7, 0), 7);
        assert_eq!(gcd(0, 0), 0);
        assert_eq!(lcm(4, 6), 12);
        assert_eq!(lcm(1_000_000_000, 999_999_999), 999_999_999_000_000_000);
    }

    #[test]
    fn test_prime_factorize() {
        assert_eq!(prime_factorize(360), vec![(2, 3), (3, 2), (5, 1)]);
        assert_eq!(prime_factorize(1), vec![]);
        assert_eq!(prime_factorize(97), vec![(97, 1)]);
        assert_eq!(
            prime_factorize(999_999_937 * 2),
            vec![(2, 1), (999_999_937, 1)]
        );
    }

    #[test]
    fn test_divisors() {
        assert_eq!(divisors(12), vec![1, 2, 3, 4, 6, 12]);
        assert_eq!(divisors(1), vec![1]);
        assert_eq!(divisors(36), vec![1, 2, 3, 4, 6, 9, 12, 18, 36]);
    }

    #[test]
    fn test_sieve() {
        assert_eq!(primes(20), vec![2, 3, 5, 7, 11, 13, 17, 19]);
        assert_eq!(primes(1), vec![]);
        assert_eq!(sieve(0), vec![false]);
    }
}
