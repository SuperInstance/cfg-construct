//! Dominance analysis.

use crate::basic_block::BlockId;
use crate::cfg::Cfg;

/// Dominance tree computed from a CFG.
///
/// A block that cannot be reached from the entry has no immediate dominator,
/// dominates nothing and is dominated by nothing.
#[derive(Debug)]
pub struct DominanceTree {
    idom: Vec<Option<usize>>,
    children: Vec<Vec<usize>>,
    /// Entry and exit times in a walk of the tree; `None` if unreachable.
    span: Vec<Option<(usize, usize)>>,
}

impl DominanceTree {
    /// Compute dominance (Cooper, Harvey and Kennedy, "A Simple, Fast
    /// Dominance Algorithm").
    pub fn compute(cfg: &Cfg) -> Self {
        let n = cfg.len();
        let order = cfg.reverse_postorder();
        let mut rank = vec![usize::MAX; n];
        for (i, b) in order.iter().enumerate() {
            rank[b.0] = i;
        }
        let preds = cfg.predecessor_lists();
        let entry = cfg.entry().0;

        let mut idom: Vec<Option<usize>> = vec![None; n];
        idom[entry] = Some(entry);
        let mut changed = true;
        while changed {
            changed = false;
            for b in order.iter().map(|b| b.0).filter(|&b| b != entry) {
                let mut best: Option<usize> = None;
                for &p in &preds[b] {
                    if idom[p].is_none() {
                        continue;
                    }
                    best = Some(match best {
                        None => p,
                        Some(mut a) => {
                            let mut c = p;
                            while a != c {
                                while rank[a] > rank[c] {
                                    a = idom[a].unwrap_or(entry);
                                }
                                while rank[c] > rank[a] {
                                    c = idom[c].unwrap_or(entry);
                                }
                            }
                            a
                        }
                    });
                }
                if best != idom[b] {
                    idom[b] = best;
                    changed = true;
                }
            }
        }
        idom[entry] = None;

        let mut children = vec![Vec::new(); n];
        for (b, parent) in idom.iter().enumerate() {
            if let Some(p) = *parent {
                children[p].push(b);
            }
        }

        let mut span = vec![None; n];
        let mut time = 0;
        let mut stack = vec![(entry, false)];
        while let Some((b, done)) = stack.pop() {
            if done {
                if let Some((start, _)) = span[b] {
                    span[b] = Some((start, time));
                }
            } else {
                span[b] = Some((time, time));
                time += 1;
                stack.push((b, true));
                stack.extend(children[b].iter().map(|&c| (c, false)));
            }
        }

        Self {
            idom,
            children,
            span,
        }
    }

    /// Get the immediate dominator of a block.
    pub fn idom(&self, b: BlockId) -> Option<BlockId> {
        self.idom.get(b.0).copied().flatten().map(BlockId)
    }

    /// Check if block `a` dominates block `b` (a block dominates itself).
    pub fn dominates(&self, a: BlockId, b: BlockId) -> bool {
        match (self.span.get(a.0), self.span.get(b.0)) {
            (Some(&Some((a0, a1))), Some(&Some((b0, _)))) => a0 <= b0 && b0 < a1,
            _ => false,
        }
    }

    /// Whether `b` can be reached from the entry.
    pub fn is_reachable(&self, b: BlockId) -> bool {
        matches!(self.span.get(b.0), Some(Some(_)))
    }

    /// Get all other blocks dominated by `a`.
    pub fn dominated_by(&self, a: BlockId) -> Vec<BlockId> {
        (0..self.span.len())
            .map(BlockId)
            .filter(|&b| b != a && self.dominates(a, b))
            .collect()
    }

    /// Get the dominance tree children of a block.
    pub fn children(&self, a: BlockId) -> Vec<BlockId> {
        let found = self.children.get(a.0).map(|c| c.as_slice());
        found.unwrap_or(&[]).iter().copied().map(BlockId).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cfg::Cfg;

    fn linear_cfg() -> Cfg {
        let mut cfg = Cfg::new();
        let b1 = cfg.add_block();
        let b2 = cfg.add_block();
        cfg.add_edge(BlockId::ENTRY, b1);
        cfg.add_edge(b1, b2);
        cfg
    }

    #[test]
    fn test_linear_dominance() {
        let cfg = linear_cfg();
        let dom = DominanceTree::compute(&cfg);
        assert!(dom.dominates(BlockId::ENTRY, BlockId(1)));
        assert!(dom.dominates(BlockId::ENTRY, BlockId(2)));
        assert!(dom.dominates(BlockId(1), BlockId(2)));
        assert!(!dom.dominates(BlockId(2), BlockId(1)));
    }

    #[test]
    fn test_idom() {
        let cfg = linear_cfg();
        let dom = DominanceTree::compute(&cfg);
        assert_eq!(dom.idom(BlockId(1)), Some(BlockId::ENTRY));
        assert_eq!(dom.idom(BlockId(2)), Some(BlockId(1)));
    }

    #[test]
    fn test_entry_has_no_idom() {
        let cfg = Cfg::new();
        let dom = DominanceTree::compute(&cfg);
        assert_eq!(dom.idom(BlockId::ENTRY), None);
    }

    #[test]
    fn test_dominated_by() {
        let cfg = linear_cfg();
        let dom = DominanceTree::compute(&cfg);
        let dominated = dom.dominated_by(BlockId::ENTRY);
        assert!(dominated.contains(&BlockId(1)));
        assert!(dominated.contains(&BlockId(2)));
    }

    #[test]
    fn test_diamond_cfg() {
        let mut cfg = Cfg::new();
        let left = cfg.add_block();
        let right = cfg.add_block();
        let merge = cfg.add_block();
        cfg.add_edge(BlockId::ENTRY, left);
        cfg.add_edge(BlockId::ENTRY, right);
        cfg.add_edge(left, merge);
        cfg.add_edge(right, merge);
        let dom = DominanceTree::compute(&cfg);
        assert!(dom.dominates(BlockId::ENTRY, merge));
    }
}
