/// NUMA Allocation Policies
#[derive(Debug, PartialEq)]
enum NUMAAllocationPolicy {
    /// Allocate on the local NUMA node
    Local,
    /// Interleave allocations across NUMA nodes
    Interleave,
    /// Prefer a specific NUMA node
    Preferred(u8),
}

/// Selects a NUMA allocation policy based on the CPU node and a step value
///
/// # Arguments
///
/// * `cpu_node` - The CPU node to select a policy for
/// * `step` - The step value for the Preferred policy
///
/// # Returns
///
/// * `NUMAAllocationPolicy` - The selected policy
fn select_node(cpu_node: u8, step: u8) -> NUMAAllocationPolicy {
    if cpu_node % 2 == 0 {
        NUMAAllocationPolicy::Local
    } else if cpu_node % 3 == 0 {
        NUMAAllocationPolicy::Interleave
    } else {
        NUMAAllocationPolicy::Preferred(cpu_node % step)
    }
}

/// Returns the preferred NUMA node for a given CPU node and step value
///
/// # Arguments
///
/// * `cpu_node` - The CPU node to get the preferred NUMA node for
/// * `step` - The step value for the Preferred policy
///
/// # Returns
///
/// * `u8` - The preferred NUMA node
fn get_preferred_node(cpu_node: u8, step: u8) -> u8 {
    cpu_node % step
}

/// Checks if a given NUMA allocation policy is preferred
///
/// # Arguments
///
/// * `policy` - The NUMA allocation policy to check
///
/// # Returns
///
/// * `bool` - True if the policy is preferred, false otherwise
fn is_preferred_policy(policy: NUMAAllocationPolicy) -> bool {
    matches!(policy, NUMAAllocationPolicy::Preferred(_))
}
