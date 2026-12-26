# Wraith for Linux

Native Linux VPN client in Rust (egui) for VLESS / VMess / Trojan / Shadowsocks / Hysteria2 / WireGuard on **Xray-core**. This is the Linux edition of Wraith for Windows and [Wraith for Android](https://github.com/trinity13338/Wraith-android).

> Русский: Wraith для Linux — нативный клиент на Rust на ядре Xray. Он понимает подписки (с заголовками Happ), JSON Xray и авто-конфиги с балансировщиками. Язык интерфейса — русский или английский, по локали системы. Работает в режимах системного прокси (KDE / GNOME) и TUN, на Wayland и X11. С версии 0.13 интерфейс и возможности перенесены из Wraith для Android: градиент, звёздное небо, фото или видео, акцентные цвета, приветствие, внешний IP и задержка через туннель, статистика по дням, которая никуда не отправляется.

<p>
<img src="docs/screens/home-connected.png" width="240">
<img src="docs/screens/servers.png" width="240">
<img src="docs/screens/stats.png" width="240">
<img src="docs/screens/settings.png" width="240">
</p>

## Wraith 0.15.3 — чистое стекло и призма / clear glass and a prism

The glass of Wraith for Android 0.15 comes to Linux:

- **Clear glass on every surface.** Server rows, cards, buttons and the navigation are transparent. The picture behind them stays sharp and bends at the rim by Snell's law. Dialogs and messages keep a light frost, because they lie on other text.
- **A prism at the rim.** Matrix glyphs, rain, snow and stars split into colours when they cross the edge of a glass surface. A gradient, a photo or a video is bent without a rainbow.
- **The navigation refracts the page.** Lists show through the bar, and the moving lens bends the icons and labels below it. The lens stretches with speed up to a limit and gives way a little at the ends.
- **Glass over a video.** Video backgrounds are refracted too.
- **Faster connecting.** The button answers at once, and the core is started once instead of twice.

## Wraith 0.14.0 — большое обновление / big update

This is a major release:

- **Liquid Glass throughout.** Cards, chips, buttons, the connect control, the bottom navigation, settings groups and the Servers and Stats screens sample the live app background through the GPU (`egui_glass` on wgpu). Photo backgrounds are sampled as a static backdrop; video backgrounds keep the legacy translucent surface, because the decoded video texture cannot be copied into the off-screen glass pass (the same limitation as on Android).
- **Interactive press glass.** Pressable glass controls clear their tint and dark face while held, brighten the rim and glow, and swell with a spring; release springs back.
- **GlassLens bottom navigation.** Every tab has an icon and label, the selected tab rests on a dark pill, and quick taps send a clear glass lens across the bar (swelling 12% wider and 35% taller while travelling). Holding the selected tab opens the lens in place; holding another for 100 ms or dragging opens clear glass under the pointer, which follows a drag and selects the tab under it on release. The reference 16/0.6 press, 14/0.75 slide and 40/0.999 drag springs and the 6% travel threshold are used.
- **Native refresh-rate animations up to 120 Hz.** Liquid Glass, Matrix, Space, precipitation and spring loops run on egui's frame clock with no artificial FPS cap; eframe's wgpu vsync follows the display refresh rate.
- **Matrix.** Black falling glyph columns in the chosen accent colour; the screen stays empty until a connection starts the stream. Every trail leaves the bottom before its column wraps.

Details: [Liquid Glass](docs/liquid-glass.md).

Для видеофона нужен FFmpeg. Wraith ищет `ffmpeg` рядом с приложением и в PATH. Выберите **Настройки → Фон, цвета и приветствие → Видео**. В том же меню можно включить «Космос» и «Matrix».

## Download

From the [releases](https://github.com/trinity13338/Wraith-linux/releases/latest):

- **`wraith-setup-*-x64`** — the installer (`chmod +x` and run it as your user).
  - Installs into `/opt/wraith`, owned by root, so nothing you run can swap the core.
  - Gives the bundled Xray core the `cap_net_admin,cap_net_raw` file capabilities once, which TUN needs. Wraith itself always runs as your user, without root.
  - Adds Wraith to the application menu and, if you choose, to autostart and the desktop.
  - Uninstall: «Uninstall Wraith» in the menu entry's actions, or `wraith --uninstall`.
- **`Wraith-Linux-*-x64.zip`** — the portable build. Unpack it and run `./wraith`. The first TUN connection asks for the administrator password once (polkit) to give `xray` its capabilities.

## Features

- **The Android app's interface (0.15).**
  - In **Settings → Background, colours and greeting**, choose a live gradient, Space, Matrix, a photo or a video. The stars in Space drift slowly on black and accelerate in a new direction on each connection. Matrix draws falling glyphs in the accent colour on black and stays empty until a connection starts the stream.
  - **Liquid Glass** on every surface, drawn on the GPU: clear, bent at the rim, with a prism over moving backgrounds. The bottom navigation follows the GlassLens interaction model from `bilalgursen/liquid-glass`. See [Liquid Glass](docs/liquid-glass.md).
  - For video backgrounds, install FFmpeg so `ffmpeg` is on PATH or place it next to Wraith. Choose an MP4, M4V, MOV, WebM, MKV or AVI file. Wraith saves a local copy and loops it silently at 24 fps. Adjust the dimming in the same menu. Switching backgrounds keeps your saved photo and clip.
  - Accent colours: presets, the colour of your photo, or the desktop's accent (KDE / GNOME).
  - A greeting, live stats in a fixed grid (time, exit IP, delay through the tunnel, speed), a connect button with packets running through it at the speed of the traffic, and a floating tab bar: Home, Servers, Statistics, Settings.
- **Statistics that stay on the computer.** Live speed chart, this session, and daily totals for the last 14 days in `traffic.json`. Nothing is uploaded.
- **Servers.** Flags, latency chips, favourites, subscription usage and expiry notices; edit a server's link or JSON, see the Xray config, run diagnostics (the core checks the config).
- **Backup.** Export servers, subscriptions, rules and settings to a JSON file and restore them.
- **Import.** Share links, HTTPS subscriptions with Happ headers (usage, expiry, announce, routing profile), and full Xray JSON, including multi-server configs with balancers (`leastPing` + `observatory`).
- **Russian or English** interface, picked from the session locale (`LANG`, or `WRAITH_LANG=ru|en`).
- **System proxy and TUN** as independent switches; both are on by default.
  - System proxy: KDE Plasma (`kioslaverc`) and GNOME and its relatives (`gsettings`). The previous setting is saved and restored after a disconnect, a crash or a logout.
  - TUN: the `wraith0` interface. Xray adds the routes itself and binds its own connections to the physical interface. Routing rules can match programs.
- **Latency checks through the proxy.** Each row shows its result as soon as it finishes.
  - Every server of an auto config is checked, and the best result counts.
  - Keep-alive mode measures the server round trip without the handshake.
  - TCP and ICMP checks are available too.
- **DNS** is the system's by default (systemd-resolved is understood). The provider's DNS from JSON and your own DoH/DoT address are opt-in. IP addresses: Auto / IPv4 / IPv6. QUIC (UDP 443) can be blocked so browsers fall back to TCP.
- **Subscriptions** update in the background once their interval has passed (checked hourly), on start if you like, and can be pinged on start.
- **Desktop.** Tray icon (StatusNotifierItem: KDE, GNOME with the AppIndicator extension, XFCE, …), autostart, closing to the tray (also on Wayland). File dialogs for the photo and backups use kdialog or zenity.
- **Security.**
  - Settings are encrypted (ChaCha20-Poly1305) with a key that only your user can read (`~/.local/share/wraith`, mode 0700).
  - The Xray config is passed through stdin, so no config file can be swapped while the core runs with network capabilities.
  - Updates come from GitHub Releases. They are verified by SHA-256 and unpacked in memory.
  - Imported configs cannot open their own API listeners or services, and cannot write log or cache files.
  - The local proxy is reachable from the LAN only with a password.

## Building

You need Rust stable, the usual desktop libraries (`dbus`, `libxkbcommon`, `wayland`) and a Vulkan- or OpenGL-capable graphics driver (Wraith renders with wgpu).

```sh
cargo build --release
```

Put `xray`, `geoip.dat` and `geosite.dat` from the [Xray-core release](https://github.com/XTLS/Xray-core/releases) next to `target/release/wraith`. Without them Wraith uses a distribution package (`/usr/bin/xray` with `/usr/share/xray`).

The whole release (zip and installer) is built by `./package.sh`: it downloads Xray, checks its SHA-256, packs the archive and builds the installer with it embedded (`WRAITH_PAYLOAD=… cargo build --release --features setup`).

Tests: `cargo test`. `WRAITH_SHOTS=dir cargo test --release -- --ignored --test-threads=1 render_screens` draws every screen without a window into PNG files (the README screenshots).

The tests validate generated configs with the real core when `WRAITH_TEST_XRAY` points at an `xray` binary (geo files next to it) or one is found in `../.tools/xray-integration/core`. `cargo test -- --ignored` adds end-to-end checks through a local Xray server.

## License

GPL-3.0-or-later (see [LICENSE](LICENSE)). Third-party components: [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md).
