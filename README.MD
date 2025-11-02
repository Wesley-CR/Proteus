# Proteus

Discord's custom rich presence clients are limited by a single display name — you can change presence fields, but not the displayed name, which often forces people to open your profile to see details. Proteus fixes that by showing your current activity directly, while keeping detailed presence fields available on your profile for anyone who wants more information.

The presence updates automatically based on the active window and configured categories. here are some examples:

*Browsing*

![Browsing example](examples/Browsing.png)

*Coding*

![Coding example](examples/Coding.png)

*Studying*

![Studying example](examples/Studying.png)

For now this only works on hyprland and I have no plans on porting it to other platforms.

In short:
- Loads categories and per-category Discord application IDs from the configuration.
- Listens for window changes to determine the current category/state.
- Runs an HTTP endpoint (127.0.0.1:6969) to accept plugin updates (see `PLUGIN_API.md`).
- Sends presence updates to Discord via one RPC client per configured category, throttled on a 15s interval to respect rate limits.

Main entry point: `src/main.rs`.


## Quick start

### Build
```sh
cargo build --release
```
The compiled binary will be at `target/release/Proteus`.

### Run
```sh
./target/release/Proteus
```

Plugin API (summary)
- POST updates to: `http://127.0.0.1:6969/update` with a JSON body. See `PLUGIN_API.md` for field descriptions and examples.
- Supports `sticky` mode: when `sticky: true`, plugin-provided presence persists across window changes until cleared.
