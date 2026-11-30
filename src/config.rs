//! Application-local PDF settings. Environment parsing uses the framework's validation.

use std::{path::PathBuf, sync::Arc, time::Duration};

use laravel::config::Env;
use serde::Serialize;

use crate::{Error, Result, drivers::*};

/// Provider defaults. An unset driver preserves the factory supplied by the application.
#[derive(Clone, Default)]
pub struct PdfConfig {
    pub driver: Option<String>,
    pub cache: PdfCacheConfig,
    pub chrome: ChromeConfig,
    pub cloudflare: CloudflareConfig,
    pub gotenberg: GotenbergConfig,
    pub weasyprint: WeasyPrintConfig,
    pub php: PhpConfig,
}

#[derive(Debug, Clone)]
pub struct PdfCacheConfig {
    pub automatic: bool,
    pub store: Option<String>,
    pub prefix: String,
    pub ttl: Duration,
}

impl Default for PdfCacheConfig {
    fn default() -> Self {
        Self {
            automatic: false,
            store: None,
            prefix: "laravel-pdf".into(),
            ttl: Duration::from_secs(86400),
        }
    }
}

#[derive(Clone, Default)]
pub struct CloudflareConfig {
    pub account_id: String,
    pub api_token: String,
}

#[derive(Clone)]
pub struct GotenbergConfig {
    pub url: String,
    pub username: Option<String>,
    pub password: Option<String>,
}

impl Default for GotenbergConfig {
    fn default() -> Self {
        Self {
            url: "http://localhost:3000".into(),
            username: None,
            password: None,
        }
    }
}

#[derive(Debug, Clone)]
pub struct WeasyPrintConfig {
    pub binary: PathBuf,
    pub timeout: Duration,
    pub arguments: Vec<String>,
}

impl Default for WeasyPrintConfig {
    fn default() -> Self {
        Self {
            binary: "weasyprint".into(),
            timeout: Duration::from_secs(10),
            arguments: vec![],
        }
    }
}

#[derive(Debug, Clone)]
pub struct PhpConfig {
    pub binary: PathBuf,
    pub autoload: PathBuf,
    pub browsershot: BrowsershotConfig,
    pub dompdf: DompdfConfig,
}

