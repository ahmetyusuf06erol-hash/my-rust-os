const NUMA_NODES: usize = 4;
const LOCAL_DISTANCE: usize = 10;
const REMOTE_DISTANCE: usize = 20;

static NUMA_DISTANCE_MATRIX: [[usize; NUMA_NODES]; NUMA_NODES] = [
    [LOCAL_DISTANCE, REMOTE_DISTANCE, REMOTE_DISTANCE, REMOTE_DISTANCE],
    [REMOTE_DISTANCE, LOCAL_DISTANCE, REMOTE_DISTANCE, REMOTE_DISTANCE],
    [REMOTE_DISTANCE, REMOTE_DISTANCE, LOCAL_DISTANCE, REMOTE_DISTANCE],
    [REMOTE_DISTANCE, REMOTE_DISTANCE, REMOTE_DISTANCE, LOCAL_DISTANCE],
];

/// Returns the distance between two NUMA nodes.
///
/// # Arguments
///
/// * `a` - The index of the first NUMA node.
/// * `b` - The index of the second NUMA node.
///
/// # Returns
///
/// * The distance between the two nodes.
fn distance(a: usize, b: usize) -> usize {
    NUMA_DISTANCE_MATRIX[a][b]
}

/// Checks if the given node index is valid.
///
/// # Arguments
///
/// * `node` - The index of the NUMA node.
///
/// # Returns
///
/// * `true` if the node index is valid, `false` otherwise.
fn is_valid_node(node: usize) -> bool {
    node < NUMA_NODES
}

/// Returns the distance between a node and its local node.
///
/// # Arguments
///
/// * `node` - The index of the NUMA node.
///
/// # Returns
///
/// * The distance between the node and its local node.
fn local_distance(node: usize) -> usize {
    if is_valid_node(node) {
        LOCAL_DISTANCE
    } else {
        usize::MAX
    }
}

fn main() {
    // Example usage
    let node_a = 0;
    let node_b = 2;
    // println!("Distance between node {} and node {}: {}", node_a, node_b, distance(node_a, node_b));
}
