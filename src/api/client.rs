//! HubSpot API HTTP client with rate limiting and retry logic.
//!
//! Retry policy:
//! - 429 responses are retried for every request (HubSpot rejected the call,
//!   so nothing was written), honouring `Retry-After`. A 429 caused by the
//!   `DAILY` policy is never retried, and neither is one whose `Retry-After`
//!   is longer than `max_retry_delay_ms`.
//! - 502/503/504 responses and timeouts are retried only for idempotent
//!   requests ([`Idempotency::Safe`]).
//! - Connection failures (the request never reached HubSpot) are retried for
//!   every request.
//!
//! Backoff is exponential with jitter, capped at `max_retry_delay_ms`.

use std::sync::Arc;
use std::time::Duration;

use governor::{Quota, RateLimiter};
use reqwest::{header, Client, Method, Response, StatusCode};
use secrecy::ExposeSecret;
use serde::de::DeserializeOwned;
use serde::Serialize;
use serde_json::Value;
use tokio::sync::{Mutex, RwLock};

use crate::auth::AuthProvider;
use crate::cache::CacheManager;
use crate::config::ApiSettings;
use crate::error::{ApiError, AuthError, FieldError, HubspotError, PlannedRequest, Result};

/// Rate limit information from API response headers.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RateLimitInfo {
    /// `X-HubSpot-RateLimit-Daily`.
    pub daily_limit: Option<u64>,
    /// `X-HubSpot-RateLimit-Daily-Remaining`.
    pub daily_remaining: Option<u64>,
    /// `X-HubSpot-RateLimit-Secondly`.
    pub secondly_limit: Option<u32>,
    /// `X-HubSpot-RateLimit-Max` (requests allowed per rolling interval).
    pub interval_max: Option<u64>,
    /// `X-HubSpot-RateLimit-Remaining` (requests left in the current interval).
    pub interval_remaining: Option<u64>,
    /// `X-HubSpot-RateLimit-Interval-Milliseconds`.
    pub interval_milliseconds: Option<u64>,
}

/// Whether a request may be safely repeated after an ambiguous failure
/// (a timeout or a 502/503/504, where HubSpot may already have applied it).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Idempotency {
    /// Reads, deletes, and writes that set absolute values (PATCH/PUT,
    /// batch update). Repeating them has the same effect as sending once.
    Safe,
    /// Creates and merges: repeating could create duplicates.
    Unsafe,
}

/// HubSpot API client.
pub struct ApiClient {
    client: Client,
    base_url: String,
    auth: Arc<dyn AuthProvider>,
    cache: Arc<CacheManager>,
    settings: ApiSettings,
    rate_limiter: RateLimiter<
        governor::state::NotKeyed,
        governor::state::InMemoryState,
        governor::clock::DefaultClock,
    >,
    rate_limit_info: Arc<RwLock<RateLimitInfo>>,
    request_lock: Arc<Mutex<()>>,
    dry_run: bool,
}

impl ApiClient {
    /// Create a new API client.
    pub fn new(
        settings: ApiSettings,
        auth: Arc<dyn AuthProvider>,
        cache: Arc<CacheManager>,
    ) -> Result<Self> {
        let timeout = Duration::from_secs(settings.timeout_seconds.max(1));
        let client = Client::builder()
            .timeout(timeout)
            .connect_timeout(timeout.min(Duration::from_secs(10)))
            .user_agent(format!("hubspot-cli/{}", env!("CARGO_PKG_VERSION")))
            .build()
            .map_err(|e| {
                HubspotError::Api(ApiError::NetworkError {
                    message: format!("Failed to create HTTP client: {}", e),
                })
            })?;

        let rps = std::num::NonZeroU32::new(settings.rate_limit_per_second.max(1))
            .expect("rate_limit_per_second clamped to >= 1");
        let burst = std::num::NonZeroU32::new(settings.rate_limit_burst.max(1))
            .expect("rate_limit_burst clamped to >= 1");
        let quota = Quota::per_second(rps).allow_burst(burst);
        let rate_limiter = RateLimiter::direct(quota);

        Ok(Self {
            client,
            base_url: settings.base_url.trim_end_matches('/').to_string(),
            auth,
            cache,
            settings,
            rate_limiter,
            rate_limit_info: Arc::new(RwLock::new(RateLimitInfo::default())),
            request_lock: Arc::new(Mutex::new(())),
            dry_run: false,
        })
    }

