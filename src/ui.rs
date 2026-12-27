//! 先用纯文本计算列宽和换行，最后一步才添加终端样式。
use crossterm::{style::Stylize, terminal};
use std::{
    env,
    fmt::Display,
    io::{self, IsTerminal, Write},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub fn tty() -> bool {
    io::stdout().is_terminal()
}

pub fn size() -> (usize, usize) {
    let (cols, rows) = terminal::size().unwrap_or_default();
    // 保留末列，避免终端自动换行打乱菜单重绘。部分伪终端会返回 0 × 0。
    let cols = if cols == 0 { 100 } else { cols as usize };
    (
        cols.saturating_sub(1).max(1),
        if rows == 0 { 24 } else { rows as usize },
    )
}

fn colors() -> bool {
    env::var_os("NO_COLOR").is_none() && env::var_os("TERM").is_none_or(|t| t != "dumb")
}

#[derive(Clone, Copy)]
pub enum Tone {
    Accent,
    Strong,
    Muted,
    Success,
    Warning,
    Error,
}

impl Tone {
    pub fn paint(self, text: &str) -> String {
        if text.is_empty() || !colors() {
            return text.into();
        }
        match self {
            Self::Accent => text.dark_cyan().bold(),
            Self::Strong => text.bold(),
            Self::Muted => text.dim(),
            Self::Success => text.dark_green().bold(),
            Self::Warning => text.dark_yellow().bold(),
            Self::Error => text.dark_red().bold(),
        }
        .to_string()
    }
}

pub fn fit(value: &str, cols: usize) -> String {
    if cols == 0 {
        return String::new();
    }
    if value.width() <= cols {
        return value.into();
    }
    let mut width = 1;
    let mut text = String::new();
    for c in value.chars() {
        width += c.width().unwrap_or(0);
        if width > cols {
            break;
        }
        text.push(c);
    }
    text.push('…');
    text
}

// 帮助、详情和提示必须完整显示，优先在空格处断行，兼容无空格的中文和长路径。
pub fn wrap(text: &str, width: usize) -> Vec<&str> {
    let width = width.max(2);
    let mut result = vec![];
    for mut line in text.split('\n') {
        while line.width() > width {
            let mut used = 0;
            let mut space = None;
            let mut end = 0;
            for (index, c) in line.char_indices() {
                if c.is_whitespace() && index != 0 {
                    space = Some(index);
                }
                used += c.width().unwrap_or(0);
                if used > width {
                    break;
                }
                end = index + c.len_utf8();
            }
            // 中英文混排时，首部的空格不应该单独切出一两个词。
            let cut = space
                .filter(|&i| line[..i].width() >= width / 2)
                .unwrap_or(end);
            result.push(&line[..cut]);
            line = line[cut..].trim_start();
        }
        if !line.is_empty() || text.is_empty() {
            result.push(line);
        }
    }
    result
}

/// 标题与右侧计数共用一行，宽度紧张时优先保留标题。
pub fn heading(title: &str, meta: &str, cols: usize) -> String {
    let indent = if cols >= 12 { "  " } else { "" };
    let free = cols - indent.len();
    let meta = if !meta.is_empty() && free >= meta.width() + title.width().min(12) + 4 {
        format!("  {meta}")
    } else {
        String::new()
    };
    let label = fit(title, free - meta.width());
    let gap = (free - meta.width()).saturating_sub(label.width());
    let line = if gap >= 5 {
        format!("  {}", "─".repeat(gap - 2))
    } else {
        " ".repeat(gap)
    };
    format!(
        "{indent}{}{}{}",
        Tone::Accent.paint(&label),
        Tone::Muted.paint(&line),
        Tone::Strong.paint(&meta)
    )
}

pub fn section(title: &str) -> String {
    if tty() {
        heading(title, "", size().0.min(88))
    } else {
        title.into()
    }
}

// head、grep -q 等程序读到所需内容就会关闭管道。只在显示输出时忽略断管。
pub fn output(text: impl Display) -> io::Result<()> {
    match writeln!(io::stdout().lock(), "{text}") {
        Err(err) if err.kind() == io::ErrorKind::BrokenPipe => Ok(()),
        result => result,
    }
}

fn status(text: impl Display, marker: &str, tone: Tone, stderr: bool) {
    let terminal = if stderr {
        io::stderr().is_terminal()
    } else {
        tty()
    };
    let message = if terminal {
        let lines = wrap(&text.to_string(), size().0.saturating_sub(4)).join("\n    ");
        format!("  {} {lines}", tone.paint(marker))
    } else {
        text.to_string()
    };
    if stderr {
        let _ = writeln!(io::stderr().lock(), "{message}");
    } else if let Err(err) = output(message) {
        let _ = writeln!(io::stderr().lock(), "{err}");
    }
}

pub fn chosen(text: impl Display) {
    status(text, "›", Tone::Accent, false);
}
pub fn success(text: impl Display) {
    status(text, "✓", Tone::Success, false);
}
pub fn note(text: impl Display) {
    status(text, "·", Tone::Muted, false);
}
pub fn caution(text: impl Display) {
    status(text, "!", Tone::Warning, false);
}
pub fn warning(text: impl Display) {
    status(text, "!", Tone::Warning, true);
}
pub fn failure(text: impl Display) {
    status(text, "×", Tone::Error, true);
}
pub fn hint(text: impl Display) {
    status(text, "·", Tone::Accent, true);
}

/// 各行共享一份列布局。可选列按指定顺序折叠，保留账号或仓库名。
pub struct Grid(Vec<(usize, usize)>);
impl Grid {
    pub fn new(rows: &[Vec<String>]) -> Self {
        Self(
            (0..rows[0].len())
                .map(|i| (i, rows.iter().map(|row| row[i].width()).max().unwrap_or(0)))
                .collect(),
        )
    }

    pub fn width(&self) -> usize {
        self.0.iter().map(|(_, w)| w).sum::<usize>() + self.0.len().saturating_sub(1) * 2
    }

    pub fn compact(&self, budget: usize, hide: &[usize]) -> Self {
        let mut cols = self.0.clone();
        for &index in hide {
            let minimum: usize = cols.iter().map(|&(_, w)| w.min(10) + 2).sum();
            if minimum <= budget + 2 || cols.len() == 1 {
                break;
            }
            cols.retain(|&(i, _)| i != index);
        }
        // 短列用实际宽度，余量均分给长列，避免一条长备注挤走其他字段。
        let mut left = budget.saturating_sub(cols.len().saturating_sub(1) * 2);
        let count = cols.len();
        cols.sort_by_key(|&(_, width)| width);
        for (i, (_, width)) in cols.iter_mut().enumerate() {
            *width = (*width).min(left / (count - i));
            left -= *width;
        }
        cols.sort_by_key(|&(index, _)| index);
        Self(cols)
    }

    pub fn line(&self, row: &[String]) -> String {
        let mut line = String::new();
        for &(i, width) in &self.0 {
            let text = fit(&row[i], width);
            line.push_str(&text);
            line.push_str(&" ".repeat(width.saturating_sub(text.width()) + 2));
        }
        line.truncate(line.trim_end().len());
        line
    }
}

fn aligned(rows: Vec<Vec<String>>) -> Vec<String> {
    let grid = Grid::new(&rows);
    rows.iter().map(|row| grid.line(row)).collect()
}

pub fn fields(rows: Vec<Vec<String>>) -> Vec<String> {
    if !tty() {
        return aligned(rows);
    }
    let cols = size().0;
    let label_width = rows.iter().map(|row| row[0].width()).max().unwrap_or(0);
    let mut out = vec![];
    for row in rows {
        let (indent, width) = if label_width + 16 <= cols {
            let pad = " ".repeat(label_width - row[0].width() + 2);
            (
                format!("  {}{pad}", Tone::Muted.paint(&row[0])),
                label_width + 4,
            )
        } else {
            for label in wrap(&row[0], cols.saturating_sub(2)) {
                out.push(format!("  {}", Tone::Muted.paint(label)));
            }
            ("    ".into(), 4)
        };
        for (i, line) in wrap(&row[1], cols.saturating_sub(width))
            .into_iter()
            .enumerate()
        {
            if i == 0 {
                out.push(format!("{indent}{line}"));
            } else {
                out.push(format!("{}{line}", " ".repeat(width)));
            }
        }
    }
    out
}

pub fn table(rows: Vec<Vec<String>>) -> Vec<String> {
    if !tty() {
        return aligned(rows);
    }
    let grid = Grid::new(&rows);
    let mut lines = vec![];
    if grid.width() + 2 <= size().0 {
        lines.push(format!("  {}", Tone::Muted.paint(&grid.line(&rows[0]))));
        lines.extend(rows[1..].iter().map(|r| format!("  {}", grid.line(r))));
    } else {
        for row in &rows[1..] {
            if !lines.is_empty() {
                lines.push(String::new());
            }
            lines.extend(fields(
                rows[0]
                    .iter()
                    .zip(row)
                    .map(|(k, v)| vec![k.clone(), v.clone()])
                    .collect(),
            ));
        }
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compact_table_reserves_space_for_identity_and_aligns_chinese() {
        let rows = vec![
            vec!["平台".into(), "用户名".into(), "账号".into(), "备注".into()],
            vec![
                "GitHub".into(),
                "陈雨".into(),
                "alice".into(),
                "工作".repeat(32),
            ],
            vec!["Gitee".into(), "Sam".into(), "bob".into(), "—".into()],
        ];
        let grid = Grid::new(&rows);
        for width in 0..=100 {
            let compact = grid.compact(width, &[3, 1, 0]);
            for row in &rows {
                assert!(compact.line(row).width() <= width);
            }
        }
        let narrow = grid.compact(14, &[3, 1, 0]);
        assert!(narrow.line(&rows[1]).contains("alice"));
        assert!(!narrow.line(&rows[1]).contains("工作"));
        let normal = grid.compact(48, &[3, 1, 0]);
        let a = normal.line(&rows[1]);
        let b = normal.line(&rows[2]);
        assert_eq!(
            a.split_once("alice").unwrap().0.width(),
            b.split_once("bob").unwrap().0.width()
        );
        assert!(a.ends_with('…'));
    }

    #[test]
    fn wrapping_keeps_text_and_truncation_stays_within_cell_width() {
        for sample in [
            "中文 mixed 中文",
            "long/path/with-no-spaces",
            "e\u{301}cho",
            "🔧项目",
        ] {
            for width in 2..=24 {
                let lines = wrap(sample, width);
                assert!(lines.iter().all(|line| line.width() <= width));
                assert_eq!(lines.concat().replace(' ', ""), sample.replace(' ', ""));
                assert!(fit(sample, width).width() <= width);
            }
        }
        assert_eq!(fit("示例", 0), "");
        assert_eq!(fit("示例", 1), "…");
    }
}
