use crate::action::Action;
use crate::status::Status;

/// Index of a node inside a `NodeArena`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

/// One state reached during search.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    pub status: Status,
    pub parent: Option<NodeId>,
    /// The action that led here; `None` at the root.
    pub action: Option<Action>,
    pub depth: usize,
    /// Cost so far.
    pub g: f32,
    /// The survival interrupt as of this node (state passed along, not stored in the dwarf).
    pub interrupted: bool,
}

/// Owns every node of one search. Parents are indices, so there are no lifetimes.
#[derive(Debug, Default)]
pub struct NodeArena {
    nodes: Vec<Node>,
}

impl NodeArena {
    pub fn new() -> Self {
        Self { nodes: Vec::new() }
    }

    pub fn push(&mut self, node: Node) -> NodeId {
        let id = NodeId(self.nodes.len() as u32);
        self.nodes.push(node);
        id
    }

    pub fn len(&self) -> usize {
        self.nodes.len()
    }

    pub fn is_empty(&self) -> bool {
        self.nodes.is_empty()
    }

    /// The actions from the root to this node, in order.
    pub fn path_to(&self, id: NodeId) -> Vec<Action> {
        let mut actions = Vec::new();
        let mut current = Some(id);
        while let Some(i) = current {
            let node = &self[i];
            if let Some(a) = node.action {
                actions.push(a);
            }
            current = node.parent;
        }
        actions.reverse();
        actions
    }
}

impl std::ops::Index<NodeId> for NodeArena {
    type Output = Node;
    fn index(&self, id: NodeId) -> &Node {
        &self.nodes[id.0 as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn node(parent: Option<NodeId>, action: Option<Action>, depth: usize) -> Node {
        Node {
            status: Status::default(),
            parent,
            action,
            depth,
            g: 0.0,
            interrupted: false,
        }
    }

    #[test]
    fn push_returns_sequential_ids_and_index_reads_them_back() {
        let mut arena = NodeArena::new();
        assert!(arena.is_empty());
        let a = arena.push(node(None, None, 0));
        let b = arena.push(node(Some(a), Some(Action::Rest), 1));
        assert_ne!(a, b);
        assert_eq!(arena.len(), 2);
        assert_eq!(arena[a].depth, 0);
        assert_eq!(arena[b].action, Some(Action::Rest));
        assert_eq!(arena[b].parent, Some(a));
    }

    #[test]
    fn path_to_the_root_is_empty() {
        let mut arena = NodeArena::new();
        let root = arena.push(node(None, None, 0));
        assert!(arena.path_to(root).is_empty());
    }

    #[test]
    fn path_to_lists_actions_root_first() {
        let mut arena = NodeArena::new();
        let root = arena.push(node(None, None, 0));
        let a = arena.push(node(Some(root), Some(Action::Forage), 1));
        let b = arena.push(node(Some(a), Some(Action::Trade), 2));
        let side = arena.push(node(Some(a), Some(Action::Rest), 2));
        assert_eq!(arena.path_to(b), [Action::Forage, Action::Trade]);
        assert_eq!(arena.path_to(side), [Action::Forage, Action::Rest]);
        assert_eq!(arena.path_to(a), [Action::Forage]);
    }
}
