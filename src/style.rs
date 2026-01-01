use egui::{self, Color32, FontId, Shadow, Stroke, TextStyle, Vec2, vec2};

/// This is the style of the Basic Block graph node.
///
/// a.k.a. how it actually appears when rendered.
#[derive(Clone)]
pub struct NodeStyle {
    pub size: Vec2,
    /// The n,w,e,s padding inside the node.
    pub padding: Vec2,
    /// The padding for the button
    pub button_padding: Vec2,
    /// The rounding for the basic block
    pub rounding: u8,
    /// the header
    pub label_font: FontId,
    pub unconditional_edge_stroke: Stroke,
    pub basic_block_style: BasicBlockStyle,
    pub header_block_style: Option<HeaderBlockStyle>,
}

#[derive(Clone)]
pub struct BasicBlockStyle {
    /// The background color applied to the basic block
    pub bg_color: Color32,
    /// The color and size of the border
    pub stroke: Stroke,
    /// The color and thickness of the border when the basic block is selected
    pub selected_stroke: Stroke,
    /// An optional shadow
    pub shadow: Option<Shadow>,
}

impl BasicBlockStyle {
    /// Creates a new instance for the style of the basic block
    pub fn new(
        bg_color: Color32,
        stroke: Stroke,
        selected_stroke: Stroke,
        shadow: Option<Shadow>,
    ) -> Self {
        Self {
            bg_color,
            stroke,
            selected_stroke,
            shadow,
        }
    }
}

/// The style for the header.
#[derive(Clone)]
pub struct HeaderBlockStyle {
    /// The background color applied to the header
    pub bg_color: Color32,
    /// The color and thickness of the border
    pub height: f32,
    /// label font for the header
    pub label_font: FontId,
}

/// The style for the different edges. As for IDA, BinaryNinja and Ghidra, we would like to adopt
/// only three different styles. One for the unconditional jump, one for the case of taken, and others
/// for the case of not-taken. For switch cases, decompilers use unconditional jumps.
pub struct EdgesStyle {
    /// The style (color and thickness) for the unconditional edge
    pub unconditional_edge: Stroke,
    /// The style (color and thickness) for the taken edge
    pub taken_edge: Stroke,
    /// The style (color and thickness) for the not taken edge
    pub not_taken_edge: Stroke,
}

impl NodeStyle {
    pub fn from_style(style: &egui::Style) -> Self {
        let mono = style
            .text_styles
            .get(&TextStyle::Monospace)
            .cloned()
            .unwrap_or(FontId::monospace(12.0));

        let visuals = &style.visuals;
        let non_interactive = &visuals.widgets.noninteractive;
        let inactive = &visuals.widgets.inactive;
        let spacing = &style.spacing;

        Self {
            size: vec2(260.0, 120.0),
            padding: Vec2::new(10.0, 10.0),
            button_padding: spacing.button_padding,
            rounding: non_interactive.corner_radius.nw,
            label_font: mono.clone(),
            unconditional_edge_stroke: non_interactive.fg_stroke,
            basic_block_style: BasicBlockStyle {
                bg_color: visuals.code_bg_color,
                stroke: non_interactive.bg_stroke,
                selected_stroke: style.visuals.selection.stroke,
                shadow: None,
            },
            header_block_style: Some(HeaderBlockStyle {
                bg_color: inactive.bg_fill,
                height: spacing.interact_size.y,
                label_font: mono.clone(),
            }),
        }
    }
}

impl Default for NodeStyle {
    fn default() -> Self {
        Self::from_style(&egui::Style::default())
    }
}
