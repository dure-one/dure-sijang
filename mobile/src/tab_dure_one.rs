use crate::models::directory::NearbyPostcode;
use crate::viewmodel::{
    directory::{DirectoryCommand, DirectoryViewModel},
    postcode::{PostcodeCommand, PostcodeViewModel},
};
use eframe::egui::{self, Ui};
use egui_material3::{elevated_card2, select, MaterialButton, SelectVariant};

const SIDO_LIST: &[(&str, &str)] = &[
    ("gangwon", "강원특별자치도"),
    ("gyeonggi", "경기도"),
    ("gyeongnam", "경상남도"),
    ("gyeongbuk", "경상북도"),
    ("daegu", "대구광역시"),
    ("daejeon", "대전광역시"),
    ("busan", "부산광역시"),
    ("seoul", "서울특별시"),
    ("sejong", "세종특별자치시"),
    ("ulsan", "울산광역시"),
    ("incheon", "인천광역시"),
    ("jeonnam-gwangju", "전남광주통합특별시"),
    ("jeonbuk", "전북특별자치도"),
    ("jeju", "제주특별자치도"),
    ("chungnam", "충청남도"),
    ("chungbuk", "충청북도"),
];

pub struct DureOneTab {
    pub postcode_vm: PostcodeViewModel,
    pub directory_vm: DirectoryViewModel,
    pub picker_open: bool,
    pub sido_idx: Option<usize>,
    pub sigungu_idx: Option<usize>,
    pub search_query: String,
    /// Indices into postcode_vm.records matching the current search query.
    pub search_results: Vec<usize>,
    pub current_postcode: String,
    pub current_address: String,
    pub nearby_postcodes: Vec<NearbyPostcode>,
    pub last_computed_postcode: String,
    pub search_radius_km: f64,
}

impl DureOneTab {
    pub fn new(ctx: &egui::Context) -> Self {
        Self {
            postcode_vm: PostcodeViewModel::new(ctx.clone()),
            directory_vm: DirectoryViewModel::new(ctx.clone()),
            picker_open: false,
            sido_idx: None,
            sigungu_idx: None,
            search_query: String::new(),
            search_results: Vec::new(),
            current_postcode: String::new(),
            current_address: String::new(),
            nearby_postcodes: Vec::new(),
            last_computed_postcode: String::new(),
            search_radius_km: 3.0,
        }
    }

    pub fn show(&mut self, ui: &mut Ui) {
        self.postcode_vm.sync_state();
        self.directory_vm.sync_state();

        if self.postcode_vm.manifest.is_none() && !self.postcode_vm.manifest_loading {
            self.postcode_vm.send(PostcodeCommand::LoadManifest);
        }
        if self.directory_vm.postcode_business.is_empty() && !self.directory_vm.is_loading {
            self.directory_vm.send(DirectoryCommand::LoadPostcodeBusiness);
        }
        if !self.current_postcode.is_empty()
            && !self.directory_vm.postcode_business.is_empty()
            && self.last_computed_postcode != self.current_postcode
        {
            self.recompute_nearby();
        }

        self.show_address_bar(ui);

        if self.picker_open {
            self.show_postcode_picker(ui);
        }

        ui.separator();
        self.show_business_grid(ui);
    }

    fn show_address_bar(&mut self, ui: &mut Ui) {
        let label = if self.current_address.is_empty() {
            "주소 선택".to_string()
        } else {
            format!("{} {}", self.current_postcode, self.current_address)
        };
        if ui
            .add(MaterialButton::text(&label))
            .on_hover_text("클릭하여 지역 변경")
            .clicked()
        {
            self.picker_open = !self.picker_open;
        }
    }

