import os
import plistlib
import sys

package, bundle_identifier = sys.argv[1], sys.argv[2]
contents = os.path.join(package, "Applications", "Obelus.app", "Contents")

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

daemon = os.path.join(contents, "MacOS", "obelusd")
assert os.access(daemon, os.X_OK), f"obelusd missing from the bundle: {daemon}"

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
