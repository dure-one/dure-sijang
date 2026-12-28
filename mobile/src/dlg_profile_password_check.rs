// shortcut: no password verification against mycart API, unlock by name only
// upgrade when mycart credentials are introduced

use eframe::egui;
use egui_material3::dialog;
use std::cell::Cell;

#[derive(Default)]
pub struct DlgProfilePasswordCheck {
    pub open: bool,
    pub profile_name: String,
    pub error_message: String,
}

impl DlgProfilePasswordCheck {
    pub fn open(&mut self, profile_name: String) {
        self.profile_name = profile_name;
        self.error_message.clear();
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn set_error(&mut self, error: String) {
        self.error_message = error;
    }

    /// Returns Some(profile_name) when user confirms (no actual password verification).
    pub fn show(&mut self, ctx: &egui::Context) -> Option<String> {
        if !self.open {
            return None;
        }

        #[derive(Clone, Copy, PartialEq)]
        enum Action {
            None,
            Ok,
            Cancel,
        }
        let action = Cell::new(Action::None);

        let w = ctx.screen_rect().width();
        let h = ctx.screen_rect().height();
        let mut _open = true;

        dialog("dlg_profile_password_check", "프로필 열기", &mut _open)
            .min_width(350.0)
            .max_width(w - 80.0)
            .max_height(h - 80.0)
            .content(|ui, _| {
                ui.label(format!("프로필: {}", self.profile_name));
                ui.add_space(8.0);
                if !self.error_message.is_empty() {
                    ui.colored_label(
                        egui_material3::theme::get_global_color("error"),
                        &self.error_message,
                    );
                    ui.add_space(8.0);
                }
                ui.add_space(4.0);
            })
            .action("취소", || action.set(Action::Cancel))
            .primary_action("열기", || action.set(Action::Ok))
            .show(ctx);

        match action.get() {
            Action::Ok => Some(self.profile_name.clone()),
            Action::Cancel => {
                self.close();
                None
            }
            Action::None => None,
        }
    }
}
