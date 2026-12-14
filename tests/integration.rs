//! Integration tests for `vaelx-laravel-config`.

use base64::Engine as _;
use laravel::Application;
use laravel::config::{Section, app::App};
use laravel::container::Inject;
use laravel::http::StatusCode;
use laravel::testing::prelude::*;
use neotales_config::{JsonFile, TomlFile, Value};
use vaelx_laravel_config::{LaravelConfigBridge, NeotalesConfig, NeotalesConfigExt as _};
#[cfg(feature = "reload")]
use vaelx_laravel_config::{NeotalesConfigReload, RefreshOutcome};

fn test_app_key() -> String {
    format!(
        "base64:{}",
        base64::engine::general_purpose::STANDARD.encode([0x44_u8; 32])
    )
}

#[tokio::test]
async fn hydrates_laravel_config_and_tracks_provenance_across_toml_json_and_memory() {
    let dir = tempfile::tempdir().expect("tempdir");
    let toml_path = dir.path().join("base.toml");
    let json_path = dir.path().join("local.json");

    std::fs::write(
        &toml_path,
        r#"
[app]
name = "BaseApp"
url = "https://base.example"

[features]
alpha = true
beta = false
"#,
    )
    .expect("write base.toml");

    std::fs::write(
        &json_path,
        r#"{"app": {"name": "JsonApp"}, "features": {"beta": true}}"#,
    )
    .expect("write local.json");

    let bridge = LaravelConfigBridge::new()
        .toml_file("base-toml", TomlFile::new(&toml_path))
        .json_file("local-json", JsonFile::new(&json_path))
        .memory(
            "cli-override",
            Value::map([(
                "custom",
                Value::map([("greeting", Value::from("hello-layered"))]),
            )]),
        )
        .map_env("custom.greeting", "CUSTOM_GREETING");

    let app = Application::configure()
        .for_testing(dir.path())
        .with_env("APP_KEY", test_app_key())
        .with_neotales_config(bridge)
        .expect("build neotales-config bridge")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/cfg",
                    |app_cfg: Section<App>,
                     layered: Section<NeotalesConfig>,
                     injected: Inject<NeotalesConfig>| async move {
                        let name: String = injected.get("app.name").expect("app.name");
                        let name_origin = layered.origin("app.name").expect("origin app.name");
                        let beta_origin = injected.origin("features.beta").expect("origin beta");
                        let alpha: bool = layered.get("features.alpha").expect("alpha");
                        let greeting: String =
                            injected.get("custom.greeting").expect("custom.greeting");
                        format!(
                            "{}|{}|{}|{}|{}|{}|{}",
                            app_cfg.name,
                            app_cfg.url,
                            name,
                            name_origin,
                            beta_origin,
                            alpha,
                            greeting
                        )
                    },
                );
            });
        })
        .create();

    let res = app.get("/cfg").await;
    res.assert_status(StatusCode::OK);
    assert_eq!(
        res.text(),
        "JsonApp|https://base.example|JsonApp|local-json|local-json|true|hello-layered"
    );
}

#[tokio::test]
async fn later_config_section_replacement_is_also_injected() {
    let dir = tempfile::tempdir().expect("tempdir");
    let bridge = LaravelConfigBridge::new().memory("initial", Value::map([("name", "initial")]));
    let replacement = NeotalesConfig::new(
        neotales_config::Builder::new()
            .memory("replacement", Value::map([("name", "replacement")]))
            .build()
            .expect("replacement"),
    );
    let app = Application::configure()
        .for_testing(dir.path())
        .with_env("APP_KEY", test_app_key())
        .with_neotales_config(bridge)
        .expect("bridge")
        .with_config(move |config, _| {
            config.set(replacement);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/config", |section: Section<NeotalesConfig>, injected: Inject<NeotalesConfig>| async move {
                    format!("{}|{}", section.get::<String>("name").expect("section"),
                        injected.get::<String>("name").expect("injected"))
                });
            });
        })
        .create();
    let res = app.get("/config").await;
    res.assert_status(StatusCode::OK);
    assert_eq!(res.text(), "replacement|replacement");
}

#[cfg(feature = "reload")]
#[tokio::test]
async fn later_reload_section_replacement_is_also_injected() {
    let dir = tempfile::tempdir().expect("tempdir");
    let replacement = NeotalesConfigReload::new(
        neotales_config::Builder::new()
            .memory("replacement", Value::map([("name", "replacement")]))
            .build_reloadable()
            .expect("replacement"),
    );
    let app = Application::configure()
        .for_testing(dir.path())
        .with_env("APP_KEY", test_app_key())
        .with_reloadable_neotales_config(
            LaravelConfigBridge::new().memory("initial", Value::map([("name", "initial")])),
        )
        .expect("bridge")
        .with_config(move |config, _| {
            config.set(replacement);
        })
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/config",
                    |section: Section<NeotalesConfigReload>,
                     injected: Inject<NeotalesConfigReload>| async move {
                        format!(
                            "{}|{}",
                            section.snapshot().get::<String>("name").expect("section"),
                            injected.snapshot().get::<String>("name").expect("injected")
                        )
                    },
                );
            });
        })
        .create();
    let res = app.get("/config").await;
    res.assert_status(StatusCode::OK);
    assert_eq!(res.text(), "replacement|replacement");
}

