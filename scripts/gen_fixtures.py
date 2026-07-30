"""Generate VBAN binary test fixtures for Rust integration tests."""

import struct
import os

FIXTURE_DIR = os.path.join(os.path.dirname(__file__), "..", "tests", "fixtures")
os.makedirs(FIXTURE_DIR, exist_ok=True)


# ── helpers ──────────────────────────────────────────────────────────────────

def vban_header(sr_byte: int, nb_sample: int, nbc: int, fmt: int,
                stream_name: bytes, frame_counter: int = 0) -> bytes:
    assert len(stream_name) <= 16
    name = stream_name.ljust(16, b"\x00")[:16]
    return b"VBAN" + struct.pack("BBBB", sr_byte, nb_sample, nbc, fmt) + name + struct.pack("<I", frame_counter)


# ── 1. NBS0 Potato ───────────────────────────────────────────────────────────

def make_nbs0_body(vm_type: int, version: tuple, sample_rate: int,
                   input_levels: list, output_levels: list,
                   strip_states: list, bus_states: list,
                   gain_layers: list, bus_gains: list,
                   strip_labels: list, bus_labels: list) -> bytes:
    buf = bytearray(1384)
    buf[0] = vm_type
    struct.pack_into("<I", buf, 4, version[0] | (version[1] << 8) | (version[2] << 16) | (version[3] << 24))
    struct.pack_into("<I", buf, 12, sample_rate)
    for i, v in enumerate(input_levels[:34]):
        struct.pack_into("<h", buf, 16 + i*2, v)
    for i, v in enumerate(output_levels[:64]):
        struct.pack_into("<h", buf, 84 + i*2, v)
    for i, v in enumerate(strip_states[:8]):
        struct.pack_into("<I", buf, 216 + i*4, v)
    for i, v in enumerate(bus_states[:8]):
        struct.pack_into("<I", buf, 248 + i*4, v)
    for layer in range(8):
        for i in range(8):
            off = 280 + layer * 16 + i * 2
            struct.pack_into("<h", buf, off, gain_layers[layer][i])
    for i, v in enumerate(bus_gains[:8]):
        struct.pack_into("<h", buf, 408 + i*2, v)
    for i, lbl in enumerate(strip_labels[:8]):
        raw = lbl.encode("utf-8").ljust(60, b"\x00")[:60]
        buf[424 + i*60:424 + i*60 + 60] = raw
    for i, lbl in enumerate(bus_labels[:8]):
        raw = lbl.encode("utf-8").ljust(60, b"\x00")[:60]
        buf[904 + i*60:904 + i*60 + 60] = raw
    return bytes(buf)


# Potato NBS0
nbs0_potato = make_nbs0_body(
    vm_type=3,
    version=(3, 0, 2, 0),        # 2.0.3
    sample_rate=48000,
    input_levels=[-600]*34,       # -6.00 dB on all inputs
    output_levels=[-1200]*64,     # -12.00 dB on all outputs
    strip_states=[0x00001F01]*8,  # Mute+Solo+Mono+EQ.on + A1..A5
    bus_states=[0x00000101]*8,
    gain_layers=[[-300]*8 for _ in range(8)],
    bus_gains=[-400]*8,
    strip_labels=["Mic", "Guitar", "Keys", "Vox", "Drums", "Vin1", "Vin2", "VAIO3"],
    bus_labels=["A1", "A2", "A3", "A4", "A5", "B1", "B2", "B3"],
)
hdr = vban_header(sr_byte=0x60|0, nb_sample=0, nbc=33, fmt=0, stream_name=b"NBS0RECV", frame_counter=42)
with open(os.path.join(FIXTURE_DIR, "nbs0_v3_potato.bin"), "wb") as f:
    f.write(hdr + nbs0_potato)
print("nbs0_v3_potato.bin", len(hdr + nbs0_potato), "bytes")


# Banana NBS0
nbs0_banana = make_nbs0_body(
    vm_type=2,
    version=(2, 0, 6, 0),        # 2.0.6
    sample_rate=44100,
    input_levels=[-300]*34,
    output_levels=[-800]*64,
    strip_states=[0x00000901]*8,
    bus_states=[0x00000101]*8,
    gain_layers=[[-200]*8 for _ in range(8)],
    bus_gains=[-250]*8,
    strip_labels=["Strip1", "Strip2", "Strip3", "Vin1", "Vin2", "", "", ""],
    bus_labels=["A1", "A2", "A3", "B1", "B2", "", "", ""],
)
hdr = vban_header(sr_byte=0x60|0, nb_sample=0, nbc=33, fmt=0, stream_name=b"NBS0RECV", frame_counter=1)
with open(os.path.join(FIXTURE_DIR, "nbs0_v3_banana.bin"), "wb") as f:
    f.write(hdr + nbs0_banana)
print("nbs0_v3_banana.bin", len(hdr + nbs0_banana), "bytes")