    /// In dry-run mode no request is sent: every call returns
    /// [`HubspotError::DryRun`] describing the request instead.
    pub fn with_dry_run(mut self, dry_run: bool) -> Self {
        self.dry_run = dry_run;
        self
    }

    /// Whether the client is in dry-run mode.
    pub fn is_dry_run(&self) -> bool {
        self.dry_run
    }

    /// Describe a request without sending it (used for dry runs).
    pub fn plan<B: Serialize + ?Sized>(
        &self,
        method: Method,
        path: &str,
        body: Option<&B>,
    ) -> PlannedRequest {
        PlannedRequest {
            method: method.to_string(),
            url: format!("{}{}", self.base_url, path),
            query: None,
            body: body.and_then(|b| serde_json::to_value(b).ok()),
        }
    }

    /// Make a GET request.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        let response = self
            .execute(Method::GET, path, None, None, Idempotency::Safe)
            .await?;
        parse_json(response).await
    }

    /// Make a GET request with query parameters.
    pub async fn get_with_query<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T> {
        let pairs = query_pairs(query)?;
        let response = self
            .execute(Method::GET, path, Some(pairs), None, Idempotency::Safe)
            .await?;
        parse_json(response).await
    }

    /// POST that creates something (not retried on ambiguous failures).
    pub async fn post<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.post_with(path, body, Idempotency::Unsafe).await
    }

    /// POST that only reads (search, batch read) and is safe to retry.
    pub async fn post_read<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.post_with(path, body, Idempotency::Safe).await
    }

    /// POST with an explicit idempotency class.
    pub async fn post_with<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
        idempotency: Idempotency,
    ) -> Result<T> {
        let body = to_body(body)?;
        let response = self
            .execute(Method::POST, path, None, Some(body), idempotency)
            .await?;
        parse_json(response).await
    }

    /// Make a PATCH request with JSON body (sets absolute values; retried).
    pub async fn patch<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let body = to_body(body)?;
        let response = self
            .execute(Method::PATCH, path, None, Some(body), Idempotency::Safe)
            .await?;
        parse_json(response).await
    }

    /// Make a PUT request with JSON body (idempotent; retried).
    pub async fn put<T: DeserializeOwned, B: Serialize + ?Sized>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        let body = to_body(body)?;
        let response = self
            .execute(Method::PUT, path, None, Some(body), Idempotency::Safe)
            .await?;
        parse_json(response).await
    }

    /// Make a DELETE request.
    pub async fn delete(&self, path: &str) -> Result<()> {
        self.execute(Method::DELETE, path, None, None, Idempotency::Safe)
            .await?;
        Ok(())
    }

    /// Send a request with rate limiting and retries. Returns the response
    /// only when its status is 2xx; anything else becomes a typed error.
    async fn execute(
        &self,
        method: Method,
        path: &str,
        query: Option<Vec<(String, String)>>,
        body: Option<Value>,
        idempotency: Idempotency,
    ) -> Result<Response> {
        let url = format!("{}{}", self.base_url, path);

        if self.dry_run {
            return Err(HubspotError::DryRun(vec![PlannedRequest {
                method: method.to_string(),
                url,
                query: query.as_ref().map(|q| {
                    Value::Object(
                        q.iter()
                            .map(|(k, v)| (k.clone(), Value::String(v.clone())))
                            .collect(),
                    )
                }),
                body,
            }]));
        }

        let mut attempt: u32 = 0;
        loop {
            let send_result = {
                let _guard = self.request_lock.lock().await;
                self.rate_limiter.until_ready().await;
                let token = self.auth.get_token().await?;
                let mut request = self
                    .client
                    .request(method.clone(), &url)
                    .bearer_auth(token.expose_secret());
                if let Some(q) = &query {
                    request = request.query(q);
                }
                if let Some(b) = &body {
                    request = request
                        .header(header::CONTENT_TYPE, "application/json")
                        .json(b);
                }
                tracing::debug!(method = %method, url = %url, attempt, "sending request");
                request.send().await
            };

            let response = match send_result {
                Ok(resp) => resp,
                Err(e) => {
                    let retryable = e.is_connect()
                        || (idempotency == Idempotency::Safe && (e.is_timeout() || e.is_request()));
                    if retryable && attempt < self.settings.max_retries {
                        let delay = self.backoff(attempt, self.settings.retry_delay_ms);
                        tracing::debug!(error = %e, ?delay, "network error, retrying");
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(self.request_error(e));
                }
            };

            self.update_rate_limit_info(&response).await;
            let status = response.status();
            if status.is_success() {
                return Ok(response);
            }

            let retry_after = retry_after_seconds(&response);
            let correlation_id = response
                .headers()
                .get("x-hubspot-correlation-id")
                .and_then(|v| v.to_str().ok())
                .map(String::from);
            let body_text = response.text().await.unwrap_or_default();

            let delay = match status {
                StatusCode::TOO_MANY_REQUESTS => {
                    let policy = rate_limit_policy(&body_text);
                    match retry_after {
                        _ if policy.as_deref() == Some("DAILY") => None,
                        Some(secs)
                            if secs.saturating_mul(1000) > self.settings.max_retry_delay_ms =>
                        {
                            None
                        }
                        Some(secs) => Some(Duration::from_secs(secs)),
                        // HubSpot's burst window is 10 s, so back off from at
                        // least one second rather than the generic base delay.
                        None => Some(self.backoff(attempt, self.settings.retry_delay_ms.max(1000))),
                    }
                }
                StatusCode::BAD_GATEWAY
                | StatusCode::SERVICE_UNAVAILABLE
                | StatusCode::GATEWAY_TIMEOUT
                    if idempotency == Idempotency::Safe =>
                {
                    Some(self.backoff(attempt, self.settings.retry_delay_ms))
                }
                _ => None,
            };

            if let Some(delay) = delay {
                if attempt < self.settings.max_retries {
                    tracing::debug!(status = status.as_u16(), ?delay, "retrying");
                    tokio::time::sleep(delay).await;
                    attempt += 1;
                    continue;
                }
            }

            let daily_remaining = self.rate_limit_info.read().await.daily_remaining;
            return Err(error_from_status(
                status.as_u16(),
                &body_text,
                path,
                retry_after,
                correlation_id,
                daily_remaining,
            ));
        }
    }

    /// Map a transport-level error.
    fn request_error(&self, error: reqwest::Error) -> HubspotError {
        if error.is_timeout() {
            HubspotError::Api(ApiError::Timeout {
                timeout_seconds: self.settings.timeout_seconds,
            })
        } else if error.is_connect() {
            HubspotError::Api(ApiError::NetworkError {
                message: format!("Connection failed: {}", error),
            })
        } else {
            HubspotError::Api(ApiError::NetworkError {
                message: error.to_string(),
            })
        }
    }

    /// Update rate limit info from response headers.
    async fn update_rate_limit_info(&self, response: &Response) {
        let h = response.headers();
        let num = |name: &str| -> Option<u64> {
            h.get(name)
                .and_then(|v| v.to_str().ok())
                .and_then(|v| v.trim().parse().ok())
        };
        let mut info = self.rate_limit_info.write().await;
        if let Some(v) = num("x-hubspot-ratelimit-daily") {
            info.daily_limit = Some(v);
        }
        if let Some(v) = num("x-hubspot-ratelimit-daily-remaining") {
            info.daily_remaining = Some(v);
        }
        if let Some(v) = num("x-hubspot-ratelimit-secondly") {
            info.secondly_limit = u32::try_from(v).ok();
        }
        if let Some(v) = num("x-hubspot-ratelimit-max") {
            info.interval_max = Some(v);
        }
        if let Some(v) = num("x-hubspot-ratelimit-remaining") {
            info.interval_remaining = Some(v);
        }
        if let Some(v) = num("x-hubspot-ratelimit-interval-milliseconds") {
            info.interval_milliseconds = Some(v);
        }
    }

    /// Exponential backoff with jitter: a random delay in
    /// `[d/2, d]` where `d = base * 2^attempt`, capped at `max_retry_delay_ms`.
    fn backoff(&self, attempt: u32, base_ms: u64) -> Duration {
        let max = self.settings.max_retry_delay_ms;
        let exp = base_ms
            .saturating_mul(2u64.saturating_pow(attempt))
            .min(max);
        let half = exp / 2;
        let jitter = if half > 0 {
            rand::random::<u64>() % (half + 1)
        } else {
            0
        };
        Duration::from_millis(half + jitter)
    }

    /// Get current rate limit info.
    pub async fn get_rate_limit_info(&self) -> RateLimitInfo {
        self.rate_limit_info.read().await.clone()
    }

    /// The API settings in effect (base URL, retry and throttle settings).
    pub fn settings(&self) -> &ApiSettings {
        &self.settings
    }

    /// Get the cache manager.
    pub fn cache(&self) -> &CacheManager {
        &self.cache
    }
}

