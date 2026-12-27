use serde::{Deserialize, Serialize};

/// A business entry from the dure.one directory (live API or local data).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct BusinessEntry {
    pub name: String,
    pub address: String,
    pub postcode: String,
    pub ksic_code: String,
    pub prdcat_id: String,
    pub logo_url: String,
    pub mycart_url: Option<String>,
    pub mycart_number: Option<String>,
}

/// One row from KR_industry_ksic11.json (KSIC-11 ndjson).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct IndustryCode {
    pub code: String,
    pub name: String,
    /// Full hierarchy path, levels separated by " > "
    pub path: String,
    pub ht_code: String,
}

impl IndustryCode {
    /// Top-level category name (first segment of path).
    pub fn top_level(&self) -> &str {
        self.path.split(" > ").next().unwrap_or(&self.name)
    }
}

/// One row from KR_product.json (product category ndjson).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProductCategory {
    pub prdcat_id: String,
    pub prdcat: String,
    pub subcat_id: String,
    pub category: String,
    pub full_path: String,
}
