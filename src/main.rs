use compilabs::app::CompilerApp;
use compilabs::config::{self, load_config};
use compilabs::edge::{init_edge_settings, EdgeSettings};
use compilabs::nfa::{init_pretty_settings, ClassDisplayMode, PrettySettings};
use compilabs::node::{init_display_settings, DisplaySettings};
use eframe::egui;

fn main() -> eframe::Result<()> {
    let config = load_config();

    // 初始化显示设置
    init_display_settings(DisplaySettings {
        label_font_scale: config.display.label_font_scale,
        node_radius: config.display.node_radius,
    });

    // 初始化正则表达式显示设置
    init_pretty_settings(PrettySettings {
        class_display: match config.display.class_display {
            config::ClassDisplayMode::Canonical => ClassDisplayMode::Canonical,
            config::ClassDisplayMode::Explicit => ClassDisplayMode::Explicit,
            config::ClassDisplayMode::Alternation => ClassDisplayMode::Alternation,
            config::ClassDisplayMode::Smart => ClassDisplayMode::Smart,
        },
        class_explicit_max: config.display.class_explicit_max,
        class_alternation_max: config.display.class_alternation_max,
        ..PrettySettings::default()
    });

    // 初始化边（Edges）显示设置
    init_edge_settings(EdgeSettings {
        width: config.edge.width,
        tip_size: config.edge.tip_size,
        curve_size: config.edge.curve_size,
        loop_size: config.edge.loop_size,
        label_size: config.edge.label_size,
        next_edge_color: egui::Color32::from_rgb(
            config.edge.next_edge_color[0],
            config.edge.next_edge_color[1],
            config.edge.next_edge_color[2],
        ),
    });

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([config.window.width, config.window.height])
            .with_title(&config.window.title),
        ..Default::default()
    };

    eframe::run_native(
        "NFA Graph",
        native_options,
        Box::new(move |cc| {
            configure_fonts(&cc.egui_ctx);
            Ok(Box::new(CompilerApp::new(
                config.display,
                config.dfa_input.mode,
                config.regex.patterns_list(),
                config.nfa_graph,
                config.tokens,
            )))
        }),
    )
}

fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    // 如果可用，加载系统中文字体
    #[cfg(target_os = "macos")]
    let (font_path, font_name) = (
        "/System/Library/Fonts/Hiragino Sans GB.ttc",
        "Hiragino Sans GB",
    );
    #[cfg(not(target_os = "macos"))]
    let (font_path, font_name) = (r"c:\Windows\Fonts\msyh.ttc", "MicrosoftYaHei");

    if let Ok(font_data) = std::fs::read(font_path) {
        fonts.font_data.insert(
            font_name.to_owned(),
            egui::FontData::from_owned(font_data)
                .tweak(egui::FontTweak {
                    scale: 1.0,
                    ..Default::default()
                })
                .into(),
        );

        // 将其放在 Proportional 的最前面
        if let Some(vec) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
            vec.insert(0, font_name.to_owned());
        }
        // 同时将其放入 Monospace 等宽字体族作为回退
        if let Some(vec) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
            vec.push(font_name.to_owned());
        }
    } else {
        eprintln!("Warning: Could not load Chinese font from {}", font_path);
    }

    ctx.set_fonts(fonts);
}
