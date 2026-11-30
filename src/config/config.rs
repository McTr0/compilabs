//! 配置模块 - 用于解析 config.toml 配置文件

use serde::Deserialize;
use std::fs;

// === 标准化文件路径 ===
pub const GRAMMAR_FILE_PATH: &str = "src/config/grammar.txt";
pub const TRANSFORM_GRAMMAR_FILE_PATH: &str = "src/config/g.txt";
pub const SEMANTICS_FILE_PATH: &str = "src/config/rpn_translator_helper.txt";
pub const TOKEN_FILE_PATH: &str = "src/config/program.txt";
pub const PARSE_FILE_PATH: &str = "src/config/expression.txt";

#[derive(Deserialize, Clone, Copy, Debug)]
#[serde(rename_all = "snake_case")]
pub enum ClassDisplayMode {
    /// 保留 regex-syntax 的规范化字符集显示（可能包含范围如 `;->`）
    Canonical,
    /// 将小型字符集展开为显式的方括号列表（例如 `[()+*/;<>-=]`）
    Explicit,
    /// 将小型字符集展开为选择分支（例如 `(a|b|c)`）
    Alternation,
    /// 智能选择范围或显式列表
    /// 保留字母数字范围如 `0-9`、`a-z`，但将符号范围如 `;->` 展开为 `[;<= >]`
    Smart,
}

impl Default for ClassDisplayMode {
    fn default() -> Self {
        Self::Explicit
    }
}

/// NFA 输入模式
#[derive(Deserialize, Clone, Copy, Debug, PartialEq)]
#[serde(rename_all = "lowercase")]
pub enum NfaInputMode {
    /// 从正则表达式生成NFA
    Regex,
    /// 直接定义NFA图结构
    Graph,
}

impl Default for NfaInputMode {
    fn default() -> Self {
        Self::Regex
    }
}

/// DFA 输入配置
#[derive(Deserialize, Clone, Debug)]
pub struct DfaInputConfig {
    #[serde(default)]
    pub mode: NfaInputMode,
}

impl Default for DfaInputConfig {
    fn default() -> Self {
        Self {
            mode: NfaInputMode::Regex,
        }
    }
}

/// NFA 图节点定义
#[derive(Deserialize, Clone, Debug)]
pub struct NfaNodeConfig {
    pub id: u32,
    pub is_start: bool,
    pub is_accept: bool,
    pub x: f32,
    pub y: f32,
}

/// NFA 图边定义
#[derive(Deserialize, Clone, Debug)]
pub struct NfaEdgeConfig {
    pub from: u32,
    pub to: u32,
    pub label: String,
}

/// NFA 图配置
#[derive(Deserialize, Clone, Debug, Default)]
pub struct NfaGraphConfig {
    #[serde(default)]
    pub nodes: Vec<NfaNodeConfig>,
    #[serde(default)]
    pub edges: Vec<NfaEdgeConfig>,
}

/// 主配置结构
#[derive(Deserialize)]
pub struct Config {
    pub window: WindowConfig,
    pub display: DisplayConfig,
    pub edge: EdgeConfig,
    #[serde(default)]
    pub regex: RegexConfig,
    #[serde(default)]
    pub tokens: Vec<TokenConfig>,
    #[serde(default)]
    pub dfa_input: DfaInputConfig,
    #[serde(default)]
    pub nfa_graph: NfaGraphConfig,
}

/// Token 定义配置
#[derive(Deserialize, Clone, Debug)]
pub struct TokenConfig {
    pub id: usize,
    pub name: String,
    pub regex: String,
    pub priority: usize,
}

/// 正则表达式配置
#[derive(Deserialize, Clone)]
pub struct RegexConfig {
    /// 向后兼容的单模式
    #[serde(default)]
    pub pattern: Option<String>,

    /// 多模式支持；每个模式将获得独立的接受节点
    #[serde(default)]
    pub patterns: Vec<String>,
}

impl Default for RegexConfig {
    fn default() -> Self {
        Self {
            pattern: None,
            patterns: vec!["a*".to_string()],
        }
    }
}

impl RegexConfig {
    pub fn patterns_list(&self) -> Vec<String> {
        if !self.patterns.is_empty() {
            return self.patterns.clone();
        }
        if let Some(p) = &self.pattern {
            return vec![p.clone()];
        }
        vec!["a*".to_string()]
    }
}

/// 窗口配置
#[derive(Deserialize)]
pub struct WindowConfig {
    pub title: String,
    pub width: f32,
    pub height: f32,
}

/// 显示配置
#[derive(Deserialize, Clone)]
pub struct DisplayConfig {
    pub dragging_enabled: bool,
    pub zoom_and_pan_enabled: bool,
    pub fit_to_screen_enabled: bool,
    pub labels_always: bool,
    pub label_font_scale: f32,
    pub node_radius: f32,

    /// 边标签中字符集（如 `[abc]`）的渲染方式
    pub class_display: ClassDisplayMode,

    #[serde(default = "default_class_explicit_max")]
    pub class_explicit_max: usize,

    #[serde(default = "default_class_alternation_max")]
    pub class_alternation_max: usize,
}

fn default_class_explicit_max() -> usize {
    32
}

fn default_class_alternation_max() -> usize {
    8
}

/// 边配置
#[derive(Deserialize, Clone)]
pub struct EdgeConfig {
    pub width: f32,
    pub tip_size: f32,
    pub curve_size: f32,
    pub loop_size: f32,
    pub label_size: f32,

    /// 用于高亮显示即将分裂（Split）的边的 RGB 颜色
    /// TOML 示例: `next_edge_color = [255, 255, 0]`
    #[serde(default = "default_next_edge_color")]
    pub next_edge_color: [u8; 3],
}

fn default_next_edge_color() -> [u8; 3] {
    [255, 255, 0]
}

/// 从 config.toml 加载配置
pub fn load_config() -> Config {
    let config_str =
        fs::read_to_string("src/config/config.toml").expect("无法读取 config.toml 文件");
    toml::from_str(&config_str).expect("无法解析 config.toml 文件")
}
