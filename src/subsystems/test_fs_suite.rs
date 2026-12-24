/// Checks if the given cluster is the End of Chain (EOC) marker.
///
/// # Arguments
///
/// * `cluster` - The cluster number to check.
///
/// # Returns
///
/// * `true` if the cluster is the EOC marker, `false` otherwise.
pub fn is_eoc(cluster: u32) -> bool {
    cluster == 0x0FFFFFFF
}

/// Checks if the given cluster is a bad cluster.
///
/// # Arguments
///
/// * `cluster` - The cluster number to check.
///
/// # Returns
///
/// * `true` if the cluster is a bad cluster, `false` otherwise.
pub fn is_bad_cluster(cluster: u32) -> bool {
    cluster >= 0x00000002 && cluster <= 0x000000FF
}

/// Checks if the given cluster is a free cluster.
///
/// # Arguments
///
/// * `cluster` - The cluster number to check.
///
/// # Returns
///
/// * `true` if the cluster is free, `false` otherwise.
pub fn is_free_cluster(cluster: u32) -> bool {
    cluster == 0x00000000
}
