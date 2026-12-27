use crate::{
    i18n::t,
    input, line,
    ui::{self, Grid, Tone},
};
use anyhow::{anyhow, Result};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, IsTerminal, Write};
use unicode_width::UnicodeWidthStr;

pub struct RawMode;
pub fn raw() -> Result<RawMode> {
    terminal::enable_raw_mode()?;
    Ok(RawMode)
}
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
    }
}
pub fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

struct Selection {
    len: usize,
    index: usize,
    input: String,
    invalid: bool,
}
#[derive(Debug, PartialEq)]
pub enum Action {
    Back,
    Open(usize),
    Edit(usize),
    Delete(usize),
}

impl Selection {
    fn position(&self) -> Option<usize> {
        if self.input.is_empty() {
            return Some(self.index);
        }
        self.input
            .parse::<usize>()
            .ok()?
            .checked_sub(1)
            .filter(|&index| index < self.len)
    }
    // 数字只更新输入缓冲区。回车打开，账号列表另外支持修改和删除。
    fn key(&mut self, code: KeyCode) -> Option<usize> {
        self.invalid = false;
        match code {
            KeyCode::Esc => return Some(0),
            KeyCode::Enter if self.input == "0" => return Some(0),
            KeyCode::Enter => {
                if let Some(index) = self.position() {
                    return Some(index + 1);
                }
                self.invalid = true;
            }
            KeyCode::Up | KeyCode::Down => {
                let pos = self.position().unwrap_or(self.index);
                let size = self.len;
                self.index = if code == KeyCode::Up {
                    (pos + size - 1) % size
                } else {
                    (pos + 1) % size
                };
                self.input.clear();
            }
            KeyCode::Backspace | KeyCode::Delete => {
                self.input.pop();
            }
            KeyCode::Char(c) if c.is_ascii_digit() && self.input.len() < 20 => self.input.push(c),
            _ => {}
        }
        None
    }

    fn action(&mut self, code: KeyCode, editable: bool) -> Option<Action> {
        if editable && matches!(code, KeyCode::Char('u' | 'U' | 'd' | 'D')) {
            let Some(index) = self.position() else {
                self.invalid = true;
                return None;
            };
            return Some(match code {
                KeyCode::Char('d' | 'D') => Action::Delete(index),
                _ => Action::Edit(index),
            });
        }
        self.key(code).map(|n| match n {
            0 => Action::Back,
            n => Action::Open(n - 1),
        })
    }
}

enum Items<'a> {
    Options(&'a [String]),
    Table {
        rows: &'a [Vec<String>],
        grid: Grid,
        hide: &'a [usize],
    },
}

impl Items<'_> {
    fn len(&self) -> usize {
        match self {
            Self::Options(items) => items.len(),
            Self::Table { rows, .. } => rows.len() - 1,
        }
    }
}

fn footer(sel: &Selection, editable: bool, cols: usize) -> String {
    let hint = if sel.invalid {
        t("menu_number")
    } else if editable {
        t("account_keys")
    } else {
        t("keys")
    };
    let input = if sel.input.is_empty() {
        String::new()
    } else {
        format!("> {}  ", sel.input)
    };
    let free = cols.saturating_sub(input.width() + 2);
    let hint = if !sel.invalid && hint.width() > free {
        if editable {
            "↑↓  0–9  ↵  U  D  Esc"
        } else {
            "↑↓  0–9  ↵  Esc"
        }
    } else {
        hint
    };
    let tone = if sel.invalid {
        Tone::Warning
    } else {
        Tone::Muted
    };
    format!(
        "  {}{}",
        Tone::Accent.paint(&ui::fit(&input, cols.saturating_sub(2))),
        tone.paint(&ui::fit(hint, free))
    )
}

