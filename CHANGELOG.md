# Changelog

## 0.2.0

- Frontiers now include a loop header in its own frontier (strict dominance).
- Unreachable blocks have no dominator and can no longer make the frontier computation loop forever.
- One loop per header; `NaturalLoop::back_edge` is now `back_edges`. Nesting depth counts the loops containing a block.
- `add_edge` returns `bool` and rejects missing blocks. Traversal no longer recurses.
