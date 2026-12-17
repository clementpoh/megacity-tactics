"""Binary glTF I/O shared by the character rig and texture exporters."""

import json
import struct


def read_glb(path):
    data = path.read_bytes()
    magic, version, _, length, kind = struct.unpack_from("<4sIII4s", data)
    if (magic, version, kind) != (b"glTF", 2, b"JSON"):
        raise ValueError(f"{path} is not a GLB 2.0 model")
    binary_at = 20 + length
    document = json.loads(data[20:binary_at])
    binary_length, binary_kind = struct.unpack_from("<I4s", data, binary_at)
    if binary_kind != b"BIN\0":
        raise ValueError(f"{path} has no GLB binary chunk")
    return document, data[binary_at + 8:binary_at + 8 + binary_length]


def write_glb(path, document, binary):
    json_data = json.dumps(document, separators=(",", ":")).encode()
    json_data += b" " * (-len(json_data) % 4)
    header = struct.pack(
        "<4sIII4s", b"glTF", 2, 28 + len(json_data) + len(binary), len(json_data), b"JSON"
    )
    path.write_bytes(header + json_data + struct.pack("<I4s", len(binary), b"BIN\0") + binary)