fn frame(
    title: &str,
    items: &Items<'_>,
    sel: &Selection,
    editable: bool,
    cols: usize,
    height: usize,
) -> Vec<String> {
    let selected = sel.position();
    let index = selected.unwrap_or(sel.index);
    let mut output = vec![];
    let digits = sel.len.to_string().len().max(2);
    let prefix = digits + 6;
    let grid = match items {
        Items::Table { grid, hide, .. } => Some(grid.compact(cols.saturating_sub(prefix), hide)),
        Items::Options(_) => None,
    };
    if height >= 3 {
        output.push(ui::heading(
            title,
            &format!("{} / {}", index + 1, sel.len),
            cols,
        ));
    }
    if let (Items::Table { rows, .. }, Some(grid)) = (items, &grid) {
        if height >= 5 {
            let label = ui::fit(t("number"), prefix - 2);
            let line = format!(
                "  {label}{}{}",
                " ".repeat(prefix - 2 - label.width()),
                grid.line(&rows[0])
            );
            output.push(Tone::Muted.paint(&ui::fit(&line, cols)));
        }
    }
    let rule = height >= 7;
    let visible = sel.len.min(
        height
            .saturating_sub(output.len() + 1 + usize::from(rule))
            .max(1),
    );
    let top = index.saturating_sub(visible / 2).min(sel.len - visible);
    for i in top..top + visible {
        let active = selected == Some(i);
        let number = format!(" {} {:>digits$}.  ", if active { "›" } else { " " }, i + 1);
        let value = match items {
            Items::Options(items) => ui::fit(&items[i], cols.saturating_sub(prefix)),
            Items::Table { rows, .. } => grid.as_ref().unwrap().line(&rows[i + 1]),
        };
        let number = ui::fit(&number, cols);
        output.push(if active {
            format!(
                "{}{}",
                Tone::Accent.paint(&number),
                Tone::Strong.paint(&value)
            )
        } else {
            format!("{}{value}", Tone::Muted.paint(&number))
        });
    }
    if rule {
        output.push(Tone::Muted.paint(&format!("  {}", "─".repeat(cols.saturating_sub(2)))));
    }
    if height >= 2 {
        output.push(footer(sel, editable, cols));
    }
    output
}

// 在独立的终端画面内重绘，缩放窗口时不会把折行后的旧帧留在命令历史里。
struct Screen;
impl Screen {
    fn open() -> Result<Self> {
        let screen = Self;
        execute!(io::stdout(), EnterAlternateScreen, Hide)?;
        Ok(screen)
    }

    fn render(&self, lines: &[String]) -> Result<()> {
        let mut out = io::stdout().lock();
        queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
        write!(out, "{}", lines.join("\r\n"))?;
        out.flush()?;
        Ok(())
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), LeaveAlternateScreen, Show);
    }
}

pub fn choose(title: &str, items: &[String], initial: usize) -> Result<usize> {
    if items.is_empty() {
        return Ok(0);
    }
    if !interactive() {
        for (i, title) in items.iter().enumerate() {
            ui::output(format_args!("  {:>2}. {title}", i + 1))?;
        }
        ui::output(format_args!("   0. {}", t("back")))?;
        let input = line("")?;
        if input.is_empty() || input == "0" {
            return Ok(0);
        }
        return input
            .parse::<usize>()
            .ok()
            .filter(|n| (1..=items.len()).contains(n))
            .ok_or_else(|| anyhow!("{}", t("menu_number")));
    }
    Ok(
        match select(title, Items::Options(items), initial, false)? {
            Action::Open(index) => {
                ui::chosen(format!("{title}  ·  {}", items[index].trim()));
                index + 1
            }
            Action::Back => 0,
            Action::Edit(_) | Action::Delete(_) => unreachable!(),
        },
    )
}

pub fn table(
    title: &str,
    rows: &[Vec<String>],
    initial: usize,
    editable: bool,
    hide: &[usize],
) -> Result<Action> {
    select(
        title,
        Items::Table {
            rows,
            grid: Grid::new(rows),
            hide,
        },
        initial,
        editable,
    )
}

