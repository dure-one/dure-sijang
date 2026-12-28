use eframe::egui;
use egui_material3::dialog;
use std::cell::Cell;

#[derive(Default)]
pub struct DlgProfileDelete {
    pub open: bool,
    pub profile_name: String,
    pub error_message: String,
}

impl DlgProfileDelete {
    pub fn open(&mut self, profile_name: String) {
        self.profile_name = profile_name;
        self.error_message.clear();
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    /// Returns true if deletion was confirmed and successful.
    pub fn show(&mut self, ctx: &egui::Context) -> bool {
        if !self.open {
            return false;
        }

        #[derive(Clone, Copy, PartialEq)]
        enum Action {
            None,
            Confirm,
            Cancel,
        }
        let action = Cell::new(Action::None);

        let w = ctx.screen_rect().width();
        let h = ctx.screen_rect().height();

        let profile_name = self.profile_name.clone();
        let error_message = self.error_message.clone();

        dialog("dlg_profile_delete", "프로필 삭제", &mut self.open)
            .min_width(350.0)
            .max_width(w - 80.0)
            .max_height(h - 80.0)
            .content(move |ui, _| {
                if !error_message.is_empty() {
                    ui.colored_label(
                        egui_material3::theme::get_global_color("error"),
                        &error_message,
                    );
                    ui.add_space(8.0);
                }
                ui.label(format!("삭제할 프로필: {}", profile_name));
                ui.add_space(8.0);
                ui.colored_label(
                    egui_material3::theme::get_global_color("error"),
                    "이 작업은 되돌릴 수 없습니다.",
                );
                ui.add_space(12.0);
            })
            .action("취소", || action.set(Action::Cancel))
            .primary_action("삭제", || action.set(Action::Confirm))
            .show(ctx);

        match action.get() {
            Action::Confirm => {
                match crate::calc_profile::ProfileManager::delete_profile(&self.profile_name) {
                    Ok(_) => {
                        self.close();
                        true
                    }
                    Err(e) => {
                        self.error_message = e.to_string();
                        false
                    }
                }
            }
            Action::Cancel => {
                self.close();
                false
            }
            Action::None => false,
        }
    }
}
