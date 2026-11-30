{
  pkgs,
  lib,
  craneLib,
  commonArgs,
  cargoArtifacts,
}:
let
  bundleIdentifier = "sh.jb7.Obelus";
  appBundle = "Applications/Obelus.app";
  daemonInBundle = "Contents/MacOS/obelusd";

  infoPlist = pkgs.writeText "Info.plist" (
    lib.generators.toPlist { escape = true; } {
      CFBundleIdentifier = bundleIdentifier;
      CFBundleName = "Obelus";
      CFBundleDisplayName = "Obelus";
      CFBundleExecutable = "obelus-app";
      CFBundlePackageType = "APPL";
      CFBundleShortVersionString = commonArgs.version;
      CFBundleVersion = commonArgs.version;
      NSHighResolutionCapable = true;
      CFBundleURLTypes = [
        {
          CFBundleURLName = bundleIdentifier;
          CFBundleURLSchemes = [ "obelus" ];
        }
      ];
    }
  );
in
craneLib.buildPackage (
  commonArgs
  // {
    inherit cargoArtifacts;
    doCheck = false;
    postInstall = ''
      contents=$out/${appBundle}/Contents
      mkdir -p $contents/MacOS
      mv $out/bin/obelus-app $contents/MacOS/
      mv $out/bin/obelusd $out/${appBundle}/${daemonInBundle}
      cp ${infoPlist} $contents/Info.plist
    '';
    passthru = {
      inherit bundleIdentifier;
      daemonPath = "${appBundle}/${daemonInBundle}";
    };
    meta.mainProgram = "obelus";
  }
)
