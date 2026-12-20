// グリッド: 4近傍の移動と範囲の判定・グリッドの BFS

use std::collections::VecDeque;

/// 上・下・左・右
pub const DIR4: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

/// (i, j) の上下左右のうち、h 行 w 列の中に収まるマスを返す
pub fn neighbors4(h: usize, w: usize, i: usize, j: usize) -> impl Iterator<Item = (usize, usize)> {
    DIR4.iter().filter_map(move |&(di, dj)| {
        let ni = i.checked_add_signed(di)?;
        let nj = j.checked_add_signed(dj)?;
        (ni < h && nj < w).then_some((ni, nj))
    })
}

/// グリッドの BFS（幅優先探索）。start から各マスへの最短の歩数を返す。
/// 行けないマスは None。passable(i, j) が真のマスだけを通る
/// 例: let dist = bfs_grid(h, w, (si, sj), |i, j| s[i][j] != '#');
pub fn bfs_grid(
    h: usize,
    w: usize,
    start: (usize, usize),
    passable: impl Fn(usize, usize) -> bool,
) -> Vec<Vec<Option<usize>>> {
    let mut dist = vec![vec![None; w]; h];
    let mut queue = VecDeque::new();
    dist[start.0][start.1] = Some(0);
    queue.push_back(start);
    while let Some((i, j)) = queue.pop_front() {
        let d = dist[i][j].unwrap();
        for (ni, nj) in neighbors4(h, w, i, j) {
            if dist[ni][nj].is_none() && passable(ni, nj) {
                dist[ni][nj] = Some(d + 1);
                queue.push_back((ni, nj));
            }
        }
    }
    dist
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_neighbors4() {
        let mut v: Vec<_> = neighbors4(3, 3, 0, 0).collect();
        v.sort();
        assert_eq!(v, vec![(0, 1), (1, 0)]);
        assert_eq!(neighbors4(3, 3, 1, 1).count(), 4);
        assert_eq!(neighbors4(1, 1, 0, 0).count(), 0);
    }

    #[test]
    fn test_bfs_grid() {
        let s: Vec<Vec<char>> = ["..#", ".#.", "..."]
            .iter()
            .map(|r| r.chars().collect())
            .collect();
        let dist = bfs_grid(3, 3, (0, 0), |i, j| s[i][j] != '#');
        assert_eq!(dist[2][2], Some(4));
        assert_eq!(dist[1][2], Some(5));
        assert_eq!(dist[0][2], None); // 壁
        assert_eq!(dist[1][1], None); // 壁
    }
}
