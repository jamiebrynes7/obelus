{
  pkgs,
  home-manager,
  homeModule,
  obelus,
}:
let
  homeConfiguration = home-manager.lib.homeManagerConfiguration {
    inherit pkgs;
    modules = [
      homeModule
      {
        home.username = "obelus-check";
        home.homeDirectory = "/Users/obelus-check";
        home.stateVersion = "26.05";
        programs.obelus.enable = true;
        programs.obelus.settings.appearance = "light";
      }
    ];
  };
in
pkgs.runCommandLocal "home-manager-module-check" { nativeBuildInputs = [ pkgs.python3 ]; } ''
  python3 ${./home-manager-module.py} \
    ${homeConfiguration.activationPackage} \
    ${obelus} \
    ${obelus.daemonPath} \
    ${obelus.appPath} \
    ${homeConfiguration.config.home.homeDirectory}
  touch $out
''
