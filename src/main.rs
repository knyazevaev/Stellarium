use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};

use wry::{Rect, WebView, WebViewBuilder};

#[derive(Debug)]
enum UserEvent {
    Command(String),
}

fn make_bounds(width: f64, height: f64, top: f64) -> Rect {
    Rect {
        position: LogicalPosition::new(0.0, top).into(),
        size: LogicalSize::new(width, (height - top).max(0.0)).into(),
    }
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let window = WindowBuilder::new()
        .with_title("STELARIUM Browser")
        .with_inner_size(LogicalSize::new(1280.0, 800.0))
        .build(&event_loop)
        .expect("Failed to create STELARIUM window");

    let size = window.inner_size().to_logical::<f64>(window.scale_factor());

    let html = include_str!("../ui/index.html")
        .replace(
            r#"<link rel="stylesheet" href="css/style.css">"#,
            &format!(
                "<style>{}</style>",
                include_str!("../ui/css/style.css")
            ),
        )
        .replace(
            r#"<script src="js/app.js"></script>"#,
            &format!(
                "<script>{}</script>",
                include_str!("../ui/js/app.js")
            ),
        );

    let ui_webview = WebViewBuilder::new()
        .with_html(&html)?
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(size.width, size.height).into(),
        })
        .with_ipc_handler(move |request| {
            let message = request.body().to_string();
            let _ = proxy.send_event(UserEvent::Command(message));
        })
        .build_as_child(&window)?;

    let page_webview = WebViewBuilder::new()
        .with_url("about:blank")
        .with_bounds(make_bounds(size.width, size.height, 104.0))
        .build_as_child(&window)?;

    let _ui_webview = ui_webview;

    page_webview.set_visible(false)?;

    let mut page: WebView = page_webview;

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;

        match event {
            Event::UserEvent(UserEvent::Command(message)) => {
                let command: serde_json::Value =
                    match serde_json::from_str(&message) {
                        Ok(value) => value,
                        Err(error) => {
                            eprintln!("Invalid browser command: {error}");
                            return;
                        }
                    };

                match command["cmd"].as_str().unwrap_or("") {
                    "navigate" => {
                        if let Some(url) = command["url"].as_str() {
                            if url.starts_with("https://")
                                || url.starts_with("http://")
                            {
                                if let Err(error) = page.load_url(url) {
                                    eprintln!("Navigation error: {error}");
                                } else {
                                    let _ = page.set_visible(true);
                                }
                            }
                        }
                    }

                    "back" => {
                        let _ = page.go_back();
                    }

                    "forward" => {
                        let _ = page.go_forward();
                    }

                    "reload" => {
                        let _ = page.reload();
                    }

                    "home" => {
                        let _ = page.set_visible(false);
                    }

                    _ => {
                        eprintln!("Unknown browser command");
                    }
                }
            }

            Event::WindowEvent {
                event: WindowEvent::Resized(new_size),
                ..
            } => {
                let logical = new_size.to_logical::<f64>(
                    window.scale_factor(),
                );

                let ui_bounds = Rect {
                    position: LogicalPosition::new(0.0, 0.0).into(),
                    size: LogicalSize::new(
                        logical.width,
                        logical.height,
                    )
                    .into(),
                };

                let _ = _ui_webview.set_bounds(ui_bounds);

                let _ = page.set_bounds(make_bounds(
                    logical.width,
                    logical.height,
                    104.0,
                ));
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
