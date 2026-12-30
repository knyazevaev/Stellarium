mod preferences;
mod browser_data;
mod session;
mod downloads;
mod pinned_tabs;
mod tab_groups;
mod tracking_params;
mod adblock;
mod site_zoom;

use tao::{
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
use wry::{
    dpi::{LogicalPosition, LogicalSize},
    Rect,
    WebViewBuilder,
};

const TOOLBAR_HEIGHT: u32 = 132;

#[derive(Debug)]
enum BrowserEvent {
    Command(String),
}

fn bounds(x: u32, y: u32, width: u32, height: u32) -> Rect {
    Rect {
        position: LogicalPosition::new(x, y).into(),
        size: LogicalSize::new(width, height).into(),
    }
}

#[cfg(target_os = "windows")]
fn raise_ui_above_pages(ui: &wry::WebView) {
    use windows::Win32::UI::WindowsAndMessaging::{
        SetWindowPos, HWND_TOP, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
    };
    use wry::WebViewExtWindows;

    // New child WebViews are created above existing children. Keep browser chrome
    // above page surfaces so the toolbar and tab strip remain interactive.
    unsafe {
        let _ = SetWindowPos(
            ui.hwnd(),
            Some(HWND_TOP),
            0,
            0,
            0,
            0,
            SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE,
        );
    }
}

const ZOOM_STEPS: [f64; 17] = [
    0.25, 1.0 / 3.0, 0.5, 2.0 / 3.0, 0.75, 0.8, 0.9, 1.0,
    1.1, 1.25, 1.5, 1.75, 2.0, 2.5, 3.0, 4.0, 5.0,
];

fn next_page_zoom(current: f64, command: &str) -> f64 {
    const EPS: f64 = 0.001;
    match command {
        "zoom-in" => ZOOM_STEPS.iter().copied().find(|level| *level > current + EPS).unwrap_or(5.0),
        "zoom-out" => ZOOM_STEPS.iter().rev().copied().find(|level| *level < current - EPS).unwrap_or(0.25),
        _ => 1.0,
    }
}

fn set_page_zoom(page: &wry::WebView, factor: f64) {
    let factor = factor.clamp(0.25, 5.0);
    #[cfg(target_os = "windows")]
    {
        use wry::WebViewExtWindows;
        unsafe { let _ = page.controller().SetZoomFactor(factor); }
    }
    #[cfg(not(target_os = "windows"))]
    { let _ = (page, factor); }
}

fn refresh_window_title(window: &tao::window::Window, _titles: &[String], _urls: &[String], _active_tab: usize) {
    window.set_title("STELARIUM");
}

fn apply_layout(
    pages: &[wry::WebView],
    active_tab: usize,
    ui: &wry::WebView,
    width: u32,
    height: u32,
    expanded: bool,
) {
    for (index, page) in pages.iter().enumerate() {
        let page_bounds = if index != active_tab {
            bounds(0, 0, 0, 0)
        } else if expanded {
            bounds(0, 0, width, height)
        } else {
            bounds(0, TOOLBAR_HEIGHT, width, height.saturating_sub(TOOLBAR_HEIGHT))
        };
        let _ = page.set_bounds(page_bounds);
    }
    let ui_bounds = if expanded { bounds(0, 0, width, height) } else { bounds(0, 0, width, TOOLBAR_HEIGHT) };
    let _ = ui.set_bounds(ui_bounds);
}

fn main() {
    adblock::initialize();
    let event_loop = EventLoopBuilder::<BrowserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("STELARIUM Browser")
        .with_inner_size(LogicalSize::new(1360.0, 860.0))
        .build(&event_loop)
        .expect("Не удалось создать окно STELARIUM");

    let html = include_str!("../ui/index.html");
    let css = include_str!("../ui/css/style.css");
    let js = include_str!("../ui/js/app.js");
    let html = html.replace("</head>", &format!("<style>{}</style></head>", css));
    let html = html.replace("</body>", &format!("<script>{}</script></body>", js));

    // All normal tabs share one persistent Chromium/WebView2 profile so cookies,
    // cache, local storage and sign-in state behave like a real browser profile.
    let profile_dir = directories::ProjectDirs::from("com", "Stelarium", "STELARIUM")
        .map(|project| project.data_local_dir().join("webview2"));
    if let Some(path) = &profile_dir { let _ = std::fs::create_dir_all(path); }
    let mut browser_context = wry::WebContext::new(profile_dir);

    let size = window.inner_size().to_logical::<u32>(window.scale_factor());

    // Restore the last browsing session from the local application data directory.
    let restored = session::load();
    let mut tab_urls = restored.tabs;
    let mut tab_ids: Vec<u64> = (0..tab_urls.len() as u64).collect();
    let mut tab_titles = vec![String::new(); tab_urls.len()];
    let mut next_tab_id = tab_ids.len() as u64;
    let mut site_zooms = site_zoom::SiteZoom::load();
    let mut tab_zooms = Vec::with_capacity(tab_urls.len());
    let mut pages = Vec::with_capacity(tab_urls.len());
    for (tab_index, url) in tab_urls.iter().enumerate() {
        let tab_id = tab_ids[tab_index];
        let page = WebViewBuilder::new_with_web_context(&mut browser_context)
            .with_bounds(bounds(0, 0, size.width, size.height))
            .with_navigation_handler(|url| {
                url.starts_with("https://") || url.starts_with("http://") || url == "about:blank"
            })
            .with_autoplay(false)
            .with_permission_handler(|_| wry::PermissionResponse::Deny)
            .with_new_window_req_handler({
                let popup_proxy = proxy.clone();
                move |url, _features| {
                    let message = serde_json::json!({"cmd":"new-tab","url":url}).to_string();
                    let _ = popup_proxy.send_event(BrowserEvent::Command(message));
                    wry::NewWindowResponse::Deny
                }
            })
            .with_download_started_handler({
                let download_proxy = proxy.clone();
                move |url, path| {
                    let message = serde_json::json!({"cmd":"download-started","url":url,"path":path.to_string_lossy()}).to_string();
                    let _ = download_proxy.send_event(BrowserEvent::Command(message));
                    true
                }
            })
            .with_download_completed_handler({
                let download_proxy = proxy.clone();
                move |url, path, success| {
                    let message = serde_json::json!({"cmd":"download-finished","url":url,"path":path.map(|p| p.to_string_lossy().to_string()),"success":success}).to_string();
                    let _ = download_proxy.send_event(BrowserEvent::Command(message));
                }
            })
.with_on_page_load_handler({
                let page_proxy = proxy.clone();
                move |event, url| {
                    let command = match event {
                        wry::PageLoadEvent::Started => "page-loading",
                        wry::PageLoadEvent::Finished => "page-loaded",
                    };
                    let message = serde_json::json!({"cmd":command,"url":url,"id":tab_id}).to_string();
                    let _ = page_proxy.send_event(BrowserEvent::Command(message));
                }
            })
            .with_document_title_changed_handler({
                let title_proxy = proxy.clone();
                move |title| {
                    let message = serde_json::json!({"cmd":"page-title","id":tab_id,"title":title}).to_string();
                    let _ = title_proxy.send_event(BrowserEvent::Command(message));
                }
            })
            .with_url(url)
            .build_as_child(&window)
            .expect("Не удалось восстановить вкладку Chromium");
        let zoom = site_zooms.get(url);
        set_page_zoom(&page, zoom);
        tab_zooms.push(zoom);
        pages.push(page);
    }
    let mut active_tab = restored.active_tab.min(pages.len().saturating_sub(1));

    let ui_proxy = proxy.clone();
    let ui = WebViewBuilder::new()
        .with_bounds(bounds(0, 0, size.width, size.height))
        .with_html(&html)
        .with_ipc_handler(move |request| {
            let _ = ui_proxy.send_event(BrowserEvent::Command(request.body().to_string()));
        })
        .build_as_child(&window)
        .expect("Не удалось создать интерфейс STELARIUM");

    let mut expanded = true;

    event_loop.run(move |event, _, control_flow| {
        let _keep_browser_context_alive = &browser_context;
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(BrowserEvent::Command(message)) => {
                if let Ok(command) = serde_json::from_str::<serde_json::Value>(&message) {
                    match command["cmd"].as_str().unwrap_or("") {
                        "sync-tabs" => {
                            let script = format!("window.__stelariumSetTabs({}, {}, {}, {}, {});", pages.len(), active_tab, serde_json::to_string(&tab_urls).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_ids).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_titles).unwrap_or_else(|_| "[]".into()));
                            let _ = ui.evaluate_script(&script);
                            let active_url = serde_json::to_string(&tab_urls[active_tab]).unwrap_or_else(|_| "\"\"".into());
                            let _ = ui.evaluate_script(&format!("window.__stelariumSetAddress({active_url});"));
                            let zoom_percent = (tab_zooms[active_tab] * 100.0).round() as u32;
                            let _ = ui.evaluate_script(&format!("window.__stelariumSetZoom({zoom_percent});"));
                        }
                        "new-tab" => {
                            if pages.len() < 30 {
                            let new_url = command["url"].as_str()
                                .filter(|url| url.starts_with("https://") || url.starts_with("http://") || *url == "about:blank")
                                .unwrap_or("https://duckduckgo.com")
                                .to_string();
                            let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                            if let Ok(new_page) = WebViewBuilder::new_with_web_context(&mut browser_context)
                                .with_bounds(bounds(0, TOOLBAR_HEIGHT, current.width, current.height.saturating_sub(TOOLBAR_HEIGHT)))
                                .with_navigation_handler(|url| {
                                    url.starts_with("https://") || url.starts_with("http://") || url == "about:blank"
                                })
                                .with_autoplay(false)
            .with_permission_handler(|_| wry::PermissionResponse::Deny)
                                .with_new_window_req_handler({
                                    let popup_proxy = proxy.clone();
                                    move |url, _features| {
                                        let message = serde_json::json!({"cmd":"new-tab","url":url}).to_string();
                                        let _ = popup_proxy.send_event(BrowserEvent::Command(message));
                                        wry::NewWindowResponse::Deny
                                    }
                                })
                                .with_download_started_handler({
                                    let download_proxy = proxy.clone();
                                    move |url, path| {
                                        let message = serde_json::json!({"cmd":"download-started","url":url,"path":path.to_string_lossy()}).to_string();
                                        let _ = download_proxy.send_event(BrowserEvent::Command(message));
                                        true
                                    }
                                })
                                .with_download_completed_handler({
                                    let download_proxy = proxy.clone();
                                    move |url, path, success| {
                                        let message = serde_json::json!({"cmd":"download-finished","url":url,"path":path.map(|p| p.to_string_lossy().to_string()),"success":success}).to_string();
                                        let _ = download_proxy.send_event(BrowserEvent::Command(message));
                                    }
                                })
.with_on_page_load_handler({
                                    let page_proxy = proxy.clone();
                                    move |event, url| {
                                        let command = match event {
                                            wry::PageLoadEvent::Started => "page-loading",
                                            wry::PageLoadEvent::Finished => "page-loaded",
                                        };
                                        let message = serde_json::json!({"cmd":command,"url":url,"id":next_tab_id}).to_string();
                                        let _ = page_proxy.send_event(BrowserEvent::Command(message));
                                    }
                                })
                                .with_document_title_changed_handler({
                                    let title_proxy = proxy.clone();
                                    let tab_id = next_tab_id;
                                    move |title| {
                                        let message = serde_json::json!({"cmd":"page-title","id":tab_id,"title":title}).to_string();
                                        let _ = title_proxy.send_event(BrowserEvent::Command(message));
                                    }
                                })
                                .with_url(&new_url)
                                .build_as_child(&window)
                            {
                                let zoom = site_zooms.get(&new_url);
                                set_page_zoom(&new_page, zoom);
                                pages.push(new_page);
                                tab_zooms.push(zoom);
                                tab_urls.push(new_url);
                                tab_ids.push(next_tab_id);
                                next_tab_id = next_tab_id.saturating_add(1);
                                tab_titles.push(String::new());
                                raise_ui_above_pages(&ui);
                                active_tab = pages.len() - 1;
                                refresh_window_title(&window, &tab_titles, &tab_urls, active_tab);
                                let _ = session::save(&tab_urls, active_tab);
                                apply_layout(&pages, active_tab, &ui, current.width, current.height, expanded);
                                let script = format!("window.__stelariumSetTabs({}, {}, {}, {}, {});", pages.len(), active_tab, serde_json::to_string(&tab_urls).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_ids).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_titles).unwrap_or_else(|_| "[]".into()));
                                let _ = ui.evaluate_script(&script);
                                let active_url = serde_json::to_string(&tab_urls[active_tab]).unwrap_or_else(|_| "\"\"".into());
                                let _ = ui.evaluate_script(&format!("window.__stelariumSetAddress({active_url});"));
                            }
                            }
                        }
                        "switch-tab" => {
                            if let Some(index) = command["index"].as_u64().map(|value| value as usize) {
                                if index < pages.len() {
                                    active_tab = index;
                                    refresh_window_title(&window, &tab_titles, &tab_urls, active_tab);
                                    let _ = session::save(&tab_urls, active_tab);
                                    refresh_window_title(&window, &tab_titles, &tab_urls, active_tab);
                                    let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                                    apply_layout(&pages, active_tab, &ui, current.width, current.height, expanded);
                                    let script = format!("window.__stelariumSetTabs({}, {}, {}, {}, {});", pages.len(), active_tab, serde_json::to_string(&tab_urls).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_ids).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_titles).unwrap_or_else(|_| "[]".into()));
                                    let _ = ui.evaluate_script(&script);
                                    let active_url = serde_json::to_string(&tab_urls[active_tab]).unwrap_or_else(|_| "\"\"".into());
                                    let _ = ui.evaluate_script(&format!("window.__stelariumSetAddress({active_url});"));
                                }
                            }
                        }
                        "close-tab" => {
                            if pages.len() > 1 {
                                let index = command["index"].as_u64().map(|value| value as usize).unwrap_or(active_tab);
                                if index < pages.len() {
                                    pages.remove(index);
                                    tab_zooms.remove(index);
                                    tab_urls.remove(index);
                                    tab_ids.remove(index);
                                    tab_titles.remove(index);
                                    if active_tab >= pages.len() { active_tab = pages.len() - 1; }
                                    else if index < active_tab { active_tab -= 1; }
                                    let _ = session::save(&tab_urls, active_tab);
                                    let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                                    apply_layout(&pages, active_tab, &ui, current.width, current.height, expanded);
                                    let script = format!("window.__stelariumSetTabs({}, {}, {}, {}, {});", pages.len(), active_tab, serde_json::to_string(&tab_urls).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_ids).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_titles).unwrap_or_else(|_| "[]".into()));
                                    let _ = ui.evaluate_script(&script);
                                    let active_url = serde_json::to_string(&tab_urls[active_tab]).unwrap_or_else(|_| "\"\"".into());
                                    let _ = ui.evaluate_script(&format!("window.__stelariumSetAddress({active_url});"));
                                }
                            }
                        }
                        "download-started" => {
                            let url = command["url"].as_str().unwrap_or("");
                            let path = command["path"].as_str().unwrap_or("");
                            let _ = downloads::started(url, path);
                            let data = downloads::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyDownloads({json});")); }
                        }
                        "download-finished" => {
                            let url = command["url"].as_str().unwrap_or("");
                            let path = command["path"].as_str();
                            let success = command["success"].as_bool().unwrap_or(false);
                            let _ = downloads::finished(url, path, success);
                            let data = downloads::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyDownloads({json});")); }
                        }
                        "page-loading" => {
                            if let Some(id) = command["id"].as_u64() { let _ = ui.evaluate_script(&format!("window.__stelariumSetTabLoading({id}, true);")); }
                        }
                        "page-title" => {
                            if let (Some(id), Some(title)) = (command["id"].as_u64(), command["title"].as_str()) {
                                if let Some(index) = tab_ids.iter().position(|tab_id| *tab_id == id) {
                                    let safe_title: String = title.chars().filter(|c| !c.is_control()).take(120).collect();
                                    tab_titles[index] = safe_title.clone();
                                    if index == active_tab { refresh_window_title(&window, &tab_titles, &tab_urls, active_tab); }
                                    let title_json = serde_json::to_string(&safe_title).unwrap_or_else(|_| "\"\"".into());
                                    let _ = ui.evaluate_script(&format!("window.__stelariumSetTabTitle({id}, {title_json});"));
                                }
                            }
                        }
                        "page-loaded" => {
                            if let Some(id) = command["id"].as_u64() { let _ = ui.evaluate_script(&format!("window.__stelariumSetTabLoading({id}, false);")); }
                            if let Some(url) = command["url"].as_str() {
                                let _ = browser_data::record_visit(url);
                                let tab_index = command["id"].as_u64().and_then(|id| tab_ids.iter().position(|tab_id| *tab_id == id));
                                if let Some(index) = tab_index {
                                    let previous_url = tab_urls[index].clone();
                                    pinned_tabs::rename_url(&previous_url, url);
                                    tab_groups::rename_url(&previous_url, url);
                                    tab_urls[index] = url.to_string();
                                    let zoom = site_zooms.get(url);
                                    tab_zooms[index] = zoom;
                                    set_page_zoom(&pages[index], zoom);
                                    let pinned = pinned_tabs::load();
                                    if let Ok(json) = serde_json::to_string(&pinned) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyPinnedTabs({json});")); }
                                    let groups = tab_groups::load();
                                    if let Ok(json) = serde_json::to_string(&groups) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyTabGroups({json});")); }
                                    let _ = session::save(&tab_urls, active_tab);
                                    let tabs_script = format!("window.__stelariumSetTabs({}, {}, {}, {}, {});", pages.len(), active_tab, serde_json::to_string(&tab_urls).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_ids).unwrap_or_else(|_| "[]".into()), serde_json::to_string(&tab_titles).unwrap_or_else(|_| "[]".into()));
                                    let _ = ui.evaluate_script(&tabs_script);
                                    if index == active_tab {
                                        let active_url = serde_json::to_string(url).unwrap_or_else(|_| "\"\"".into());
                                        let _ = ui.evaluate_script(&format!("window.__stelariumSetAddress({active_url});"));
                                        let zoom_percent = (tab_zooms[index] * 100.0).round() as u32;
                                        let _ = ui.evaluate_script(&format!("window.__stelariumSetZoom({zoom_percent});"));
                                    }
                                }
                                let data = browser_data::load();
                                if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyBrowserData({json});")); }
                            }
                        }
                        "load-downloads" => {
                            let data = downloads::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyDownloads({json});")); }
                        }
                        "open-downloads-folder" => {
                            #[cfg(target_os = "windows")]
                            { let _ = std::process::Command::new("explorer.exe").arg("shell:Downloads").spawn(); }
                        }
                        "clear-downloads" => {
                            let _ = downloads::clear();
                            let data = downloads::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyDownloads({json});")); }
                        }
                        "load-browser-data" => {
                            let data = browser_data::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyBrowserData({json});")); }
                        }
                        "add-history" => {
                            if let Some(url) = command["url"].as_str() { let _ = browser_data::record_visit(url); }
                        }
                        "add-bookmark" => {
                            if let Some(url) = command["url"].as_str() {
                                let title = command["title"].as_str().unwrap_or(url);
                                let _ = browser_data::add_bookmark(url, title);
                            }
                            let data = browser_data::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyBrowserData({json});")); }
                        }
                        "remove-bookmark" => {
                            if let Some(url) = command["url"].as_str() { let _ = browser_data::remove_bookmark(url); }
                            let data = browser_data::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyBrowserData({json});")); }
                        }
                        "clear-history" => {
                            let _ = browser_data::clear_history();
                            let data = browser_data::load();
                            if let Ok(json) = serde_json::to_string(&data) { let _ = ui.evaluate_script(&format!("window.__stelariumApplyBrowserData({json});")); }
                        }
                        "load-tab-groups" => {
                            let groups = tab_groups::load();
                            if let Ok(json) = serde_json::to_string(&groups) {
                                let _ = ui.evaluate_script(&format!("window.__stelariumApplyTabGroups({json});"));
                            }
                        }
                        "create-tab-group" => {
                            let name = command["name"].as_str().unwrap_or("");
                            let color = command["color"].as_str().unwrap_or("#a78bfa");
                            if let Ok(mut groups) = tab_groups::create(name, color) {
                                if let Some(url) = command["url"].as_str() {
                                    if let Ok(updated) = tab_groups::assign(url, Some(name)) { groups = updated; }
                                }
                                if let Ok(json) = serde_json::to_string(&groups) {
                                    let _ = ui.evaluate_script(&format!("window.__stelariumApplyTabGroups({json});"));
                                }
                            } else {
                                let _ = ui.evaluate_script("window.__stelariumToast('Не удалось создать группу. Проверьте название и лимит групп.');");
                            }
                        }
                        "assign-tab-group" => {
                            if let Some(url) = command["url"].as_str() {
                                let name = command["name"].as_str();
                                if let Ok(groups) = tab_groups::assign(url, name) {
                                    if let Ok(json) = serde_json::to_string(&groups) {
                                        let _ = ui.evaluate_script(&format!("window.__stelariumApplyTabGroups({json});"));
                                    }
                                }
                            }
                        }
                        "set-pinned-tab" => {
                            if let Some(url) = command["url"].as_str() {
                                let pinned = command["pinned"].as_bool().unwrap_or(false);
                                if let Ok(urls) = pinned_tabs::set(url, pinned) {
                                    if let Ok(json) = serde_json::to_string(&urls) {
                                        let _ = ui.evaluate_script(&format!("window.__stelariumApplyPinnedTabs({json});"));
                                    }
                                }
                            }
                        }
                        "load-pinned-tabs" => {
                            let urls = pinned_tabs::load();
                            if let Ok(json) = serde_json::to_string(&urls) {
                                let _ = ui.evaluate_script(&format!("window.__stelariumApplyPinnedTabs({json});"));
                            }
                        }
                        "load-preferences" => {
                            let preferences = preferences::load();
                            if let Ok(json) = serde_json::to_string(&preferences) {
                                let script = format!("window.__stelariumApplyPreferences({json});");
                                let _ = ui.evaluate_script(&script);
                            }
                        }
                        "save-preferences" => {
                            if let Ok(value) = serde_json::from_value::<preferences::Preferences>(command["preferences"].clone()) {
                                let _ = preferences::save(&value);
                            }
                        }
                        "navigate" => {
                            if let Some(value) = command["url"].as_str() {
                                let value = value.trim();
                                if value.starts_with("https://") || value.starts_with("http://") {
                                    let clean_enabled = preferences::load().clean_tracking_params;
                                    let target = if clean_enabled { tracking_params::clean(value) } else { value.to_string() };
                                    let previous_url = tab_urls[active_tab].clone();
                                    pinned_tabs::rename_url(&previous_url, &target);
                                    tab_groups::rename_url(&previous_url, &target);
                                    let _ = pages[active_tab].load_url(&target);
                                    tab_urls[active_tab] = target.clone();
                                    let _ = session::save(&tab_urls, active_tab);
                                    let _ = browser_data::record_visit(&target);
                                } else if !value.is_empty() {
                                    let encoded = url_encode(value);
                                    let search_url = format!("https://duckduckgo.com/?q={encoded}");
                                    let _ = pages[active_tab].load_url(&search_url);
                                    tab_urls[active_tab] = search_url.clone();
                                    let _ = session::save(&tab_urls, active_tab);
                                    let _ = browser_data::record_visit(&search_url);
                                }
                            }
                        }
                        "find-in-page" => {
                            let query = command["query"].as_str().unwrap_or("");
                            let direction = command["direction"].as_str().unwrap_or("next");
                            let script = if direction == "clear" {
                                "window.getSelection()?.removeAllRanges();".to_string()
                            } else {
                                let query_json = serde_json::to_string(query).unwrap_or_else(|_| "\"\"".into());
                                let backwards = if direction == "previous" { "true" } else { "false" };
                                format!("window.find({query_json}, false, {backwards}, true, false, true, false);")
                            };
                            let _ = pages[active_tab].evaluate_script(&script);
                        }
                        "back" => { let _ = pages[active_tab].evaluate_script("history.back();"); }
                        "forward" => { let _ = pages[active_tab].evaluate_script("history.forward();"); }
                        "reload" => { let _ = pages[active_tab].reload(); }
                        "print" => { let _ = pages[active_tab].print(); }
                        "home" => { let previous_url = tab_urls[active_tab].clone(); pinned_tabs::rename_url(&previous_url, "https://duckduckgo.com"); tab_groups::rename_url(&previous_url, "https://duckduckgo.com"); let _ = pages[active_tab].load_url("https://duckduckgo.com"); tab_urls[active_tab] = "https://duckduckgo.com".into(); let _ = session::save(&tab_urls, active_tab); let _ = browser_data::record_visit("https://duckduckgo.com"); }
                        "zoom-in" | "zoom-out" | "zoom-reset" => {
                            if active_tab < pages.len() {
                                let next = next_page_zoom(
                                    tab_zooms[active_tab],
                                    command["cmd"].as_str().unwrap_or(""),
                                );
                                tab_zooms[active_tab] = next;
                                set_page_zoom(&pages[active_tab], next);
                                let _ = site_zooms.set(&tab_urls[active_tab], next);
                                let _ = site_zooms.save();
                                let percent = (next * 100.0).round() as u32;
                                let _ = ui.evaluate_script(&format!("window.__stelariumSetZoom({percent});"));
                            }
                        }
                        "toggle-fullscreen" => {
                            if window.fullscreen().is_some() {
                                window.set_fullscreen(None);
                            } else {
                                window.set_fullscreen(Some(tao::window::Fullscreen::Borderless(None)));
                            }
                        }
                        "expand-ui" => {
                            expanded = true;
                            let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                            apply_layout(&pages, active_tab, &ui, current.width, current.height, expanded);
                        }
                        "compact-ui" => {
                            expanded = false;
                            let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                            apply_layout(&pages, active_tab, &ui, current.width, current.height, expanded);
                        }
                        _ => {}
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(new_size), .. } => {
                let logical = new_size.to_logical::<u32>(window.scale_factor());
                apply_layout(&pages, active_tab, &ui, logical.width, logical.height, expanded);
            }
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            _ => {}
        }
    });
}

fn url_encode(value: &str) -> String {
    value.bytes().map(|byte| {
        if byte.is_ascii_alphanumeric() || b"-_.~".contains(&byte) {
            (byte as char).to_string()
        } else if byte == b' ' {
            "+".to_string()
        } else {
            format!("%{byte:02X}")
        }
    }).collect()
}
