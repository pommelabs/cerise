//! Control flow analysis of a function body: dominators, post-dominators
//! and natural loops, which turning LLVM's branches back into structured
//! `if`s and loops needs.

use std::collections::BTreeSet;

use crate::ir::{BlockId, Body};

pub struct Cfg {
    pub succs: Vec<Vec<BlockId>>,
    /// Immediate post-dominator of each block; `None` when it is the
    /// virtual exit after every return.
    pub ipdom: Vec<Option<BlockId>>,
    /// For each loop header, the blocks of its loop.
    pub loops: Vec<Option<BTreeSet<BlockId>>>,
}

impl Cfg {
    pub fn new(body: &Body) -> Cfg {
        let n = body.blocks.len();
        let mut succs = vec![Vec::new(); n];
        for (b, block) in body.blocks.iter().enumerate() {
            if let Some(&last) = block.insts.last() {
                succs[b] = body.insts[last].inst.successors();
            }
        }
        let mut preds = vec![Vec::new(); n];
        for (b, s) in succs.iter().enumerate() {
            for &t in s {
                if !preds[t].contains(&b) {
                    preds[t].push(b);
                }
            }
        }
        let idom = dominators(n, 0, &succs, &preds);
        // Post-dominators: dominators of the reversed graph from a virtual
        // exit node `n` that every block without successors leads to.
        let mut rsuccs = vec![Vec::new(); n + 1];
        let mut rpreds = vec![Vec::new(); n + 1];
        for b in 0..n {
            if succs[b].is_empty() {
                rsuccs[n].push(b);
                rpreds[b].push(n);
            }
            for &t in &succs[b] {
                rsuccs[t].push(b);
                rpreds[b].push(t);
            }
        }
        let pdom = dominators(n + 1, n, &rsuccs, &rpreds);
        let ipdom = (0..n).map(|b| pdom[b].filter(|&p| p != n)).collect();
        let mut loops: Vec<Option<BTreeSet<BlockId>>> = vec![None; n];
        for (u, succ) in succs.iter().enumerate() {
            for &h in succ {
                if dominates(&idom, h, u) {
                    let set = loops[h].get_or_insert_with(|| BTreeSet::from([h]));
                    let mut stack = vec![u];
                    while let Some(x) = stack.pop() {
                        if set.insert(x) {
                            stack.extend(preds[x].iter().copied());
                        }
                    }
                }
            }
        }
        Cfg {
            succs,
            ipdom,
            loops,
        }
    }
}

/// Whether `a` dominates `b`.
pub fn dominates(idom: &[Option<BlockId>], a: BlockId, mut b: BlockId) -> bool {
    loop {
        if a == b {
            return true;
        }
        match idom.get(b).copied().flatten() {
            Some(p) if p != b => b = p,
            _ => return false,
        }
    }
}

/// Immediate dominators by Cooper, Harvey and Kennedy's iterative
/// algorithm ("A Simple, Fast Dominance Algorithm", 2001).
fn dominators(
    n: usize,
    entry: usize,
    succs: &[Vec<usize>],
    preds: &[Vec<usize>],
) -> Vec<Option<usize>> {
    // Reverse postorder.
    let mut order = Vec::new();
    let mut seen = vec![false; n];
    let mut stack = vec![(entry, 0usize)];
    seen[entry] = true;
    while let Some((b, i)) = stack.pop() {
        if let Some(&t) = succs[b].get(i) {
            stack.push((b, i + 1));
            if !seen[t] {
                seen[t] = true;
                stack.push((t, 0));
            }
        } else {
            order.push(b);
        }
    }
    order.reverse();
    let mut rank = vec![usize::MAX; n];
    for (i, &b) in order.iter().enumerate() {
        rank[b] = i;
    }
    let mut idom: Vec<Option<usize>> = vec![None; n];
    idom[entry] = Some(entry);
    let mut changed = true;
    while changed {
        changed = false;
        for &b in order.iter().skip(1) {
            let mut new: Option<usize> = None;
            for &p in &preds[b] {
                if idom[p].is_none() {
                    continue;
                }
                new = Some(match new {
                    None => p,
                    Some(mut x) => {
                        let mut y = p;
                        while x != y {
                            while rank[x] > rank[y] {
                                x = idom[x].unwrap();
                            }
                            while rank[y] > rank[x] {
                                y = idom[y].unwrap();
                            }
                        }
                        x
                    }
                });
            }
            if new != idom[b] {
                idom[b] = new;
                changed = true;
            }
        }
    }
    idom
}
