use std::{io, time::Duration};

use crossterm::event::{self, Event, KeyCode, KeyEvent, KeyEventKind, KeyModifiers};

use crate::app::App;

const SEARCH_LIMIT: usize = 256;

pub enum Action {
    None,
    Redraw,
    Quit(u8),
}

pub fn poll(app: &mut App, timeout: Duration) -> io::Result<Action> {
    match read(timeout) {
        Ok(Some(Event::Resize(..))) => Ok(Action::Redraw),
        Ok(Some(Event::Key(key))) if key.kind != KeyEventKind::Release => Ok(handle_key(app, key)),
        Ok(_) => Ok(Action::None),
        Err(error) if error.kind() == io::ErrorKind::Interrupted => Ok(Action::None),
        Err(error) => Err(error),
    }
}

fn read(timeout: Duration) -> io::Result<Option<Event>> {
    if event::poll(timeout)? {
        event::read().map(Some)
    } else {
        Ok(None)
    }
}

fn handle_key(app: &mut App, key: KeyEvent) -> Action {
    let KeyEvent {
        code, modifiers, ..
    } = key;
    if code == KeyCode::Char('c') && modifiers.contains(KeyModifiers::CONTROL) {
        return Action::Quit(130);
    }
    if app.help {
        return match code {
            KeyCode::Esc | KeyCode::Char('?') => {
                app.help = false;
                Action::Redraw
            }
            KeyCode::Char('q') => Action::Quit(0),
            _ => Action::None,
        };
    }
    if app.searching() {
        match code {
            KeyCode::Esc => app.cancel_search(),
            KeyCode::Enter => app.apply_search(),
            KeyCode::Backspace => {
                let mut query = app.query().to_owned();
                query.pop();
                app.set_query(query);
            }
            KeyCode::Char('u') if modifiers.contains(KeyModifiers::CONTROL) => {
                app.set_query(String::new())
            }
            KeyCode::Char(ch)
                if !ch.is_control()
                    && !modifiers.intersects(
                        KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER,
                    )
                    && app.query().chars().count() < SEARCH_LIMIT =>
            {
                let mut query = app.query().to_owned();
                query.push(ch);
                app.set_query(query);
            }
            KeyCode::Up => app.navigate(-1, false),
            KeyCode::Down => app.navigate(1, false),
            KeyCode::PageUp => app.navigate(-1, true),
            KeyCode::PageDown => app.navigate(1, true),
            _ => return Action::None,
        }
        return Action::Redraw;
    }
    if modifiers.intersects(KeyModifiers::CONTROL | KeyModifiers::ALT | KeyModifiers::SUPER) {
        return Action::None;
    }
    match code {
        KeyCode::Char('q') => return Action::Quit(0),
        KeyCode::Char('?') => app.help = true,
        KeyCode::Char('p') => app.paused = !app.paused,
        KeyCode::Char('s') if app.view.has_processes() => app.cycle_sort(),
        KeyCode::Char('r') if app.view.has_processes() => app.reverse_sort(),
        KeyCode::Char('/') => app.begin_search(),
        KeyCode::Esc if !app.query().is_empty() => app.set_query(String::new()),
        KeyCode::Tab => app.cycle_view(modifiers.contains(KeyModifiers::SHIFT)),
        KeyCode::BackTab => app.cycle_view(true),
        KeyCode::Up | KeyCode::Char('k') => app.navigate(-1, false),
        KeyCode::Down | KeyCode::Char('j') => app.navigate(1, false),
        KeyCode::PageUp => app.navigate(-1, true),
        KeyCode::PageDown => app.navigate(1, true),
        _ => return Action::None,
    }
    Action::Redraw
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cli::Sort;

    #[test]
    fn global_shortcuts_are_text_while_searching_except_interrupt() {
        let mut app = App::new(Sort::Cpu);
        handle_key(
            &mut app,
            KeyEvent::new(KeyCode::Char('/'), KeyModifiers::NONE),
        );
        for ch in "pqrs?".chars() {
            assert!(matches!(
                handle_key(
                    &mut app,
                    KeyEvent::new(KeyCode::Char(ch), KeyModifiers::NONE)
                ),
                Action::Redraw
            ));
        }
        assert_eq!(app.query(), "pqrs?");
        assert!(!app.paused && !app.help);
        assert_eq!(app.sort, Sort::Cpu);
        assert!(matches!(
            handle_key(
                &mut app,
                KeyEvent::new(KeyCode::Char('c'), KeyModifiers::CONTROL)
            ),
            Action::Quit(130)
        ));
    }
}
