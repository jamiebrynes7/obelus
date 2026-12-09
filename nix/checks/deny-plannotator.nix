{ pkgs, lib }:
let
  projectDir = lib.fileset.toSource {
    root = ../..;
    fileset = lib.fileset.unions [
      ../../.claude/settings.json
      ../../.claude/hooks
    ];
  };
in
pkgs.runCommandLocal "deny-plannotator-check"
  {
    nativeBuildInputs = [
      pkgs.python3
      pkgs.jq
    ];
  }
  ''
    python3 ${./deny-plannotator.py} ${projectDir}
    touch $out
  ''
