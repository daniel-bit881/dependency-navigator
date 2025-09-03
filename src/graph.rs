use petgraph::graph::Graph;
use petgraph::visit::IntoNodes;

struct DependencyGraph {
    graph: Graph<String, ()>,
}

impl DependencyGraph {
    pub fn new() -> Self {
        DependencyGraph {
            graph: Graph::new(),
        }
    }
    // TODO: Implement graph logic
}