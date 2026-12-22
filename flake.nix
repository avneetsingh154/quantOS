{
  description = "quant-os NixOS restoration flake";

  inputs = {
    nixpkgs.url = "github:NixOS/nixpkgs/nixos-unstable";
    nixos-wsl = {
      url = "github:nix-community/NixOS-WSL";
      inputs.nixpkgs.follows = "nixpkgs";
    };
  };

  outputs = { self, nixpkgs, nixos-wsl }:
    let
      system = "x86_64-linux";
      pkgs = import nixpkgs { inherit system; };
    in {
      nixosConfigurations.trader-desktop = nixpkgs.lib.nixosSystem {
        inherit system;
        modules = [
          nixos-wsl.nixosModules.default
          ({ pkgs, ... }: {
            wsl.enable = true;
            wsl.defaultUser = "nixos";
            wsl.wslConf.network.generateResolvConf = true;
            system.stateVersion = "26.11";

            environment.systemPackages = with pkgs; [
              cargo
              rustc
              gcc
              pkg-config
              gawk
              git
            ];

            systemd.services.quant-os-risk-replay = {
              description = "quant-os deterministic risk replay check";
              after = [ "network.target" ];
              serviceConfig = {
                Type = "oneshot";
                WorkingDirectory = "/mnt/c/Users/SS/Desktop/quant-os";
                ExecStart = pkgs.writeShellScript "quant-os-risk-replay-runner" ''
                  set -euo pipefail
                  export CARGO_TARGET_DIR=/tmp/quant-os-target
                  export CARGO_BUILD_JOBS=2
                  AWK="${pkgs.gawk}/bin/awk"
                  "$AWK" --version >/dev/null
                  ${pkgs.cargo}/bin/cargo test --offline -p risk-core -p pipeline-test
                '';
              };
            };
          })
        ];
      };
    };
}
