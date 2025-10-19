use std::sync::Arc;

use vulkano::{
    buffer::{
        Buffer, BufferContents, BufferCreateInfo, BufferUsage
    }, device::{
        physical::{
            PhysicalDevice, PhysicalDeviceType
        }, 
        Device, 
        DeviceCreateInfo, 
        DeviceExtensions, 
        Queue, 
        QueueCreateInfo, 
        QueueFlags
    }, instance::{Instance, InstanceCreateFlags, InstanceCreateInfo}, library::VulkanLibrary, memory::allocator::{
        AllocationCreateInfo, MemoryTypeFilter, StandardMemoryAllocator
    }, pipeline::graphics::vertex_input::Vertex, swapchain::Surface
};

use winit::{event_loop::EventLoop, window::Window};

use crate::{error_log, info};

#[derive(BufferContents, Vertex)]
#[repr(C)]
pub struct VlkVertex {
    #[format(R32G32_SFLOAT)]
    position: [f32; 2],
}

pub struct VlkTriangle {
    vertices: [VlkVertex; 3],
}

pub struct VlkGraphics {
    pub instance: Arc<Instance>,
    pub physical_device: Option<Arc<PhysicalDevice>>,
    pub device: Option<Arc<Device>>,
    mem_alloc: Option<Arc<StandardMemoryAllocator>>
}

impl VlkGraphics {

    pub fn init(event_loop: &EventLoop<()>) -> Self {
        Self {
            instance: Self::create_instance(event_loop).unwrap(),
            physical_device: None,
            device: None,
            mem_alloc: None
        }
    }

    fn create_instance(event_loop: &EventLoop<()>) -> Option<Arc<Instance>> {
        let lib = match VulkanLibrary::new() {
            Ok(lib) => lib,
            Err(err) => {
                error_log!("Unable to create libraries: {err}");
                return None;
            },
        };

        let exts = match Surface::required_extensions(event_loop) {
            Ok(exts) => exts,
            Err(err) => {
                error_log!("Unable to get required extensions for the window: {err}");
                return None;
            }
        };

        let instance_result = Instance::new(
    lib,
InstanceCreateInfo {
                flags: InstanceCreateFlags::ENUMERATE_PORTABILITY,
                enabled_extensions: exts,
                ..Default::default()
            },
        );

        match instance_result {
            Ok(inst) => return Some(inst),
            Err(_) => {
                error_log!("[ERROR] Unable to create an instance");
                return None;
            }
        }
    }

    pub fn get_physical_devices(&self) -> Vec<Arc<PhysicalDevice>> {
        let devices= self.instance.enumerate_physical_devices().expect("Unable to enumerate devices");
        devices.collect()
    }

    pub fn choose_device(&self, devices: Vec<Arc<PhysicalDevice>>, window: Arc<Window>) -> Option<Arc<PhysicalDevice>> {

        let device_exts = DeviceExtensions {
            khr_swapchain: true,
            ..DeviceExtensions::empty()
        };

        let surface = match Surface::from_window(self.instance.clone(), window) {
            Ok(surface) => surface,
            Err(err) => {
                error_log!("creating window : {err}");
                return None;
            }
        };

        let (physical_device, queue_family_index) = devices.into_iter().filter(|device| {
            device.supported_extensions().contains(&device_exts) // Looking for devices that support creating a swapchain
        })
        .filter_map(|device| {
            device.queue_family_properties().iter().enumerate()
                .position(|(i, q)| {
                    q.queue_flags.contains(QueueFlags::GRAPHICS) // Supports graphics operations
                    && device.surface_support(i as u32, &surface).unwrap_or(false) // Able to present images to the surface
                })
                .map(|q| (device, q as u32))
        })
        .min_by_key(|(device, _) | match device.properties().device_type {
            PhysicalDeviceType::DiscreteGpu => 0,
            PhysicalDeviceType::IntegratedGpu => 1,
            PhysicalDeviceType::VirtualGpu => 2,
            PhysicalDeviceType::Cpu => 3,
            _ => 4,
        }).expect("No device matching requirements");

        Some(physical_device)
    }

    pub fn create_device(&self, physical_device: Arc<PhysicalDevice>) -> (Arc<Device>, Vec<Arc<Queue>>){
        let queue_family_index = physical_device
            .queue_family_properties()
            .iter()
            .enumerate()
            .position(|(_queue_family_index, queue_family_properties)| {
                queue_family_properties.queue_flags.contains(QueueFlags::GRAPHICS)
            })
            .expect("couldn't find a graphical queue family") as u32;


        
        let (device, queues) = Device::new(
            physical_device,
            DeviceCreateInfo {
                // here we pass the desired queue family to use by index
                queue_create_infos: vec![QueueCreateInfo {
                    queue_family_index,
                    ..Default::default()
                }],
                ..Default::default()
            },
        ).expect("failed to create device");

        (device, queues.collect())
    }

    pub fn print_devices_info(devices: Vec<Arc<PhysicalDevice>>) {

        for (idx, device) in devices.into_iter().enumerate() {
            let props = device.properties();
            info!("Device {idx}");
            info!("Name: {} (type: {:?})", props.device_name, props.device_type);
            info!("API Version: {}", props.api_version);
    
            for family in device.queue_family_properties() {
                info!("Found a queue family with {:?} queue(s)", family.queue_count);
            }

        }
    }

    pub fn create_memory_allocator(&mut self) {
        let device = self.device.clone().unwrap();
        self.mem_alloc = Some(Arc::new(StandardMemoryAllocator::new_default(device)));

    }

    pub fn create_vertex_buffer(&self) {
        let triangle = VlkTriangle {
            vertices: [
                VlkVertex {
                    position: [-0.5,-0.5]
                },
                VlkVertex {
                    position: [0.0, 0.5]
                },
                VlkVertex {
                    position: [0.5,-0.25]
                }
            ]
        };
        Buffer::from_iter(
            self.mem_alloc.clone().unwrap(),
            BufferCreateInfo {
                usage: BufferUsage::VERTEX_BUFFER,
                ..Default::default()
            },
            AllocationCreateInfo {
                memory_type_filter: MemoryTypeFilter::HOST_SEQUENTIAL_WRITE | MemoryTypeFilter::PREFER_DEVICE,
                ..Default::default()
            },
            triangle.vertices
        );
    }
}

