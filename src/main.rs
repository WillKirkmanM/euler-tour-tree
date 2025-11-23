use rand::{rng, Rng};
use std::collections::HashMap;

// We use type aliases to make the code readable. 
// "None" is represented by usize::MAX in this arena approach.
type NodeIdx = usize;
const NULL: NodeIdx = usize::MAX;

#[derive(Debug, Clone)]
struct TreapNode {
    l: NodeIdx,
    r: NodeIdx,
    p: NodeIdx,     // Parent pointer is crucial for finding the root
    priority: u64,  // Random priority for balancing
    size: usize,    // Subtree size (needed for implicit indexing)
}

struct EulerTourForest {
    arena: Vec<TreapNode>,
    // Maps a directed edge (u, v) to the specific node index in the Treap.
    // In ETT, an edge (u, v) is distinct from (v, u).
    edge_map: HashMap<(usize, usize), NodeIdx>, 
    rng: rand::rngs::ThreadRng,
}

impl EulerTourForest {
    fn new() -> Self {
        EulerTourForest {
            arena: Vec::new(),
            edge_map: HashMap::new(),
            rng: rng(),
        }
    }
 
    // --- low level Treap / Arena helpers ---
 
    fn new_node(&mut self) -> NodeIdx {
        let idx = self.arena.len();
        self.arena.push(TreapNode {
            l: NULL,
            r: NULL,
            p: NULL,
            priority: self.rng.random::<u64>(),
            size: 1,
        });
        idx
    }
 
    fn update(&mut self, idx: NodeIdx) {
        if idx == NULL { return; }

        let l_idx = self.arena[idx].l;
        let r_idx = self.arena[idx].r;

        let left_size = if l_idx != NULL { self.arena[l_idx].size } else { 0 };
        let right_size = if r_idx != NULL { self.arena[r_idx].size } else { 0 };
        self.arena[idx].size = 1 + left_size + right_size;
        
        // Update parent pointers of children
        if l_idx != NULL { self.arena[l_idx].p = idx; }
        if r_idx != NULL { self.arena[r_idx].p = idx; }
    }

    // Split the tree rooted at `root` into two trees: 
    // `left` (containing the first `k` nodes) and `right` (the rest).
    fn split(&mut self, root: NodeIdx, k: usize) -> (NodeIdx, NodeIdx) {
        if root == NULL {
            return (NULL, NULL);
        }
        
        let left_child = self.arena[root].l;
        let l_size = if left_child != NULL { self.arena[left_child].size } else { 0 };

        if l_size >= k {
            let (ll, rr) = self.split(left_child, k);
            self.arena[root].l = rr;
            self.update(root);
            
            // Clear parent of the detached part
            if ll != NULL { self.arena[ll].p = NULL; } 
            self.arena[root].p = NULL; // root becomes new head of right split
            
            (ll, root)
        } else {
            let (ll, rr) = self.split(self.arena[root].r, k - l_size - 1);
            self.arena[root].r = ll;
            self.update(root);
            
            if rr != NULL { self.arena[rr].p = NULL; }
            self.arena[root].p = NULL; 
            
            (root, rr)
        }
    }

    // Merge two treaps `l` and `r` into one.
    fn merge(&mut self, l: NodeIdx, r: NodeIdx) -> NodeIdx {
        if l == NULL { return r; }
        if r == NULL { return l; }

        if self.arena[l].priority > self.arena[r].priority {
            let new_r = self.merge(self.arena[l].r, r);
            self.arena[l].r = new_r;
            self.update(l);
            // ensure returned root has no parent
            self.arena[l].p = NULL;
            l
        } else {
            let new_l = self.merge(l, self.arena[r].l);
            self.arena[r].l = new_l;
            self.update(r);
            // ensure returned root has no parent
            self.arena[r].p = NULL;
            r
        }
    }

    // Find the index of a node within its current Treap (sequence rank).
    // Returns (Root of the treap, rank/index of the node)
    fn get_root_and_rank(&self, u: NodeIdx) -> (NodeIdx, usize) {
        let mut rank = if self.arena[u].l != NULL { self.arena[self.arena[u].l].size } else { 0 };
        let mut curr = u;
        while self.arena[curr].p != NULL {
            let parent = self.arena[curr].p;
            // If we are the right child, add parent + left sibling size
            if self.arena[parent].r == curr {
                let p_left = self.arena[parent].l;
                let p_left_sz = if p_left != NULL { self.arena[p_left].size } else { 0 };
                rank += 1 + p_left_sz;
            }
            curr = parent;
        }
        (curr, rank)
    }

    fn get_root(&self, u: NodeIdx) -> NodeIdx {
        let (root, _) = self.get_root_and_rank(u);
        root
    }

    // --- High Level ETT Operations ---

