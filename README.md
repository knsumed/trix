# Trix

A Roblox launcher for Linux, written in Rust (egui). It manages FastFlags and the FPS cap for
[Sober](https://sober.vinegarhq.org/), then starts it.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/knsumed/trix/main/install.sh | bash
```

The installer sets up everything it needs:
- system packages (git, gcc, curl, flatpak, X11/GL libraries) through apt, dnf, pacman or zypper. It asks for your sudo password only if something is missing.
- Rust via rustup (per-user)
- [Sober](https://flathub.org/apps/org.vinegarhq.Sober) from Flathub (per-user)

Then it builds Trix. The first build takes a few minutes.

Run `trix` or open **Trix** from your app menu. Trix checks for new commits at startup. To update, run `install.sh` again.

## What it does

- **Flags**: only flags on [Roblox's FastFlag allowlist](https://devforum.roblox.com/t/allowlist-for-local-client-configuration-via-fast-flags/3966569).
  Roblox ignores every other flag. They are listed best first (stable and big FPS gain), by category, with search and an ON/OFF toggle each.
  Flags that are Windows-only or risky are left out (for example texture level 3, which crashes Sober with OutOfMemory).
- **Presets**: Performance, Balanced, Quality. A preset also sets Sober's own `graphics_optimization_mode`.
- **FPS unlocker**: Roblox removed `DFIntTaskSchedulerTargetFps` from the allowlist, so Trix sets `FramerateCap` in
  Sober's `GlobalBasicSettings_13.xml`. Join a game in Sober once first so this file exists.
- **Themes**: Dark, Light, Ocean.

On every launch, Trix writes the `fflags` key into `~/.var/app/org.vinegarhq.Sober/config/sober/config.json`
and keeps your other Sober settings. It replaces any flags you added by hand. Trix will not touch a config that is not valid JSON.
It refuses to launch while Sober is already running.

Trix settings are in `~/.config/trix/config.toml`.

Roblox can change the allowlist at any time. A flag removed from the list stops working; nothing else happens.
