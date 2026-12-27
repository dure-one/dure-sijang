use crate::models::directory::{BusinessEntry, IndustryCode, ProductCategory};
use std::sync::{Arc, Mutex};

pub struct DirectoryData {
    pub industry_codes: Vec<IndustryCode>,
    pub product_categories: Vec<ProductCategory>,
    /// Stub: live business entries come from the dure.one search API (not loaded here).
    pub sample_entries: Vec<BusinessEntry>,
}

/// Shared cell filled by the background loader; `None` = still loading.
pub type DirectoryDataCell = Arc<Mutex<Option<Result<DirectoryData, String>>>>;

/// Kick off a background thread that loads directory data and signals egui to repaint.
pub fn load_directory_async(ctx: eframe::egui::Context) -> DirectoryDataCell {
    let cell: DirectoryDataCell = Arc::new(Mutex::new(None));
    let cell2 = cell.clone();
    std::thread::spawn(move || {
        let result = load_directory_sync();
        *cell2.lock().unwrap() = Some(result.map_err(|e| e.to_string()));
        ctx.request_repaint();
    });
    cell
}

fn load_directory_sync() -> anyhow::Result<DirectoryData> {
    let industry_codes = load_industry_codes()?;
    let product_categories = load_product_categories()?;
    Ok(DirectoryData {
        industry_codes,
        product_categories,
        sample_entries: Vec::new(),
    })
}

#[cfg(debug_assertions)]
fn industry_codes_source() -> anyhow::Result<String> {
    let path = "reference/dure.one/web/public/data/KR_industry_ksic11.json";
    Ok(std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Cannot read {path}: {e}"))?)
}

#[cfg(not(debug_assertions))]
fn industry_codes_source() -> anyhow::Result<String> {
    let resp = ureq::get("https://dure.one/data/KR_industry_ksic11.json")
        .call()
        .map_err(|e| anyhow::anyhow!("HTTP: {e}"))?;
    Ok(resp.into_string()?)
}

#[cfg(debug_assertions)]
fn product_categories_source() -> anyhow::Result<String> {
    let path = "reference/dure.one/web/public/data/KR_product.json";
    Ok(std::fs::read_to_string(path)
        .map_err(|e| anyhow::anyhow!("Cannot read {path}: {e}"))?)
}

#[cfg(not(debug_assertions))]
fn product_categories_source() -> anyhow::Result<String> {
    let resp = ureq::get("https://dure.one/data/KR_product.json")
        .call()
        .map_err(|e| anyhow::anyhow!("HTTP: {e}"))?;
    Ok(resp.into_string()?)
}

fn load_industry_codes() -> anyhow::Result<Vec<IndustryCode>> {
    let text = industry_codes_source()?;
    let mut codes = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<IndustryCode>(line) {
            Ok(c) => codes.push(c),
            Err(e) => log::warn!("skip industry line: {e}"),
        }
    }
    // Deduplicate by code (ndjson has repeats for multi-ht_code entries)
    codes.dedup_by(|a, b| a.code == b.code);
    Ok(codes)
}

fn load_product_categories() -> anyhow::Result<Vec<ProductCategory>> {
    let text = product_categories_source()?;
    let mut cats = Vec::new();
    for line in text.lines() {
        let line = line.trim();
        if line.is_empty() {
            continue;
        }
        match serde_json::from_str::<ProductCategory>(line) {
            Ok(c) => cats.push(c),
            Err(e) => log::warn!("skip product line: {e}"),
        }
    }
    Ok(cats)
}