/// Serialize a request body, mapping failures to a validation-style error.
fn to_body<B: Serialize + ?Sized>(body: &B) -> Result<Value> {
    serde_json::to_value(body).map_err(|e| {
        HubspotError::Api(ApiError::InvalidResponse {
            message: format!("Failed to serialize request body: {}", e),
        })
    })
}

/// Flatten a serializable query (struct, map or list of pairs) into
/// string pairs. `null` values are dropped; arrays are comma-joined.
fn query_pairs<Q: Serialize + ?Sized>(query: &Q) -> Result<Vec<(String, String)>> {
    fn scalar(v: &Value) -> Option<String> {
        match v {
            Value::Null => None,
            Value::String(s) => Some(s.clone()),
            Value::Array(items) => Some(
                items
                    .iter()
                    .filter_map(scalar)
                    .collect::<Vec<_>>()
                    .join(","),
            ),
            other => Some(other.to_string()),
        }
    }

    let value = to_body(query)?;
    let mut pairs = Vec::new();
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if let Some(s) = scalar(&v) {
                    pairs.push((k, s));
                }
            }
        }
        Value::Array(items) => {
            for item in items {
                if let Value::Array(kv) = item {
                    if let (Some(Value::String(k)), Some(v)) = (kv.first(), kv.get(1)) {
                        if let Some(s) = scalar(v) {
                            pairs.push((k.clone(), s));
                        }
                    }
                }
            }
        }
        _ => {}
    }
    Ok(pairs)
}

