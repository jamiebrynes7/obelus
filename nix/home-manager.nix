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
  daemonLog = "${logDirectory}/obelusd.log";
in
{
  options.programs.obelus = {
    enable = lib.mkEnableOption "obelus, its app, and obelusd as a LaunchAgent";
    package = lib.mkOption {
      type = lib.types.package;
      default = obelusPackages.${pkgs.stdenv.hostPlatform.system}.default;
      defaultText = lib.literalExpression "obelus.packages.\${system}.default";
      description = "The obelus package providing the CLI and Obelus.app; must expose `daemonPath`.";
    };
  };

  config = lib.mkIf cfg.enable {
    home.packages = [ cfg.package ];

    home.activation.createObelusLogDirectory =
      lib.hm.dag.entryBetween [ "setupLaunchAgents" ] [ "writeBoundary" ]
        ''
          run mkdir -p ${lib.escapeShellArg logDirectory}
        '';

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