    fn show_postcode_picker(&mut self, ui: &mut Ui) {
        ui.group(|ui| {
            ui.horizontal(|ui| {
                // ── Sido select ──
                let prev_sido = self.sido_idx;
                let sido_w = SIDO_LIST
                    .iter()
                    .enumerate()
                    .fold(
                        select(&mut self.sido_idx)
                            .variant(SelectVariant::Filled)
                            .label("시/도")
                            .width(180.0),
                        |w, (i, (_, n))| w.option(i, *n),
                    );
                ui.add(sido_w);

                if self.sido_idx != prev_sido {
                    self.sigungu_idx = None;
                    self.search_query = String::new();
                    self.search_results = Vec::new();
                }

                ui.add_space(8.0);

                // ── Sigungu select ──
                let sigungu_list = self
                    .sido_idx
                    .and_then(|i| SIDO_LIST.get(i))
                    .and_then(|(key, _)| {
                        self.postcode_vm.manifest.as_ref()?.get(*key).cloned()
                    })
                    .unwrap_or_default();

                let prev_sg = self.sigungu_idx;
                let enabled = !sigungu_list.is_empty();
                ui.add_enabled_ui(enabled, |ui| {
                    let sg_w = sigungu_list
                        .iter()
                        .enumerate()
                        .fold(
                            select(&mut self.sigungu_idx)
                                .variant(SelectVariant::Filled)
                                .label("시/군/구")
                                .width(180.0)
                                .placeholder("선택"),
                            |w, (i, s)| w.option(i, s.as_str()),
                        );
                    ui.add(sg_w);
                });

                if self.sigungu_idx != prev_sg {
                    if let (Some(si), Some(sg_i)) = (self.sido_idx, self.sigungu_idx) {
                        if let (Some((sido_key, _)), Some(sg_name)) =
                            (SIDO_LIST.get(si), sigungu_list.get(sg_i))
                        {
                            if !self.postcode_vm.is_loaded(sido_key, sg_name) {
                                self.postcode_vm.send(PostcodeCommand::LoadSigungu {
                                    sido: sido_key.to_string(),
                                    sigungu: sg_name.clone(),
                                });
                            }
                        }
                    }
                }
            });

            ui.add_space(4.0);

            // ── Search field ──
            let search_enabled = !self.postcode_vm.records.is_empty();
            ui.add_enabled_ui(search_enabled, |ui| {
                let prev_q = self.search_query.clone();
                ui.add(
                    egui::TextEdit::singleline(&mut self.search_query)
                        .hint_text("도로명, 동명, 건물명, 우편번호 입력...")
                        .desired_width(ui.available_width()),
                );
                if self.search_query != prev_q {
                    self.update_search_results();
                }
            });

            ui.add_space(4.0);

            let status = self.picker_status();
            ui.label(egui::RichText::new(status).weak());

            self.show_postcode_results(ui);
        });
    }

    fn picker_status(&self) -> String {
        if self.postcode_vm.manifest_loading {
            return "목록 로딩 중...".into();
        }
        if let Some(e) = &self.postcode_vm.manifest_error {
            return format!("매니페스트 오류: {e}");
        }
        if self.postcode_vm.records_loading {
            return "주소 데이터 로딩 중...".into();
        }
        if let Some(e) = &self.postcode_vm.records_error {
            return format!("오류: {e}");
        }
        if !self.postcode_vm.records.is_empty() && self.search_query.is_empty() {
            return format!(
                "{}개 주소 로드 완료. 검색어를 입력하세요.",
                self.postcode_vm.records.len()
            );
        }
        if !self.search_results.is_empty() {
            let n = self.search_results.len();
            return format!(
                "{}개 결과{}",
                n,
                if n > 100 { " (상위 100개 표시)" } else { "" }
            );
        }
        if !self.postcode_vm.records.is_empty() {
            return "검색 결과가 없습니다.".into();
        }
        "시/도 → 시/군/구를 선택하세요.".into()
    }

