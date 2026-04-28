//! Distribution table parsing and `(target, backend)` lookup.

use std::env;

use super::super::feature::Backend;
use super::super::vars;

const DIST_TABLE: &str = include_str!("dist.txt");

#[derive(Debug, Clone)]
pub struct Dist {
    pub feature_set: String,
    pub target: String,
    pub url: String,
    pub sha256: String,
}

impl Dist {
    pub fn cache_filename(&self) -> String {
        let url_segment = self.url.rsplit('/').next().unwrap_or("dist.tar.zst");
        format!("{}-{url_segment}", self.feature_set)
    }
}

pub fn resolve(backend: Backend) -> Result<Dist, String> {
    let target =
        env::var("TARGET").map_err(|_| "TARGET environment variable is not set".to_owned())?;

    if let Some(custom_url) = vars::get(vars::PREBUILT_OVERRIDE_URL) {
        return Ok(Dist {
            feature_set: backend.feature_set().to_owned(),
            target,
            url: custom_url,
            sha256: String::new(),
        });
    }

    let primary = backend.feature_set();
    if let Some(dist) = lookup(&target, primary) {
        return Ok(dist);
    }

    if primary != "none" {
        if let Some(fallback) = lookup(&target, "none") {
            return Ok(fallback);
        }
    }

    Err(format!(
        "no prebuilt binary registered for target `{target}` with feature set `{primary}`"
    ))
}

fn lookup(target: &str, feature_set: &str) -> Option<Dist> {
    DIST_TABLE
        .lines()
        .filter_map(parse_line)
        .find(|d| d.target == target && d.feature_set == feature_set)
}

fn parse_line(line: &str) -> Option<Dist> {
    let line = line.trim();
    if line.is_empty() || line.starts_with('#') {
        return None;
    }
    let mut parts = line.split('\t');
    let feature_set = parts.next()?.trim().to_owned();
    let target = parts.next()?.trim().to_owned();
    let url = parts.next()?.trim().to_owned();
    let sha256 = parts.next()?.trim().to_owned();
    if feature_set.is_empty() || target.is_empty() || url.is_empty() || sha256.is_empty() {
        return None;
    }
    Some(Dist {
        feature_set,
        target,
        url,
        sha256,
    })
}
