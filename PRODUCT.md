# Lid & Coffee

<!-- impeccable:product-schema 1 -->

## Platform

Native macOS desktop menu bar utility.

## Stack

Rust, as requested, with AppKit through objc2. No web runtime.

## Product Purpose

Two simple toggles: prevent sleep with the lid closed, and caffeinate with the lid open.

## Capabilities and Constraints

- Lightweight and fast; no Dock window, daemon, network, telemetry, or idle polling.
- Lid behavior uses `pmset -a disablesleep 1` and `0` with native administrator authorization.
- Caffeinate uses `caffeinate -dims` and controls only the app's own process.
- Read existing system state on launch and menu opening.
- Implementation choice: lid changes persist after quitting, consistent with pmset; the menu explains this. Caffeinate ends on quitting or process death.
- Do not change power settings merely by launching or inspecting the app.

## Visual Commitment

The user's explicit brief is a simple native menu bar tool with two switches. Use standard macOS menu toggles, system symbols, keyboard navigation, and automatic system appearance.
