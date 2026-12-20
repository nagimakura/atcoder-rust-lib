// 座標圧縮: 値を小さい順の番号に置き換える

/// a の各値を「重複を除いて小さい順に並べたときの番号」に置き換える。
/// 返り値は (番号の並び, 重複を除いて並べた値)。番号 i の元の値は values[i]
/// 例: [100, 5, 100, 30] → ([2, 0, 2, 1], [5, 30, 100])
pub fn compress<T: Ord + Clone>(a: &[T]) -> (Vec<usize>, Vec<T>) {
    let mut values = a.to_vec();
    values.sort();
    values.dedup();
    let idx = a
        .iter()
        .map(|x| values.partition_point(|v| v < x))
        .collect();
    (idx, values)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_compress() {
        let (idx, values) = compress(&[100, 5, 100, 30]);
        assert_eq!(idx, vec![2, 0, 2, 1]);
        assert_eq!(values, vec![5, 30, 100]);
        let (idx, values) = compress::<i64>(&[]);
        assert!(idx.is_empty() && values.is_empty());
    }
}
