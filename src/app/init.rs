use vulkano::{library, VulkanLibrary};
use vulkano::instance::{Instance, InstanceCreateFlags, InstanceCreateInfo};
use vulkano::device::physical::PhysicalDevice;
use vulkano::device::{QueueFlags, Device, DeviceCreateInfo, QueueCreateInfo};
use std::sync::Arc;
use anyhow::{Result, bail};

fn create_instance() -> Result<Arc<Instance>> {
    let library = match VulkanLibrary::new() {
        Ok(lib) => lib,
        Err(_) => bail!("[ERROR] No local Vulkan library/DLL"),
    };

    let instance_result = Instance::new(
        library,
        InstanceCreateInfo {
            flags: InstanceCreateFlags::ENUMERATE_PORTABILITY,
            ..Default::default()
        },
    );

    match instance_result {
        Ok(inst) => Ok(inst),
        Err(_) => bail!("[ERROR] Unable to create an instance"),
    }
}

fn print_device_info(device: &Arc<PhysicalDevice>, device_idx: usize) {
    let props = device.properties();
    println!("[INFO] Device {device_idx}");
    println!("[INFO] Name: {} (type: {:?})", props.device_name, props.device_type);
    println!("[INFO] API Version: {}", props.api_version);

    for family in device.queue_family_properties() {
        println!("[INFO] Found a queue family with {:?} queue(s)", family.queue_count);
    }
}