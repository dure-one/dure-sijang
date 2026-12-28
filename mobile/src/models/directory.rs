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

/// Expanded v2 postcode record (fields match the JS expandV2 output).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PostcodeRecord {
    pub z: String,  // 우편번호
    pub s: String,  // 시도
    pub g: String,  // 시군구
    pub e: String,  // 읍면동
    pub r: String,  // 도로명
    pub u: String,  // 지하 여부 ("0"/"1")
    pub b: String,  // 건물 본번
    pub bs: String, // 건물 부번
    pub n: String,  // 건물명
    pub d: String,  // 지번 동
    pub ri: String, // 리
    pub h: String,  // 읍면
    pub m: String,  // 산 여부 ("0"/"1")
    pub l: String,  // 지번 본번
    pub ls: String, // 지번 부번
}

impl PostcodeRecord {
    pub fn road_addr(&self) -> String {
        let sub = if self.bs != "0" { format!("-{}", self.bs) } else { String::new() };
        let und = if self.u == "1" { "지하 ".to_string() } else { String::new() };
        let bnum = format!("{}{}{}", und, self.b, sub);
        [self.s.as_str(), &self.g, &self.e, &self.r, &bnum]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn lot_addr(&self) -> String {
        let sub = if self.ls != "0" { format!("-{}", self.ls) } else { String::new() };
        let mt = if self.m == "1" { "산" } else { "" };
        let lnum = format!("{}{}{}", mt, self.l, sub);
        [self.s.as_str(), &self.g, &self.e, &self.d, &self.ri, &lnum]
            .iter()
            .filter(|s| !s.is_empty())
            .copied()
            .collect::<Vec<_>>()
            .join(" ")
    }

    pub fn matches(&self, q: &str) -> bool {
        if q.is_empty() { return false; }
        self.z.contains(q)
            || self.r.to_lowercase().contains(q)
            || self.n.to_lowercase().contains(q)
            || self.d.to_lowercase().contains(q)
            || self.e.to_lowercase().contains(q)
    }
}

/// manifest.json: sido_key → list of sigungu names.
pub type PostcodeManifest = std::collections::HashMap<String, Vec<String>>;

/// One entry from index/postcode_business.json.
#[derive(Debug, Clone, Deserialize)]
pub struct PostcodeBusinessEntry {
    pub business_count: u32,
    pub lat: f64,
    pub lng: f64,
    pub categories: Vec<String>,
}

/// A postcode area nearby the user's selected postcode, sorted by haversine distance.
#[derive(Debug, Clone)]
pub struct NearbyPostcode {
    pub postcode: String,
    pub distance_km: f64,
    pub business_count: u32,
    pub lat: f64,
    pub lng: f64,
}
