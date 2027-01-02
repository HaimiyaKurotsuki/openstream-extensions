use async_trait::async_trait;
use openstream_core::{
    api::{
        ExtError, ExtResult, FlowOutcome, Page,
        recipe::{RecipeManifest, RecipeStep, Setting},
    },
    recipe::{Documents, execute, load_manifest, resume},
};
use semver::Version;
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

const APP_VERSION: &str = "0.1.0";

struct FixtureDocuments {
    routes: BTreeMap<String, FixtureRoute>,
}

struct FixtureRoute {
    body: String,
    final_url: Option<String>,
    media_type: Option<String>,
    is_media: bool,
    is_hls: bool,
}

impl FixtureDocuments {
    fn from_fixtures(
        fixtures: Option<&serde_json::Map<String, Value>>,
        base: &Path,
    ) -> Result<Self, Box<dyn std::error::Error>> {
        let mut routes = BTreeMap::new();
        if let Some(fixtures) = fixtures {
            for (url, spec) in fixtures {
                let body = match spec.get("file").and_then(Value::as_str) {
                    Some(file) => fs::read_to_string(base.join("fixtures").join(file))?,
                    None => String::new(),
                };
                let media_type = spec
                    .get("media_type")
                    .and_then(Value::as_str)
                    .map(str::to_owned);
                let is_media = media_type
                    .as_deref()
                    .is_some_and(|value| value.starts_with("video/"));
                routes.insert(
                    url.clone(),
                    FixtureRoute {
                        body,
                        final_url: spec
                            .get("final_url")
                            .and_then(Value::as_str)
                            .map(str::to_owned),
                        media_type,
                        is_media,
                        is_hls: spec.get("is_hls").and_then(Value::as_bool).unwrap_or(false),
                    },
                );
            }
        }
        Ok(Self { routes })
    }
}

#[async_trait]
impl Documents for FixtureDocuments {
    async fn fetch(&self, url: &str) -> ExtResult<String> {
        self.routes
            .get(url)
            .map(|route| route.body.clone())
            .ok_or_else(|| ExtError::Http(format!("missing fixture for {url}")))
    }

    async fn fetch_page(&self, url: &str) -> ExtResult<Page> {
        let route = self
            .routes
            .get(url)
            .ok_or_else(|| ExtError::Http(format!("missing fixture for {url}")))?;
        Ok(Page {
            url: route.final_url.clone().unwrap_or_else(|| url.to_owned()),
            body: route.body.clone(),
            media_type: route.media_type.clone(),
            disposition: None,
            is_media: route.is_media,
            is_hls: route.is_hls,
        })
    }
}

fn recipes_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../recipes")
}

fn defaults(manifest: &RecipeManifest) -> BTreeMap<String, Value> {
    manifest
        .settings
        .iter()
        .map(|(key, setting)| {
            let value = match setting {
                Setting::String { default } | Setting::Enum { default, .. } => json!(default),
                Setting::Boolean { default } => json!(default),
                Setting::Number { default, .. } => json!(default),
                Setting::Strings { default } => json!(default),
                Setting::Object { default } => json!(default),
            };
            (key.clone(), value)
        })
        .collect()
}

fn merge_object(
    base: &mut serde_json::Map<String, Value>,
    overrides: &serde_json::Map<String, Value>,
) {
    for (key, value) in overrides {
        match (base.get_mut(key), value) {
            (Some(Value::Object(nested)), Value::Object(over)) => merge_object(nested, over),
            _ => {
                base.insert(key.clone(), value.clone());
            }
        }
    }
}

fn subset(expected: &Value, actual: &Value) -> bool {
    match (expected, actual) {
        (Value::Object(expected), Value::Object(actual)) => expected
            .iter()
            .all(|(key, value)| actual.get(key).is_some_and(|actual| subset(value, actual))),
        (Value::Array(expected), Value::Array(actual)) => {
            expected.len() == actual.len()
                && expected
                    .iter()
                    .zip(actual)
                    .all(|(expected, actual)| subset(expected, actual))
        }
        _ => expected == actual,
    }
}

