use regex_syntax::hir::{Class, Hir, HirKind};
use std::sync::OnceLock;

use super::EPSILON;

/// 如何渲染字符类如 `[abc]`
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ClassDisplayMode {
    Canonical,
    Explicit,
    Alternation,
    Smart,
}

#[derive(Clone, Copy, Debug)]
pub struct PrettySettings {
    pub class_display: ClassDisplayMode,
    pub class_explicit_max: usize,
    pub class_alternation_max: usize,
}

impl Default for PrettySettings {
    fn default() -> Self {
        Self {
            class_display: ClassDisplayMode::Explicit,
            class_explicit_max: 32,
            class_alternation_max: 8,
        }
    }
}

static PRETTY_SETTINGS: OnceLock<PrettySettings> = OnceLock::new();

pub fn init_pretty_settings(settings: PrettySettings) {
    let _ = PRETTY_SETTINGS.set(settings);
}

fn get_pretty_settings() -> PrettySettings {
    *PRETTY_SETTINGS.get().unwrap_or(&PrettySettings::default())
}

/// 将 `regex_syntax` 的 HIR 渲染回紧凑的正则表达式字符串
///
/// `regex-syntax` 自带的 Display 会打印规范形式，通常会添加非捕获组如 `(?:...)`
/// 对于教学/可视化，我们更喜欢熔惯的正则表示法
pub fn hir_to_pretty_regex(hir: &Hir) -> String {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
    enum Prec {
        Alt = 0,
        Concat = 1,
        Repeat = 2,
        Atom = 3,
    }

    fn needs_parens(child: Prec, parent: Prec) -> bool {
        child < parent
    }

    fn literal_bytes_to_string(bytes: &[u8]) -> String {
        if let Ok(s) = std::str::from_utf8(bytes) {
            let mut out = String::new();
            for ch in s.chars() {
                // 仅用于显示：不转义正则元字符
                // 例如显示 '+' 而不是 '\+'
                out.push(ch);
            }
            out
        } else {
            // 非 UTF8 字面量的回退处理
            let mut out = String::new();
            for b in bytes {
                out.push_str(&format!("\\x{:02X}", b));
            }
            out
        }
    }

    fn class_to_pretty_regex(class: &Class, fallback: &str, settings: PrettySettings) -> String {
        // 首先收集所有范围以统一逻辑
        let ranges: Vec<(u32, u32)> = match class {
            Class::Bytes(bytes) => bytes
                .iter()
                .map(|r| (r.start() as u32, r.end() as u32))
                .collect(),
            Class::Unicode(uni) => uni
                .iter()
                .map(|r| (r.start() as u32, r.end() as u32))
                .collect(),
        };

        // 如果是简单规范模式，直接返回回退值 (regex-syntax 默认值)
        if settings.class_display == ClassDisplayMode::Canonical {
            return fallback.to_string();
        }

        // 检查总基数以防止大规模展开
        let mut total_count: u64 = 0;
        for (start, end) in &ranges {
            total_count = total_count.saturating_add((end - start + 1) as u64);
        }

        let cap = settings
            .class_explicit_max
            .max(settings.class_alternation_max)
            .max(1) as u64;

        // 策略选择:
        // 1. Alternation: 总数小且仅包含可打印字符
        let use_alternation = match settings.class_display {
            ClassDisplayMode::Alternation => total_count <= settings.class_alternation_max as u64,
            ClassDisplayMode::Smart => total_count <= settings.class_alternation_max as u64,
            _ => false,
        };

        if use_alternation {
            let mut all_chars = Vec::new();
            for (start, end) in &ranges {
                for c in *start..=*end {
                    if let Some(ch) = std::char::from_u32(c) {
                        if ch.is_ascii_graphic() || ch == ' ' {
                            all_chars.push(ch);
                        } else {
                            // alternation 中的不可打印字符很丑，放弃
                            return fallback.to_string();
                        }
                    }
                }
            }
            // 构建 alternation
            let mut out = String::from("(");
            for (i, ch) in all_chars.iter().enumerate() {
                if i > 0 {
                    out.push('|');
                }
                out.push(*ch);
            }
            out.push(')');
            return out;
        }

        // 2. Explicit 或 Smart
        // 如果是 "Explicit"，我们想要展开所有内容 (如果在上限内)
        // 如果是 "Smart"，我们只想展开混淆的范围

        // 如果总数很大且在有意义的范围内，Smart 模式应该保留它们
        // Explicit 模式通常在字符总数超限时失败，比如 [0-9]
        // 但如果我们想让 [1-9] 保持为 [1-9]，我们就将其视为范围

        let mut final_items: Vec<String> = Vec::new(); // strings like "a", "0-9"
        let mut single_chars: Vec<char> = Vec::new();

        for (start, end) in ranges {
            let start_char = std::char::from_u32(start).unwrap_or('\u{FFFD}');
            let end_char = std::char::from_u32(end).unwrap_or('\u{FFFD}');

            // 是否应该保留这个范围？
            let keep_range = match settings.class_display {
                ClassDisplayMode::Smart => {
                    // 如果看起来像“好”的范围则保留
                    let len = end - start + 1;
                    if len <= 1 {
                        false
                    } else if len > 200 {
                        // 假设巨大范围是故意的 (如 CJK)
                        true
                    } else {
                        // 检查是否符合标准类别
                        let s = start_char;
                        let e = end_char;
                        (s.is_ascii_digit() && e.is_ascii_digit())
                            || (s.is_ascii_lowercase() && e.is_ascii_lowercase())
                            || (s.is_ascii_uppercase() && e.is_ascii_uppercase())
                    }
                }
                ClassDisplayMode::Explicit => false, // 始终展开
                _ => true,                           // Canonical/Alternation 不应达到此处
            };

            if keep_range {
                // 如果是巨大范围，我们可能只为这部分使用回退表示？
                // 但我们正在构建自定义的 [...] 字符串
                // 我们可以直接推入 "start-end"
                // 但我们需要处理 start/end 在 [] 中的特殊字符转义
                // 实际上，如果我们混合范围和字符，我们可以为所有非范围的内容使用字符逻辑

                // 注意: 在一个 [] 中混合 "0-9" 和 "a" 是可以的: [0-9a]
                // 我们只需要确保不会意外创建歧义范围
                // regex-syntax 的 `fallback` 通常很健壮，但我们想自定义部分
                // 完整重新实现范围格式化很棘手？
                // 实际上，直接推入 `start_char` `-` `end_char` 通常就足够了
                // 只要 `-` 不会被错误解释
                // 但是，如果我们有 [a-z0-9]，打印 a-z0-9。'z' 和 '0' 相邻？不是。
                // 这样可以工作

                // 立即格式化范围
                if start_char == end_char {
                    single_chars.push(start_char);
                } else {
                    // 直接推入到 final items？
                    // 我们需要与 single_chars 协调以形成漂亮的最终字符串
                    // 假设范围在单字符之后打印 (或混合？)
                    // 对于 `-`，顺序很重要

                    // 简单方法: 格式化为字符串
                    let mut s = String::new();
                    // 如果需要转义？在 [] 内只有 ] \\ - ^ 需要注意
                    // 对于 0-9 这样的范围，不需要转义
                    s.push(start_char);
                    s.push('-');
                    s.push(end_char);
                    final_items.push(s);
                }
            } else {
                // 展开
                if (end - start + 1) as u64 > cap {
                    // 太大无法展开，而且我们决定不保留范围？
                    // 例如 [0-9a-z] 的 Explicit 模式 (计数 62 > 32)
                    // 回退到严格范围以避免展开失败？
                    // 或返回全局回退
                    if settings.class_display == ClassDisplayMode::Explicit {
                        return fallback.to_string();
                    }
                    // 对于 Smart 模式，如果它未通过"好范围"检查但很大，
                    // 也许我们应该保留它？
                    // 例如一个正好很大的符号范围？
                    // 如果太大就回退到范围表示
                    let mut s = String::new();
                    s.push(start_char);
                    s.push('-');
                    s.push(end_char);
                    final_items.push(s);
                } else {
                    for c in start..=end {
                        if let Some(ch) = std::char::from_u32(c) {
                            single_chars.push(ch);
                        }
                    }
                }
            }
        }

        // 构建输出 [ ... ]
        // 我们有 single_chars 和 final_items (范围)

        let mut out = String::from("[");

        let mut safe_chars = Vec::new();
        let mut has_close_bracket = false;
        let mut has_caret = false;
        let mut has_dash = false;

        single_chars.sort_unstable();
        single_chars.dedup();

        for &c in &single_chars {
            match c {
                ']' => has_close_bracket = true,
                '^' => has_caret = true,
                '-' => has_dash = true,
                _ => safe_chars.push(c),
            }
        }

        if has_close_bracket {
            out.push(']');
        }

        for c in safe_chars {
            if c.is_ascii_graphic() || c == ' ' {
                out.push(c);
            } else {
                // 对于非图形/非空格字符，使用十六进制转义
                out.push_str(&format!("\\x{{{:X}}}", c as u32));
            }
        }

        // 追加保留的范围
        for range_str in final_items {
            out.push_str(&range_str);
        }

        // 放置 '^' (除了开头外任何地方都安全，但我们已经先放了 ']' 或其他字符)
        // 如果 '^' 是目前唯一的字符，我们可能需要小心？
        // Regex 语法: `[^...]` 是否定。`[...^...]` 是字面量
        // 如果它是 `[` 后的第一个字符，它是否定
        // 如果 `out` 只是 `[`，且 `has_caret` 为 true，我们需要转义它
        // 否则没问题
        if has_caret {
            if out.len() == 1 {
                // 目前只有 '['
                out.push_str("\\^");
            } else {
                out.push('^');
            }
        }
        // 把 '-' 放在最后
        if has_dash {
            out.push('-');
        }
        out.push(']');
        out
    }

    fn fmt(h: &Hir) -> (String, Prec) {
        match h.kind() {
            HirKind::Empty => (EPSILON.to_string(), Prec::Atom),

            // 类原子的情况
            HirKind::Look(_) => (h.to_string(), Prec::Atom),

            HirKind::Class(class) => {
                let settings = get_pretty_settings();
                let fallback = h.to_string();
                (
                    class_to_pretty_regex(class, &fallback, settings),
                    Prec::Atom,
                )
            }

            // 重要: 直接渲染 `Literal`。为字面量渲染*整个* HIR
            // 可能会引入规范的非捕获组如 `(?:ab)`
            HirKind::Literal(lit) => (literal_bytes_to_string(lit.0.as_ref()), Prec::Atom),

            HirKind::Capture(c) => {
                let (inner, _p) = fmt(c.sub.as_ref());
                (format!("({})", inner), Prec::Atom)
            }

            HirKind::Repetition(rep) => {
                let (inner, inner_prec) = fmt(rep.sub.as_ref());
                let atom = if needs_parens(inner_prec, Prec::Repeat) {
                    format!("({})", inner)
                } else {
                    inner
                };

                let suffix = match (rep.min, rep.max) {
                    (0, None) => "*".to_string(),
                    (1, None) => "+".to_string(),
                    (0, Some(1)) => "?".to_string(),
                    (m, Some(n)) if m == n => format!("{{{}}}", m),
                    (m, Some(n)) => format!("{{{},{}}}", m, n),
                    (m, None) => format!("{{{},}}", m),
                };
                (format!("{}{}", atom, suffix), Prec::Repeat)
            }

            HirKind::Concat(subs) => {
                if subs.is_empty() {
                    return (EPSILON.to_string(), Prec::Atom);
                }

                let mut out = String::new();
                for sub in subs {
                    let (s, p) = fmt(sub);
                    if needs_parens(p, Prec::Concat) {
                        out.push('(');
                        out.push_str(&s);
                        out.push(')');
                    } else {
                        out.push_str(&s);
                    }
                }
                (out, Prec::Concat)
            }

            HirKind::Alternation(subs) => {
                let mut parts: Vec<String> = Vec::with_capacity(subs.len());
                for sub in subs {
                    let (s, p) = fmt(sub);
                    parts.push(if needs_parens(p, Prec::Alt) {
                        format!("({})", s)
                    } else {
                        s
                    });
                }
                (parts.join("|"), Prec::Alt)
            }
        }
    }

    fmt(hir).0
}

/// 检查字符类是否应该被渲染（并处理）为 alternation
pub fn should_render_as_alternation(class: &Class) -> bool {
    let settings = get_pretty_settings();
    if settings.class_display == ClassDisplayMode::Canonical
        || settings.class_display == ClassDisplayMode::Explicit
    {
        return false;
    }

    let ranges: Vec<(u32, u32)> = match class {
        Class::Bytes(bytes) => bytes
            .iter()
            .map(|r| (r.start() as u32, r.end() as u32))
            .collect(),
        Class::Unicode(uni) => uni
            .iter()
            .map(|r| (r.start() as u32, r.end() as u32))
            .collect(),
    };

    let mut total_count: u64 = 0;
    for (start, end) in &ranges {
        total_count = total_count.saturating_add((end - start + 1) as u64);
    }

    match settings.class_display {
        ClassDisplayMode::Alternation => total_count <= settings.class_alternation_max as u64,
        ClassDisplayMode::Smart => total_count <= settings.class_alternation_max as u64,
        _ => false,
    }
}
