import hashlib
import os
import plistlib
import struct
import sys

MACHO_64_MAGIC = 0xFEEDFACF
LC_CODE_SIGNATURE = 0x1D
EMBEDDED_SIGNATURE_MAGIC = 0xFADE0CC0
CODE_DIRECTORY_SLOT = 0
CODE_DIRECTORY_MAGIC = 0xFADE0C02
SHA256_HASH_TYPE = 2


def code_signing_identifier(path):
    with open(path, "rb") as handle:
        binary = handle.read()

    magic, _, _, _, command_count = struct.unpack_from("<5I", binary, 0)
    assert magic == MACHO_64_MAGIC, f"not a thin 64-bit Mach-O: {path}"

    command_offset = 32
    signature_offset = None
    for _ in range(command_count):
        command, size = struct.unpack_from("<2I", binary, command_offset)
        if command == LC_CODE_SIGNATURE:
            (signature_offset,) = struct.unpack_from("<I", binary, command_offset + 8)
            break
        command_offset += size
    assert signature_offset is not None, f"no code signature: {path}"

    magic, _, blob_count = struct.unpack_from(">3I", binary, signature_offset)
    assert magic == EMBEDDED_SIGNATURE_MAGIC, f"malformed code signature: {path}"
    for index in range(blob_count):
        slot, blob_offset = struct.unpack_from(">2I", binary, signature_offset + 12 + 8 * index)
        if slot == CODE_DIRECTORY_SLOT:
            return verified_identifier(binary, signature_offset + blob_offset, path)
    raise AssertionError(f"no code directory: {path}")


def verified_identifier(binary, directory, path):
    (
        magic,
        _,
        _,
        _,
        hash_offset,
        identifier_offset,
        _,
        code_slot_count,
        code_limit,
        hash_size,
        hash_type,
        _,
        page_size_log2,
    ) = struct.unpack_from(">9I4B", binary, directory)
    assert magic == CODE_DIRECTORY_MAGIC, f"malformed code directory: {path}"
    assert hash_type == SHA256_HASH_TYPE, f"code directory hash type {hash_type} is not SHA-256: {path}"

    page_size = 1 << page_size_log2
    for page in range(code_slot_count):
        page_start = page * page_size
        recorded_start = directory + hash_offset + page * hash_size
        recorded = binary[recorded_start : recorded_start + hash_size]
        actual = hashlib.sha256(binary[page_start : min(page_start + page_size, code_limit)]).digest()
        assert actual == recorded, f"code signature does not match page {page}: {path}"

    identifier_start = directory + identifier_offset
    return binary[identifier_start : binary.index(b"\0", identifier_start)].decode()


package, bundle_identifier, daemon_path, app_path = sys.argv[1:5]
assert (
    app_path == "Applications/Obelus.app"
), f"the home-manager module finds superseded builds to unregister by appPath, so it cannot move: {app_path}"
daemon = os.path.join(package, daemon_path)
contents = os.path.dirname(os.path.dirname(daemon))
assert contents == os.path.join(package, app_path, "Contents"), f"obelusd is not in the bundle at appPath: {daemon}"

with open(os.path.join(contents, "Info.plist"), "rb") as handle:
    info = plistlib.load(handle)

assert info["CFBundleIdentifier"] == bundle_identifier, info["CFBundleIdentifier"]
assert info["CFBundlePackageType"] == "APPL", info["CFBundlePackageType"]

assert info["CFBundleExecutable"] == "obelus-app", info["CFBundleExecutable"]
executable = os.path.join(contents, "MacOS", info["CFBundleExecutable"])
assert os.access(executable, os.X_OK), f"bundle executable missing: {executable}"

icon = os.path.join(contents, "Resources", info["CFBundleIconFile"])
with open(icon, "rb") as handle:
    assert handle.read(4) == b"icns", f"bundle icon is not an icns file: {icon}"

font_licences = os.path.join(contents, "Resources", "FontLicences")
for licence in ["Inter-OFL.txt", "JetBrainsMono-OFL.txt"]:
    with open(os.path.join(font_licences, licence)) as handle:
        assert "SIL OPEN FONT LICENSE" in handle.read().upper(), f"{licence} is not the SIL OFL"

assert os.access(daemon, os.X_OK), f"obelusd missing from the bundle: {daemon}"
daemon_identifier = code_signing_identifier(daemon)
assert daemon_identifier == bundle_identifier, (
    f"obelusd is signed as {daemon_identifier}, not the bundle identifier {bundle_identifier}"
)

schemes = [
    scheme
    for url_type in info.get("CFBundleURLTypes", [])
    for scheme in url_type.get("CFBundleURLSchemes", [])
]
assert schemes == ["obelus"], f"expected only the obelus URL scheme, found {schemes}"

cli = os.path.join(package, "bin", "obelus")
assert os.access(cli, os.X_OK), f"obelus CLI missing: {cli}"

stray = sorted(set(os.listdir(os.path.join(package, "bin"))) - {"obelus"})
assert not stray, f"only the CLI belongs in bin, found {stray}"
