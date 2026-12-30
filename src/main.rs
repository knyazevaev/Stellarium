mod preferences;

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

fn apply_layout(
    page: &wry::WebView,
    ui: &wry::WebView,
    width: u32,
    height: u32,
    expanded: bool,
) {
    if expanded {
        let _ = page.set_bounds(bounds(0, 0, width, height));
        let _ = ui.set_bounds(bounds(0, 0, width, height));
    } else {
        let _ = page.set_bounds(bounds(
            0,
            TOOLBAR_HEIGHT,
            width,
            height.saturating_sub(TOOLBAR_HEIGHT),
        ));
        let _ = ui.set_bounds(bounds(0, 0, width, TOOLBAR_HEIGHT));
    }
}

fn main() {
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

    let size = window.inner_size().to_logical::<u32>(window.scale_factor());

    // Until onboarding is complete, the interface occupies the whole window.
    let page = WebViewBuilder::new()
        .with_bounds(bounds(0, 0, size.width, size.height))
        .with_url("about:blank")
        .build_as_child(&window)
        .expect("Не удалось создать Chromium WebView");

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
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(BrowserEvent::Command(message)) => {
                if let Ok(command) = serde_json::from_str::<serde_json::Value>(&message) {
                    match command["cmd"].as_str().unwrap_or("") {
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
                                    let _ = page.load_url(value);
                                } else if !value.is_empty() {
                                    let encoded = url_encode(value);
                                    let _ = page.load_url(&format!("https://www.google.com/search?q={encoded}"));
                                }
                            }
                        }
                        "back" => { let _ = page.evaluate_script("history.back();"); }
                        "forward" => { let _ = page.evaluate_script("history.forward();"); }
                        "reload" => { let _ = page.reload(); }
                        "home" => { let _ = page.load_url("https://www.google.com"); }
                        "expand-ui" => {
                            expanded = true;
                            let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                            apply_layout(&page, &ui, current.width, current.height, expanded);
                        }
                        "compact-ui" => {
                            expanded = false;
                            let current = window.inner_size().to_logical::<u32>(window.scale_factor());
                            apply_layout(&page, &ui, current.width, current.height, expanded);
                        }
                        _ => {}
                    }
                }
            }
            Event::WindowEvent { event: WindowEvent::Resized(new_size), .. } => {
                let logical = new_size.to_logical::<u32>(window.scale_factor());
                apply_layout(&page, &ui, logical.width, logical.height, expanded);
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
