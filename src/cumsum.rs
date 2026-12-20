// 累積和: 1次元・2次元の累積和と、いもす法（imos）
// 区間はすべて Rust の範囲（0始まり・右端を含まない `l..r`）で渡す。
// 1始まりで両端を含む [L, R] なら `L - 1..R` と書く

use std::ops::Range;

/// 1次元の累積和。sum(l..r) が a[l] + … + a[r - 1] を O(1) で返す
pub struct CumSum {
    s: Vec<i64>,
}

impl CumSum {
    pub fn new(a: &[i64]) -> Self {
        let mut s = vec![0; a.len() + 1];
        for (i, &x) in a.iter().enumerate() {
            s[i + 1] = s[i] + x;
        }
        CumSum { s }
    }

    pub fn sum(&self, r: Range<usize>) -> i64 {
        self.s[r.end] - self.s[r.start]
    }
}

/// 2次元の累積和。sum(行の範囲, 列の範囲) が長方形の合計を O(1) で返す
pub struct CumSum2D {
    s: Vec<Vec<i64>>,
}

impl CumSum2D {
    pub fn new(a: &[Vec<i64>]) -> Self {
        let h = a.len();
        let w = if h == 0 { 0 } else { a[0].len() };
        let mut s = vec![vec![0; w + 1]; h + 1];
        for i in 0..h {
            for j in 0..w {
                s[i + 1][j + 1] = s[i][j + 1] + s[i + 1][j] - s[i][j] + a[i][j];
            }
        }
        CumSum2D { s }
    }

    pub fn sum(&self, rows: Range<usize>, cols: Range<usize>) -> i64 {
        let (i0, i1, j0, j1) = (rows.start, rows.end, cols.start, cols.end);
        self.s[i1][j1] - self.s[i0][j1] - self.s[i1][j0] + self.s[i0][j0]
    }
}

/// いもす法（1次元）。区間への足し込みを溜めて、最後に build で各位置の値を出す
pub struct Imos {
    d: Vec<i64>,
}

impl Imos {
    /// 位置 0..n を扱う
    pub fn new(n: usize) -> Self {
        Imos { d: vec![0; n + 1] }
    }

    /// 区間 l..r の各位置に v を足す。O(1)
    pub fn add(&mut self, r: Range<usize>, v: i64) {
        self.d[r.start] += v;
        self.d[r.end] -= v;
    }

    /// 各位置の値（長さ n）。O(n)
    pub fn build(&self) -> Vec<i64> {
        let n = self.d.len() - 1;
        self.d[..n]
            .iter()
            .scan(0, |acc, &x| {
                *acc += x;
                Some(*acc)
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cumsum() {
        let cs = CumSum::new(&[3, 1, 4, 1, 5]);
        assert_eq!(cs.sum(0..5), 14);
        assert_eq!(cs.sum(1..3), 5);
        assert_eq!(cs.sum(2..2), 0);
        // 1始まりで両端を含む [2, 4] → 1..4
        assert_eq!(cs.sum(2 - 1..4), 6);
    }

    #[test]
    fn test_cumsum2d() {
        let a = vec![vec![1, 2, 3], vec![4, 5, 6], vec![7, 8, 9]];
        let cs = CumSum2D::new(&a);
        assert_eq!(cs.sum(0..3, 0..3), 45);
        assert_eq!(cs.sum(1..3, 1..3), 28);
        assert_eq!(cs.sum(0..1, 0..3), 6);
        assert_eq!(cs.sum(1..1, 0..3), 0);
    }

    #[test]
    fn test_imos() {
        let mut im = Imos::new(5);
        im.add(0..3, 1);
        im.add(2..5, 10);
        assert_eq!(im.build(), vec![1, 1, 11, 10, 10]);
    }
}
