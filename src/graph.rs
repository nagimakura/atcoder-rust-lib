// グラフ: ダイクストラ法・トポロジカルソート
// 頂点は 0 始まり。入力が 1 始まりなら proconio の Usize1 で読む

use std::cmp::Reverse;
use std::collections::{BinaryHeap, VecDeque};

/// ダイクストラ法。adj[u] に (行き先, 重み) を並べたグラフで、start から各頂点への最短距離を返す。
/// 行けない頂点は None。重みは 0 以上。O((N + M) log N)
pub fn dijkstra(adj: &[Vec<(usize, i64)>], start: usize) -> Vec<Option<i64>> {
    let mut dist = vec![None; adj.len()];
    let mut heap = BinaryHeap::new();
    dist[start] = Some(0);
    heap.push(Reverse((0, start)));
    while let Some(Reverse((d, u))) = heap.pop() {
        if dist[u].is_some_and(|du| du < d) {
            continue;
        }
        for &(v, w) in &adj[u] {
            let nd = d + w;
            if dist[v].is_none_or(|dv| nd < dv) {
                dist[v] = Some(nd);
                heap.push(Reverse((nd, v)));
            }
        }
    }
    dist
}

/// トポロジカルソート（Kahn 法）。adj[u] に u → v の行き先を並べた有向グラフで、
/// 辺の向きに沿った頂点の並びを返す。閉路があれば None。O(N + M)
pub fn topological_sort(adj: &[Vec<usize>]) -> Option<Vec<usize>> {
    let n = adj.len();
    let mut indeg = vec![0; n];
    for vs in adj {
        for &v in vs {
            indeg[v] += 1;
        }
    }
    let mut queue: VecDeque<usize> = (0..n).filter(|&v| indeg[v] == 0).collect();
    let mut order = Vec::with_capacity(n);
    while let Some(u) = queue.pop_front() {
        order.push(u);
        for &v in &adj[u] {
            indeg[v] -= 1;
            if indeg[v] == 0 {
                queue.push_back(v);
            }
        }
    }
    (order.len() == n).then_some(order)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_dijkstra() {
        // 0 -1-> 1 -2-> 2, 0 -5-> 2, 3 は孤立
        let mut adj = vec![vec![]; 4];
        adj[0].push((1, 1));
        adj[1].push((2, 2));
        adj[0].push((2, 5));
        let dist = dijkstra(&adj, 0);
        assert_eq!(dist, vec![Some(0), Some(1), Some(3), None]);
    }

    #[test]
    fn test_topological_sort() {
        let adj = vec![vec![1, 2], vec![3], vec![3], vec![]];
        let order = topological_sort(&adj).unwrap();
        let pos: Vec<usize> = (0..4)
            .map(|v| order.iter().position(|&x| x == v).unwrap())
            .collect();
        for (u, vs) in adj.iter().enumerate() {
            for &v in vs {
                assert!(pos[u] < pos[v]);
            }
        }
        // 閉路
        assert_eq!(topological_sort(&[vec![1], vec![0]]), None);
    }
}
