use std::sync::Arc;

use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

use core::App;
use winit::{
    event::{Event, WindowEvent},
    event_loop::EventLoop,
    window::Window,
};

#[wasm_bindgen(start)]
pub fn start() {
    // Browser-friendly panics + logs
    std::panic::set_hook(Box::new(console_error_panic_hook::hook));
    let _ = console_log::init_with_level(log::Level::Info);

    // Build event loop & window attributes
    let event_loop = EventLoop::new().expect("EventLoop::new");
    let mut attrs = Window::default_attributes();

    // On web: bind to an existing <canvas id="canvas">
    #[cfg(target_arch = "wasm32")]
    {
        use wasm_bindgen::JsCast;
        use winit::platform::web::WindowAttributesExtWebSys;

        let doc = web_sys::window().unwrap().document().unwrap();
        let canvas = doc
            .get_element_by_id("canvas")
            .expect("missing <canvas id=\"canvas\"> in index.html")
            .dyn_into::<web_sys::HtmlCanvasElement>()
            .unwrap();

        attrs = attrs.with_canvas(Some(canvas));
    }

    let window = event_loop
        .create_window(attrs)
        .expect("create_window failed");

    // Do async init (App::new) then run the event loop
    spawn_local(run(event_loop, window));
}

async fn run(event_loop: EventLoop<()>, window: Window) {
    // Create shared core App (your async initializer)
    let mut app = App::new(Arc::new(window)).await.expect("App::new failed");
    app.window().request_redraw();

    // Drive events like your native version
    event_loop
        .run(move |event, target| {
            match event {
                Event::WindowEvent { event, .. } => match event {
                    WindowEvent::CloseRequested => target.exit(),
                    WindowEvent::RedrawRequested => {
                        let _ = app.render();
                        app.window().request_redraw();
                    }
                    WindowEvent::Resized(size) => {
                        app.resize(size);
                    }
                    _ => {}
                },
                // (Optional) uncomment for continuous redraws even without events:
                // Event::AboutToWait => app.window().request_redraw(),
                _ => {}
            }
        })
        .expect("event_loop run");
}
