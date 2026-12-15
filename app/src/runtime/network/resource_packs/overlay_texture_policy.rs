/// The renderer's requested device limit, installed before a session can compile packs.
pub(super) static OVERLAY_TEXTURE_LAYER_LIMIT: std::sync::OnceLock<std::sync::OnceLock<u32>> =
    std::sync::OnceLock::new();

/// Makes direct-connect pack workers wait until startup publishes the actual device limit.
pub(crate) fn await_overlay_texture_device() {
    OVERLAY_TEXTURE_LAYER_LIMIT.get_or_init(std::sync::OnceLock::new);
}

/// Publishes the active device's texture policy and array limit to pack workers.
fn publish_overlay_texture_policy(max_dimension_2d: u32, max_array_layers: u32, memory_bytes: u64) {
    assets::texture::policy::set_device_policy(max_dimension_2d);
    assets::texture::policy::set_terrain_device_policy(
        max_dimension_2d,
        resource_pack::subpacks::device_memory_tier(memory_bytes),
    );
    let _ = OVERLAY_TEXTURE_LAYER_LIMIT
        .get_or_init(std::sync::OnceLock::new)
        .set(max_array_layers);
}

/// Publishes the active device's array limit to pack preparation workers at RenderStartup.
pub(crate) fn initialize_overlay_texture_limit(
    device: Option<bevy::prelude::Res<bevy::render::renderer::RenderDevice>>,
    memory: Option<bevy::prelude::Res<crate::host_memory::HostMemory>>,
) {
    let max_dimension_2d = device.as_ref().map_or_else(
        || wgpu::Limits::default().max_texture_dimension_2d,
        |device| device.limits().max_texture_dimension_2d,
    );
    let max_array_layers = device.map_or_else(
        || wgpu::Limits::default().max_texture_array_layers,
        |device| device.limits().max_texture_array_layers,
    );
    let memory_bytes = memory.map_or_else(
        || crate::host_memory::HostMemory::default().0,
        |memory| memory.0,
    );
    publish_overlay_texture_policy(max_dimension_2d, max_array_layers, memory_bytes);
}

/// Releases workers with conservative limits when no render sub-app could be created.
pub(crate) fn initialize_overlay_texture_limit_default() {
    if OVERLAY_TEXTURE_LAYER_LIMIT.get().is_none() {
        return;
    }
    publish_overlay_texture_policy(
        wgpu::Limits::default().max_texture_dimension_2d,
        wgpu::Limits::default().max_texture_array_layers,
        crate::host_memory::HostMemory::default().0,
    );
}

/// Waits for a requested device; fixtures without renderer setup use conservative limits.
pub(in crate::runtime::network) fn overlay_texture_layer_limit() -> u32 {
    let limit = OVERLAY_TEXTURE_LAYER_LIMIT.get().map_or_else(
        || wgpu::Limits::default().max_texture_array_layers,
        |limit| *limit.wait(),
    );
    limit.min(assets::MAX_TEXTURE_LAYERS as u32)
}
