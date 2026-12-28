use eframe::egui;
use egui_material3::{dialog, MaterialInput};
use std::cell::Cell;

#[derive(Default)]
pub struct DlgProfileCreate {
    pub open: bool,
    pub profile_name: String,
    pub error_message: String,
}

impl DlgProfileCreate {
    pub fn open(&mut self) {
        self.profile_name.clear();
        self.error_message.clear();
        self.open = true;
    }

    pub fn close(&mut self) {
        self.open = false;
    }

    pub fn set_error(&mut self, error: String) {
        self.error_message = error;
    }

    /// Returns Some(profile_name) when user confirms creation.
    pub fn show(&mut self, ctx: &egui::Context) -> Option<String> {
        if !self.open {
            return None;
        }

        #[derive(Clone, Copy, PartialEq)]
        enum Action {
            None,
            Submit,
            Cancel,
        }
        let action = Cell::new(Action::None);

        let w = ctx.screen_rect().width();
        let h = ctx.screen_rect().height();
        let mut _open = true;
        let profile_name = self.profile_name.clone();

        dialog("dlg_profile_create", "프로필 만들기", &mut _open)
            .min_width(360.0)
            .max_width(w - 80.0)
            .max_height(h - 80.0)
            .content(|ui, _| {
                if !self.error_message.is_empty() {
                    ui.colored_label(
                        egui_material3::theme::get_global_color("error"),
                        &self.error_message,
                    );
                    ui.add_space(8.0);
                }
                ui.label("프로필 이름");
                ui.add(
                    MaterialInput::filled(&mut self.profile_name)
                        .placeholder("my-profile"),
                );
                ui.add_space(4.0);
                ui.label(
                    egui::RichText::new("영문, 숫자, -, _ 사용 가능 (최대 64자)")
                        .small()
                        .color(egui_material3::theme::get_global_color("onSurfaceVariant")),
                );
                ui.add_space(12.0);
            })
            .action("취소", || action.set(Action::Cancel))
            .primary_action("만들기", || {
                if !profile_name.is_empty() {
                    action.set(Action::Submit);
                }
            })
            .show(ctx);

        match action.get() {
            Action::Submit => {
                if let Err(e) =
                    crate::calc_profile::ProfileManager::validate_name(&self.profile_name)
                {
                    self.error_message = e.to_string();
                    return None;
                }
                Some(self.profile_name.clone())
            }
            Action::Cancel => {
                self.close();
                None
            }
            Action::None => None,
        }
    }
}
