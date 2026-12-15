{ pkgs }:
pkgs.runCommandLocal "obelus-app-fonts" { } ''
  mkdir -p $out/licences
  for face in Regular Italic Medium MediumItalic SemiBold SemiBoldItalic Bold BoldItalic; do
    cp ${pkgs.inter.src}/extras/ttf/Inter-$face.ttf $out/
    cp ${pkgs.jetbrains-mono.src}/fonts/ttf/JetBrainsMono-$face.ttf $out/
  done
  cp ${pkgs.inter.src}/LICENSE.txt $out/licences/Inter-OFL.txt
  cp ${pkgs.jetbrains-mono.src}/OFL.txt $out/licences/JetBrainsMono-OFL.txt
''
