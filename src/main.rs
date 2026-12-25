// A release build on Windows is a GUI program, so it gets no console window.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod chrome;
mod document;
mod editor;
mod find;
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
    // macOS takes the Dock icon from the app bundle; empty icon data keeps
    // eframe from replacing it with its own.
    #[cfg(target_os = "macos")]
    let builder = builder.with_icon(egui::IconData::default());
    #[cfg(not(target_os = "macos"))]
    let builder = builder.with_icon(
        eframe::icon_data::from_png_bytes(include_bytes!("../assets/icon.png"))
            .expect("assets/icon.png is a valid PNG"),
    );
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
/// some Windows machines, so the app names its backend. It asks for the
/// low-power GPU, because creating a DX12 device on the high-performance one
/// fails with `Device(Lost)` on some multi-GPU machines. `WGPU_BACKEND` and
/// `WGPU_POWER_PREF` override both choices.
#[cfg(target_os = "windows")]
fn with_backend(
    mut options: eframe::NativeOptions,
    backend: eframe::wgpu::Backends,
) -> eframe::NativeOptions {
    use eframe::wgpu::{Backends, PowerPreference};

    if let eframe::egui_wgpu::WgpuSetup::CreateNew(setup) = &mut options.wgpu_options.wgpu_setup {
        setup.instance_descriptor.backends = Backends::from_env().unwrap_or(backend);
        setup.power_preference = PowerPreference::from_env().unwrap_or(PowerPreference::LowPower);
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

    let options = || eframe::NativeOptions {
        viewport: viewport(),
        ..Default::default()
    };
    let run = |options: eframe::NativeOptions| {
        let files = files.clone();
        eframe::run_native(
            "mde",
            options,
            Box::new(move |cc| Ok(Box::new(app::App::new(cc, files, started)))),
        )
    };

    // winit's default macOS menu has a Quit item that ends the process at once,
    // skipping the unsaved-changes prompt. The app installs its own menu.
    #[cfg(target_os = "macos")]
    return run(eframe::NativeOptions {
        event_loop_builder: Some(Box::new(|builder| {
            use winit::platform::macos::EventLoopBuilderExtMacOS as _;
            builder.with_default_menu(false);
        })),
        ..options()
    });

    // OpenGL starts much faster than DX12. DX12 is only loaded if OpenGL cannot
    // be set up, since merely enumerating it alongside slows every launch.
    #[cfg(target_os = "windows")]
    return match run(with_backend(options(), eframe::wgpu::Backends::GL)) {
        Err(eframe::Error::Wgpu(error)) => {
            eprintln!("OpenGL failed ({error}), trying DirectX 12");
            run(with_backend(options(), eframe::wgpu::Backends::DX12))
        }
        result => result,
    };

    #[cfg(not(any(target_os = "macos", target_os = "windows")))]
    run(options())
}