fn select(title: &str, items: Items<'_>, initial: usize, editable: bool) -> Result<Action> {
    let _guard = raw()?;
    let screen = Screen::open()?;
    let mut sel = Selection {
        len: items.len(),
        index: initial,
        input: String::new(),
        invalid: false,
    };
    loop {
        let (cols, height) = ui::size();
        let lines = frame(title, &items, &sel, editable, cols.min(96), height);
        screen.render(&lines)?;
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code != KeyCode::Esc {
                    input::navigation(key)?;
                }
                if key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                {
                    continue;
                }
                if let Some(action) = sel.action(key.code, editable) {
                    if action == Action::Back && matches!(items, Items::Table { .. }) {
                        // 退出后保留列表快照，便于按编号执行下一条命令。
                        drop(screen);
                        let tail = usize::from(height >= 2) + usize::from(height >= 7);
                        write!(
                            io::stdout(),
                            "{}\r\n",
                            lines[..lines.len() - tail].join("\r\n")
                        )?;
                    }
                    return Ok(action);
                }
            }
            _ => continue,
        }
    }
}

pub fn show_detail(load: impl Fn() -> Vec<String>) -> Result<()> {
    let _guard = raw()?;
    let screen = Screen::open()?;
    let mut lines = load();
    let mut top = 0usize;
    loop {
        let (cols, height) = ui::size();
        let page = height.saturating_sub(1).max(1);
        let last = lines.len().saturating_sub(page);
        top = top.min(last);
        let end = (top + page).min(lines.len());
        let mut view = lines[top..end].to_vec();
        if height > 1 {
            let hint = if last == 0 {
                t("detail_keys").to_owned()
            } else {
                format!(
                    "↑↓  {}–{end}/{}  {}",
                    top + 1,
                    lines.len(),
                    t("detail_keys")
                )
            };
            view.push(Tone::Muted.paint(&ui::fit(&format!("  {hint}"), cols)));
        }
        screen.render(&view)?;
        match event::read()? {
            Event::Resize(_, _) => lines = load(),
            Event::Key(key) if key.kind != KeyEventKind::Release => match key.code {
                KeyCode::Esc | KeyCode::Enter => break,
                KeyCode::Up => top = top.saturating_sub(1),
                KeyCode::Down => top += 1,
                KeyCode::PageUp => top = top.saturating_sub(page),
                KeyCode::PageDown => top += page,
                KeyCode::Home => top = 0,
                KeyCode::End => top = last,
                _ => input::navigation(key)?,
            },
            _ => {}
        }
    }
    Ok(())
}

#[test]
fn edit_digits_before_confirming_and_scope_list_shortcuts() {
    use KeyCode::*;
    let mut sel = Selection {
        len: 12,
        index: 0,
        input: String::new(),
        invalid: false,
    };
    for key in [
        Char('1'),
        Char('0'),
        Backspace,
        Char('1'),
        Delete,
        Char('2'),
    ] {
        assert_eq!(sel.key(key), None);
    }
    assert_eq!(sel.key(Enter), Some(12));
    assert_eq!(sel.key(Down), None);
    assert_eq!(sel.key(Enter), Some(1));
    assert_eq!(sel.key(Char('0')), None);
    assert_eq!(sel.key(Char('1')), None);
    sel.key(Char('9'));
    assert_eq!(sel.key(Enter), None);
    assert!(sel.invalid);
    assert_eq!(sel.key(Esc), Some(0));
    assert_eq!(sel.action(Char('u'), true), None);
    assert!(sel.invalid);
    assert_eq!(sel.action(Char('d'), true), None);
    assert!(sel.invalid);
    sel.key(Backspace);
    sel.key(Char('0'));
    assert_eq!(sel.action(Char('u'), false), None);
    assert_eq!(sel.action(Char('u'), true), Some(Action::Edit(9)));
    assert_eq!(sel.action(Char('U'), true), Some(Action::Edit(9)));
    assert_eq!(sel.action(Char('d'), false), None);
    assert_eq!(sel.action(Char('D'), true), Some(Action::Delete(9)));
    assert_eq!(sel.action(Enter, true), Some(Action::Open(9)));
}
