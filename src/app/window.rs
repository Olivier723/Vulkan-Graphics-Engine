use std::sync::Arc;

use winit:: {
    application::ApplicationHandler, 
    event::WindowEvent, 
    event_loop::ActiveEventLoop, 
    window::{WindowId, Window}
};

use crate::{info, VlkApp};

impl ApplicationHandler for VlkApp {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        let attribs = Window::default_attributes().with_title("Vulkan App");
        self.window = Some(Arc::new(event_loop.create_window(attribs).unwrap()));
    }

    fn window_event(
            &mut self,
            event_loop: &ActiveEventLoop,
            window_id: WindowId,
            event: WindowEvent,
        ) {
        
        match event {
            WindowEvent::CloseRequested => {
                info!("Closing window, id: {window_id:?}");
                event_loop.exit();
            },
            WindowEvent::RedrawRequested => {
                info!("Redraw Requested");
            }
            _ => (),
        }
    }
}