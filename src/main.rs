// A release build on Windows is a GUI program, so it gets no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod chrome;
mod document;
mod editor;
mod menu;
mod preview;
mod theme;
mod worker;

#[cfg(test)]
mod perf;

use std::path::PathBuf;
use std::time::Instant;

fn viewport() -> egui::ViewportBuilder {
    let builder = egui::ViewportBuilder::default()
        .with_title("mde")
        .with_inner_size([1100.0, 750.0])
        .with_min_inner_size([480.0, 320.0]);
    // macOS hides the system title bar; the app draws a header behind the
    // traffic lights. Elsewhere the system keeps its own title bar.
    #[cfg(target_os = "macos")]
    let builder = builder
        .with_fullsize_content_view(true)
        .with_titlebar_shown(false)
        .with_title_shown(false);
    builder
}

/// wgpu's default enumeration can settle on a Vulkan driver that crashes on
/// some Windows machines. DX12 is the native backend; GL stays as a fallback.
/// `WGPU_BACKEND` still overrides this.
#[cfg(target_os = "windows")]
fn prefer_dx12(mut options: eframe::NativeOptions) -> eframe::NativeOptions {
    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = eframe::wgpu::Backends::from_env()
            .unwrap_or(eframe::wgpu::Backends::DX12 | eframe::wgpu::Backends::GL);
    }
    options
}

fn main() -> eframe::Result {
    let started = Instant::now();
    // `-psn_…` is added by Finder when launching an app bundle.
    let files: Vec<PathBuf> = std::env::args_os()
        .skip(1)
        .filter(|a| !cfg!(target_os = "macos") || !a.to_string_lossy().starts_with("-psn_"))
        .map(PathBuf::from)
        .collect();

    let options = eframe::NativeOptions {
        viewport: viewport(),
        ..Default::default()
    };
    // winit's default macOS menu has a Quit item that ends the process at once,
    // skipping the unsaved-changes prompt. The app installs its own menu.
    #[cfg(target_os = "macos")]
    let options = eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS as _;
            builder.with_default_menu(false);
        })),
        ..options
    };
    #[cfg(target_os = "windows")]
    let options = prefer_dx12(options);

    eframe::run_native(
        "mde",
        options,
        Box::new(move |cc| Ok(Box::new(app::App::new(cc, files, started)))),
    )
}