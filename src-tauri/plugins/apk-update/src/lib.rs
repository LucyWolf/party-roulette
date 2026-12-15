//! Android-Update: die App darf sich nicht selbst ersetzen. Sie kann aber die neue
//! APK laden und das Installationsfenster öffnen – dann reicht ein Tipp auf
//! „Aktualisieren". Gleicher Signaturschlüssel = Daten bleiben erhalten.
#![cfg_attr(not(target_os = "android"), allow(dead_code, unused_imports))]
use serde::Serialize;
use tauri::{
    plugin::{Builder, PluginHandle, TauriPlugin},
    Manager, Runtime, State,
};

struct Handle<R: Runtime>(PluginHandle<R>);

#[derive(Serialize)]
struct InstallArgs {
    url: String,
}

#[tauri::command]
async fn install<R: Runtime>(handle: State<'_, Handle<R>>, url: String) -> Result<(), String> {
    if !url.starts_with("https://github.com/LucyWolf/party-roulette/releases/download/") {
        return Err("Unerwartete Download-Adresse".into());
    }
    // run_mobile_plugin gibt es nur in Android- und iOS-Bauten
    #[cfg(target_os = "android")]
    return handle
        .0
        .run_mobile_plugin::<()>("install", InstallArgs { url })
        .map_err(|e| e.to_string());
    #[cfg(not(target_os = "android"))]
    {
        let _ = (handle, url);
        Err("Nur auf Android".into())
    }
}

pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("apk-update")
        .invoke_handler(tauri::generate_handler![install])
        .setup(|_app, _api| {
            #[cfg(target_os = "android")]
            {
                let handle = _api.register_android_plugin("io.github.lucywolf.apkupdate", "ApkUpdatePlugin")?;
                _app.manage(Handle(handle));
            }
            Ok(())
        })
        .build()
}
