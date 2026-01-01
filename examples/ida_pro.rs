use egui_cfg::{BlockLike, EdgeKind, LayoutConfig, style::NodeStyle, view::CfgView};

use eframe::egui::{self, Rect, pos2, vec2};
use eframe::emath::{Vec2};
use eframe::epaint::text::LayoutJob;
use eframe::{self};
use egui::{Color32, FontId, Stroke, TextFormat};
use egui_cfg::style::BasicBlockStyle;
use petgraph::stable_graph::StableGraph;

#[derive(Clone, Debug, Hash)]
struct BasicBlock {
    addr: u64,
    title: String,
    code: Vec<AstNode>,
}

impl BlockLike for BasicBlock {
    fn title(&self) -> &String {
        &self.title
    }

    fn body_layouts(&self) -> LayoutJob {
        HighLighter::from_ast_node(self.code.as_slice())
    }
}

#[derive(Clone, Debug, PartialEq, Hash)]
pub enum AstNode {
    Opcode(String),
    Register(String),
    Value(String),
    Newline,
}

pub struct HighLighter {}

impl HighLighter {
    pub fn from_ast_node(code: &[AstNode]) -> LayoutJob {
        let mut job = LayoutJob::default();

        for node in code {
            match node {
                AstNode::Opcode(opcode) => {
                    Self::highlight_opcode(opcode, &mut job);
                }
                AstNode::Register(register) => {
                    Self::highlight_register(register, &mut job);
                }
                AstNode::Value(value) => {
                    Self::highlight_value(value, &mut job);
                }
                AstNode::Newline => {
                    job.append("\n", 0.0f32, TextFormat::default());
                }
            }

            if *node != AstNode::Newline {
                job.append(" ", 0.0f32, TextFormat::default());
            }
        }

        job
    }

    fn highlight_opcode(opcode: &String, layout_job: &mut LayoutJob) {
        layout_job.append(
            format!("{}", opcode).as_str(),
            0.0,
            TextFormat::simple(FontId::monospace(12.0), Color32::from_rgb(0, 0, 0)),
        )
    }
    fn highlight_register(register: &String, layout_job: &mut LayoutJob) {
        layout_job.append(
            format!("{}", register).as_str(),
            0.0,
            TextFormat::simple(FontId::monospace(12.0), Color32::from_rgb(0, 0, 255)),
        )
    }
    fn highlight_value(value: &String, layout_job: &mut LayoutJob) {
        layout_job.append(
            format!("{}", value).as_str(),
            0.0,
            TextFormat::simple(FontId::monospace(12.0), Color32::from_rgb(0, 128, 0)),
        )
    }
}

fn build_dummy_cfg() -> StableGraph<BasicBlock, EdgeKind> {
    let mut g = StableGraph::new();

    let entry = g.add_node(BasicBlock {
        addr: 0x1000,
        title: "bb_0".into(),
        code: vec![
            AstNode::Opcode("push".into()),
            AstNode::Register("rbp".into()),
            AstNode::Newline,
            AstNode::Opcode("mov".into()),
            AstNode::Register("rbp,".into()),
            AstNode::Register("rsp".into()),
            AstNode::Newline,
            AstNode::Opcode("jmp".into()),
            AstNode::Value("0x05".into()),
        ],
    });

    let cond = g.add_node(BasicBlock {
        addr: 0x1005,
        title: "bb_1".into(),
        code: vec![
            AstNode::Opcode("cmp".into()),
            AstNode::Register("rdi,".into()),
            AstNode::Value("0".into()),
            AstNode::Newline,
            AstNode::Opcode("jl".into()),
            AstNode::Value("then".into()),
        ],
    });

    let then_ = g.add_node(BasicBlock {
        addr: 0x1010,
        title: "bb_2".into(),
        code: vec![
            AstNode::Opcode("neg".into()),
            AstNode::Register("rdi".into()),
            AstNode::Newline,
            AstNode::Opcode("mov".into()),
            AstNode::Register("rax,".into()),
            AstNode::Register("rdi".into()),
        ],
    });

    let else_ = g.add_node(BasicBlock {
        addr: 0x1018,
        title: "bb_3".into(),
        code: vec![
            AstNode::Opcode("mov".into()),
            AstNode::Register("rax,".into()),
            AstNode::Register("rdi".into()),
        ],
    });

    let exit = g.add_node(BasicBlock {
        addr: 0x1020,
        title: "bb_4".into(),
        code: vec![
            AstNode::Opcode("pop".into()),
            AstNode::Register("rbp".into()),
            AstNode::Newline,
            AstNode::Opcode("ret".into()),
        ],
    });

    /*let exit_2 = g.add_node(BasicBlock {
        addr: 0x10200,
        title: "bb_4".into(),
        code: vec![
            AstNode::Opcode("pop".into()),
            AstNode::Register("rbp".into()),
            AstNode::Newline,
            AstNode::Opcode("ret".into()),
        ],
    });*/

    g.add_edge(entry, cond, EdgeKind::Unconditional);
    g.add_edge(cond, then_, EdgeKind::Taken);
    g.add_edge(cond, else_, EdgeKind::NotTaken);
    g.add_edge(then_, exit, EdgeKind::Unconditional);
    g.add_edge(then_, cond, EdgeKind::NotTaken);
    g.add_edge(else_, exit, EdgeKind::Unconditional);
    //g.add_edge(exit_2, exit, EdgeKind::NotTaken);
    //g.add_edge(exit_2, exit_2, EdgeKind::Taken);

    g
}

