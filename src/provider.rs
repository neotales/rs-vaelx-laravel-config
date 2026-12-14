//! Service provider and [`ApplicationBuilder`] extensions for `neotales-config`.

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::{ApplicationBuilder, ServiceProvider};

use crate::bridge::{BuiltLaravelConfig, LaravelConfigBridge, NeotalesConfig};
#[cfg(feature = "reload")]
use crate::bridge::{BuiltReloadableLaravelConfig, NeotalesConfigReload};

/// Registers [`NeotalesConfig`] (and optional `NeotalesConfigReload`) with Laravel Rust.
#[derive(Clone, Debug)]
pub struct NeotalesConfigServiceProvider {
    config: NeotalesConfig,
    #[cfg(feature = "reload")]
    reload: Option<NeotalesConfigReload>,
}

impl NeotalesConfigServiceProvider {
    /// Creates a provider serving an immutable [`NeotalesConfig`] snapshot.
    #[must_use]
    pub const fn new(config: NeotalesConfig) -> Self {
        Self {
            config,
            #[cfg(feature = "reload")]
            reload: None,
        }
    }

    /// Creates a provider serving both a [`NeotalesConfigReload`] holder and its initial snapshot.
    ///
    /// `Section<NeotalesConfig>` and `Inject<NeotalesConfig>` hold the startup snapshot.
    /// [`NeotalesConfigReload::snapshot()`] reads live reloaded snapshots; a pinned snapshot
    /// retains its initial values. Refresh does not rehydrate Laravel's startup `Env`.
    /// With a bridge, automatic hydration overlays `Env` via `with_envs`, so layer
    /// `Environment::process()` last when process environment must win over config files.
    #[cfg(feature = "reload")]
    #[must_use]
    pub fn reloadable(reload: NeotalesConfigReload) -> Self {
        let snapshot = reload.snapshot();
        Self {
            config: snapshot,
            reload: Some(reload),
        }
    }
}

impl ServiceProvider for NeotalesConfigServiceProvider {
    fn config(&self, config: &mut Config, _env: &Env) {
        config.set(self.config.clone());
        #[cfg(feature = "reload")]
        if let Some(reload) = &self.reload {
            config.set(reload.clone());
        }
    }

    fn register(&self, app: &mut Registrar) {
        let config = app
            .config()
            .get::<NeotalesConfig>()
            .cloned()
            .unwrap_or_else(|| self.config.clone());
        app.instance(config);
        #[cfg(feature = "reload")]
        if let Some(reload) = app
            .config()
            .get::<NeotalesConfigReload>()
            .cloned()
            .or_else(|| self.reload.clone())
        {
            app.instance(reload);
        }
    }
}

/// Extension methods attaching [`LaravelConfigBridge`] to [`ApplicationBuilder`].
pub trait NeotalesConfigExt: Sized {
    /// Builds an immutable [`NeotalesConfig`] snapshot, hydrates Laravel `Env` values, and
    /// registers [`NeotalesConfigServiceProvider`].
    ///
    /// # Errors
    ///
    /// Returns [`neotales_config::Error`] if building or parsing any configured source fails.
    fn with_neotales_config(
        self,
        bridge: LaravelConfigBridge,
    ) -> Result<Self, neotales_config::Error>;

    /// Builds a [`NeotalesConfigReload`] holder, hydrates Laravel's startup `Env` from the initial
    /// snapshot, and registers [`NeotalesConfigServiceProvider`].
    ///
    /// # Errors
    ///
    /// Returns [`neotales_config::Error`] if the initial build fails.
    #[cfg(feature = "reload")]
    fn with_reloadable_neotales_config(
        self,
        bridge: LaravelConfigBridge,
    ) -> Result<Self, neotales_config::Error>;
}

impl NeotalesConfigExt for ApplicationBuilder {
    fn with_neotales_config(
        self,
        bridge: LaravelConfigBridge,
    ) -> Result<Self, neotales_config::Error> {
        let BuiltLaravelConfig {
            config,
            env_vars,
            replace_env,
        } = bridge.build_snapshot()?;

        let builder = apply_env(self, env_vars, replace_env);
        Ok(builder.with_providers(|providers| {
            providers.add(NeotalesConfigServiceProvider::new(config));
        }))
    }

    #[cfg(feature = "reload")]
    fn with_reloadable_neotales_config(
        self,
        bridge: LaravelConfigBridge,
    ) -> Result<Self, neotales_config::Error> {
        let BuiltReloadableLaravelConfig {
            reload,
            env_vars,
            replace_env,
        } = bridge.build_reloadable_snapshot()?;

        let builder = apply_env(self, env_vars, replace_env);
        Ok(builder.with_providers(|providers| {
            providers.add(NeotalesConfigServiceProvider::reloadable(reload));
        }))
    }
}

fn apply_env(
    builder: ApplicationBuilder,
    env_vars: Vec<(String, String)>,
    replace_env: bool,
) -> ApplicationBuilder {
    if replace_env {
        builder.replace_env(Env::from_iter(env_vars))
    } else if env_vars.is_empty() {
        builder
    } else {
        builder.with_envs(env_vars)
    }
}
