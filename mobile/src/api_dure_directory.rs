use crate::models::directory::{IndustryCode, PostcodeBusinessEntry, PostcodeManifest, PostcodeRecord, ProductCategory};
use flate2::read::GzDecoder;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};
use std::io::Read;

const POSTCODE_CDN: &str = "https://cdn.jsdelivr.net/gh/nikescar/postcode-kr@release";

// ── v2 raw deserialization ─────────────────────────────────────────────────

#[derive(serde::Deserialize)]
struct RawRow {
    z: usize,
    e: Option<usize>,
    r: usize,
    u: Option<u8>,
    b: u32,
    bs: Option<u32>,
    n: Option<String>,
    d: usize,
    ri: Option<usize>,
    h: usize,
    m: Option<u8>,
    l: u32,
    ls: Option<u32>,
    g: Option<usize>,
}

#[derive(serde::Deserialize)]
struct RawMeta {
    z: Vec<String>,
    e: Vec<String>,
    r: Vec<String>,
    d: Vec<String>,
    ri: Vec<String>,
    h: Vec<String>,
    g: Option<Vec<String>>,
}

#[derive(serde::Deserialize)]
#[serde(untagged)]
enum PostcodePayload {
    V2 {
        #[allow(dead_code)]
        v: u8,
        sido: String,
        sigungu: Option<String>,
        meta: RawMeta,
        rows: Vec<RawRow>,
    },
    V1(Vec<PostcodeRecord>),
}

fn expand_v2(
    sido: &str,
    sigungu: &Option<String>,
    meta: &RawMeta,
    rows: &[RawRow],
) -> Vec<PostcodeRecord> {
    rows.iter()
        .map(|row| PostcodeRecord {
            z: meta.z[row.z].clone(),
            s: sido.to_string(),
            g: sigungu.clone().unwrap_or_else(|| {
                row.g
                    .and_then(|i| meta.g.as_ref()?.get(i).cloned())
                    .unwrap_or_default()
            }),
            e: row.e.map(|i| meta.e[i].clone()).unwrap_or_default(),
            r: meta.r[row.r].clone(),
            u: row.u.unwrap_or(0).to_string(),
            b: row.b.to_string(),
            bs: row.bs.unwrap_or(0).to_string(),
            n: row.n.clone().unwrap_or_default(),
            d: meta.d[row.d].clone(),
            ri: row.ri.map(|i| meta.ri[i].clone()).unwrap_or_default(),
            h: meta.h[row.h].clone(),
            m: row.m.unwrap_or(0).to_string(),
            l: row.l.to_string(),
            ls: row.ls.unwrap_or(0).to_string(),
        })
        .collect()
}

// ── Public sync fns (called by actors) ────────────────────────────────────

pub fn fetch_manifest() -> anyhow::Result<PostcodeManifest> {
    let resp = ureq::get(&format!("{POSTCODE_CDN}/manifest.json"))
        .call()
        .map_err(|e| anyhow::anyhow!("HTTP: {e}"))?;
    Ok(serde_json::from_reader(resp.into_reader())?)
}

pub fn fetch_sigungu(sido: &str, sigungu: &str) -> anyhow::Result<Vec<PostcodeRecord>> {
    let encoded = utf8_percent_encode(sigungu, NON_ALPHANUMERIC).to_string();
    let url = format!("{POSTCODE_CDN}/{sido}_{encoded}.json.gz");
    let resp = ureq::get(&url)
        .call()
        .map_err(|e| anyhow::anyhow!("HTTP: {e}"))?;
    let mut bytes = Vec::new();
    resp.into_reader().read_to_end(&mut bytes)?;
    let mut gz = GzDecoder::new(bytes.as_slice());
    let mut text = String::new();
    gz.read_to_string(&mut text)?;
    let payload: PostcodePayload = serde_json::from_str(&text)?;
    Ok(match payload {
        PostcodePayload::V2 { sido: s, sigungu: sg, meta, rows, .. } => {
            expand_v2(&s, &sg, &meta, &rows)
        }
        PostcodePayload::V1(records) => records,
    })
}

pub fn fetch_postcode_business(
) -> anyhow::Result<std::collections::HashMap<String, PostcodeBusinessEntry>> {
    let resp = ureq::get("https://dure.one/data/index/postcode_business.json")
        .call()
        .map_err(|e| anyhow::anyhow!("HTTP: {e}"))?;
    Ok(serde_json::from_reader(resp.into_reader())?)
}

// ── Industry / product category loaders ───────────────────────────────────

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

pub fn load_industry_codes_sync() -> anyhow::Result<Vec<IndustryCode>> {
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
    codes.dedup_by(|a, b| a.code == b.code);
    Ok(codes)
}

pub fn load_product_categories_sync() -> anyhow::Result<Vec<ProductCategory>> {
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

#[cfg(test)]
mod tests {
    use crate::models::directory::PostcodeRecord;

    #[test]
    fn test_road_addr_underground() {
        let r = PostcodeRecord {
            s: "서울특별시".into(),
            g: "관악구".into(),
            r: "신림로".into(),
            u: "1".into(),
            b: "123".into(),
            bs: "0".into(),
            z: "08738".into(),
            ..Default::default()
        };
        let addr = r.road_addr();
        assert!(addr.contains("지하 123"), "got: {addr}");
    }

    #[test]
    fn test_lot_addr_mountain() {
        let r = PostcodeRecord {
            m: "1".into(),
            l: "5".into(),
            ls: "0".into(),
            s: "강원".into(),
            ..Default::default()
        };
        assert!(r.lot_addr().contains("산5"));
    }

    #[test]
    fn test_matches() {
        let r = PostcodeRecord {
            r: "신림로".into(),
            z: "08738".into(),
            ..Default::default()
        };
        assert!(r.matches("신림"));
        assert!(!r.matches("강남"));
        assert!(!r.matches(""));
    }
}
