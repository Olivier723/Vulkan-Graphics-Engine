use winit::event_loop::EventLoop;
use crate::app::VlkApp;

mod app;

// fn copy_data_buffers(
//     memory_allocator: &Arc<GenericMemoryAllocator<FreeListAllocator>>,
//     device: &Arc<Device>,
//     queue: &Arc<Queue>,
//     q_idx: u32,
// ){
//     let data: Vec<i32> = (0..64).collect();
//     let source_buffer = Buffer::from_iter(
//         memory_allocator.clone(),
//         BufferCreateInfo {
//             usage: BufferUsage::TRANSFER_SRC,
//             ..Default::default()
//         },
//         AllocationCreateInfo {
//             memory_type_filter: MemoryTypeFilter::PREFER_HOST
//                 | MemoryTypeFilter::HOST_SEQUENTIAL_WRITE,
//             ..Default::default()
//         },
//         data,
//     )
//     .expect("failed to create buffer");

//     let dest_data = Vec::from([0; 64]);
//     let destination = Buffer::from_iter(
//         memory_allocator.clone(),
//         BufferCreateInfo {
//             usage: BufferUsage::TRANSFER_DST,
//             ..Default::default()
//         },
//         AllocationCreateInfo {
//             memory_type_filter: MemoryTypeFilter::PREFER_HOST | MemoryTypeFilter::HOST_RANDOM_ACCESS,
//             ..Default::default()
//         },
//         dest_data
//     ).expect("Unable to create destination buffer");

//     // Creation du buffer de commande
//     let command_buffer_allocator = Arc::new(StandardCommandBufferAllocator::new(
//         device.clone(),
//         StandardCommandBufferAllocatorCreateInfo::default(),
//     ));


//     let mut builder = AutoCommandBufferBuilder::primary(
//         command_buffer_allocator,
//         q_idx,
//         CommandBufferUsage::OneTimeSubmit,
//     )
//     .unwrap();

//     builder
//         .copy_buffer(CopyBufferInfo::buffers(source_buffer.clone(), destination.clone()))
//         .unwrap();

//     let command_buffer = builder.build().unwrap();

//     let future = sync::now(device.clone())
//         .then_execute(queue.clone(), command_buffer)
//         .unwrap()
//         .then_signal_fence_and_flush() // same as signal fence, and then flush
//         .unwrap();

//     future.wait(None).unwrap();
    
//     let src_content = source_buffer.read().unwrap();
//     let destination_content = destination.read().unwrap();
    
//     println!("Input buffer: {:?}\nOutput Buffer: {:?}", src_content, destination_content);
// }

fn main() {
    // Window stuff

    let event_loop = EventLoop::new().unwrap();
    
    let mut app = VlkApp::init(&event_loop);

    app.run(event_loop);



    // Computing Shader
    // copy_data_buffers(&memory_allocator, &device, &queue, queue_family_index);
}
