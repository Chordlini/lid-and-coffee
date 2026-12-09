<p align="center">
  <img src="assets/icon.png" width="160" alt="Lid & Coffee icon: a steaming cup on a closed laptop under a crescent moon">
</p>

<h1 align="center">Lid & Coffee</h1>

<p align="center">
  <b>Close the lid. Keep the coffee hot.</b><br>
  A tiny native macOS menu bar app with two switches: keep your Mac awake with the lid shut, and caffeinate it with the lid open.
</p>

<p align="center">
  Rust · AppKit · ~500 lines · no Electron, no daemon, no network
</p>

---

Click the ☕ in your menu bar and you get two switches:

| Switch | What it does |
| --- | --- |
| **Keep awake with lid closed** | Runs `pmset -a disablesleep 1` (and `0` to turn it back off). macOS asks for your admin password. This overrides sleep for the whole system, on battery and on AC. It stays set after you quit or reboot, and opening the app never changes it. |
| **Caffeinate** | Runs `/usr/bin/caffeinate -dims -w <app PID>`. This stops display, disk and idle sleep (`-s` applies only on AC power). It ends when you switch it off or quit, and also if the app crashes. Other apps' caffeinate processes are left alone. |

The cup fills in while either switch is on.

### Why

Built-in `caffeinate` can't keep your Mac running with the lid closed; macOS sleeps regardless. That's useful for running a long build, a download or an AI agent with the laptop shut on your desk. Lid & Coffee puts both controls one click away and shows which ones are on.

### Lightweight

- A single native binary using AppKit through [`objc2`](https://github.com/madsmtm/objc2). No web runtime.
- No background service, root helper, network access or telemetry, and it stores no password.
- It does nothing while idle and only checks the system state when you open the menu.
- Native menus mean keyboard navigation, VoiceOver and light/dark mode all work automatically.
- A lock stops a second copy from running.

## Install

Requires macOS 13+ and Rust 1.89+. Build it on the Mac you'll run it on (Apple Silicon or Intel).

```sh
git clone https://github.com/Chordlini/lid-and-coffee.git
cd lid-and-coffee
cargo test --locked
sh scripts/bundle.sh
cp -R "dist/Lid & Coffee.app" /Applications/
open "/Applications/Lid & Coffee.app"
```

To launch it at login, go to **System Settings → General → Login Items → +** and pick Lid & Coffee.

The bundle is ad-hoc signed, not notarized. If you download a built copy instead of building it yourself, right-click → **Open** the first time.

## Useful commands

```sh
# Show the current state without opening the menu or changing anything
cargo run -- --check

# Turn normal sleep back on by hand
sudo pmset -a disablesleep 0
```

> ⚠️ **Turn off "Keep awake with lid closed" before putting your Mac in a bag.** It keeps the whole machine awake, and a closed laptop with nowhere for heat to go can get hot.

## Icon

The app icon is drawn in code. To re-render it:

```sh
swift scripts/make-icon.swift assets/icon.png
```

## License

MIT
