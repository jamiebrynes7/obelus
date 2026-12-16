obelusPackages:
{
  config,
  lib,
  pkgs,
  ...
}:
let
  cfg = config.programs.obelus;
  logDirectory = "${config.home.homeDirectory}/Library/Logs/obelus";
  obelusHome = "Library/Application Support/obelus";
  settingsFormat = pkgs.formats.json { };
  daemonLog = "${logDirectory}/obelusd.log";
  lsregister = "/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister";
  installedApp = "${cfg.package}/${cfg.package.appPath}";
  kLSApplicationNotFoundErr = "-10814";
in
{
  options.programs.obelus = {
    enable = lib.mkEnableOption "obelus, its app, and obelusd as a LaunchAgent";
    package = lib.mkOption {
      type = lib.types.package;
      default = obelusPackages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "obelus.packages.\${system}.default";
      description = "The obelus package providing the CLI and Obelus.app; must expose `appPath` and `daemonPath`.";
    };
    settings = lib.mkOption {
      type = lib.types.submodule {
        options.appearance = lib.mkOption {
          type = lib.types.enum [
            "system"
            "light"
            "dark"
          ];
          default = "system";
          description = "The appearance Obelus.app opens in unless one is chosen from its View > Appearance menu.";
        };
      };
      default = { };
      description = "Obelus.app's configured settings, written to config.json in the obelus home. A setting chosen in the app wins over its value here.";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];

    home.activation.createObelusLogDirectory =
      lib.hm.dag.entryBetween [ "setupLaunchAgents" ] [ "writeBoundary" ]
        ''
          run mkdir -p ${lib.escapeShellArg logDirectory}
        '';

    home.activation.createObelusHome =
      lib.hm.dag.entryBetween [ "linkGeneration" ] [ "writeBoundary" ]
        ''
          run mkdir -p -m 700 ${lib.escapeShellArg "${config.home.homeDirectory}/${obelusHome}"}
        '';

    home.activation.registerObelusApp = lib.hm.dag.entryAfter [ "writeBoundary" ] ''
      for bundle in /nix/store/*/${lib.escapeShellArg cfg.package.appPath}; do
        if [ -d "$bundle" ] && [ ! -L "$bundle" ] && [ "$bundle" != ${lib.escapeShellArg installedApp} ]; then
          if ! unregisterOutput=$(run ${lsregister} -u "$bundle" 2>&1) \
            && [[ $unregisterOutput != *${kLSApplicationNotFoundErr}* ]]; then
            warnEcho "obelus: failed to unregister superseded $bundle: $unregisterOutput"
          fi
        fi
      done
      run ${lsregister} -f ${lib.escapeShellArg installedApp}
    '';

    home.file."${obelusHome}/config.json".source =
      settingsFormat.generate "obelus-config.json" cfg.settings;

    launchd.agents.obelusd = {
      enable = true;
      config = {
        ProgramArguments = [ "${cfg.package}/${cfg.package.daemonPath}" ];
        KeepAlive.SuccessfulExit = false;
        RunAtLoad = true;
        StandardOutPath = daemonLog;
        StandardErrorPath = daemonLog;
      };
    };
  };
}
