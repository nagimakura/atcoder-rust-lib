// 二分探索: lower_bound / upper_bound・答えで二分探索（条件を満たす境目を探す）

/// 小さい順に並んだ a で、x 以上が始まる位置（全部 x より小さければ a.len()）
pub fn lower_bound<T: Ord>(a: &[T], x: &T) -> usize {
    a.partition_point(|v| v < x)
}

/// 小さい順に並んだ a で、x より大きいものが始まる位置（全部 x 以下なら a.len()）
pub fn upper_bound<T: Ord>(a: &[T], x: &T) -> usize {
    a.partition_point(|v| v <= x)
}

/// めぐる式の二分探索。f(ok) は真、f(ng) は偽と決めて呼ぶ（ok・ng は範囲の外側の値でよい）。
/// 返り値は「f が真になる、ng に最も近い値」。ok < ng でも ok > ng でも動く
/// 例: x * x <= 50 を満たす最大の x → bisect(0, 51, |x| x * x <= 50) == 7
pub fn bisect(mut ok: i64, mut ng: i64, f: impl Fn(i64) -> bool) -> i64 {
    while (ok - ng).abs() > 1 {
        let mid = ok + (ng - ok) / 2;
        if f(mid) {
            ok = mid;
        } else {
            ng = mid;
        }
    }
    ok
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_bounds() {
        let a = vec![1, 3, 3, 5, 8];
        assert_eq!(lower_bound(&a, &3), 1);
        assert_eq!(upper_bound(&a, &3), 3);
        assert_eq!(lower_bound(&a, &0), 0);
        assert_eq!(lower_bound(&a, &9), 5);
        assert_eq!(upper_bound(&a, &8), 5);
    }

    #[test]
    fn test_bisect() {
        // 上向き: x * x <= 50 を満たす最大の x
        assert_eq!(bisect(0, 51, |x| x * x <= 50), 7);
        // 下向き: x * x >= 50 を満たす最小の x
        assert_eq!(bisect(51, 0, |x| x * x >= 50), 8);
        // 大きな範囲
        assert_eq!(
            bisect(0, 2_000_000_001, |x| x <= 1_234_567_890),
            1_234_567_890
        );
    }
}
