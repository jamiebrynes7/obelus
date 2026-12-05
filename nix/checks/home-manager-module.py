import os
import plistlib
import sys

generation, package, daemon_path, home_directory = sys.argv[1:5]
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