/// Parse a 2xx response body as JSON. An empty body (e.g. 204) parses as
/// JSON `null`, so callers expecting `Value` or `Option<_>` still work.
async fn parse_json<T: DeserializeOwned>(response: Response) -> Result<T> {
    let text = response.text().await.map_err(|e| {
        HubspotError::Api(ApiError::NetworkError {
            message: format!("Failed to read response body: {}", e),
        })
    })?;
    let text = if text.trim().is_empty() {
        "null"
    } else {
        &text
    };
    serde_json::from_str(text).map_err(|e| {
        HubspotError::Api(ApiError::InvalidResponse {
            message: format!("Failed to parse response: {}", e),
        })
    })
}

/// `Retry-After` in whole seconds (HubSpot sends delta-seconds).
fn retry_after_seconds(response: &Response) -> Option<u64> {
    response
        .headers()
        .get(header::RETRY_AFTER)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.trim().parse::<f64>().ok())
        .filter(|v| v.is_finite() && *v >= 0.0)
        .map(|v| v.ceil() as u64)
}

/// The `policyName` field HubSpot includes in 429 bodies.
fn rate_limit_policy(body: &str) -> Option<String> {
    serde_json::from_str::<Value>(body)
        .ok()?
        .get("policyName")?
        .as_str()
        .map(String::from)
}

/// HubSpot API error response structure.
#[derive(Debug, Default, serde::Deserialize)]
struct HubSpotErrorResponse {
    #[serde(default)]
    message: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    context: serde_json::Map<String, Value>,
    #[serde(default)]
    errors: Vec<Value>,
}

