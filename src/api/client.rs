//! HubSpot API HTTP client with rate limiting and retry logic.

use std::sync::Arc;
use std::time::Duration;

use governor::{Quota, RateLimiter};
use reqwest::{header, Client, Response, StatusCode};
use secrecy::ExposeSecret;
use serde::de::DeserializeOwned;
use serde::Serialize;
use tokio::sync::{Mutex, RwLock};

use crate::auth::AuthProvider;
use crate::cache::CacheManager;
use crate::config::ApiSettings;
use crate::error::{ApiError, AuthError, FieldError, HubspotError, Result};

/// Rate limit information from API response headers.
#[derive(Debug, Clone, Default)]
pub struct RateLimitInfo {
    pub daily_limit: Option<u64>,
    pub daily_remaining: Option<u64>,
    pub secondly_limit: Option<u32>,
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
}

impl ApiClient {
    /// Create a new API client.
    pub fn new(
        settings: ApiSettings,
        auth: Arc<dyn AuthProvider>,
        cache: Arc<CacheManager>,
    ) -> Result<Self> {
        let client = Client::builder()
            .timeout(Duration::from_secs(settings.timeout_seconds))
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
            base_url: settings.base_url.clone(),
            auth,
            cache,
            settings,
            rate_limiter,
            rate_limit_info: Arc::new(RwLock::new(RateLimitInfo::default())),
            request_lock: Arc::new(Mutex::new(())),
        })
    }

    /// Make a GET request.
    pub async fn get<T: DeserializeOwned>(&self, path: &str) -> Result<T> {
        self.request(reqwest::Method::GET, path, Option::<&()>::None)
            .await
    }

    /// Make a GET request with query parameters.
    pub async fn get_with_query<T: DeserializeOwned, Q: Serialize + ?Sized>(
        &self,
        path: &str,
        query: &Q,
    ) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let response = self
            .send_with_retry(|token| {
                self.client
                    .get(&url)
                    .bearer_auth(token.expose_secret())
                    .query(query)
            })
            .await?;
        self.handle_response(response).await
    }

    /// Make a POST request with JSON body.
    pub async fn post<T: DeserializeOwned, B: Serialize>(&self, path: &str, body: &B) -> Result<T> {
        self.request(reqwest::Method::POST, path, Some(body)).await
    }

    /// Make a PATCH request with JSON body.
    pub async fn patch<T: DeserializeOwned, B: Serialize>(
        &self,
        path: &str,
        body: &B,
    ) -> Result<T> {
        self.request(reqwest::Method::PATCH, path, Some(body)).await
    }

    /// Make a DELETE request.
    pub async fn delete(&self, path: &str) -> Result<()> {
        let url = format!("{}{}", self.base_url, path);
        let response = self
            .send_with_retry(|token| {
                self.client.delete(&url).bearer_auth(token.expose_secret())
            })
            .await?;

        if response.status().is_success() {
            Ok(())
        } else {
            Err(self.handle_error_response(response).await)
        }
    }

    /// Make a generic request with optional JSON body.
    async fn request<T: DeserializeOwned, B: Serialize>(
        &self,
        method: reqwest::Method,
        path: &str,
        body: Option<&B>,
    ) -> Result<T> {
        let url = format!("{}{}", self.base_url, path);
        let response = self
            .send_with_retry(|token| {
                let mut request = self
                    .client
                    .request(method.clone(), &url)
                    .bearer_auth(token.expose_secret())
                    .header(header::CONTENT_TYPE, "application/json");
                if let Some(b) = body {
                    request = request.json(b);
                }
                request
            })
            .await?;
        self.handle_response(response).await
    }

    /// Send a request with rate-limiting, 429/5xx retries, and transient
    /// network-error retries. The builder closure is invoked for each attempt.
    async fn send_with_retry<F>(&self, build_request: F) -> Result<Response>
    where
        F: Fn(&secrecy::SecretString) -> reqwest::RequestBuilder,
    {
        let mut attempt = 0;

        loop {
            let send_result = {
                let _guard = self.request_lock.lock().await;
                self.rate_limiter.until_ready().await;
                let token = self.auth.get_token().await?;
                build_request(&token).send().await
            };

            let response = match send_result {
                Ok(resp) => resp,
                Err(e) => {
                    if is_transient_network_error(&e) && attempt < self.settings.max_retries {
                        let delay = self.calculate_retry_delay(attempt, None);
                        tokio::time::sleep(delay).await;
                        attempt += 1;
                        continue;
                    }
                    return Err(self.handle_request_error(e));
                }
            };

            self.update_rate_limit_info(&response).await;

            if response.status() == StatusCode::TOO_MANY_REQUESTS
                && attempt < self.settings.max_retries
            {
                let retry_after = self.get_retry_after(&response);
                let delay = self.calculate_retry_delay(attempt, retry_after);
                tokio::time::sleep(delay).await;
                attempt += 1;
                continue;
            }

            if response.status().is_server_error() && attempt < self.settings.max_retries {
                let delay = self.calculate_retry_delay(attempt, None);
                tokio::time::sleep(delay).await;
                attempt += 1;
                continue;
            }

            return Ok(response);
        }
    }

    /// Handle a successful or error response.
    async fn handle_response<T: DeserializeOwned>(&self, response: Response) -> Result<T> {
        let status = response.status();

        if status.is_success() {
            response.json::<T>().await.map_err(|e| {
                HubspotError::Api(ApiError::NetworkError {
                    message: format!("Failed to parse response: {}", e),
                })
            })
        } else {
            Err(self.handle_error_response(response).await)
        }
    }

    /// Handle an error response.
    async fn handle_error_response(&self, response: Response) -> HubspotError {
        let status = response.status();
        let correlation_id = response
            .headers()
            .get("x-hubspot-correlation-id")
            .and_then(|v| v.to_str().ok())
            .map(String::from);
        // Extract retry-after header before consuming the body.
        let retry_after = self.get_retry_after(&response);

        // Try to parse HubSpot error response
        let error_body = response.text().await.ok();

        match status {
            StatusCode::UNAUTHORIZED => HubspotError::Auth(AuthError::InvalidToken {
                suggestion: "Your access token may be invalid or expired. Generate a new token at https://app.hubspot.com/private-apps/".to_string(),
            }),

            StatusCode::FORBIDDEN => {
                // Try to extract scope information from error
                if let Some(ref body) = error_body {
                    if let Ok(err) = serde_json::from_str::<HubSpotErrorResponse>(body) {
                        if err.category == "MISSING_SCOPES" {
                            return HubspotError::Auth(AuthError::InsufficientScope {
                                required_scopes: err.context.get("requiredScopes")
                                    .and_then(|v| v.as_array())
                                    .map(|arr| arr.iter().filter_map(|v| v.as_str().map(String::from)).collect())
                                    .unwrap_or_default(),
                                current_scopes: vec![],
                                suggestion: "Regenerate your access token with the required scopes".to_string(),
                            });
                        }
                    }
                }
                HubspotError::Auth(AuthError::InsufficientScope {
                    required_scopes: vec![],
                    current_scopes: vec![],
                    suggestion: "Your token lacks the required permissions for this operation".to_string(),
                })
            }

            StatusCode::NOT_FOUND => {
                HubspotError::Api(ApiError::NotFound {
                    resource_type: "resource".to_string(),
                    resource_id: "unknown".to_string(),
                })
            }

            StatusCode::TOO_MANY_REQUESTS => {
                let info = self.rate_limit_info.read().await;
                HubspotError::Api(ApiError::RateLimitExceeded {
                    retry_after_seconds: retry_after,
                    daily_remaining: info.daily_remaining,
                    reset_at: None,
                })
            }

            StatusCode::BAD_REQUEST => {
                let mut field_errors = vec![];
                let mut message = "Invalid request".to_string();

                if let Some(ref body) = error_body {
                    if let Ok(err) = serde_json::from_str::<HubSpotErrorResponse>(body) {
                        message = err.message;
                        // Parse validation errors if present
                        if let Some(errors) = err.context.get("validationResults") {
                            if let Some(arr) = errors.as_array() {
                                for item in arr {
                                    if let Some(obj) = item.as_object() {
                                        field_errors.push(FieldError {
                                            field: obj.get("name")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("unknown")
                                                .to_string(),
                                            message: obj.get("message")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("")
                                                .to_string(),
                                            code: obj.get("error")
                                                .and_then(|v| v.as_str())
                                                .unwrap_or("VALIDATION_ERROR")
                                                .to_string(),
                                        });
                                    }
                                }
                            }
                        }
                    }
                }

                HubspotError::Api(ApiError::BadRequest {
                    message,
                    field_errors,
                })
            }

            _ if status.is_server_error() => {
                let message = error_body.unwrap_or_else(|| "Internal server error".to_string());
                HubspotError::Api(ApiError::ServerError {
                    message,
                    status_code: status.as_u16(),
                    correlation_id,
                })
            }

            _ => {
                let message = error_body.unwrap_or_else(|| format!("Request failed with status {}", status));
                HubspotError::Api(ApiError::NetworkError { message })
            }
        }
    }

    /// Handle a request error (network/connection error).
    fn handle_request_error(&self, error: reqwest::Error) -> HubspotError {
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
        let mut info = self.rate_limit_info.write().await;

        if let Some(daily) = response
            .headers()
            .get("x-hubspot-ratelimit-daily")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
        {
            info.daily_limit = Some(daily);
        }

        if let Some(remaining) = response
            .headers()
            .get("x-hubspot-ratelimit-daily-remaining")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
        {
            info.daily_remaining = Some(remaining);
        }
    }

    /// Get retry-after header value.
    fn get_retry_after(&self, response: &Response) -> Option<u64> {
        response
            .headers()
            .get("retry-after")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.parse().ok())
    }

    /// Calculate retry delay with exponential backoff and jitter.
    fn calculate_retry_delay(&self, attempt: u32, retry_after: Option<u64>) -> Duration {
        let max = Duration::from_millis(self.settings.max_retry_delay_ms);

        if let Some(seconds) = retry_after {
            let requested = Duration::from_secs(seconds);
            return requested.min(max);
        }

        let base = self.settings.retry_delay_ms;
        // Saturating math avoids overflow when attempt is large.
        let exponential = base.saturating_mul(2u64.saturating_pow(attempt));
        let jitter = rand::random::<u64>() % (exponential / 4 + 1);
        let delay_ms = exponential.saturating_add(jitter);

        Duration::from_millis(delay_ms).min(max)
    }

    /// Get current rate limit info.
    pub async fn get_rate_limit_info(&self) -> RateLimitInfo {
        self.rate_limit_info.read().await.clone()
    }

    /// Get the cache manager.
    pub fn cache(&self) -> &CacheManager {
        &self.cache
    }
}

/// HubSpot API error response structure.
#[derive(Debug, serde::Deserialize)]
struct HubSpotErrorResponse {
    #[serde(default)]
    message: String,
    #[serde(default)]
    category: String,
    #[serde(default)]
    context: serde_json::Map<String, serde_json::Value>,
}

/// Decide whether a reqwest error looks transient and worth retrying.
fn is_transient_network_error(error: &reqwest::Error) -> bool {
    error.is_timeout() || error.is_connect() || error.is_request()
}

// Using rand crate for jitter