# ── 2. NBS1 Potato ───────────────────────────────────────────────────────────

def make_nbs1_body(vm_type: int, strips: list) -> bytes:
    """strips: list of 16 bytearray(174) or bytes(174)"""
    buf = bytearray(16 + 16 * 174)
    buf[0] = vm_type
    for i, s in enumerate(strips):
        off = 16 + i * 174
        buf[off:off + len(s)] = s[:174]
    return bytes(buf)


def make_strip_data(mode: int, aud: int, positions, eq_gains,
                    eq_on, eq_type, eq_gain_f, eq_freq_f, eq_q_f,
                    sends, comp, gate, denoiser: int, pitch) -> bytes:
    s = bytearray(174)
    struct.pack_into("<I", s, 0, mode)
    struct.pack_into("<h", s, 8, aud)
    for i, v in enumerate(positions[:4]):
        struct.pack_into("<h", s, 10 + i*2, v)
    for i, v in enumerate(eq_gains[:3]):
        struct.pack_into("<h", s, 18 + i*2, v)
    for i in range(6):
        s[24 + i] = eq_on[i] if i < len(eq_on) else 0
        s[30 + i] = eq_type[i] if i < len(eq_type) else 0
    for i in range(6):
        if i < len(eq_gain_f):
            struct.pack_into("<f", s, 36 + i*4, eq_gain_f[i])
        if i < len(eq_freq_f):
            struct.pack_into("<f", s, 60 + i*4, eq_freq_f[i])
        if i < len(eq_q_f):
            struct.pack_into("<f", s, 84 + i*4, eq_q_f[i])
    if len(positions) >= 6:
        struct.pack_into("<h", s, 114, positions[4])
        struct.pack_into("<h", s, 116, positions[5])
    for i, v in enumerate(sends[:4]):
        struct.pack_into("<h", s, 118 + i*2, v)
    c = comp
    struct.pack_into("<h", s, 130, c[0])   # gain_in
    struct.pack_into("<H", s, 132, c[1])   # attack_ms
    struct.pack_into("<H", s, 134, c[2])   # release_ms
    struct.pack_into("<h", s, 136, c[3])   # knee
    struct.pack_into("<h", s, 138, c[4])   # ratio
    struct.pack_into("<h", s, 140, c[5])   # threshold
    s[142] = c[6]                          # enabled
    s[144] = c[7]                          # auto_makeup
    struct.pack_into("<h", s, 146, c[8])   # gain_out
    g = gate
    struct.pack_into("<h", s, 148, g[0])   # threshold_in
    struct.pack_into("<h", s, 150, g[1])   # damping_max
    struct.pack_into("<H", s, 152, g[2])   # bp_sidechain
    struct.pack_into("<H", s, 154, g[3])   # attack_ms
    struct.pack_into("<H", s, 156, g[4])   # hold_ms
    struct.pack_into("<H", s, 158, g[5])   # release_ms
    struct.pack_into("<h", s, 160, denoiser)
    s[162] = pitch[0]                      # enabled
    struct.pack_into("<h", s, 164, pitch[1]) # dry_wet
    struct.pack_into("<h", s, 166, pitch[2]) # value
    struct.pack_into("<h", s, 168, pitch[3]) # formant_lo
    struct.pack_into("<h", s, 170, pitch[4]) # formant_med
    struct.pack_into("<h", s, 172, pitch[5]) # formant_hi
    return bytes(s)


strip0 = make_strip_data(
    mode=42, aud=500, positions=[100, 200, -50, 0, 0, 0],
    eq_gains=[100, 200, 300],
    eq_on=[1, 1, 0, 0, 0, 0], eq_type=[2, 3, 0, 0, 0, 0],
    eq_gain_f=[3.0, -2.0, 0.0, 0.0, 0.0, 0.0],
    eq_freq_f=[1000.0, 5000.0, 0.0, 0.0, 0.0, 0.0],
    eq_q_f=[0.7, 1.2, 0.0, 0.0, 0.0, 0.0],
    sends=[1000, 0, 0, 0],
    comp=(100, 50, 100, 300, 400, -200, 1, 0, 50),
    gate=(0, -600, 100, 20, 50, 100),
    denoiser=0, pitch=(0, 0, 0, 0, 0, 0),
)

# Fill remaining 15 strips with empty data
nbs1_strips = [strip0] + [make_strip_data(0, 0, [0]*6, [0]*3, [0]*6, [0]*6,
    [0.0]*6, [0.0]*6, [0.0]*6, [0]*4,
    (0,)*9, (0,)*6, 0, (0,)*6) for _ in range(15)]

nbs1_body = make_nbs1_body(vm_type=3, strips=nbs1_strips)
hdr = vban_header(sr_byte=0x60|0, nb_sample=1, nbc=33, fmt=0, stream_name=b"NBS1RECV")
with open(os.path.join(FIXTURE_DIR, "nbs1_v3_potato.bin"), "wb") as f:
    f.write(hdr + nbs1_body)
