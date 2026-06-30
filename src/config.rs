use std::env;

#[derive(Debug, Clone)]
pub struct AppConfig {
    pub cdn_host: String,
    pub port: String,
}

impl AppConfig {
    pub fn from_env() -> Self {
        let cdn_host = env::var("CDN_HOST").unwrap_or_else(|_| "localhost".to_string());
        let port = env::var("PORT").unwrap_or_else(|_| "80".to_string());
        AppConfig { cdn_host, port }
    }

    pub fn base_url(&self) -> String {
        format!("http://{}:{}", self.cdn_host, self.port)
    }
}
