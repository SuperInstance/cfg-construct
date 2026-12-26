use cfg_construct::*;

#[test]
fn dead_code_feeding_a_live_join_terminates() {
    let mut cfg = Cfg::new();
    let (join, d1, d2) = (cfg.add_block(), cfg.add_block(), cfg.add_block());
    cfg.add_edge(BlockId::ENTRY, join);
    cfg.add_edge(d1, join);
    let _ = d2;
    let dom = DominanceTree::compute(&cfg);
    assert_eq!(dom.idom(d1), None);
    assert_eq!(dom.idom(join), Some(BlockId::ENTRY));
    DominanceFrontier::compute(&cfg, &dom);
}

#[test]
fn edge_to_a_missing_block_changes_nothing() {
    let mut cfg = Cfg::new();
    cfg.add_edge(BlockId::ENTRY, BlockId(9));
    assert!(cfg.get(BlockId::ENTRY).unwrap().successors.is_empty());
    assert_eq!(cfg.reverse_postorder(), vec![BlockId::ENTRY]);
}

#[test]
fn long_chain_does_not_overflow_the_stack() {
    let mut cfg = Cfg::new();
    let mut last = BlockId::ENTRY;
    for _ in 0..200_000 {
        let next = cfg.add_block();
        cfg.add_edge(last, next);
        last = next;
    }
    assert_eq!(cfg.reverse_postorder().len(), 200_001);
    let dom = DominanceTree::compute(&cfg);
    assert!(dom.dominates(BlockId::ENTRY, last));
}