    fn show_postcode_results(&mut self, ui: &mut Ui) {
        if self.search_results.is_empty() {
            return;
        }
        let top: Vec<usize> = self.search_results.iter().take(100).copied().collect();
        egui::ScrollArea::vertical()
            .id_salt("postcode_results")
            .max_height(240.0)
            .show(ui, |ui| {
                for idx in top {
                    let rec = &self.postcode_vm.records[idx];
                    let zip = rec.z.clone();
                    let road = rec.road_addr();
                    let lot = rec.lot_addr();
                    let bld = rec.n.clone();

                    let frame = egui::Frame::group(ui.style())
                        .inner_margin(egui::Margin::symmetric(8_i8, 6_i8));
                    let resp = frame.show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.label(egui::RichText::new(&zip).strong().size(16.0));
                        ui.label(egui::RichText::new(format!("도로명  {road}")).size(12.0));
                        ui.label(
                            egui::RichText::new(format!("지번    {lot}")).size(11.0).weak(),
                        );
                        if !bld.is_empty() {
                            ui.label(egui::RichText::new(format!("건물  {bld}")).size(11.0));
                        }
                    });

                    if ui
                        .interact(
                            resp.response.rect,
                            resp.response.id.with("click"),
                            egui::Sense::click(),
                        )
                        .clicked()
                    {
                        self.current_postcode = zip;
                        self.current_address = road;
                        self.nearby_postcodes.clear();
                        self.search_radius_km = 3.0;
                        self.picker_open = false;
                    }

                    ui.add_space(4.0);
                }
            });
    }

    fn update_search_results(&mut self) {
        let q = self.search_query.to_lowercase();
        if q.is_empty() {
            self.search_results.clear();
            return;
        }
        self.search_results = self
            .postcode_vm
            .records
            .iter()
            .enumerate()
            .filter(|(_, r)| r.matches(&q))
            .take(300)
            .map(|(i, _)| i)
            .collect();
    }

    fn show_business_grid(&mut self, ui: &mut Ui) {
        if self.directory_vm.is_loading {
            ui.horizontal(|ui| {
                ui.spinner();
                ui.label("데이터 로딩 중...");
            });
            return;
        }
        if let Some(err) = self.directory_vm.error.clone() {
            ui.colored_label(egui::Color32::RED, format!("로딩 실패: {err}"));
            if ui.button("재시도").clicked() {
                self.directory_vm.error = None;
                self.directory_vm.send(DirectoryCommand::LoadPostcodeBusiness);
            }
            return;
        }

        // ── Debug info panel ──────────────────────────────────────────────────
        {
            let map_size = self.directory_vm.postcode_business.len();
            let in_map = self.directory_vm.postcode_business.contains_key(&self.current_postcode);
            let sample: Vec<&String> =
                self.directory_vm.postcode_business.keys().take(3).collect();
            ui.collapsing("🔍 debug", |ui| {
                ui.label(format!("postcode_business 크기: {map_size}"));
                ui.label(format!("current_postcode: '{}'", self.current_postcode));
                ui.label(format!("postcode in map: {in_map}"));
                ui.label(format!("search_radius_km: {:.0}", self.search_radius_km));
                ui.label(format!("last_computed: '{}'", self.last_computed_postcode));
                ui.label(format!("nearby count: {}", self.nearby_postcodes.len()));
                ui.label(format!("map sample keys: {sample:?}"));
            });
        }
        // ──────────────────────────────────────────────────────────────────────

        if self.current_postcode.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.label("주소를 선택하면 근처 사업체 지역이 표시됩니다.");
            });
            return;
        }

        if self.nearby_postcodes.is_empty() && !self.directory_vm.postcode_business.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.label(format!(
                    "반경 {}km 내 사업체 지역이 없습니다.",
                    self.search_radius_km as u32
                ));
            });
            return;
        }

        if self.nearby_postcodes.is_empty() {
            ui.vertical_centered(|ui| {
                ui.add_space(32.0);
                ui.spinner();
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
                for chunk in self.nearby_postcodes.chunks(cols) {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = egui::vec2(gutter, gutter);
                        for area in chunk {
                            let dist = format!("{:.1} km", area.distance_km);
                            let biz = format!("사업체 {}개", area.business_count);
                            let card = elevated_card2()
                                .header(&area.postcode, Some(dist.as_str()))
                                .content(|ui| {
                                    ui.label(&biz);
                                })
                                .width(card_w)
                                .clickable(false);
                            ui.add(card);
                        }
                    });
                }
            });

        let expand_label =
            format!("더 넓게 보기 ({}km → {}km)", self.search_radius_km as u32, self.search_radius_km as u32 + 3);
        if ui.button(expand_label).clicked() {
            self.search_radius_km += 3.0;
            self.recompute_nearby();
        }
    }

    fn recompute_nearby(&mut self) {
        // Always mark as computed to prevent per-frame re-triggering even on early return.
        self.last_computed_postcode = self.current_postcode.clone();

        let origin = match self.directory_vm.postcode_business.get(&self.current_postcode) {
            Some(e) => {
                log::info!(
                    "[nearby] origin postcode={} lat={:.4} lng={:.4} map_size={}",
                    self.current_postcode, e.lat, e.lng,
                    self.directory_vm.postcode_business.len()
                );
                (e.lat, e.lng)
            }
            None => {
                log::info!(
                    "[nearby] postcode '{}' NOT found in postcode_business map (size={}). \
                     first 5 keys: {:?}",
                    self.current_postcode,
                    self.directory_vm.postcode_business.len(),
                    self.directory_vm.postcode_business.keys().take(5).collect::<Vec<_>>()
                );
                return;
            }
        };
        // Auto-expand radius in +3km steps until we find at least one result (max 30km).
        loop {
            let radius = self.search_radius_km;
            let mut nearby: Vec<NearbyPostcode> = self
                .directory_vm
                .postcode_business
                .iter()
                .filter_map(|(postcode, entry)| {
                    let d = haversine_km(origin.0, origin.1, entry.lat, entry.lng);
                    if d <= radius {
                        Some(NearbyPostcode {
                            postcode: postcode.clone(),
                            distance_km: d,
                            business_count: entry.business_count,
                            lat: entry.lat,
                            lng: entry.lng,
                        })
                    } else {
                        None
                    }
                })
                .collect();
            nearby.sort_by(|a, b| {
                a.distance_km
                    .partial_cmp(&b.distance_km)
                    .unwrap_or(std::cmp::Ordering::Equal)
            });
            nearby.truncate(50);
            log::info!(
                "[nearby] radius={:.0}km → {} results",
                radius, nearby.len()
            );
            if !nearby.is_empty() || radius >= 30.0 {
                self.nearby_postcodes = nearby;
                break;
            }
            self.search_radius_km += 3.0;
        }
    }
}

fn haversine_km(lat1: f64, lng1: f64, lat2: f64, lng2: f64) -> f64 {
    const R: f64 = 6371.0;
    let dlat = (lat2 - lat1).to_radians();
    let dlng = (lng2 - lng1).to_radians();
    let a = (dlat / 2.0).sin().powi(2)
        + lat1.to_radians().cos() * lat2.to_radians().cos() * (dlng / 2.0).sin().powi(2);
    2.0 * R * a.sqrt().asin()
}
