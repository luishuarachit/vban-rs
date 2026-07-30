# vban-rs v0.9.0

> Cross-platform Rust implementation of the VBAN protocol suite.
> Drop-in replacement for `VoicemeeterRemote64.dll` on Windows, native library
> for Linux/macOS, and WebAssembly bridge for browser control.

---

## What is vban-rs?

**vban-rs** is a pure-Rust implementation of the [VB-Audio VBAN protocol](https://vb-audio.com/Voicemeeter/vban.htm)
— a lightweight UDP-based protocol for transmitting audio, MIDI, remote-control
commands (TEXT/RT), and service messages (PING/PONG) over a local network.

It replaces the proprietary `VoicemeeterRemote64.dll` with an open-source,
cross-compilable library that provides **the same C ABI** — existing C#
applications need only swap the DLL and optionally call `VBVMR_LoginEx(0)` to
configure host/port via environment variables.

## Architecture — 9 Crates

```
vban-core      — Zero-dependency protocol types: header, enums, traits, errors
vban-transport — UDP socket wrapper and rate limiter (with optional tokio async)
vban-text      — TEXT command sending (strip, bus, recorder, command control)
vban-rt        — RT state reception (NBS0/NBS1 packet parsing, state mirror)
vban-service   — High-level VmClient orchestrating TEXT + RT
vban-audio     — Audio PCM streaming over VBAN
vban-midi      — MIDI message send/receive over VBAN
vban-ffi       — C ABI compatible with VoicemeeterRemote64.dll (cdylib)
vban-wasm      — WebAssembly bridge (WebSocket-to-UDP relay)
```

## Phase Coverage

| Phase | Protocol | Status | FFI Coverage |
|-------|----------|--------|-------------|
| 1 | **TEXT** (parameter control) | ✅ Stable | `VBVMR_SetParameterFloat`, `SetParameterStringA`, `SetParameters` |
| 2 | **RT** (NBS0/NBS1 state mirror) | ✅ Stable | `GetParameterFloat`, `GetParameterStringA`, `GetLevel`, `IsParametersDirty` |
| 3 | **Audio** PCM streaming | ✅ Stable | Standalone `vban-audio` crate; audio callbacks stubbed |
| 4 | **MIDI** messaging | ✅ Stable | `VBVMR_SendMidiMessage`; `GetMidiMessage` stubbed |
| 5 | **Service** (PING/PONG) | ✅ Stable | `VBVMR_Login`, `LoginEx` (with PING probe for return code `1`) |
| 6 | **WASM** browser bridge | ✅ Stable | Via WebSocket relay — no native UDP in browsers |

## Quick Start

```rust
use vban_service::VmClient;

let mut client = VmClient::new("192.168.1.50", 6980, "Command1")?;
client.login("192.168.1.50", 6980)?;
client.set_float("Strip[0].Gain", -6.0)?;
client.set_string("Strip[1].Label", "Guitar")?;

let level = client.get_level(0, 0);   // strip 0 pre-fader level
let vm_type = client.get_voicemeeter_type();  // 1=Basic, 2=Banana, 3=Potato
client.logout();
```

Or via the C ABI (C#):

```csharp
[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_LoginEx(int properties);

VBVMR_LoginEx(0);  // reads VBAN_HOST, VBAN_PORT, VBAN_STREAM from environment
VBVMR_SetParameterFloat("Strip[0].Mute", 1.0f);
```

## Run the Tests

```powershell
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps --document-private-items
```

## Reference Implementations / Inspiration

This project was designed after studying and adapting ideas from:

| Project | Author | Language | Description |
|---------|--------|----------|-------------|
| [`vban-cmd-python`](https://github.com/onyx-and-iris/vban-cmd-python) | [onyx-and-iris](https://github.com/onyx-and-iris) | Python | Full-featured TEXT + RT client (~2,450 lines). The main reference for NBS0/NBS1 parsing, event system, and kind-based channel mapping. |
| [`vbantxt`](https://github.com/onyx-and-iris/vbantxt) | [onyx-and-iris](https://github.com/onyx-and-iris) | Go | Minimal TEXT-only client (~300 lines). Reference for the functional-options pattern and clean packet assembly. |
| [Voicemeeter SDK](https://vb-audio.com/Voicemeeter/) | VB-Audio | C | Official SDK with `VoicemeeterRemote.h`, `vban_cmd.h`, and dual-path architecture (direct DLL vs VBAN network). Reference for the exact C ABI signatures, packet structures, and error codes. |

We are deeply grateful to these projects and their authors for making the VBAN
protocol accessible to the broader open-source community.

## Contributing

vban-rs is in active development and we welcome feedback, bug reports, and
suggestions. Even if you just tried it and it didn't work — that's valuable.

- **Report issues:** [https://github.com/luishuarachit/vban-rs/issues](https://github.com/luishuarachit/vban-rs/issues)
- **Start a discussion:** [https://github.com/luishuarachit/vban-rs/discussions](https://github.com/luishuarachit/vban-rs/discussions)
- **Send feedback directly:** open an issue or start a discussion on GitHub

Areas where we especially welcome input:
- Testing on real Voicemeeter instances (Basic, Banana, Potato)
- Cross-compilation on Linux/macOS for Windows targets
- Feature requests for additional VBAN protocol features
- Wide-char (`*W`) FFI variants for full C ABI parity
- Performance profiling and benchmarking
- Documentation and translation improvements

## License

MIT — see [LICENSE](Docs/EN/LICENSE.md) (English) / [LICENCIA](Docs/ES/LICENCIA.md) (Español)
