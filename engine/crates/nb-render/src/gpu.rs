//! Création de l'adaptateur et du périphérique wgpu.

/// Demande un adaptateur et un périphérique (compatibles avec `surface` si fournie).
pub async fn request_device(
    instance: &wgpu::Instance,
    surface: Option<&wgpu::Surface<'_>>,
) -> Result<(wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let adapter = instance
        .request_adapter(&wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::HighPerformance,
            force_fallback_adapter: false,
            compatible_surface: surface,
            ..Default::default()
        })
        .await
        .map_err(|e| format!("aucun adaptateur GPU : {e}"))?;
    let (device, queue) = adapter
        .request_device(&wgpu::DeviceDescriptor {
            label: Some("nb-render"),
            required_features: wgpu::Features::empty(),
            required_limits: adapter.limits(),
            memory_hints: wgpu::MemoryHints::Performance,
            ..Default::default()
        })
        .await
        .map_err(|e| format!("création du périphérique : {e}"))?;
    Ok((adapter, device, queue))
}

/// Contexte GPU sans fenêtre (tests, rendu hors écran, bancs d'essai).
#[cfg(not(target_arch = "wasm32"))]
pub fn headless() -> Result<(wgpu::Instance, wgpu::Adapter, wgpu::Device, wgpu::Queue), String> {
    let instance = wgpu::Instance::new(wgpu::InstanceDescriptor::new_without_display_handle_from_env());
    let (adapter, device, queue) = pollster::block_on(request_device(&instance, None))?;
    Ok((instance, adapter, device, queue))
}