print("nbs1_v3_potato.bin", len(hdr + nbs1_body), "bytes")


# ── 3. PING payload ──────────────────────────────────────────────────────────

def make_ping_payload(client_name=b"vban-rs Rust Client\0",
                      app_name=b"vban-rs\0",
                      prot_ver=0x0000_0001,
                      vm_ver=0x0001_0000,
                      sr_48k=48000, sr_8k=8000, sr_192k=192000) -> bytes:
    buf = bytearray(676)
    struct.pack_into("<I", buf, 0, prot_ver)
    struct.pack_into("<I", buf, 4, vm_ver)
    struct.pack_into("<I", buf, 12, sr_48k)
    struct.pack_into("<I", buf, 16, sr_8k)
    struct.pack_into("<I", buf, 20, sr_192k)
    buf[124:124 + len(client_name)] = client_name
    buf[252:252 + len(app_name)] = app_name
    return bytes(buf)

ping = make_ping_payload()
with open(os.path.join(FIXTURE_DIR, "ping_payload.bin"), "wb") as f:
    f.write(ping)
print("ping_payload.bin", len(ping), "bytes")


# ── 4. PONG from Voicemeeter ────────────────────────────────────────────────

def make_pong_payload(vm_type=3, vm_ver=(3, 0, 2, 0)) -> bytes:
    """PONG response. Same 676-byte structure as PING, but with
    Voicemeeter type at byte 4 and version info filled."""
    buf = bytearray(676)
    # Voicemeeter reports protocol version different from PING
    struct.pack_into("<I", buf, 4, vm_type)  # VM type in this position
    packed_ver = vm_ver[0] | (vm_ver[1] << 8) | (vm_ver[2] << 16) | (vm_ver[3] << 24)
    struct.pack_into("<I", buf, 8, packed_ver)
    struct.pack_into("<I", buf, 12, 48000)
    return bytes(buf)

pong_data = make_pong_payload()
pong_hdr = vban_header(sr_byte=0x60|0, nb_sample=0, nbc=0, fmt=0,
                        stream_name=b"PING0", frame_counter=0)
with open(os.path.join(FIXTURE_DIR, "pong_vm.bin"), "wb") as f:
    f.write(pong_hdr + pong_data)
print("pong_vm.bin", len(pong_hdr + pong_data), "bytes")


# ── 5. Audio 16-bit stereo ──────────────────────────────────────────────────

def make_audio_payload(channels: int, samples: int, bit_depth: int) -> bytes:
    bps = {0:1, 1:2, 2:3, 3:4}[bit_depth]
    total = channels * samples * bps
    buf = bytearray(total)
    for s in range(samples):
        for ch in range(channels):
            off = (s * channels + ch) * bps
            val = (s * 100 + ch * 50) % 32767
            if bps == 2:
                struct.pack_into("<h", buf, off, val)
            elif bps == 4:
                struct.pack_into("<f", buf, off, val * 0.001)
            elif bps == 1:
                buf[off] = val & 0xFF
            else:  # 24-bit
                buf[off:off+3] = (val & 0xFFFFFF).to_bytes(3, 'little')
    return bytes(buf)

for bd, name, ch, ns in [(1, "audio_16bit_stereo", 2, 64), (3, "audio_32bit_mono", 1, 128)]:
    sr_idx = 12  # 48000 Hz = index 12
    payload = make_audio_payload(ch, ns, bd)
    hdr = vban_header(sr_byte=sr_idx | 0x00, nb_sample=ns-1, nbc=ch-1, fmt=bd,
                       stream_name=b"Audio1")
    with open(os.path.join(FIXTURE_DIR, f"{name}.bin"), "wb") as f:
        f.write(hdr + payload)
    print(f"{name}.bin", len(hdr + payload), "bytes")


# ── 6. MIDI note-on ─────────────────────────────────────────────────────────

midi_msg = bytes([0x90, 60, 100])  # Note On, channel 0, note 60, vel 100
hdr = vban_header(sr_byte=0x20, nb_sample=0, nbc=0, fmt=0,
                   stream_name=b"MIDI1")
with open(os.path.join(FIXTURE_DIR, "midi_note_on.bin"), "wb") as f:
    f.write(hdr + midi_msg)
print("midi_note_on.bin", len(hdr + midi_msg), "bytes")


# ── 7. TEXT command packet ──────────────────────────────────────────────────

text_cmd = b"Strip[0].Mute=1;Strip[0].Gain=-6.0;"
hdr = vban_header(sr_byte=0x40, nb_sample=0, nbc=0, fmt=0,
                   stream_name=b"Command1", frame_counter=7)
with open(os.path.join(FIXTURE_DIR, "text_command.bin"), "wb") as f:
    f.write(hdr + text_cmd)
print("text_command.bin", len(hdr + text_cmd), "bytes")


print("\nAll fixtures generated in", FIXTURE_DIR)
