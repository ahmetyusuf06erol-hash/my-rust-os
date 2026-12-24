fn is_ssh2_banner(buf: &[u8]) -> bool {
    buf.starts_with(b"SSH-2.0-")
}
