pub mod planning;
pub mod postgres;
pub mod sqlite;
pub mod types;

pub use types::*;

use async_trait::async_trait;

#[async_trait]
pub trait GraphStore: Send + Sync {
    async fn init(&self) -> anyhow::Result<()>;

    async fn set_meta(&self, key: &str, value: &str) -> anyhow::Result<()>;
    async fn get_meta(&self, key: &str) -> anyhow::Result<Option<String>>;

    async fn upsert_file(&self, node: FileNode) -> anyhow::Result<()>;
    async fn get_file_cache_key(&self, file_path: &str) -> anyhow::Result<Option<String>>;

    async fn replace_symbols(
        &self,
        file_path: &str,
        symbols: Vec<SymbolNode>,
    ) -> anyhow::Result<()>;
    async fn replace_edges(&self, src_file_path: &str, edges: Vec<Edge>) -> anyhow::Result<()>;

    async fn query_symbols_by_name(
        &self,
        name: &str,
        limit: usize,
    ) -> anyhow::Result<Vec<SymbolNode>>;
    async fn get_file_symbols(&self, file_path: &str) -> anyhow::Result<Vec<SymbolNode>>;

    async fn neighbors(
        &self,
        node: &NodeRef,
        limit: usize,
    ) -> anyhow::Result<Vec<(EdgeKind, NodeRef)>>;

    /// Deterministic bounded BFS expansion for impact analysis.
    ///
    /// Backends may override for performance, but the default implementation is stable and
    /// backend-agnostic.
    async fn impact_expand(
        &self,
        seeds: Vec<NodeRef>,
        max_depth: usize,
        max_nodes: usize,
        neighbor_limit: usize,
    ) -> anyhow::Result<Vec<ImpactNode>> {
        use std::collections::{HashMap, VecDeque};

        let max_depth = max_depth.clamp(0, 6);
        let max_nodes = max_nodes.clamp(1, 5000);
        let neighbor_limit = neighbor_limit.clamp(1, 2000);

        let mut out: Vec<ImpactNode> = Vec::new();
        let mut seen: std::collections::BTreeSet<NodeRef> = std::collections::BTreeSet::new();
        let mut parent: HashMap<NodeRef, (NodeRef, EdgeKind)> = HashMap::new();
        let mut q: VecDeque<(NodeRef, usize)> = VecDeque::new();

        let mut seeds = seeds;
        seeds.sort();
        seeds.dedup();

        for s in seeds {
            if seen.insert(s.clone()) {
                q.push_back((s.clone(), 0));
                out.push(ImpactNode {
                    node: s,
                    depth: 0,
                    reason_path: Vec::new(),
                });
            }
        }

        while let Some((cur, depth)) = q.pop_front() {
            if out.len() >= max_nodes {
                break;
            }
            if depth >= max_depth {
                continue;
            }
            let mut neigh = self.neighbors(&cur, neighbor_limit).await?;
            neigh.sort_by(|a, b| (a.0.as_str(), &a.1).cmp(&(b.0.as_str(), &b.1)));

            for (k, next) in neigh {
                if seen.insert(next.clone()) {
                    parent.insert(next.clone(), (cur.clone(), k));
                    q.push_back((next.clone(), depth + 1));
                    out.push(ImpactNode {
                        node: next,
                        depth: depth + 1,
                        reason_path: Vec::new(),
                    });
                    if out.len() >= max_nodes {
                        break;
                    }
                }
            }
        }

        // Fill reason paths
        for n in out.iter_mut() {
            let mut path: Vec<(EdgeKind, NodeRef)> = Vec::new();
            let mut cur = n.node.clone();
            while let Some((p, kind)) = parent.get(&cur).cloned() {
                path.push((kind, cur.clone()));
                cur = p;
            }
            path.reverse();
            n.reason_path = path;
        }

        Ok(out)
    }
}
