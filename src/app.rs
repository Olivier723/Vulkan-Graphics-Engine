pub mod window;
pub mod graphics;

use std::sync::Arc;
use winit::{event_loop::EventLoop, window::Window};

use crate::app::graphics::VlkGraphics;

#[macro_export]
macro_rules! info {
    ($($arg:tt)*) => {
        println!("INFO: {}", format!($($arg)*));
    };
}

#[macro_export]
macro_rules! error_log {
    ($($arg:tt)*) => {
        eprintln!("ERROR: {}", format!($($arg)*));
    };
}

pub struct VlkApp {
    pub window: Option<Arc<Window>>,
    pub graphics: VlkGraphics
}

impl VlkApp {
    pub fn init(event_loop: &EventLoop<()>) -> Self {

        Self {
            window: None,
            graphics: VlkGraphics::init(event_loop),
        }
    }

    pub fn run(&mut self, event_loop: EventLoop<()>) {

        event_loop.run_app(self).unwrap();

        let devices = self.graphics.get_physical_devices();

        VlkGraphics::print_devices_info(devices.clone());

        let chosen_device = self.graphics.choose_device(devices, self.window.clone().unwrap()).unwrap();

        self.graphics.create_device(chosen_device);
    }
}