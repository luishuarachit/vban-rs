# vban-rs v0.9.0

> Implementación multiplataforma en Rust del conjunto de protocolos VBAN.
> Reemplazo directo de `VoicemeeterRemote64.dll` en Windows, biblioteca nativa
> para Linux/macOS, y puente WebAssembly para control desde el navegador.

---

## ¿Qué es vban-rs?

**vban-rs** es una implementación en Rust puro del [protocolo VBAN de VB-Audio](https://vb-audio.com/Voicemeeter/vban.htm)
— un protocolo ligero basado en UDP para transmitir audio, MIDI, comandos de
control remoto (TEXT/RT) y mensajes de servicio (PING/PONG) a través de una red local.

Reemplaza la DLL propietaria `VoicemeeterRemote64.dll` con una biblioteca de
código abierto y compilable de forma cruzada que ofrece **la misma ABI en C** —
las aplicaciones C# existentes solo necesitan intercambiar el DLL y opcionalmente
llamar a `VBVMR_LoginEx(0)` para configurar host/puerto mediante variables de entorno.

## Arquitectura — 9 Crates

```
vban-core      — Tipos de protocolo sin dependencias externas: cabecera, enumeraciones, traits, errores
vban-transport — Envoltura de socket UDP y limitador de tasa (con tokio async opcional)
vban-text      — Envío de comandos TEXT (control de pista, bus, grabador, comandos)
vban-rt        — Recepción de estado RT (análisis de paquetes NBS0/NBS1, espejo de estado)
vban-service   — Cliente VmClient de alto nivel que orquesta TEXT + RT
vban-audio     — Streaming de audio PCM sobre VBAN
vban-midi      — Envío/recepción de mensajes MIDI sobre VBAN
vban-ffi       — ABI en C compatible con VoicemeeterRemote64.dll (cdylib)
vban-wasm      — Puente WebAssembly (relé WebSocket a UDP)
```

## Cobertura por Fase

| Fase | Protocolo | Estado | Cobertura FFI |
|------|-----------|--------|---------------|
| 1 | **TEXT** (control de parámetros) | ✅ Estable | `VBVMR_SetParameterFloat`, `SetParameterStringA`, `SetParameters` |
| 2 | **RT** (espejo de estado NBS0/NBS1) | ✅ Estable | `GetParameterFloat`, `GetParameterStringA`, `GetLevel`, `IsParametersDirty` |
| 3 | **Audio** streaming PCM | ✅ Estable | Crate `vban-audio` independiente; callbacks de audio como stubs |
| 4 | **MIDI** mensajería | ✅ Estable | `VBVMR_SendMidiMessage`; `GetMidiMessage` como stub |
| 5 | **Service** (PING/PONG) | ✅ Estable | `VBVMR_Login`, `LoginEx` (con sonda PING para código de retorno `1`) |
| 6 | **WASM** puente para navegador | ✅ Estable | Vía relé WebSocket — sin UDP nativo en navegadores |

## Inicio Rápido

```rust
use vban_service::VmClient;

let mut client = VmClient::new("192.168.1.50", 6980, "Command1")?;
client.login("192.168.1.50", 6980)?;
client.set_float("Strip[0].Gain", -6.0)?;
client.set_string("Strip[1].Label", "Guitarra")?;

let level = client.get_level(0, 0);   // nivel pre-fader de pista 0
let vm_type = client.get_voicemeeter_type();  // 1=Basic, 2=Banana, 3=Potato
client.logout();
```

O mediante la ABI en C (C#):

```csharp
[DllImport("VoicemeeterRemote64", CallingConvention = CallingConvention.StdCall)]
static extern int VBVMR_LoginEx(int properties);

VBVMR_LoginEx(0);  // lee VBAN_HOST, VBAN_PORT, VBAN_STREAM del entorno
VBVMR_SetParameterFloat("Strip[0].Mute", 1.0f);
```

## Ejecutar las Pruebas

```powershell
cargo test --all-features
cargo clippy --all-targets --all-features -- -D warnings
cargo doc --no-deps --document-private-items
```

## Implementaciones de Referencia / Inspiración

Este proyecto se diseñó tras estudiar y adaptar ideas de:

| Proyecto | Autor | Lenguaje | Descripción |
|----------|-------|----------|-------------|
| [`vban-cmd-python`](https://github.com/onyx-and-iris/vban-cmd-python) | [onyx-and-iris](https://github.com/onyx-and-iris) | Python | Cliente TEXT + RT completo (~2,450 líneas). Referencia principal para el análisis de NBS0/NBS1, sistema de eventos y mapeo de canales por tipo. |
| [`vbantxt`](https://github.com/onyx-and-iris/vbantxt) | [onyx-and-iris](https://github.com/onyx-and-iris) | Go | Cliente mínimo solo TEXT (~300 líneas). Referencia para el patrón de opciones funcionales y ensamblaje limpio de paquetes. |
| [Voicemeeter SDK](https://vb-audio.com/Voicemeeter/) | VB-Audio | C | SDK oficial con `VoicemeeterRemote.h`, `vban_cmd.h` y arquitectura de doble ruta (DLL directa vs red VBAN). Referencia para las firmas exactas de ABI en C, estructuras de paquetes y códigos de error. |

Estamos profundamente agradecidos con estos proyectos y sus autores por hacer
accesible el protocolo VBAN a la comunidad de código abierto.

## Contribuir

vban-rs está en desarrollo activo y agradecemos comentarios, informes de errores
y sugerencias. Incluso si solo lo probaste y no funcionó — eso es valioso.

- **Reportar problemas:** [https://github.com/luishuarachit/vban-rs/issues](https://github.com/luishuarachit/vban-rs/issues)
- **Iniciar una discusión:** [https://github.com/luishuarachit/vban-rs/discussions](https://github.com/luishuarachit/vban-rs/discussions)
- **Enviar comentarios directamente:** abre un issue o discusión en GitHub

Áreas donde especialmente agradecemos aportes:
- Pruebas en instancias reales de Voicemeeter (Basic, Banana, Potato)
- Compilación cruzada en Linux/macOS para objetivos Windows
- Solicitudes de funciones para características adicionales del protocolo VBAN
- Variantes FFI de caracteres anchos (`*W`) para paridad completa con la ABI en C
- Perfilado de rendimiento y benchmarking
- Mejoras en documentación y traducciones

## Licencia

MIT — consulte [LICENSE](Docs/EN/LICENSE.md) (inglés) / [LICENCIA](Docs/ES/LICENCIA.md) (español)
