use crate::{
    i18n::t,
    menu,
    ui::{self, Tone},
};
use anyhow::{bail, Result};
use crossterm::{
    cursor::MoveToColumn,
    event::{
        self, DisableBracketedPaste, EnableBracketedPaste, Event, KeyCode, KeyEvent, KeyEventKind,
        KeyModifiers,
    },
    execute, queue,
    terminal::{Clear, ClearType},
};
use std::{
    fmt,
    io::{self, IsTerminal, Write},
};
use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};
use zeroize::Zeroizing;

// Esc 只请求上一层处理返回。Ctrl+C 的取消错误一直传到命令入口。
#[derive(Debug)]
pub struct Back;
impl fmt::Display for Back {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(t("back"))
    }
}

pub fn navigation(key: KeyEvent) -> Result<()> {
    match key.code {
        KeyCode::Esc => bail!(Back),
        KeyCode::Char('c' | 'C') if control(key) => {
            bail!("{}", t("cancelled"))
        }
        _ => Ok(()),
    }
}

fn control(key: KeyEvent) -> bool {
    // 部分 Windows 键盘布局用 Ctrl+Alt 表示 AltGr，例如输入邮箱中的 @。
    key.modifiers.contains(KeyModifiers::CONTROL) && !key.modifiers.contains(KeyModifiers::ALT)
}

fn prefix(prompt: &str, cols: usize) -> String {
    let label = ui::fit(prompt, cols.saturating_sub(10));
    if label.is_empty() {
        if cols < 6 {
            ">".into()
        } else {
            "  > ".into()
        }
    } else {
        format!("  {label} > ")
    }
}

#[derive(Default)]
struct Editor {
    value: Zeroizing<String>,
    cursor: usize, // UTF-8 字节边界
}
impl Editor {
    fn left(&self) -> usize {
        self.value[..self.cursor]
            .char_indices()
            .next_back()
            .map_or(0, |(i, _)| i)
    }

    fn right(&self) -> usize {
        self.cursor
            + self.value[self.cursor..]
                .chars()
                .next()
                .map_or(0, char::len_utf8)
    }

    fn insert(&mut self, text: &str) {
        self.value.insert_str(self.cursor, text);
        self.cursor += text.len();
    }

    fn key(&mut self, key: KeyEvent) -> Result<bool> {
        navigation(key)?;
        let ctrl = control(key);
        match key.code {
            KeyCode::Enter => return Ok(true),
            KeyCode::Home => self.cursor = 0,
            KeyCode::End => self.cursor = self.value.len(),
            KeyCode::Left => self.cursor = self.left(),
            KeyCode::Right => self.cursor = self.right(),
            KeyCode::Backspace if self.cursor != 0 => {
                self.cursor = self.left();
                self.value.remove(self.cursor);
            }
            KeyCode::Delete if self.cursor < self.value.len() => {
                self.value.remove(self.cursor);
            }
            KeyCode::Char('a') if ctrl => self.cursor = 0,
            KeyCode::Char('e') if ctrl => self.cursor = self.value.len(),
            KeyCode::Char('u') if ctrl => {
                self.value.drain(..self.cursor);
                self.cursor = 0;
            }
            KeyCode::Char('k') if ctrl => self.value.truncate(self.cursor),
            KeyCode::Char('d') if ctrl && self.value.is_empty() => bail!("{}", t("cancelled")),
            KeyCode::Char(c) if !c.is_control() && !ctrl => {
                self.value.insert(self.cursor, c);
                self.cursor += c.len_utf8();
            }
            _ => {}
        }
        Ok(false)
    }

    // 只把可显示的一行写到终端，保留中文字符的实际列宽。隐藏输入不调用此方法。
    fn draw(&self, out: &mut impl Write, prompt: &str) -> Result<()> {
        let cols = ui::size().0;
        let label = prefix(prompt, cols);
        let available = cols.saturating_sub(label.width());
        let mut start = self.cursor;
        let mut width = 0;
        for (i, c) in self.value[..self.cursor].char_indices().rev() {
            let next = width + c.width().unwrap_or(0);
            if next > available {
                break;
            }
            start = i;
            width = next;
        }
        let after = &self.value[self.cursor..];
        let right = if width == available {
            String::new()
        } else {
            ui::fit(after, available - width)
        };
        queue!(out, MoveToColumn(0), Clear(ClearType::CurrentLine))?;
        write!(
            out,
            "{}{}{right}",
            Tone::Accent.paint(&label),
            &self.value[start..self.cursor]
        )?;
        queue!(out, MoveToColumn((label.width() + width) as u16))?;
        out.flush()?;
        Ok(())
    }
}

fn edit(out: &mut impl Write, prompt: &str, hidden: bool) -> Result<Zeroizing<String>> {
    let mut editor = Editor::default();
    // 长地址和警告必须完整可见，确认选项留在输入行。只刷新可见字段。
    let cols = ui::size().0;
    let prompt = if prompt.contains('\n') || prompt.width() + 10 > cols {
        let (message, suffix) = prompt
            .strip_suffix(" [y/N]")
            .map_or((prompt, ""), |s| (s, "[y/N]"));
        for line in ui::wrap(message, cols.saturating_sub(2)) {
            write!(out, "  {line}\r\n")?;
        }
        suffix
    } else {
        prompt
    };
    if hidden {
        write!(out, "{}", Tone::Accent.paint(&prefix(prompt, cols)))?;
        out.flush()?;
    } else {
        editor.draw(out, prompt)?;
    }
    loop {
        match event::read()? {
            Event::Key(key) if key.kind != KeyEventKind::Release => {
                if editor.key(key)? {
                    return Ok(editor.value);
                }
            }
            Event::Paste(text) => {
                let text = Zeroizing::new(text);
                let single = text.trim_end_matches(['\n', '\r']);
                if !single.chars().any(char::is_control) {
                    editor.insert(single);
                }
            }
            Event::Resize(..) => {}
            _ => continue,
        }
        if !hidden {
            editor.draw(out, prompt)?;
        }
    }
}

pub fn read(prompt: &str, hidden: bool) -> Result<Zeroizing<String>> {
    let _raw = menu::raw()?;
    let mut out: Box<dyn Write> =
        if (hidden && io::stderr().is_terminal()) || !io::stdout().is_terminal() {
            Box::new(io::stderr())
        } else {
            Box::new(io::stdout())
        };
    let paste = execute!(out, EnableBracketedPaste).is_ok();
    let result = edit(&mut out, prompt, hidden);
    if paste {
        let _ = execute!(out, DisableBracketedPaste);
    }
    writeln!(out, "\r")?;
    out.flush()?;
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn back_and_cancel_are_distinct() {
        let mut value = Editor::default();
        value.insert("demo");
        assert!(value.key(KeyCode::Esc.into()).unwrap_err().is::<Back>());
        let cancel = KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL);
        assert_eq!(value.key(cancel).unwrap_err().to_string(), t("cancelled"));
    }

    #[test]
    fn edit_unicode_without_splitting_characters() {
        let mut input = Editor::default();
        input.insert("本地A户");
        for code in [
            KeyCode::Left,
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Char('账'),
            KeyCode::Char('号'),
        ] {
            assert!(!input.key(code.into()).unwrap());
        }
        assert!(input.key(KeyCode::Enter.into()).unwrap());
        assert_eq!(&*input.value, "本地账号");
        input
            .key(KeyEvent::new(
                KeyCode::Char('@'),
                KeyModifiers::CONTROL | KeyModifiers::ALT,
            ))
            .unwrap();
        assert_eq!(&*input.value, "本地账号@");
    }
}
