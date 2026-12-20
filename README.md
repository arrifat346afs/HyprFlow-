<p align="center">
  <img src="packaging/hyprflow.png" alt="HyprFlow app icon" width="128" height="128">
</p>

# HyprFlow

A desktop settings app for Hyprland, built with Rust and GPUI. Adjust your configuration through a graphical interface and save settings to HyprFlow’s managed Lua files.

![HyprFlow showing general settings and a tiling preview](docs/images/hyprflow-general.png)


## Features

- **General:** window gaps, borders, and a tiling preview.
- **Decoration:** rounding, blur, and shadows.
- **Animations:** animation settings and presets.
- **Keybinds:** browse and manage shortcuts, with Hyprland presets for window actions, focus/movement, and switching to or moving windows across workspaces 1–10 (Mod+1–9 and Mod+0).
- **Input:** keyboard layouts and repeat behavior, mouse sensitivity and focus, and touchpad tapping, scrolling, and drag lock.
- **Monitors:** configure display modes, scaling, and positioning.
- **Layout:** choose a tiling layout.
- **Window Rules:** select a recently focused window and add persistent rules.

## Install

Download the versioned AppImage from [GitHub Releases](https://github.com/arrifat346afs/HyprFlow-/releases), make it executable, and launch it from your Hyprland session. Replace `v0.3.0` below with the version you downloaded:

```sh
chmod +x HyprFlow-v0.3.0.AppImage
./HyprFlow-v0.3.0.AppImage
```

HyprFlow requires Hyprland with Lua configuration support, `hyprctl` available on your `PATH`, and working graphics drivers. The AppImage targets Linux x86_64.

On first use, click **Setup Configuration**. HyprFlow expects `~/.config/hypr/hyprland.lua`, creates a backup at `hyprland.lua.backup` if one does not already exist, and registers its settings under `~/.config/hypr/hyprflow/`. These paths follow `XDG_CONFIG_HOME` when set.

General, Decoration, and Input read their current values from Hyprland. Use **Refresh settings** after changing your configuration elsewhere. Edits apply immediately and persist only the setting you changed, preserving other Lua entries and externally managed border colors. Input text and numeric fields use **Apply**; switches and dropdowns apply when selected. Per-device Hyprland settings can override the global Input defaults.

## Build from source

Install a current stable Rust toolchain and the native build dependencies. On Ubuntu/Debian:

```sh
sudo apt-get update
sudo apt-get install -y build-essential pkg-config libfontconfig-dev \
  libwayland-dev libxkbcommon-dev libxcb1-dev libxkbcommon-x11-dev libvulkan1
```

Then build and run:

```sh
git clone https://github.com/arrifat346afs/HyprFlow-.git
cd HyprFlow-
cargo build --locked --release
./target/release/HyprFlow
```

## Publish an AppImage

The [Build AppImage workflow](.github/workflows/appimage.yml) runs manually. In GitHub, open **Actions → Build AppImage → Run workflow**, select `main`, and enter a release tag such as `v0.3.0`. After a successful build, the workflow uploads the AppImage as an Actions artifact and attaches it to a GitHub Release.

Release filenames include the tag: for example, `HyprFlow-v0.3.0.AppImage` and `HyprFlow-v0.3.0.AppImage.zsync`. Each build embeds update information pointing to the latest GitHub Release, using a filename pattern that matches future versions. Compatible AppImage managers can use these to discover and download updates. The AppImage also includes a root `.DirIcon` and AppStream metadata with the project's GitHub URL.

## App icon

The [512×512 packaging icon](packaging/hyprflow.png) is included in the AppImage. The [original icon artwork](Glowing%20Purple%20H%20Penguin%20App%20Icon.png) is also available in the repository.
