//! Checks against the textbook definitions, computed the slow way.
use cfg_construct::*;
use std::collections::HashSet;

/// Blocks reachable from `from` without entering `avoid`.
fn reach(g: &[Vec<usize>], from: usize, avoid: Option<usize>) -> HashSet<usize> {
    let mut seen = HashSet::new();
    let mut todo = vec![from];
    while let Some(x) = todo.pop() {
        if Some(x) != avoid && seen.insert(x) {
            todo.extend(&g[x]);
        }
    }
    seen
}

#[test]
fn random_graphs_match_the_definitions() {
    let mut state = 7u64;
    let mut rnd = move |n: u64| {
        state = state.wrapping_mul(6364136223846793005).wrapping_add(1);
        (state >> 33) % n
    };
    for _ in 0..3000 {
        let n = 1 + rnd(7) as usize;
        let mut cfg = Cfg::new();
        for _ in 1..n {
            cfg.add_block();
        }
        let mut g = vec![Vec::new(); n];
        // Only reachable code here: dead code has its own test.
        for _ in 0..rnd(2 * n as u64 + 2) {
            let (a, b) = (rnd(n as u64) as usize, rnd(n as u64) as usize);
            cfg.add_edge(BlockId(a), BlockId(b));
            g[a].push(b);
        }
        let live = reach(&g, 0, None);
        let dom = |a: usize, b: usize| {
            live.contains(&a)
                && live.contains(&b)
                && (a == b || !reach(&g, 0, Some(a)).contains(&b))
        };
        let tree = DominanceTree::compute(&cfg);
        for a in 0..n {
            for &b in &live {
                assert_eq!(
                    tree.dominates(BlockId(a), BlockId(b)),
                    dom(a, b),
                    "{g:?} {a} {b}"
                );
            }
        }
        let df = DominanceFrontier::compute(&cfg, &tree);
        for &x in &live {
            for &y in &live {
                let want =
                    !(x != y && dom(x, y)) && live.iter().any(|&p| g[p].contains(&y) && dom(x, p));
                assert_eq!(
                    df.in_frontier(BlockId(x), BlockId(y)),
                    want,
                    "DF {g:?} {x} {y}"
                );
            }
        }
        let info = LoopInfo::detect(&cfg);
        let mut loops = Vec::new();
        for &h in &live {
            let latches: Vec<usize> = live
                .iter()
                .copied()
                .filter(|&t| g[t].contains(&h) && dom(h, t))
                .collect();
            if latches.is_empty() {
                continue;
            }
            let body: HashSet<BlockId> = live
                .iter()
                .copied()
                .filter(|&x| x == h || latches.iter().any(|t| reach(&g, x, Some(h)).contains(t)))
                .map(BlockId)
                .collect();
            loops.push((BlockId(h), body));
        }
        assert_eq!(info.len(), loops.len(), "{g:?}");
        for l in &info.loops {
            assert!(loops.contains(&(l.header, l.body.clone())), "{g:?} {l:?}");
        }
        for b in 0..n {
            let want = loops.iter().filter(|l| l.1.contains(&BlockId(b))).count();
            assert_eq!(
                info.nesting.depth(BlockId(b)).unwrap_or(0),
                want,
                "{g:?} {b}"
            );
        }
    }
}
