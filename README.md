# cfg-construct

Control flow graph construction from basic blocks with dominance analysis for compiler infrastructure.

## Features

- **Basic blocks** — Instructions, predecessors, successors
- **CFG construction** — Block creation, edge insertion, reverse postorder
- **Dominance analysis** — Iterative dominance computation with immediate dominators
- **Dominance frontier** — Frontier computation for SSA construction
- **Natural loop detection** — One loop per header, with its back edges, body and nesting depth
- **Zero dependencies** — Pure `std` implementation

Blocks that cannot be reached from the entry take no part in dominance,
frontiers or loops. Cycles with two entry points are not natural loops.

```rust
use cfg_construct::{BlockId, Cfg, DominanceTree, LoopInfo};

let mut cfg = Cfg::new();
let header = cfg.add_block();
let body = cfg.add_block();
cfg.add_edge(BlockId::ENTRY, header);
cfg.add_edge(header, body);
cfg.add_edge(body, header);

assert!(DominanceTree::compute(&cfg).dominates(header, body));
assert_eq!(LoopInfo::detect(&cfg).loops[0].header, header);
```

## License

MIT