#[cfg(feature = "reload")]
fn build_reloadable_test_app(
    dir: &std::path::Path,
    toml_path: &std::path::Path,
    pinned: std::sync::Arc<std::sync::Mutex<Option<NeotalesConfig>>>,
) -> Application {
    let bridge = LaravelConfigBridge::new().toml_file("dynamic", TomlFile::new(toml_path));
    Application::configure()
        .for_testing(dir)
        .with_env("APP_KEY", test_app_key())
        .with_reloadable_neotales_config(bridge)
        .expect("build reloadable config")
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get(
                    "/banner",
                    |reload: Inject<NeotalesConfigReload>| async move {
                        let msg: String = reload.snapshot().get("banner.message").expect("banner");
                        format!("{}:{}", reload.generation(), msg)
                    },
                );
                route.post("/pin", move |reload: Inject<NeotalesConfigReload>| {
                    let pinned = std::sync::Arc::clone(&pinned);
                    async move {
                        *pinned.lock().expect("lock pinned") = Some(reload.snapshot());
                        "pinned"
                    }
                });
                route.post(
                    "/refresh",
                    |reload: Inject<NeotalesConfigReload>| async move {
                        match reload.refresh() {
                            RefreshOutcome::Reloaded => "reloaded",
                            RefreshOutcome::Unchanged => "unchanged",
                            RefreshOutcome::Failed(_) => "failed",
                            _ => "unknown",
                        }
                    },
                );
                route.get(
                    "/last-error",
                    |reload: Inject<NeotalesConfigReload>| async move {
                        if reload.last_error().is_some() {
                            "err"
                        } else {
                            "none"
                        }
                    },
                );
            });
        })
        .create()
}

#[tokio::test]
#[cfg(feature = "reload")]
async fn reloadable_config_refreshes_atomic_snapshots_on_file_update() {
    let dir = tempfile::tempdir().expect("tempdir");
    let toml_path = dir.path().join("dynamic.toml");

    std::fs::write(
        &toml_path,
        "[app]\nname = \"ReloadInitial\"\n\n[banner]\nmessage = \"v1\"\n",
    )
    .expect("write initial dynamic.toml");

    let pinned = std::sync::Arc::new(std::sync::Mutex::new(None::<NeotalesConfig>));
    let app = build_reloadable_test_app(dir.path(), &toml_path, std::sync::Arc::clone(&pinned));

    // Initial request sees generation 0 / v1.
    let res1 = app.get("/banner").await;
    res1.assert_status(StatusCode::OK);
    assert_eq!(res1.text(), "0:v1");

    // Pin an independent initial snapshot handle via a handler.
    app.post("/pin").await.assert_status(StatusCode::OK);
    let pinned_old_snapshot = pinned
        .lock()
        .expect("lock pinned")
        .take()
        .expect("pinned snapshot");
    assert_eq!(
        pinned_old_snapshot
            .get::<String>("banner.message")
            .expect("old msg"),
        "v1"
    );

    // Update file on disk and refresh.
    std::fs::write(
        &toml_path,
        r#"
[app]
name = "ReloadInitial"

[banner]
message = "v2"
"#,
    )
    .expect("write updated dynamic.toml");

    let refresh_res = app.post("/refresh").await;
    refresh_res.assert_status(StatusCode::OK);
    assert_eq!(refresh_res.text(), "reloaded");

    // New requests observe generation 1 / v2 while pinned_old_snapshot keeps v1.
    let res2 = app.get("/banner").await;
    res2.assert_status(StatusCode::OK);
    assert_eq!(res2.text(), "1:v2");
    assert_eq!(
        pinned_old_snapshot
            .get::<String>("banner.message")
            .expect("pinned v1"),
        "v1"
    );

    // Invalid TOML fails refresh without discarding the last good v2 snapshot.
    std::fs::write(&toml_path, "[app\nbroken =").expect("write invalid toml");
    let fail_res = app.post("/refresh").await;
    fail_res.assert_status(StatusCode::OK);
    assert_eq!(fail_res.text(), "failed");

    let err_flag = app.get("/last-error").await;
    assert_eq!(err_flag.text(), "err");

    let still_v2 = app.get("/banner").await;
    assert_eq!(still_v2.text(), "1:v2");
}
