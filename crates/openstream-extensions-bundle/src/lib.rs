//! Default recipe data distributed with OpenStream.

/// The catalog shipped with this bundle.
pub const CATALOG: &str = include_str!("../../../recipes/catalog.json");

/// Recipe manifests embedded in the application build.
pub const DEFAULT_RECIPES: &[&str] = &[
    include_str!("../../../recipes/yts/manifest.json"),
    include_str!("../../../recipes/moviesda/manifest.json"),
    include_str!("../../../recipes/isaidub/manifest.json"),
    include_str!("../../../recipes/dubbed/manifest.json"),
];

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::Value;
    use std::collections::BTreeMap;

    #[test]
    fn catalog_matches_embedded_recipes() -> Result<(), Box<dyn std::error::Error>> {
        let catalog: Vec<Value> = serde_json::from_str(CATALOG)?;
        let mut listed = BTreeMap::new();
        for entry in catalog {
            let id = entry["id"].as_str().ok_or("catalog entry has no id")?;
            let version = entry["version"]
                .as_str()
                .ok_or("catalog entry has no version")?;
            assert!(listed.insert(id.to_owned(), version.to_owned()).is_none());
        }
        let mut embedded = BTreeMap::new();
        for manifest in DEFAULT_RECIPES {
            let entry: Value = serde_json::from_str(manifest)?;
            let id = entry["id"].as_str().ok_or("manifest has no id")?;
            let version = entry["version"].as_str().ok_or("manifest has no version")?;
            assert!(embedded.insert(id.to_owned(), version.to_owned()).is_none());
        }
        assert_eq!(listed, embedded);
        Ok(())
    }
}
