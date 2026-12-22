use crate::{i18n::t, line};
use anyhow::{anyhow, Result};
use crossterm::{
    cursor::{Hide, MoveToColumn, MoveUp, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, SetAttribute},
    terminal::{self, Clear, ClearType},
};
use std::io::{self, IsTerminal, Write};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

pub struct RawMode;
pub fn raw() -> Result<RawMode> {
    terminal::enable_raw_mode()?;
    Ok(RawMode)
}
impl Drop for RawMode {
    fn drop(&mut self) {
        let _ = terminal::disable_raw_mode();
        let _ = execute!(io::stdout(), SetAttribute(Attribute::Reset), Show);
    }
}
pub fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}

struct Selection<'a> {
    ids: &'a [u64],
    index: usize,
    input: String,
    invalid: bool,
}
impl Selection<'_> {
    fn position(&self) -> Option<usize> {
        if self.input.is_empty() {
            return Some(self.index);
        }
        let n = self.input.parse::<u64>().ok()?;
        self.ids.iter().position(|id| *id == n)
    }
    // 数字只更新输入缓冲区。唯一提交选择的按键是 Enter。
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
                let size = self.ids.len();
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
}

fn fit(value: &str, cols: usize) -> String {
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

fn draw(items: &[String], sel: &Selection<'_>, previous: u16) -> Result<u16> {
    let mut out = io::stdout().lock();
    let (width, height) = terminal::size().unwrap_or((100, 24));
    let cols = if width < 8 { 100 } else { width as usize - 1 };
    let lines = items
        .len()
        .min(if height < 4 { 16 } else { height as usize - 3 });
    let selected = sel.position();
    let top = selected
        .unwrap_or(sel.index)
        .saturating_sub(lines / 2)
        .min(items.len() - lines);
    if previous > 0 {
        queue!(
            out,
            MoveUp(previous),
            MoveToColumn(0),
            Clear(ClearType::FromCursorDown)
        )?;
    }
    for (index, title) in items.iter().enumerate().skip(top).take(lines) {
        let active = selected == Some(index);
        if active {
            queue!(out, SetAttribute(Attribute::Reverse))?;
        }
        let label = format!(
            " {} {:>2}. {} ",
            if active { "›" } else { " " },
            sel.ids[index],
            title
        );
        write!(out, "{}", fit(&label, cols))?;
        queue!(out, SetAttribute(Attribute::Reset))?;
        write!(out, "\r\n")?;
    }
    let count = if lines < items.len() {
        format!(" [{}–{}/{}]", top + 1, top + lines, items.len())
    } else {
        String::new()
    };
    let hint = t(if sel.invalid { "menu_number" } else { "keys" });
    write!(
        out,
        "{}",
        fit(&format!(" > {}  {}{}", sel.input, hint, count), cols)
    )?;
    out.flush()?;
    Ok(lines as u16)
}

pub fn choose(items: &[String], initial: usize) -> Result<usize> {
    let ids: Vec<u64> = (1..=items.len() as u64).collect();
    numbered(items, &ids, initial)
}
// 返回从 1 开始的行号。账号编号有空缺时，显示、输入仍使用原账号编号。
pub fn numbered(items: &[String], ids: &[u64], initial: usize) -> Result<usize> {
    if items.is_empty() {
        return Ok(0);
    }
    if !interactive() {
        for (i, title) in items.iter().enumerate() {
            println!("  {:>2}. {title}", ids[i]);
        }
        println!("   0. {}", t("back"));
        let input = line("")?;
        if input.is_empty() || input == "0" {
            return Ok(0);
        }
        let n = input
            .parse::<u64>()
            .map_err(|_| anyhow!("{}", t("menu_number")))?;
        let index = ids
            .iter()
            .position(|v| *v == n)
            .ok_or_else(|| anyhow!("{}", t("menu_number")))?;
        return Ok(index + 1);
    }
    let _guard = raw()?;
    execute!(io::stdout(), Hide)?;
    let mut sel = Selection {
        ids,
        index: initial,
        input: String::new(),
        invalid: false,
    };
    let mut lines = draw(items, &sel, 0)?;
    let choice = loop {
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code == KeyCode::Char('c') && key.modifiers.contains(KeyModifiers::CONTROL) {
                    execute!(io::stdout(), MoveToColumn(0), Clear(ClearType::CurrentLine))?;
                    anyhow::bail!("{}", t("cancelled"))
                }
                if let Some(n) = sel.key(key.code) {
                    break n;
                }
            }
            Event::Resize(_, _) => {}
            _ => continue,
        }
        lines = draw(items, &sel, lines)?;
    };
    execute!(io::stdout(), MoveToColumn(0), Clear(ClearType::CurrentLine))?;
    Ok(choice)
}

#[test]
fn edit_digits_before_confirming_and_navigate_sparse_ids() {
    use KeyCode::*;
    let mut sel = Selection {
        ids: &[1, 4, 10, 12],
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
    assert_eq!(sel.key(Enter), Some(4));
    assert_eq!(sel.key(Down), None);
    assert_eq!(sel.key(Enter), Some(1));
    assert_eq!(sel.key(Char('2')), None);
    assert_eq!(sel.key(Enter), None);
    assert!(sel.invalid);
    assert_eq!(sel.key(Esc), Some(0));
}
