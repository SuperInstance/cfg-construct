//! Control flow graph construction.

use crate::basic_block::{BasicBlock, BlockId, Instruction};

/// A control flow graph.
pub struct Cfg {
    blocks: Vec<BasicBlock>,
    entry: BlockId,
}

impl Cfg {
    /// Create a new CFG with an entry block.
    pub fn new() -> Self {
        Self {
            blocks: vec![BasicBlock::new(BlockId::ENTRY)],
            entry: BlockId::ENTRY,
        }
    }

    /// Add a new block and return its ID.
    pub fn add_block(&mut self) -> BlockId {
        let id = BlockId(self.blocks.len());
        self.blocks.push(BasicBlock::new(id));
        id
    }

    /// Add an edge from one block to another.
    ///
    /// Returns `false`, and changes nothing, if either block does not exist.
    pub fn add_edge(&mut self, from: BlockId, to: BlockId) -> bool {
        if from.0 >= self.blocks.len() || to.0 >= self.blocks.len() {
            return false;
        }
        self.blocks[from.0].add_successor(to);
        self.blocks[to.0].add_predecessor(from);
        true
    }

    /// Get a reference to a block.
    pub fn get(&self, id: BlockId) -> Option<&BasicBlock> {
        self.blocks.get(id.0)
    }

    /// Get a mutable reference to a block.
    pub fn get_mut(&mut self, id: BlockId) -> Option<&mut BasicBlock> {
        self.blocks.get_mut(id.0)
    }

    /// Number of blocks.
    pub fn len(&self) -> usize {
        self.blocks.len()
    }

    /// Returns true if empty (should never be, since entry always exists).
    pub fn is_empty(&self) -> bool {
        self.blocks.is_empty()
    }

    /// Returns the entry block ID.
    pub fn entry(&self) -> BlockId {
        self.entry
    }

    /// Iterate over all blocks.
    pub fn blocks(&self) -> impl Iterator<Item = &BasicBlock> {
        self.blocks.iter()
    }

    /// Reverse postorder of the blocks reachable from the entry.
    pub fn reverse_postorder(&self) -> Vec<BlockId> {
        let mut visited = vec![false; self.blocks.len()];
        let mut order = Vec::new();
        // An explicit stack, so a long chain cannot overflow the call stack.
        let mut stack = vec![(self.entry.0, 0)];
        visited[self.entry.0] = true;
        while let Some((id, next)) = stack.pop() {
            match self.blocks[id].successors.get(next) {
                Some(&s) => {
                    stack.push((id, next + 1));
                    if visited.get(s.0) == Some(&false) {
                        visited[s.0] = true;
                        stack.push((s.0, 0));
                    }
                }
                None => order.push(BlockId(id)),
            }
        }
        order.reverse();
        order
    }

    /// Predecessors of every block, taken from the successor lists, so that
    /// hand edits through `get_mut` cannot make the two disagree.
    pub(crate) fn predecessor_lists(&self) -> Vec<Vec<usize>> {
        let mut preds = vec![Vec::new(); self.blocks.len()];
        for (from, block) in self.blocks.iter().enumerate() {
            for s in &block.successors {
                if let Some(p) = preds.get_mut(s.0) {
                    p.push(from);
                }
            }
        }
        preds
    }

    /// Compute all exit blocks (blocks with no successors or returning).
    pub fn exit_blocks(&self) -> Vec<BlockId> {
        self.blocks
            .iter()
            .enumerate()
            .filter(|(_, b)| {
                b.successors.is_empty()
                    || matches!(b.instructions.last(), Some(Instruction::Return { .. }))
            })
            .map(|(i, _)| BlockId(i))
            .collect()
    }
}

impl Default for Cfg {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_cfg_creation() {
        let cfg = Cfg::new();
        assert_eq!(cfg.len(), 1);
        assert_eq!(cfg.entry(), BlockId::ENTRY);
    }

    #[test]
    fn test_add_block() {
        let mut cfg = Cfg::new();
        let b1 = cfg.add_block();
        assert_eq!(b1, BlockId(1));
        assert_eq!(cfg.len(), 2);
    }

    #[test]
    fn test_add_edge() {
        let mut cfg = Cfg::new();
        let b1 = cfg.add_block();
        cfg.add_edge(BlockId::ENTRY, b1);
        assert_eq!(cfg.get(BlockId::ENTRY).unwrap().successors.len(), 1);
        assert_eq!(cfg.get(b1).unwrap().predecessors.len(), 1);
    }

    #[test]
    fn test_reverse_postorder() {
        let mut cfg = Cfg::new();
        let b1 = cfg.add_block();
        let b2 = cfg.add_block();
        cfg.add_edge(BlockId::ENTRY, b1);
        cfg.add_edge(b1, b2);
        let rpo = cfg.reverse_postorder();
        assert_eq!(rpo[0], BlockId::ENTRY);
    }

    #[test]
    fn test_exit_blocks() {
        let mut cfg = Cfg::new();
        cfg.get_mut(BlockId::ENTRY)
            .unwrap()
            .push(Instruction::Return { value: None });
        let exits = cfg.exit_blocks();
        assert!(exits.contains(&BlockId::ENTRY));
    }
}
