use core::num::NonZeroU8;

#[derive(Debug, Clone, Copy)]
enum Tool {
    Brush,
    Eraser,
    Line,
    Rect,
    Fill,
}

#[derive(Debug, Clone, Copy)]
struct BrushState {
    size: NonZeroU8,
    color: u32,
}

impl BrushState {
    /// Creates a new `BrushState` with the given size and color.
    fn new(size: u8, color: u32) -> Self {
        BrushState {
            size: NonZeroU8::new(size).unwrap(),
            color,
        }
    }
}

#[derive(Debug, Clone, Copy)]
struct PaintTool {
    tool: Tool,
    brush_state: BrushState,
}

impl PaintTool {
    /// Creates a new `PaintTool` with the given tool and brush state.
    fn new(tool: Tool, brush_state: BrushState) -> Self {
        PaintTool { tool, brush_state }
    }

    /// Sets the tool for this `PaintTool`.
    fn set_tool(&mut self, tool: Tool) {
        self.tool = tool;
    }

    /// Sets the brush size for this `PaintTool`.
    fn set_brush_size(&mut self, size: u8) {
        self.brush_state.size = NonZeroU8::new(size).unwrap();
    }

    /// Sets the color for this `PaintTool`.
    fn set_color(&mut self, color: u32) {
        self.brush_state.color = color;
    }

    /// Helper method to check if the brush size is valid.
    fn is_brush_size_valid(&self) -> bool {
        self.brush_state.size.get() > 0
    }

    /// Helper method to get the brush size as a u8.
    fn brush_size(&self) -> u8 {
        self.brush_state.size.get()
    }
}
