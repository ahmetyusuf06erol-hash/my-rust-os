enum SvgCmd {
    MoveTo,
    LineTo,
    HorizontalLineTo,
    VerticalLineTo,
    CurveTo,
    SmoothCurveTo,
    QuadraticBezierTo,
    SmoothQuadraticBezierTo,
    ClosePath,
}

fn classify_cmd(byte: u8) -> Option<SvgCmd> {
    match byte {
        b'M' => Some(SvgCmd::MoveTo),
        b'L' => Some(SvgCmd::LineTo),
        b'H' => Some(SvgCmd::HorizontalLineTo),
        b'V' => Some(SvgCmd::VerticalLineTo),
        b'C' => Some(SvgCmd::CurveTo),
        b'S' => Some(SvgCmd::SmoothCurveTo),
        b'Q' => Some(SvgCmd::QuadraticBezierTo),
        b'T' => Some(SvgCmd::SmoothQuadraticBezierTo),
        b'Z' | b'z' => Some(SvgCmd::ClosePath),
        _ => None,
    }
}
