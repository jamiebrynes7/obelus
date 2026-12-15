{
  pkgs,
  lib,
  craneLib,
  commonArgs,
  cargoArtifacts,
  appFonts,
}:
let
  bundleIdentifier = "sh.jb7.Obelus";
  appBundle = "Applications/Obelus.app";
  daemonInBundle = "Contents/MacOS/obelusd";
  iconFile = "AppIcon.icns";

  appIcon =
    pkgs.runCommandLocal iconFile
      {
        nativeBuildInputs = [
          pkgs.librsvg
          pkgs.libicns
        ];
      }
      ''
        for size in 16 32 48 128 256 512 1024; do
          rsvg-convert --width $size --height $size ${../icon.svg} --output icon_$size.png
        done
        png2icns $out icon_*.png
      '';

  infoPlist = pkgs.writeText "Info.plist" (
    lib.generators.toPlist { escape = true; } {
      CFBundleIdentifier = bundleIdentifier;
      CFBundleName = "Obelus";
      CFBundleDisplayName = "Obelus";
      CFBundleExecutable = "obelus-app";
      CFBundlePackageType = "APPL";
      CFBundleIconFile = iconFile;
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
      mkdir -p $contents/Resources
      cp ${appIcon} $contents/Resources/${iconFile}
      install -D -m444 -t $contents/Resources/FontLicences ${appFonts}/licences/*
    '';
    postFixup = ''
      ${pkgs.darwin.sigtool}/bin/codesign --force --sign - --identifier ${bundleIdentifier} \
        $out/${appBundle}/${daemonInBundle}
    '';
    passthru = {
      inherit bundleIdentifier;
      appPath = appBundle;
      daemonPath = "${appBundle}/${daemonInBundle}";
    };
    meta.mainProgram = "obelus";
  }
)
