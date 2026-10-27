//! # Aether OpenAPI v3.1 Spec Generator
//!
//! Generates full OpenAPI JSON Schemas at build time or startup,
//! completely isolated from the runtime request processing path.

use serde::Serialize;
use std::collections::BTreeMap;

#[derive(Serialize, Debug, Clone)]
pub struct OpenApiSpec {
    pub openapi: &'static str,
    pub info: Info,
    /// `BTreeMap`, not `HashMap`: a spec is a build artifact that gets diffed and
    /// version-controlled, so the key order in the emitted JSON must be stable across
    /// runs and processes.
    pub paths: BTreeMap<String, PathItem>,
}

#[derive(Serialize, Debug, Clone)]
pub struct Info {
    pub title: String,
    pub version: String,
    pub description: String,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct PathItem {
    #[serde(skip_serializing_if = "Option::is_none")]
    pub get: Option<Operation>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub post: Option<Operation>,
}

#[derive(Serialize, Debug, Clone, Default)]
pub struct Operation {
    pub summary: String,
    /// OpenAPI spells this key `operationId`; a snake_case key is not the document it claims to be.
    #[serde(rename = "operationId")]
    pub operation_id: String,
    pub responses: BTreeMap<String, ResponseSpec>,
}

#[derive(Serialize, Debug, Clone)]
pub struct ResponseSpec {
    pub description: String,
}

impl OpenApiSpec {
    pub fn new(title: &str, version: &str) -> Self {
        Self {
            openapi: "3.1.0",
            info: Info {
                title: title.to_string(),
                version: version.to_string(),
                description: "Native Aether Ultra-High-Performance REST API".to_string(),
            },
            paths: BTreeMap::new(),
        }
    }

    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string_pretty(self)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_document_uses_the_specs_field_names() {
        let mut spec = OpenApiSpec::new("Aether", "1.0.0");
        spec.paths.insert(
            "/health".to_string(),
            PathItem {
                get: Some(Operation {
                    summary: "Health check".to_string(),
                    operation_id: "health".to_string(),
                    responses: BTreeMap::from([(
                        "200".to_string(),
                        ResponseSpec {
                            description: "healthy".to_string(),
                        },
                    )]),
                }),
                post: None,
            },
        );

        let json = spec.to_json().expect("a populated spec serialises");
        assert!(json.contains("\"openapi\": \"3.1.0\""), "{json}");
        assert!(json.contains("\"operationId\": \"health\""), "{json}");
        assert!(
            !json.contains("operation_id"),
            "the Rust field name is not an OpenAPI key: {json}"
        );
    }
}
