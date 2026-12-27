use crate::api_dure_directory::DirectoryDataCell;
use crate::models::directory::{BusinessEntry, IndustryCode, ProductCategory};
use eframe::egui::{self, Ui};
use egui_material3::{chip_set, elevated_card2, filter_chip, MaterialButton};

pub struct DureOneTab {
    /// Background-loaded directory data; None = not yet triggered.
    pub data_cell: Option<DirectoryDataCell>,
    /// Resolved data once loading completes.
    pub industry_codes: Vec<IndustryCode>,
    pub product_categories: Vec<ProductCategory>,
    pub entries: Vec<BusinessEntry>,
    /// Loading state
    pub loading: bool,
    pub load_error: Option<String>,
    /// Filter state
    pub selected_top_category: Option<String>,
    pub selected_prdcat: Option<String>,
    /// Address display (display-only for now)
    pub current_postcode: String,
    pub current_address: String,
}

impl Default for DureOneTab {
    fn default() -> Self {
        Self {
            data_cell: None,
            industry_codes: Vec::new(),
            product_categories: Vec::new(),
            entries: Vec::new(),
            loading: false,
            load_error: None,
            selected_top_category: None,
            selected_prdcat: None,
            current_postcode: String::new(),
            current_address: String::new(),
        }
    }
}

impl DureOneTab {
    /// Trigger background data load; call once from `update()` on first render.
    pub fn start_load(&mut self, ctx: &egui::Context) {
        if self.data_cell.is_none() && !self.loading {
            self.loading = true;
            self.data_cell =
                Some(crate::api_dure_directory::load_directory_async(ctx.clone()));
        }
    }

    /// Poll the data cell; resolve into local vecs when ready.
    pub fn poll(&mut self) {
        let cell = match &self.data_cell {
            Some(c) => c.clone(),
            None => return,
        };
        let mut guard = cell.lock().unwrap();
        if let Some(result) = guard.take() {
            self.loading = false;
            self.data_cell = None;
            match result {
                Ok(data) => {
                    self.industry_codes = data.industry_codes;
                    self.product_categories = data.product_categories;
                    self.entries = data.sample_entries;
                }
                Err(e) => {
                    self.load_error = Some(e);
                }
            }
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.start_load(ui.ctx());
        self.poll();

        // Address bar
        ui.horizontal(|ui| {
            let addr = if self.current_address.is_empty() {
                "주소 선택".to_string()
            } else {
                format!("{} {}", self.current_postcode, self.current_address)
            };
            if ui
                .add(MaterialButton::text(&addr))
                .on_hover_text("클릭하여 지역 변경")
                .clicked()
            {
                // shortcut: postcode picker not implemented, toggles placeholder
                self.current_address = "관악구 충용동".to_string();
                self.current_postcode = "08738".to_string();
            }
        });

        ui.separator();

        if self.loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("데이터 로딩 중...");
            });
            return;
        }

        if let Some(err) = &self.load_error {
            ui.colored_label(egui::Color32::RED, format!("로딩 실패: {err}"));
            if ui.button("재시도").clicked() {
                self.load_error = None;
            }
            return;
        }

        if self.industry_codes.is_empty() {
            ui.label("데이터 없음");
            return;
        }

        // 업종 (top-level KSIC category) filter chips
        ui.label("업종");
        let top_cats: Vec<String> = {
            let mut seen = std::collections::HashSet::new();
            self.industry_codes
                .iter()
                .map(|c| c.top_level().to_string())
                .filter(|s| seen.insert(s.clone()))
                .take(20)
                .collect()
        };

        egui::ScrollArea::horizontal()
            .id_salt("upjong_scroll")
            .show(ui, |ui| {
                chip_set(ui, |ui| {
                    for cat in &top_cats {
                        let mut sel = self.selected_top_category.as_deref() == Some(cat.as_str());
                        if ui.add(filter_chip(cat, &mut sel)).clicked() {
                            if sel {
                                self.selected_top_category = Some(cat.clone());
                                self.selected_prdcat = None;
                            } else {
                                self.selected_top_category = None;
                            }
                        }
                    }
                });
            });

        // Product category filter
        let prdcats: Vec<String> = {
            let mut seen = std::collections::HashSet::new();
            self.product_categories
                .iter()
                .map(|c| c.prdcat.clone())
                .filter(|s| seen.insert(s.clone()))
                .collect()
        };

        if !prdcats.is_empty() {
            ui.label("상품 카테고리");
            egui::ScrollArea::horizontal()
                .id_salt("prdcat_scroll")
                .show(ui, |ui| {
                    chip_set(ui, |ui| {
                        for cat in &prdcats {
                            let mut sel =
                                self.selected_prdcat.as_deref() == Some(cat.as_str());
                            if ui.add(filter_chip(cat, &mut sel)).clicked() {
                                if sel {
                                    self.selected_prdcat = Some(cat.clone());
                                } else {
                                    self.selected_prdcat = None;
                                }
                            }
                        }
                    });
                });
        }

        ui.separator();

        // Business card grid
        self.show_business_grid(ui);
    }

    fn show_business_grid(&mut self, ui: &mut Ui) {
        if self.entries.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.label("등록된 사업체가 없습니다.");
                ui.label("dure.one 검색 API 연동 후 표시됩니다.");
            });
            return;
        }

        let available = ui.available_width();
        let gutter = 8.0;
        let cols = if available > 600.0 { 3 } else { 2 };
        let card_w = (available - gutter * (cols as f32 + 1.0)) / cols as f32;

        egui::ScrollArea::vertical()
            .id_salt("biz_scroll")
            .show(ui, |ui| {
                let entries: Vec<_> = self.entries.clone();
                for chunk in entries.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(gutter, gutter);
                        for entry in chunk {
                            let entry = entry.clone();
                            let card = elevated_card2()
                                .header(&entry.name, Some(entry.address.as_str()))
                                .content(|ui| {
                                    ui.label(&entry.ksic_code);
                                })
                                .width(card_w)
                                .clickable(true);
                            if ui.add(card).clicked() {
                                self.on_entry_clicked(&entry);
                            }
                        }
                    });
                }
            });
    }

    fn on_entry_clicked(&self, entry: &BusinessEntry) {
        // Mycart tab opening is handled by the parent app via return value inspection.
        // For now log the selection.
        if entry.mycart_url.is_some() {
            log::info!("Selected mycart store: {}", entry.name);
        } else if entry.mycart_number.is_some() {
            log::info!("Selected chat store: {}", entry.name);
        }
    }
}
