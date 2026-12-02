//! Ollama may proxy Cloud models even on loopback. Metadata, not the socket or alias,
//! determines whether a model may receive a Local prompt. Never follow metadata URLs.
use crate::*;
use futures_util::StreamExt;
use serde_json::Value;
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ModelLocality {
    Local,
    Cloud,
    Unverified,
}

impl ModelLocality {
    pub fn require_local(self) -> Result<()> {
        match self {
            Self::Local => Ok(()),
            Self::Cloud => Err(Error::Locality("Ollama Cloud models are blocked in Local mode; choose a verified on-machine model".into())),
            Self::Unverified => Err(Error::Locality("Ollama model locality is unverified; Local inference is blocked until local GGUF metadata can be confirmed".into())),
        }
    }
}

pub fn cloud_name(name: &str) -> bool {
    let name = name.trim().to_ascii_lowercase();
    name.contains(":cloud")
        || name.contains("-cloud")
        || name.starts_with("cloud/")
        || name.starts_with("http://")
        || name.starts_with("https://")
}

/// Endpoint validation shared by metadata/discovery and both inference transports.
pub fn validate_endpoint(base: &str) -> Result<reqwest::Url> {
    let url =
        reqwest::Url::parse(base).map_err(|_| Error::Invalid("invalid model server URL".into()))?;
    if !matches!(url.scheme(), "http" | "https")
        || url.host_str().is_none()
        || !url.username().is_empty()
        || url.password().is_some()
        || url.query().is_some()
        || url.fragment().is_some()
    {
        return Err(Error::Invalid(
            "model server URL must be HTTP(S), without credentials, query or fragment".into(),
        ));
    }
    Ok(url)
}

pub fn is_loopback(base: &str) -> bool {
    validate_endpoint(base).ok().is_some_and(|url| {
        let host = url.host_str().unwrap_or("").trim_matches(['[', ']']);
        host.eq_ignore_ascii_case("localhost")
            || host
                .parse::<std::net::IpAddr>()
                .is_ok_and(|ip| ip.is_loopback())
    })
}

pub fn metadata_client() -> Result<reqwest::Client> {
    reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(1))
        .timeout(Duration::from_secs(2))
        .build()
        .map_err(|_| Error::Locality("model locality check could not be initialized".into()))
}

/// Bounded, cancellable response parsing, with no server text in errors.
async fn json(response: reqwest::Response) -> Option<Value> {
    if !response.status().is_success() {
        return None;
    }
    let mut stream = response.bytes_stream();
    let mut bytes = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.ok()?;
        if bytes.len() + chunk.len() > 4 * 1024 * 1024 {
            return None;
        }
        bytes.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&bytes).ok()
}

/// Remote routing fields are authoritative even for innocent-looking aliases.
pub fn classify(model: &str, value: &Value) -> ModelLocality {
    if cloud_name(model) {
        return ModelLocality::Cloud;
    }
    for field in ["remote_host", "remote_model"] {
        if let Some(value) = value.get(field) {
            match value.as_str() {
                Some("") => {}
                Some(_) => return ModelLocality::Cloud,
                None => return ModelLocality::Unverified,
            }
        }
    }
    if value["details"]["parent_model"]
        .as_str()
        .is_some_and(cloud_name)
        || value["modelfile"].as_str().is_some_and(|text| {
            text.lines()
                .any(|line| line.trim().strip_prefix("FROM ").is_some_and(cloud_name))
        })
    {
        return ModelLocality::Cloud;
    }
    if value.get("error").is_some() {
        return ModelLocality::Unverified;
    }
    if value["details"]["format"].as_str() == Some("gguf")
        && value["model_info"]["general.architecture"]
            .as_str()
            .is_some_and(|s| !s.trim().is_empty())
        && value["model_info"]["general.parameter_count"]
            .as_u64()
            .is_some_and(|n| n > 0)
    {
        ModelLocality::Local
    } else {
        ModelLocality::Unverified
    }
}

pub async fn inspect_with(client: &reqwest::Client, base: &str, model: &str) -> ModelLocality {
    if cloud_name(model) {
        return ModelLocality::Cloud;
    }
    if !is_loopback(base) {
        return ModelLocality::Unverified;
    }
    match client
        .post(format!("{}/api/show", base.trim_end_matches('/')))
        .json(&serde_json::json!({"model": model}))
        .send()
        .await
    {
        Ok(response) => json(response)
            .await
            .map(|body| classify(model, &body))
            .unwrap_or(ModelLocality::Unverified),
        Err(_) => ModelLocality::Unverified,
    }
}

pub async fn ensure_local(base: &str, model: &str, cancellation: CancellationToken) -> Result<()> {
    validate_endpoint(base)?;
    if !is_loopback(base) {
        return Err(Error::Locality(
            "Ollama metadata requires a loopback endpoint".into(),
        ));
    }
    let client = metadata_client()?;
    tokio::select! {
        biased;
        _ = cancellation.cancelled() => Err(Error::Cancelled),
        locality = inspect_with(&client, base, model) => locality.require_local(),
    }
}

/// Detect Ollama on its alternative OpenAI API. Only definite absence (404) permits a
/// different loopback server; failed/ambiguous probes must not bypass the Ollama guard.
pub async fn endpoint_is_ollama(base: &str) -> Result<bool> {
    let url = validate_endpoint(base)?;
    if !is_loopback(base) {
        return Err(Error::Locality(
            "metadata transport requires loopback".into(),
        ));
    }
    let client = metadata_client()?;
    let mut ollama = url.port_or_known_default() == Some(11434);
    for path in ["/api/tags", "/api/version", "/v1/models"] {
        let response = client
            .get(format!("{base}{path}"))
            .send()
            .await
            .map_err(|_| {
                Error::Locality(
                    "model server identity is unverified; Local inference is blocked".into(),
                )
            })?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            continue;
        }
        let body = json(response).await.ok_or_else(|| {
            Error::Locality(
                "model server identity is unverified; Local inference is blocked".into(),
            )
        })?;
        if (path == "/api/tags" && body["models"].is_array())
            || (path == "/api/version" && body["version"].is_string())
        {
            ollama = true;
            break;
        }
        if path == "/v1/models" && body["data"].is_array() {
            ollama |= body["data"].as_array().unwrap().iter().any(|entry| {
                entry["owned_by"]
                    .as_str()
                    .is_some_and(|s| s.eq_ignore_ascii_case("ollama"))
            });
            break;
        }
        return Err(Error::Locality(
            "model server identity is unverified; Local inference is blocked".into(),
        ));
    }
    Ok(ollama)
}

pub async fn openai_locality(base: &str, model: &str) -> ModelLocality {
    if cloud_name(model) {
        return ModelLocality::Cloud;
    }
    match endpoint_is_ollama(base).await {
        Ok(true) => match metadata_client() {
            Ok(client) => inspect_with(&client, base, model).await,
            Err(_) => ModelLocality::Unverified,
        },
        Ok(false) => ModelLocality::Local,
        Err(_) => ModelLocality::Unverified,
    }
}

pub async fn guard_openai(base: &str, model: &str, cancellation: CancellationToken) -> Result<()> {
    validate_endpoint(base)?;
    if !is_loopback(base) {
        return Ok(());
    }
    tokio::select! {
        biased;
        _ = cancellation.cancelled() => Err(Error::Cancelled),
        result = openai_locality(base, model) => result.require_local(),
    }
}
