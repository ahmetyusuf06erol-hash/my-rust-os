const ICMPV6_RS: u8 = 133;
const ICMPV6_RA: u8 = 134;
const ICMPV6_NS: u8 = 135;
const ICMPV6_NA: u8 = 136;

fn is_ndp_type(t: u8) -> bool {
    matches!(t, ICMPV6_RS | ICMPV6_RA | ICMPV6_NS | ICMPV6_NA)
}