/// Map a non-2xx HTTP status and body to a typed error.
pub(crate) fn error_from_status(
    status: u16,
    body: &str,
    path: &str,
    retry_after: Option<u64>,
    correlation_id: Option<String>,
    daily_remaining: Option<u64>,
) -> HubspotError {
    let parsed: Option<HubSpotErrorResponse> = serde_json::from_str(body).ok();
    let message = parsed
        .as_ref()
        .map(|e| e.message.clone())
        .filter(|m| !m.is_empty())
        .unwrap_or_else(|| {
            let trimmed = body.trim();
            if trimmed.is_empty() {
                format!("Request failed with HTTP {}", status)
            } else {
                trimmed.chars().take(500).collect()
            }
        });

    match status {
        401 => HubspotError::Auth(AuthError::InvalidToken {
            suggestion: "Your access token may be invalid or expired. Generate a new token at https://app.hubspot.com/private-apps/".to_string(),
        }),

        403 => {
            let required_scopes = parsed
                .as_ref()
                .filter(|e| e.category == "MISSING_SCOPES")
                .and_then(|e| {
                    e.context
                        .get("requiredGranularScopes")
                        .or_else(|| e.context.get("requiredScopes"))
                        .and_then(|v| v.as_array())
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|v| v.as_str().map(String::from))
                                .collect()
                        })
                })
                .unwrap_or_default();
            HubspotError::Auth(AuthError::InsufficientScope {
                required_scopes,
                current_scopes: vec![],
                suggestion: format!("HubSpot refused the request: {}", message),
            })
        }

        404 => HubspotError::Api(ApiError::NotFound {
            resource_type: "resource".to_string(),
            resource_id: path.to_string(),
        }),

        409 => HubspotError::Api(ApiError::Conflict { message }),

        429 => HubspotError::Api(ApiError::RateLimitExceeded {
            retry_after_seconds: retry_after,
            daily_remaining,
            reset_at: None,
            policy: rate_limit_policy(body),
        }),

        400 | 422 => {
            let mut field_errors = vec![];
            if let Some(err) = &parsed {
                let items = err
                    .context
                    .get("validationResults")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                for item in items.iter().chain(err.errors.iter()) {
                    if let Some(obj) = item.as_object() {
                        let field = obj
                            .get("name")
                            .or_else(|| obj.get("in"))
                            .and_then(|v| v.as_str())
                            .unwrap_or("unknown")
                            .to_string();
                        field_errors.push(FieldError {
                            field,
                            message: obj
                                .get("message")
                                .and_then(|v| v.as_str())
                                .unwrap_or("")
                                .to_string(),
                            code: obj
                                .get("error")
                                .or_else(|| obj.get("code"))
                                .and_then(|v| v.as_str())
                                .unwrap_or("VALIDATION_ERROR")
                                .to_string(),
                        });
                    }
                }
            }
            HubspotError::Api(ApiError::BadRequest {
                message,
                field_errors,
            })
        }

        500..=599 => HubspotError::Api(ApiError::ServerError {
            message,
            status_code: status,
            correlation_id,
        }),

        _ => HubspotError::Api(ApiError::UnexpectedStatus {
            status_code: status,
            message,
            correlation_id,
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::auth::PrivateTokenAuth;
    use crate::config::CacheSettings;
    use crate::error::ExitCode;
    use wiremock::matchers::{method, path};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    fn client(base_url: &str) -> ApiClient {
        let settings = ApiSettings {
            base_url: base_url.to_string(),
            timeout_seconds: 5,
            max_retries: 3,
            retry_delay_ms: 1,
            max_retry_delay_ms: 2_000,
            rate_limit_per_second: 1_000,
            rate_limit_burst: 1_000,
        };
        let cache_settings = CacheSettings {
            enabled: false,
            directory: Some(std::env::temp_dir().join("hubspot-cli-client-tests")),
            ..CacheSettings::default()
        };
        let cache = Arc::new(CacheManager::new(cache_settings, Some("test")).unwrap());
        let auth = Arc::new(PrivateTokenAuth::from_token("pat-test-token-123456".into()));
        ApiClient::new(settings, auth, cache).unwrap()
    }

    fn rate_limited(policy: &str) -> ResponseTemplate {
        ResponseTemplate::new(429)
            .insert_header("Retry-After", "0")
            .set_body_json(serde_json::json!({
                "status": "error",
                "message": "You have reached your limit.",
                "errorType": "RATE_LIMIT",
                "policyName": policy,
            }))
    }

    #[tokio::test]
    async fn get_retries_on_503_then_succeeds() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/x"))
            .respond_with(ResponseTemplate::new(503))
            .up_to_n_times(2)
            .expect(2)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/x"))
            .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({"ok": true})))
            .expect(1)
            .mount(&server)
            .await;

        let v: Value = client(&server.uri()).get("/x").await.unwrap();
        assert_eq!(v["ok"], true);
    }

    #[tokio::test]
    async fn create_post_is_not_retried_on_503() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/create"))
            .respond_with(ResponseTemplate::new(503))
            .expect(1)
            .mount(&server)
            .await;

        let err = client(&server.uri())
            .post::<Value, _>("/create", &serde_json::json!({}))
            .await
            .unwrap_err();
        assert_eq!(ExitCode::from(&err), ExitCode::ServerError);
    }

    #[tokio::test]
    async fn create_post_is_retried_on_429_with_retry_after() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path("/create"))
            .respond_with(rate_limited("TEN_SECONDLY_ROLLING"))
            .up_to_n_times(1)
            .expect(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path("/create"))
            .respond_with(ResponseTemplate::new(201).set_body_json(serde_json::json!({"id": "1"})))
            .expect(1)
            .mount(&server)
            .await;

        let v: Value = client(&server.uri())
            .post("/create", &serde_json::json!({}))
            .await
            .unwrap();
        assert_eq!(v["id"], "1");
    }

    #[tokio::test]
    async fn daily_limit_429_is_not_retried() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/x"))
            .respond_with(rate_limited("DAILY"))
            .expect(1)
            .mount(&server)
            .await;

        let err = client(&server.uri()).get::<Value>("/x").await.unwrap_err();
        assert_eq!(ExitCode::from(&err), ExitCode::RateLimitError);
        match err {
            HubspotError::Api(ApiError::RateLimitExceeded { policy, .. }) => {
                assert_eq!(policy.as_deref(), Some("DAILY"))
            }
            other => panic!("unexpected error {:?}", other),
        }
    }

    #[tokio::test]
    async fn retry_after_longer_than_cap_is_not_waited_for() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/x"))
            .respond_with(ResponseTemplate::new(429).insert_header("Retry-After", "3600"))
            .expect(1)
            .mount(&server)
            .await;

        let err = client(&server.uri()).get::<Value>("/x").await.unwrap_err();
        match err {
            HubspotError::Api(ApiError::RateLimitExceeded {
                retry_after_seconds,
                ..
            }) => assert_eq!(retry_after_seconds, Some(3600)),
            other => panic!("unexpected error {:?}", other),
        }
    }

    #[tokio::test]
    async fn retries_are_bounded() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/x"))
            .respond_with(ResponseTemplate::new(502))
            .expect(4) // first attempt + max_retries (3)
            .mount(&server)
            .await;

        let err = client(&server.uri()).get::<Value>("/x").await.unwrap_err();
        assert_eq!(ExitCode::from(&err), ExitCode::ServerError);
    }

    #[tokio::test]
    async fn connection_refused_maps_to_network_error() {
        // Bind and drop a listener to get a port with nothing behind it.
        let port = {
            let l = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
            l.local_addr().unwrap().port()
        };
        let err = client(&format!("http://127.0.0.1:{}", port))
            .post::<Value, _>("/create", &serde_json::json!({}))
            .await
            .unwrap_err();
        assert_eq!(ExitCode::from(&err), ExitCode::NetworkError);
    }

    #[tokio::test]
    async fn dry_run_sends_nothing() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .respond_with(ResponseTemplate::new(201))
            .expect(0)
            .mount(&server)
            .await;

        let err = client(&server.uri())
            .with_dry_run(true)
            .post::<Value, _>(
                "/crm/v3/objects/contacts",
                &serde_json::json!({"properties": {"email": "a@b.c"}}),
            )
            .await
            .unwrap_err();
        match err {
            HubspotError::DryRun(reqs) => {
                assert_eq!(reqs.len(), 1);
                assert_eq!(reqs[0].method, "POST");
                assert!(reqs[0].url.ends_with("/crm/v3/objects/contacts"));
                assert_eq!(
                    reqs[0].body.as_ref().unwrap()["properties"]["email"],
                    "a@b.c"
                );
            }
            other => panic!("unexpected error {:?}", other),
        }
    }

    #[tokio::test]
    async fn rate_limit_headers_are_recorded() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .respond_with(
                ResponseTemplate::new(200)
                    .insert_header("X-HubSpot-RateLimit-Daily", "250000")
                    .insert_header("X-HubSpot-RateLimit-Daily-Remaining", "249000")
                    .insert_header("X-HubSpot-RateLimit-Max", "100")
                    .insert_header("X-HubSpot-RateLimit-Remaining", "99")
                    .insert_header("X-HubSpot-RateLimit-Interval-Milliseconds", "10000")
                    .set_body_json(serde_json::json!({})),
            )
            .mount(&server)
            .await;
        let c = client(&server.uri());
        let _: Value = c.get("/x").await.unwrap();
        let info = c.get_rate_limit_info().await;
        assert_eq!(info.daily_limit, Some(250_000));
        assert_eq!(info.daily_remaining, Some(249_000));
        assert_eq!(info.interval_max, Some(100));
        assert_eq!(info.interval_remaining, Some(99));
        assert_eq!(info.interval_milliseconds, Some(10_000));
    }

    #[test]
    fn status_mapping_matches_exit_codes() {
        let code = |status: u16, body: &str| {
            ExitCode::from(&error_from_status(status, body, "/p", None, None, None))
        };
        assert_eq!(code(400, r#"{"message":"bad"}"#), ExitCode::ValidationError);
        assert_eq!(code(401, ""), ExitCode::AuthenticationError);
        assert_eq!(
            code(403, r#"{"category":"MISSING_SCOPES"}"#),
            ExitCode::AuthorizationError
        );
        assert_eq!(code(404, ""), ExitCode::NotFoundError);
        assert_eq!(
            code(409, r#"{"message":"Contact already exists"}"#),
            ExitCode::ValidationError
        );
        assert_eq!(code(429, ""), ExitCode::RateLimitError);
        assert_eq!(code(500, ""), ExitCode::ServerError);
        assert_eq!(code(503, ""), ExitCode::ServerError);
        assert_eq!(code(405, ""), ExitCode::GeneralError);
    }

    #[test]
    fn bad_request_collects_validation_results() {
        let body = r#"{"status":"error","message":"Property values were not valid","category":"VALIDATION_ERROR",
            "context":{"validationResults":[{"name":"email","message":"Email address is invalid","error":"INVALID_EMAIL"}]}}"#;
        match error_from_status(400, body, "/p", None, None, None) {
            HubspotError::Api(ApiError::BadRequest {
                message,
                field_errors,
            }) => {
                assert_eq!(message, "Property values were not valid");
                assert_eq!(field_errors.len(), 1);
                assert_eq!(field_errors[0].field, "email");
                assert_eq!(field_errors[0].code, "INVALID_EMAIL");
            }
            other => panic!("unexpected {:?}", other),
        }
    }

    #[test]
    fn query_pairs_flattens_structs_and_pairs() {
        let pairs =
            query_pairs(&serde_json::json!({"limit": 10, "after": null, "properties": ["a", "b"]}))
                .unwrap();
        assert!(pairs.contains(&("limit".into(), "10".into())));
        assert!(pairs.contains(&("properties".into(), "a,b".into())));
        assert!(!pairs.iter().any(|(k, _)| k == "after"));

        let pairs = query_pairs(&[("email", "x@y.z".to_string())]).unwrap();
        assert_eq!(pairs, vec![("email".to_string(), "x@y.z".to_string())]);
    }
}
