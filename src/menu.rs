use crate::{i18n::t, line};
use anyhow::Result;
use crossterm::{
    cursor::{Hide, MoveToColumn, MoveUp, Show},
    event::{self, Event, KeyCode, KeyEventKind, KeyModifiers},
    execute, queue,
    style::{Attribute, SetAttribute},
    terminal::{self, Clear, ClearType},
};
use std::{
    io::{self, IsTerminal, Write},
    time::Duration,
};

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

fn draw(items: &[String], ids: &[u64], selected: usize, redraw: bool) -> Result<()> {
    let mut out = io::stdout().lock();
    if redraw {
        queue!(out, MoveUp(items.len() as u16), MoveToColumn(0))?;
    }
    for (index, title) in items.iter().enumerate() {
        queue!(out, Clear(ClearType::CurrentLine))?;
        if index == selected {
            queue!(out, SetAttribute(Attribute::Reverse))?;
        }
        write!(
            out,
            " {} {:>2}. {} ",
            if index == selected { "›" } else { " " },
            ids[index],
            title
        )?;
        queue!(out, SetAttribute(Attribute::Reset))?;
        write!(out, "\r\n")?;
    }
    queue!(out, Clear(ClearType::CurrentLine))?;
    write!(out, " {}", t("keys"))?;
    out.flush()?;
    Ok(())
}

// 返回从 1 开始的编号。0 和 Esc 都返回上一级。
pub fn interactive() -> bool {
    io::stdin().is_terminal() && io::stdout().is_terminal()
}
pub fn choose(items: &[String], initial: usize) -> Result<usize> {
    let ids: Vec<u64> = (1..=items.len() as u64).collect();
    numbered(items, &ids, initial)
}
pub fn numbered(items: &[String], ids: &[u64], initial: usize) -> Result<usize> {
    if !interactive() {
        for (i, title) in items.iter().enumerate() {
            println!("  {:>2}. {title}", ids[i]);
        }
        println!("   0. {}", t("back"));
        let input = line("")?;
        if input.is_empty() || input == "0" {
            return Ok(0);
        }
        let n = input.parse::<u64>()?;
        let index = ids
            .iter()
            .position(|v| *v == n)
            .ok_or_else(|| anyhow::anyhow!("{}", t("menu_number")))?;
        return Ok(index + 1);
    }
    let _guard = raw()?;
    execute!(io::stdout(), Hide)?;
    let mut pos = initial;
    draw(items, ids, pos, false)?;
    let choice = loop {
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        match key.code {
            KeyCode::Up => pos = (pos + items.len() - 1) % items.len(),
            KeyCode::Down => pos = (pos + 1) % items.len(),
            KeyCode::Enter => break pos + 1,
            KeyCode::Esc | KeyCode::Char('0') => break 0,
            KeyCode::Char('c') if key.modifiers.contains(KeyModifiers::CONTROL) => {
                anyhow::bail!("{}", t("cancelled"))
            }
            KeyCode::Char(digit) if digit.is_ascii_digit() => {
                let mut prefix = digit.to_string();
                while ids.iter().any(|id| {
                    let s = id.to_string();
                    s.starts_with(&prefix) && s.len() > prefix.len()
                }) && event::poll(Duration::from_millis(550))?
                {
                    if let Event::Key(key) = event::read()? {
                        if key.kind == KeyEventKind::Release {
                            continue;
                        }
                        match key.code {
                            KeyCode::Char(next) if next.is_ascii_digit() => prefix.push(next),
                            KeyCode::Esc => return Ok(0),
                            KeyCode::Enter => break,
                            _ => break,
                        }
                    }
                }
                if let Some(index) = ids.iter().position(|id| id.to_string() == prefix) {
                    pos = index;
                    draw(items, ids, pos, true)?;
                    break index + 1;
                }
            }
            _ => continue,
        }
        draw(items, ids, pos, true)?;
    };
    execute!(io::stdout(), MoveToColumn(0), Clear(ClearType::CurrentLine))?;
    Ok(choice)
}
