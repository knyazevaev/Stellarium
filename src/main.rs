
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

fn main() {
    let event_loop =
        EventLoopBuilder::<BrowserEvent>::with_user_event().build();

    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("STELARIUM Browser")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("Не удалось создать окно STELARIUM");

    let html = include_str!("../ui/index.html");
    let css = include_str!("../ui/css/style.css");
    let js = include_str!("../ui/js/app.js");

    let html = html.replace(
        "</head>",
        &format!("<style>{}</style></head>", css),
    );

    let html = html.replace(
        "</body>",
        &format!("<script>{}</script></body>", js),
    );

    let size = window
        .inner_size()
        .to_logical::<u32>(window.scale_factor());

    let page_bounds = Rect {
        position: LogicalPosition::new(0, TOOLBAR_HEIGHT).into(),
        size: LogicalSize::new(
            size.width,
            size.height.saturating_sub(TOOLBAR_HEIGHT),
        )
        .into(),
    };

    let page = WebViewBuilder::new()
        .with_bounds(page_bounds)
        .with_url("https://www.google.com")
        .build_as_child(&window)
        .expect("Не удалось создать область сайта");

    let ui_proxy = proxy.clone();

    let ui_bounds = Rect {
        position: LogicalPosition::new(0, 0).into(),
        size: LogicalSize::new(size.width, TOOLBAR_HEIGHT).into(),
    };

    let ui = WebViewBuilder::new()
        .with_bounds(ui_bounds)
        .with_html(&html)
        .with_ipc_handler(move |request| {
            let message = request.body().to_string();

            let _ = ui_proxy.send_event(
                BrowserEvent::Command(message),
            );
        })
        .build_as_child(&window)
        .expect("Не удалось создать интерфейс STELARIUM");

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(BrowserEvent::Command(message)) => {
                if let Ok(command) =
                    serde_json::from_str::<serde_json::Value>(&message)
                {
                    let cmd = command["cmd"].as_str().unwrap_or("");

                    match cmd {
                        "navigate" => {
                            if let Some(url) = command["url"].as_str() {
                                let url = url.trim();

                                if url.starts_with("https://")
                                    || url.starts_with("http://")
                                {
                                    let _ = page.load_url(url);
                                } else if !url.is_empty() {
                                    let encoded = url.replace(' ', "+");
                                    let search_url = format!(
                                        "https://www.google.com/search?q={}",
                                        encoded
                                    );

                                    let _ = page.load_url(&search_url);
                                }
                            }
                        }

                        "back" => {
                            let _ = page.evaluate_script(
                                "history.back();",
                            );
                        }

                        "forward" => {
                            let _ = page.evaluate_script(
                                "history.forward();",
                            );
                        }

                        "reload" => {
                            let _ = page.reload();
                        }

                        "home" => {
                            let _ = page.load_url(
                                "https://www.google.com",
                            );
                        }

                        _ => {}
                    }
                }
            }

            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                let logical_size =
                    new_size.to_logical::<u32>(window.scale_factor());

                let page_bounds = Rect {
                    position: LogicalPosition::new(0, TOOLBAR_HEIGHT)
                        .into(),
                    size: LogicalSize::new(
                        logical_size.width,
                        logical_size.height
                            .saturating_sub(TOOLBAR_HEIGHT),
                    )
                    .into(),
                };

                let ui_bounds = Rect {
                    position: LogicalPosition::new(0, 0).into(),
                    size: LogicalSize::new(
                        logical_size.width,
                        TOOLBAR_HEIGHT,
                    )
                    .into(),
                };

                let _ = page.set_bounds(page_bounds);
                let _ = ui.set_bounds(ui_bounds);
            }

            Event::WindowEvent {
                event: WindowEvent::CloseRequested,
                ..
            } => {
                *control_flow = ControlFlow::Exit;
            }

            _ => {}
        }
    });
}