    // Check if two graph vertices are in the same component
    // Logic: Do they belong to the same Treap?
    pub fn is_connected(&self, u_rep: NodeIdx, v_rep: NodeIdx) -> bool {
        if u_rep == v_rep { return true; }

        // Two vertices are connected if they are in the same Euler Tour Treap.
        let root_u = self.get_root(u_rep);
        let root_v = self.get_root(v_rep);
        root_u == root_v
    }
    
    // The "Reroot" operation: Make `u` the start of the Euler Tour.
    // This is a cyclic shift of the sequence.
    // If tour is [A, B, u, C, D], result is [u, C, D, A, B]
    fn make_root(&mut self, node_idx: NodeIdx) {
        let (root, rank) = self.get_root_and_rank(node_idx);
        let (left_part, right_part) = self.split(root, rank);
        let new_root = self.merge(right_part, left_part);
        if new_root != NULL { self.arena[new_root].p = NULL; }
    }

    // Connect graph vertices u and v.
    // Precondition: u and v are in different trees.
    // We need representatives for u and v. Let's assume `u_rep` and `v_rep` are known node indices.
    // In a full system, you look these up in `self.vertex_reps`.
    pub fn link(&mut self, u_rep: NodeIdx, v_rep: NodeIdx, u_val: usize, v_val: usize) {
        // 1. Reroot the tour of U at u
        self.make_root(u_rep);
        // 2. Reroot the tour of V at v
        self.make_root(v_rep);
 
        // 3. Create new nodes for the edges (u, v) and (v, u)
        let uv_node = self.new_node(); // effectively edge u->v
        let vu_node = self.new_node(); // effectively edge v->u
 
        self.edge_map.insert((u_val, v_val), uv_node);
        self.edge_map.insert((v_val, u_val), vu_node);
 
        // 4. Concatenate: Tour(U) + (u,v) + Tour(V) + (v,u)
        // Current u_root is Tour(U). Current v_root is Tour(V).
        let root_u = self.get_root(u_rep);
        let root_v = self.get_root(v_rep);
        let t1 = self.merge(root_u, uv_node);
        let t2 = self.merge(t1, root_v);
        let new_root = self.merge(t2, vu_node);
        if new_root != NULL { self.arena[new_root].p = NULL; }
    }
 
    // Cut the edge between u and v.
    pub fn cut(&mut self, u_val: usize, v_val: usize) {
        // 1. Find the Treap nodes corresponding to (u, v) and (v, u)
        let uv_idx = *self.edge_map.get(&(u_val, v_val)).expect("Edge does not exist");
        let vu_idx = *self.edge_map.get(&(v_val, u_val)).expect("Edge does not exist");

        // 2. We need to remove these two nodes from the sequence.
        // Because the sequence is circular (semantically) but linear (in Treap),
        // removing nodes splits the treap into up to 3 pieces.
        
        // Move (u,v) to the end of the sequence by rerooting at it implies shifting.
        // Standard trick: Split the treap so (u,v) is effectively the split point.
        
        self.make_root(uv_idx); 
        // Now sequence starts with (uv_idx). 
        // Tour looks like: [(u,v), ... nodes in V ..., (v,u), ... nodes in U ...]
        
        let root = self.get_root(uv_idx);
        
        // Remove (u,v) (which is now at rank 0)
        let (_, _rest) = self.split(root, 1);
        
        // Now we need to find (v,u) in `rest` and remove it.
        let (root_rest, rank_vu) = self.get_root_and_rank(vu_idx);
        
        // Split around (v, u)
        let (_part1, temp) = self.split(root_rest, rank_vu);
        let (_, _part2) = self.split(temp, 1); // Remove vu_idx
        
        // part1 contains the tour of V. part2 contains the tour of U.
        // They are now separated.
        
        // Clean up maps
        self.edge_map.remove(&(u_val, v_val));
        self.edge_map.remove(&(v_val, u_val));
    }
}

fn main() {
    let mut ett = EulerTourForest::new();
    
    // Create initial representatives for vertices 1 and 2 (as singletons)
    let u = ett.new_node();
    let v = ett.new_node();
    let w = ett.new_node();

    println!("Linking 1 and 2");
    ett.link(u, v, 1, 2);
    
    // Check roots to verify connectivity
    let root1 = ett.get_root(u);
    let root2 = ett.get_root(v);
    let root3 = ett.get_root(w);
    
    println!("1 and 2 connected? {}", root1 == root2);
    println!("1 and 3 connected? {}", root1 == root3);

    println!("Cutting 1 and 2");
    ett.cut(1, 2);
    println!("1 and 2 connected? {}", ett.is_connected(u, v));
    println!("1 and 3 connected? {}", ett.is_connected(u, w));
    println!("1 and 2 connected? {}", ett.is_connected(u, v));
}
