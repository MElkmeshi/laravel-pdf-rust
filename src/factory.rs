use std::{collections::BTreeMap, sync::Arc};

use laravel::foundation::ServiceProvider;
use serde_json::Value;
use spatie_package_tools::Package;

use crate::{drivers::PdfDriver, *};

#[derive(Clone)]
pub struct PdfFactory {
    defaults: PdfBuilder,
    drivers: BTreeMap<String, Arc<dyn PdfDriver>>,
    config: PdfConfig,
}

impl PdfFactory {
    pub fn new(defaults: PdfBuilder) -> Self {
        Self {
            defaults,
            drivers: BTreeMap::new(),
            config: PdfConfig::default(),
        }
    }

    pub fn defaults(&mut self, defaults: PdfBuilder) {
        self.defaults = defaults;
    }

    pub fn builder(&self) -> PdfBuilder {
        let mut builder = self.defaults.clone();
        builder.cache_config = self.config.cache.clone();
        builder
    }

    pub fn html(&self, html: impl Into<String>) -> PdfBuilder {
        self.builder().html(html)
    }

    pub fn view(&self, name: impl Into<String>, data: Value) -> PdfBuilder {
        self.builder().view(name, data)
    }

    /// Decrypt with the application's encrypter, including any custom implementation.
    pub fn decrypt(&self, bytes: &[u8], password: &str) -> Result<Vec<u8>> {
        self.defaults.encrypter.decrypt(bytes, password)
    }

    pub fn decrypt_file(
        &self,
        path: impl AsRef<std::path::Path>,
        password: &str,
    ) -> Result<Vec<u8>> {
        self.decrypt(&std::fs::read(path)?, password)
    }

    pub fn register_driver(&mut self, name: impl Into<String>, driver: impl PdfDriver + 'static) {
        self.drivers.insert(name.into(), Arc::new(driver));
    }

    pub fn driver(&self, name: &str) -> Result<PdfBuilder> {
        let mut builder = self.builder();
        builder.driver = match self.drivers.get(name) {
            Some(driver) => driver.clone(),
            None => self.config.driver(name)?,
        };
        Ok(builder)
    }

    pub(crate) fn resolve_driver(&self, identity: &str) -> Result<Arc<dyn PdfDriver>> {
        if self.defaults.driver.cache_identity() == identity {
            return Ok(self.defaults.driver.clone());
        }
        if let Some(driver) = self
            .drivers
            .values()
            .find(|driver| driver.cache_identity() == identity)
        {
            return Ok(driver.clone());
        }
        for name in [
            "chrome",
            "cloudflare",
            "gotenberg",
            "weasyprint",
            "browsershot",
            "dompdf",
            "lambda",
        ] {
            // Unselected cloud backends need not have credentials configured.
            if let Ok(driver) = self.config.driver(name)
                && driver.cache_identity() == identity
            {
                return Ok(driver);
            }
        }
        Err(Error::Invalid("queued PDF driver is not registered".into()))
    }
}

/// Register the configured factory and environment-backed typed settings.
/// Application config and container bindings retain their native override precedence.
pub fn service_provider(factory: PdfFactory) -> impl ServiceProvider {
    Package::new("pdf")
        .config(|config, env| {
            config.set(PdfConfig::from_env(env));
        })
        .register(move |app| {
            let mut factory = factory.clone();
            factory.config = app.config().section::<PdfConfig>().clone();
            app.singleton(move |_| {
                let factory = factory.clone();
                async move {
                    let mut factory = factory;
                    if let Some(driver) = &factory.config.driver {
                        factory.defaults.driver = factory.driver(driver)?.driver;
                    }
                    Ok(factory)
                }
            });
        })
}
