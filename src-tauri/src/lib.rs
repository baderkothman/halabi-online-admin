mod keychain;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let minidump = sentry::integrations::minidump::MinidumpIntegration::new();
    let dsn = std::env::var("SENTRY_DSN")
        .ok()
        .or_else(|| option_env!("SENTRY_DSN").map(str::to_owned));
    let environment = if cfg!(debug_assertions) {
        "development"
    } else {
        "production"
    };
    let traces_sample_rate = if cfg!(debug_assertions) { 1.0 } else { 0.1 };
    let mut sentry_options = sentry::ClientOptions::new()
        .maybe_release(sentry::release_name!())
        .environment(environment)
        .traces_sample_rate(traces_sample_rate)
        .add_integration(minidump);
    if let Some(dsn) = dsn.as_deref() {
        sentry_options = sentry_options.dsn(dsn);
    }
    let _sentry_guard = sentry::init(sentry_options);
    sentry::configure_scope(|scope| scope.set_tag("runtime", "tauri"));

    tauri::Builder::default()
        // `opener` is the only plugin enabled, and its capability file narrows
        // it to the mailto:, https: and WhatsApp URLs the admin workflows need.
        .plugin(tauri_plugin_opener::init())
        // Checks GitHub Releases for a newer signed build and installs it;
        // `process` is only used to relaunch the app once the update lands.
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_notification::init())
        .invoke_handler(tauri::generate_handler![
            keychain::store_session,
            keychain::load_session,
            keychain::clear_session,
        ])
        .run(tauri::generate_context!())
        .expect("error while running Halabi Online Admin");
}
