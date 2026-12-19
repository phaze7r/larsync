use crate::router::Device;
use crate::theme::Theme;
use ratatui::crossterm::event::{KeyCode, KeyModifiers};

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Action {
    Test,
    Scan,
    Fix,
    Devices,
    Game,
    Undo,
}

impl Action {
    pub const ALL: [(char, Action); 6] = [
        ('t', Action::Test),
        ('s', Action::Scan),
        ('f', Action::Fix),
        ('d', Action::Devices),
        ('g', Action::Game),
        ('u', Action::Undo),
    ];

    pub fn from_key(key: char) -> Option<Action> {
        let key = key.to_ascii_lowercase();
        Self::ALL.iter().find(|(k, _)| *k == key).map(|(_, a)| *a)
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Tab {
    #[default]
    Devices,
    Scan,
    Test,
}

pub struct App {
    pub tab: Tab,
    pub theme: Theme,
    pub status: String,
    pub devices: Vec<Device>,
    pub quit: bool,
}

impl Default for App {
    fn default() -> Self {
        App {
            tab: Tab::default(),
            theme: Theme::default(),
            status: "Not connected to a router.".into(),
            devices: Vec::new(),
            quit: false,
        }
    }
}

impl App {
    pub fn on_key(&mut self, code: KeyCode, modifiers: KeyModifiers) {
        match code {
            KeyCode::Char('c') if modifiers.contains(KeyModifiers::CONTROL) => self.quit = true,
            KeyCode::Char('q') | KeyCode::Esc => self.quit = true,
            KeyCode::Char('1') => self.tab = Tab::Devices,
            KeyCode::Char('2') => self.tab = Tab::Scan,
            KeyCode::Char('3') => self.tab = Tab::Test,
            KeyCode::Char(c) => {
                if let Some(action) = Action::from_key(c) {
                    match action {
                        Action::Devices => self.tab = Tab::Devices,
                        Action::Scan => self.tab = Tab::Scan,
                        Action::Test => self.tab = Tab::Test,
                        _ => {}
                    }
                    self.status = format!("{action:?} is not built yet.");
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_button_key_reaches_its_action() {
        for (key, action) in Action::ALL {
            assert_eq!(Action::from_key(key), Some(action));
            assert_eq!(Action::from_key(key.to_ascii_uppercase()), Some(action));
        }
        assert_eq!(Action::from_key('x'), None);
    }

    #[test]
    fn number_and_action_keys_switch_tabs() {
        let mut app = App::default();
        assert_eq!(app.tab, Tab::Devices);
        for (key, tab) in [('2', Tab::Scan), ('3', Tab::Test), ('1', Tab::Devices)] {
            app.on_key(KeyCode::Char(key), KeyModifiers::NONE);
            assert_eq!(app.tab, tab);
        }
        for (key, tab) in [('s', Tab::Scan), ('t', Tab::Test), ('d', Tab::Devices)] {
            app.on_key(KeyCode::Char(key), KeyModifiers::NONE);
            assert_eq!(app.tab, tab);
            assert_eq!(
                app.status,
                format!("{:?} is not built yet.", Action::from_key(key).unwrap())
            );
        }
        app.on_key(KeyCode::Char('f'), KeyModifiers::NONE);
        assert_eq!(app.tab, Tab::Devices);
    }

    #[test]
    fn q_esc_and_ctrl_c_quit() {
        for (code, modifiers) in [
            (KeyCode::Char('q'), KeyModifiers::NONE),
            (KeyCode::Esc, KeyModifiers::NONE),
            (KeyCode::Char('c'), KeyModifiers::CONTROL),
        ] {
            let mut app = App::default();
            app.on_key(code, modifiers);
            assert!(app.quit);
        }
    }
}
