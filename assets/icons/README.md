# Application icons

Keep the source artwork and platform-specific application icons here:

- `app-icon.svg`: editable source artwork.
- `app-icon.ico`: Windows executable, installer, and system tray icon.
- `app-icon.icns`: macOS application bundle icon.
- `app-icon.png`: Linux desktop entry icon (prefer 512x512).

The system tray decodes `app-icon.ico` directly at startup. Keep common icon
sizes such as 16, 20, 24, 32, 48, and 256 pixels in the ICO container so
Windows can select an appropriate size without scaling artifacts.