struct App {
    scene_rect: Rect,
    cfg_view: CfgView<BasicBlock, EdgeKind>,
}

impl eframe::App for App {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default().show(ctx, |ui| {
            self.cfg_view.show(ui, &mut self.scene_rect);
        });
    }
}
#[cfg(not(target_arch = "wasm32"))]
fn main() -> eframe::Result<()> {
    let scene_rect = Rect::from_min_size(pos2(-1000.0, -1000.0), vec2(2000.0, 2000.0));

    let style = NodeStyle {
        size: vec2(260.0, 120.0),
        padding: Vec2::new(10.0, 10.0),
        button_padding: Default::default(),
        rounding: 0,
        label_font: Default::default(),
        unconditional_edge_stroke: Stroke::new(1.0, Color32::BLUE),
        select_bg: Color32::from_gray(4u8),
        basic_block_style: BasicBlockStyle {
            bg_color: Color32::WHITE,
            stroke: Stroke::new(1.0, Color32::BLACK),
            selected_stroke: Default::default(),
            shadow: None,
        },
        header_block_style: None,
    };

    let cfg = CfgView::new(build_dummy_cfg(), LayoutConfig::default(), style);

    eframe::run_native(
        "CFG Demo",
        eframe::NativeOptions::default(),
        Box::new(|_| {
            Ok(Box::new(App {
                scene_rect,
                cfg_view: cfg,
            }))
        }),
    )
}

#[cfg(target_arch = "wasm32")]
fn main() {
    use eframe::wasm_bindgen::JsCast as _;

    // Redirect `log` message to `console.log` and friends:
    eframe::WebLogger::init(log::LevelFilter::Debug).ok();

    wasm_bindgen_futures::spawn_local(async {
        let document = web_sys::window()
            .expect("No window")
            .document()
            .expect("No document");

        let canvas = document
            .get_element_by_id("the_canvas_id")
            .expect("Failed to find the_canvas_id")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");

        let _canvas_2 = document
            .get_element_by_id("the_canvas_id_2")
            .expect("Failed to find the_canvas_id_2")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .expect("the_canvas_id was not a HtmlCanvasElement");

        let start_result = eframe::WebRunner::new()
            .start(
                canvas,
                eframe::WebOptions::default(),
                Box::new(|_| {
                    let scene_rect =
                        Rect::from_min_size(pos2(-1000.0, -1000.0), vec2(2000.0, 2000.0));
                    let style = NodeStyle {
                        size: vec2(260.0, 120.0),
                        padding: Vec2::new(10.0, 10.0),
                        button_padding: Default::default(),
                        rounding: 0,
                        label_font: Default::default(),
                        unconditional_edge_stroke: Stroke::new(1.0, Color32::BLACK),
                        select_bg: Color32::from_gray(4u8),
                        basic_block_style: BasicBlockStyle {
                            bg_color: Color32::WHITE,
                            stroke: Stroke::new(1.0, Color32::BLACK),
                            selected_stroke: Default::default(),
                            shadow: None,
                        },
                        header_block_style: None,
                    };

                    let graph = build_dummy_cfg();

                    let cfg = CfgView::new(graph, LayoutConfig::default(), style);

                    Ok(Box::new(App {
                        scene_rect,
                        cfg_view: cfg,
                    }))
                }),
            )
            .await;
    });
}