async fn run_case(
    manifest: &RecipeManifest,
    case: &Value,
    documents: &FixtureDocuments,
) -> Result<(), String> {
    let mut values = defaults(manifest);
    if let Some(settings) = case.get("settings").and_then(Value::as_object) {
        for (key, value) in settings {
            match (values.get_mut(key), value) {
                (Some(Value::Object(base)), Value::Object(overrides)) => {
                    merge_object(base, overrides);
                }
                _ => {
                    values.insert(key.clone(), value.clone());
                }
            }
        }
    }
    let phase = case
        .get("phase")
        .and_then(Value::as_str)
        .unwrap_or("search");
    let steps: Vec<RecipeStep> = if phase == "search" {
        values.insert(
            "query".into(),
            case.get("query").cloned().unwrap_or(json!("")),
        );
        values.insert(
            "year".into(),
            case.get("year").cloned().unwrap_or(Value::Null),
        );
        values.insert("source".into(), json!(manifest.id));
        manifest.search.clone()
    } else {
        values.insert(
            "title".into(),
            case.get("title").cloned().unwrap_or(json!("")),
        );
        values.insert("url".into(), case.get("url").cloned().unwrap_or(json!("")));
        values.insert(
            "source".into(),
            case.get("source").cloned().unwrap_or(json!(manifest.id)),
        );
        manifest.resolve.clone()
    };
    let expect = case.get("expect").cloned().unwrap_or(json!({}));
    let result = execute(&steps, values, documents).await;
    if let Some(expected_error) = expect.get("error_contains").and_then(Value::as_str) {
        return match result {
            Err(error) if error.to_string().contains(expected_error) => Ok(()),
            Err(error) => Err(format!(
                "expected error containing {expected_error:?}, got {error}"
            )),
            Ok(_) => Err(format!(
                "expected error containing {expected_error:?}, got success"
            )),
        };
    }
    let mut output = result.map_err(|error| format!("unexpected error: {error}"))?;
    if let Some(expected_results) = expect.get("results") {
        let actual = serde_json::to_value(&output.results).map_err(|error| error.to_string())?;
        if !subset(expected_results, &actual) {
            return Err(format!(
                "results mismatch: expected {expected_results}, got {actual}"
            ));
        }
    }
    let expects_flow = expect.get("media").is_some() || expect.get("prompts").is_some();
    if !expects_flow {
        if output.flow.is_some() {
            return Err("unexpected flow outcome".into());
        }
        return Ok(());
    }
    if output.flow.is_none() {
        return Err("missing flow outcome".into());
    }
    let desired_choices: Vec<String> = case
        .get("choices")
        .and_then(Value::as_array)
        .map(|items| {
            items
                .iter()
                .filter_map(Value::as_str)
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default();
    let mut prompts = Vec::new();
    let media: Option<Value>;
    let mut choice_index = 0;
    loop {
        let flow = output.flow.clone().ok_or("missing flow outcome")?;
        match flow {
            FlowOutcome::Ready { request } => {
                media = Some(serde_json::to_value(request).map_err(|error| error.to_string())?);
                break;
            }
            FlowOutcome::Choice {
                prompt,
                continuation,
            } => {
                prompts.push(
                    prompt
                        .options
                        .iter()
                        .map(|option| option.label.clone())
                        .collect::<Vec<_>>(),
                );
                let desired = desired_choices
                    .get(choice_index)
                    .ok_or_else(|| format!("unexpected prompt {:?}", prompt))?;
                choice_index += 1;
                let option = prompt
                    .options
                    .iter()
                    .find(|option| &option.label == desired)
                    .ok_or_else(|| format!("missing choice {desired:?} in {:?}", prompt.options))?;
                let next = resume(continuation, &option.id, documents)
                    .await
                    .map_err(|error| error.to_string())?;
                output.flow = Some(next);
            }
            FlowOutcome::Cancelled => return Err("cancelled".into()),
        }
    }
    if let Some(expected_prompts) = expect.get("prompts") {
        let actual = serde_json::to_value(&prompts).map_err(|error| error.to_string())?;
        if &actual != expected_prompts {
            return Err(format!(
                "prompts mismatch: expected {expected_prompts}, got {actual}"
            ));
        }
    }
    if let Some(expected_media) = expect.get("media") {
        let actual = media.ok_or("missing media request")?;
        if !subset(expected_media, &actual) {
            return Err(format!(
                "media mismatch: expected {expected_media}, got {actual}"
            ));
        }
    }
    Ok(())
}

async fn run_recipe(recipe_id: &str) -> Result<(), Box<dyn std::error::Error>> {
    let root = recipes_root();
    let base = root.join(recipe_id).join("tests");
    let manifest_text = fs::read_to_string(root.join(recipe_id).join("manifest.json"))?;
    let manifest = load_manifest(&manifest_text, &Version::parse(APP_VERSION)?)?;
    assert_eq!(manifest.id, recipe_id);
    assert!(manifest.update_url.is_some(), "missing updateUrl");
    let cases: Value = serde_json::from_str(&fs::read_to_string(base.join("cases.json"))?)?;
    let documents =
        FixtureDocuments::from_fixtures(cases.get("fixtures").and_then(Value::as_object), &base)
            .map_err(|error| error.to_string())?;
    let list = cases
        .get("cases")
        .and_then(Value::as_array)
        .ok_or("cases.json missing cases array")?;
    for case in list {
        let name = case
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("unnamed");
        run_case(&manifest, case, &documents)
            .await
            .map_err(|error| format!("{recipe_id}::{name}: {error}"))?;
    }
    Ok(())
}

#[tokio::test]
async fn embedded_manifests_validate_and_match_catalog() -> Result<(), Box<dyn std::error::Error>> {
    let root = recipes_root();
    let catalog: Vec<Value> = serde_json::from_str(openstream_extensions_bundle::CATALOG)?;
    assert!(!catalog.is_empty());
    let version = Version::parse(APP_VERSION)?;
    for manifest_text in openstream_extensions_bundle::DEFAULT_RECIPES {
        let manifest = load_manifest(manifest_text, &version)?;
        let entry = catalog
            .iter()
            .find(|entry| entry["id"] == manifest.id)
            .ok_or_else(|| format!("catalog missing {}", manifest.id))?;
        assert_eq!(entry["version"], manifest.version.to_string());
        assert_eq!(
            entry["manifestUrl"],
            manifest.update_url.clone().unwrap_or_default()
        );
        let disk = fs::read_to_string(root.join(&manifest.id).join("manifest.json"))?;
        assert_eq!(&disk, *manifest_text);
    }
    Ok(())
}

#[tokio::test]
async fn recipe_cases_pass_offline() -> Result<(), Box<dyn std::error::Error>> {
    let root = recipes_root();
    for entry in fs::read_dir(&root)? {
        let path = entry?.path();
        if !path.is_dir() || !path.join("tests/cases.json").exists() {
            continue;
        }
        let id = path
            .file_name()
            .and_then(|name| name.to_str())
            .ok_or("invalid recipe directory")?;
        run_recipe(id).await?;
    }
    Ok(())
}
