import json
import os
import plistlib
import sys

generation, package, daemon_path, app_path, home_directory = sys.argv[1:6]
home_path = os.path.join(generation, "home-path")

cli = os.path.join(home_path, "bin", "obelus")
assert os.path.realpath(cli) == os.path.realpath(
    os.path.join(package, "bin", "obelus")
), f"obelus on PATH is not the package's CLI: {cli}"

daemon = os.path.join(package, daemon_path)
installed_daemon = os.path.join(home_path, daemon_path)
assert os.path.realpath(installed_daemon) == os.path.realpath(
    daemon
), f"Obelus.app is not installed from the package: {installed_daemon}"

agent_path = os.path.join(
    generation, "LaunchAgents", "org.nix-community.home.obelusd.plist"
)
with open(agent_path, "rb") as handle:
    agent = plistlib.load(handle)

launched_program = agent["ProgramArguments"][-1]
assert launched_program == daemon or launched_program.endswith(
    f"exec {daemon}"
), agent["ProgramArguments"]
assert agent["KeepAlive"] == {"SuccessfulExit": False}, agent["KeepAlive"]
assert agent["RunAtLoad"] is True, agent["RunAtLoad"]

log = os.path.join(home_directory, "Library", "Logs", "obelus", "obelusd.log")
assert agent["StandardOutPath"] == log, agent["StandardOutPath"]
assert agent["StandardErrorPath"] == log, agent["StandardErrorPath"]

with open(os.path.join(generation, "activate")) as handle:
    activation = handle.read()
log_directory = os.path.dirname(log)
assert f"mkdir -p {log_directory}" in activation, "activation does not create the log directory"

obelus_home = os.path.join(home_directory, "Library", "Application Support", "obelus")
create_home = activation.find(f"mkdir -p -m 700 '{obelus_home}'")
link_generation = activation.find('"Activating %s" "linkGeneration"')
assert create_home != -1, "activation does not create the obelus home readable only by its owner"
assert (
    link_generation != -1 and create_home < link_generation
), "activation links the generation before it creates the obelus home"

lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister"
installed_app = os.path.join(package, app_path)
sweep_start = activation.find(f"for bundle in /nix/store/*/{app_path}; do")
sweep_guard = activation.find(
    f'if [ -d "$bundle" ] && [ ! -L "$bundle" ] && [ "$bundle" != {installed_app} ]; then'
)
unregister = activation.find(f'if ! unregisterOutput=$(run {lsregister} -u "$bundle" 2>&1)')
never_registered_tolerated = activation.find("[[ $unregisterOutput != *-10814* ]]; then", unregister)
tolerated_unregister = activation.find(
    'warnEcho "obelus: failed to unregister superseded $bundle: $unregisterOutput"',
    never_registered_tolerated,
)
register_installed = activation.find(f"run {lsregister} -f {installed_app}\n")
assert sweep_start != -1, "activation does not look for superseded Obelus.app bundles in the store"
assert (
    sweep_start < sweep_guard < unregister < never_registered_tolerated < tolerated_unregister
), "activation does not unregister only the existing, non-symlinked store Obelus.app bundles other than the installed one, warning on failure unless the bundle was never registered"
assert (
    register_installed > tolerated_unregister
), "activation does not register the installed Obelus.app, failing the switch if it cannot, after unregistering superseded ones"

config_path = os.path.join(
    generation, "home-files", "Library", "Application Support", "obelus", "config.json"
)
with open(config_path) as handle:
    app_config = json.load(handle)
assert app_config == {"appearance": "light"}, app_config
