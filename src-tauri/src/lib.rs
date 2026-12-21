//! 紫微斗数桌面应用 Rust 核心。
//!
//! AI 流量一律经本进程 reqwest 发出（前端无网络权限）；
//! 提供商配置持久化于应用配置目录 ai-providers.json。

mod ai;
mod classics;
mod commands;
mod store;

use commands::AppState;
use tauri::Manager;
// 该 crate 仅 Android 分支实际调用；桌面端保留引用以消除 cargo 的 unused_dependencies 警告。
use tauri_plugin_fs as _;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .plugin(tauri_plugin_sql::Builder::new().build());

    // Android 上古籍库随包以 APK assets 提供，需 fs 插件在 Rust 侧读取 asset:// 资源。
    // 桌面端不注册该插件，保持原有权限面不变（前端无网络、无额外文件权限）。
    #[cfg(mobile)]
    let builder = builder.plugin(tauri_plugin_fs::init());

    builder
        .setup(|app| {
            // 启动时确保古籍原典库（classics.db）就位：主拷贝程序同目录，只读布局按需回落（设计 M1/R17）
            if let Err(e) = classics::init(app.handle()) {
                eprintln!("classics.db 初始化失败：{e}");
            }
            // 启动时从磁盘恢复提供商配置
            let loaded = store::load(app.handle());
            match loaded {
                Ok(s) => {
                    *app.state::<AppState>()
                        .providers
                        .lock()
                        .expect("providers mutex poisoned") = s;
                }
                Err(e) => {
                    eprintln!("加载 ai-providers.json 失败（按空配置继续）：{e}");
                }
            }
            Ok(())
        })
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::providers_list,
            commands::provider_save,
            commands::provider_delete,
            commands::provider_set_active,
            commands::active_provider_id,
            commands::presets_list,
            commands::provider_test,
            commands::ai_chat,
            commands::ai_cancel,
            classics::classics_db_init,
            classics::classics_db_path,
            classics::classics_db_reset,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
