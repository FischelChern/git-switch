use crate::{i18n::t, input, line};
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
        if io::stdout().is_terminal() {
            let _ = execute!(io::stdout(), SetAttribute(Attribute::Reset), Show);
        }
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

pub(crate) fn fit(value: &str, cols: usize) -> String {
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

fn draw(items: &[String], sel: &Selection, previous: u16, editable: bool) -> Result<u16> {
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
            index + 1,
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
    let hint = t(if sel.invalid {
        "menu_number"
    } else if editable {
        "account_keys"
    } else {
        "keys"
    });
    write!(
        out,
        "{}",
        fit(&format!(" > {}  {}{}", sel.input, hint, count), cols)
    )?;
    out.flush()?;
    Ok(lines as u16)
}

pub fn choose(items: &[String], initial: usize) -> Result<usize> {
    if items.is_empty() {
        return Ok(0);
    }
    if !interactive() {
        for (i, title) in items.iter().enumerate() {
            println!("  {:>2}. {title}", i + 1);
        }
        println!("   0. {}", t("back"));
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
    Ok(match select(items, initial, false)? {
        Action::Open(index) => index + 1,
        Action::Back => 0,
        Action::Edit(_) | Action::Delete(_) => unreachable!(),
    })
}

pub fn select(items: &[String], initial: usize, editable: bool) -> Result<Action> {
    let _guard = raw()?;
    execute!(io::stdout(), Hide)?;
    let mut sel = Selection {
        len: items.len(),
        index: initial,
        input: String::new(),
        invalid: false,
    };
    let mut lines = draw(items, &sel, 0, editable)?;
    let choice = loop {
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if key.code == KeyCode::Esc {
                    break Action::Back;
                }
                if let Err(err) = input::navigation(key) {
                    execute!(io::stdout(), MoveToColumn(0), Clear(ClearType::CurrentLine))?;
                    return Err(err);
                }
                if key
                    .modifiers
                    .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                {
                    continue;
                }
                if let Some(n) = sel.action(key.code, editable) {
                    break n;
                }
            }
            Event::Resize(_, _) => {}
            _ => continue,
        }
        lines = draw(items, &sel, lines, editable)?;
    };
    execute!(io::stdout(), MoveToColumn(0), Clear(ClearType::CurrentLine))?;
    Ok(choice)
}

pub fn show_detail(load: impl FnOnce() -> Vec<String>) -> Result<()> {
    let _guard = raw()?;
    for line in load() {
        println!("{line}\r");
    }
    println!("{}\r", t("detail_keys"));
    loop {
        if let Event::Key(key) = event::read()? {
            if key.kind == KeyEventKind::Release {
                continue;
            }
            match key.code {
                KeyCode::Esc | KeyCode::Enter => return Ok(()),
                _ => input::navigation(key)?,
            }
        }
    }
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