impl Default for PhpConfig {
    fn default() -> Self {
        Self {
            binary: "php".into(),
            autoload: "vendor/autoload.php".into(),
            browsershot: BrowsershotConfig::default(),
            dompdf: DompdfConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct BrowsershotConfig {
    pub node_binary: Option<PathBuf>,
    pub npm_binary: Option<PathBuf>,
    pub include_path: Option<String>,
    pub chrome_path: Option<PathBuf>,
    pub node_modules_path: Option<PathBuf>,
    pub bin_path: Option<PathBuf>,
    pub temp_path: Option<PathBuf>,
    pub write_options_to_file: bool,
    pub no_sandbox: bool,
}

impl Default for BrowsershotConfig {
    fn default() -> Self {
        Self {
            node_binary: None,
            npm_binary: None,
            include_path: None,
            chrome_path: None,
            node_modules_path: None,
            bin_path: None,
            temp_path: None,
            write_options_to_file: true,
            no_sandbox: false,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize)]
pub struct DompdfConfig {
    pub is_remote_enabled: bool,
    pub chroot: Option<PathBuf>,
    pub font_dir: Option<PathBuf>,
    pub font_cache: Option<PathBuf>,
}

impl PdfConfig {
    pub fn from_env(env: &Env) -> Self {
        let mut config = Self {
            driver: env.get("LARAVEL_PDF_DRIVER"),
            ..Self::default()
        };
        config.cache.automatic = env.get("LARAVEL_PDF_CACHE_AUTOMATIC").unwrap_or(false);
        config.cache.store = env.get("LARAVEL_PDF_CACHE_STORE");
        config.cache.ttl = Duration::from_secs(env.get("LARAVEL_PDF_CACHE_TTL").unwrap_or(86400));
        config.chrome.binary = env
            .get("LARAVEL_PDF_CHROME_BINARY")
            .unwrap_or(config.chrome.binary);
        config.chrome.no_sandbox = env.get("LARAVEL_PDF_CHROME_NO_SANDBOX").unwrap_or(false);
        config.chrome.startup_timeout =
            Duration::from_secs(env.get("LARAVEL_PDF_CHROME_STARTUP_TIMEOUT").unwrap_or(30));
        config.chrome.operation_timeout = Duration::from_millis(
            env.get("LARAVEL_PDF_CHROME_OPERATION_TIMEOUT")
                .unwrap_or(5000),
        );
        config.cloudflare.account_id = env.get("CLOUDFLARE_ACCOUNT_ID").unwrap_or_default();
        config.cloudflare.api_token = env.get("CLOUDFLARE_API_TOKEN").unwrap_or_default();
        config.gotenberg.url = env.get("GOTENBERG_URL").unwrap_or(config.gotenberg.url);
        config.gotenberg.username = env.get("GOTENBERG_USERNAME");
        config.gotenberg.password = env.get("GOTENBERG_PASSWORD");
        config.weasyprint.binary = env
            .get("LARAVEL_PDF_WEASYPRINT_BINARY")
            .unwrap_or(config.weasyprint.binary);
        config.php.binary = env
            .get("LARAVEL_PDF_PHP_BINARY")
            .unwrap_or(config.php.binary);
        config.php.autoload = env
            .get("LARAVEL_PDF_PHP_AUTOLOAD")
            .unwrap_or(config.php.autoload);
        config.php.browsershot = BrowsershotConfig {
            node_binary: env.get("LARAVEL_PDF_NODE_BINARY"),
            npm_binary: env.get("LARAVEL_PDF_NPM_BINARY"),
            include_path: env.get("LARAVEL_PDF_INCLUDE_PATH"),
            chrome_path: env.get("LARAVEL_PDF_CHROME_PATH"),
            node_modules_path: env.get("LARAVEL_PDF_NODE_MODULES_PATH"),
            bin_path: env.get("LARAVEL_PDF_BIN_PATH"),
            temp_path: env.get("LARAVEL_PDF_TEMP_PATH"),
            write_options_to_file: env.get("LARAVEL_PDF_WRITE_OPTIONS_TO_FILE").unwrap_or(true),
            no_sandbox: env.get("LARAVEL_PDF_NO_SANDBOX").unwrap_or(false),
        };
        config.php.dompdf = DompdfConfig {
            is_remote_enabled: env
                .get("LARAVEL_PDF_DOMPDF_REMOTE_ENABLED")
                .unwrap_or(false),
            chroot: env.get("LARAVEL_PDF_DOMPDF_CHROOT"),
            font_dir: env.get("LARAVEL_PDF_DOMPDF_FONT_DIR"),
            font_cache: env.get("LARAVEL_PDF_DOMPDF_FONT_CACHE"),
        };
        config
    }

    pub(crate) fn driver(&self, name: &str) -> Result<Arc<dyn PdfDriver>> {
        match name {
            "chrome" => Ok(Arc::new(ChromeDriver::trusted_network(self.chrome.clone()))),
            "cloudflare" => Ok(Arc::new(CloudflareDriver::new(
                &self.cloudflare.account_id,
                &self.cloudflare.api_token,
            )?)),
            "gotenberg" => {
                let mut driver = GotenbergDriver::new(&self.gotenberg.url);
                if let Some(username) = &self.gotenberg.username {
                    driver = driver.basic_auth(
                        username,
                        self.gotenberg.password.as_deref().unwrap_or_default(),
                    );
                }
                Ok(Arc::new(driver))
            }
            "weasyprint" => Ok(Arc::new(WeasyPrintDriver {
                binary: self.weasyprint.binary.clone(),
                timeout: self.weasyprint.timeout,
                arguments: self.weasyprint.arguments.clone(),
            })),
            "browsershot" | "dompdf" | "lambda" => {
                let engine = match name {
                    "dompdf" => PhpEngine::Dompdf,
                    "lambda" => PhpEngine::Lambda,
                    _ => PhpEngine::Browsershot,
                };
                let mut driver = PhpBridgeDriver::new(engine, &self.php.autoload);
                driver.php = self.php.binary.clone();
                driver.config = if engine == PhpEngine::Dompdf {
                    serde_json::to_value(&self.php.dompdf)?
                } else {
                    serde_json::to_value(&self.php.browsershot)?
                };
                Ok(Arc::new(driver))
            }
            _ => Err(Error::Invalid(format!("unknown driver: {name}"))),
        }
    }
}

impl std::fmt::Debug for PdfConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("PdfConfig")
            .field("driver", &self.driver)
            .field("cache", &self.cache)
            .field("chrome", &self.chrome)
            .field("weasyprint", &self.weasyprint)
            .finish_non_exhaustive()
    }
}
