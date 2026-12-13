{ pkgs, obelus }:
pkgs.runCommandLocal "bundle-layout-check" { nativeBuildInputs = [ pkgs.python3 ]; } ''
  python3 ${./bundle-layout.py} ${obelus} ${obelus.bundleIdentifier} ${obelus.daemonPath} ${obelus.appPath}
  touch $out
''
