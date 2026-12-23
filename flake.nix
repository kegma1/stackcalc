{
  description = "Flake for stackcalc";
  inputs = {
    nixpkgs.url = "https://channels.nixos.org/nixpkgs-unstable/nixexprs.tar.zst";
  };

  outputs = {
    nixpkgs,
    ...
  }: let
    lib = nixpkgs.lib;
    systems = lib.platforms.linux ++ lib.platforms.darwin;

    packageFor = system: let
      pkgs = nixpkgs.legacyPackages.${system};
    in
      pkgs.rustPlatform.buildRustPackage (finalAttrs: {
        pname = "stackcalc";
        version = "1.0";

        src = ./.;

        cargoHash = "sha256-fhRfGPQdx0ErLjEXQKBinvkEYojDZlduXwiLhENzlY4=";

        meta = {
          description = "A rust program to calculate how many stacks is in a number. Primarily for Minecraft.";
          homepage = "https://github.com/kegma1/stackcalc";
          license = lib.licenses.mit;
          mainProgram = "stackcalc";
          platforms = systems;
        };
      });

    packageOutputs = nixpkgs.lib.genAttrs systems (system: {
      default = packageFor system;
    });

    devShellOutputs = nixpkgs.lib.genAttrs systems (system: let
      pkgs = nixpkgs.legacyPackages.${system};
    in {
      default = (packageFor systems).overrideAttrs (old: {
        nativeBuildInputs = old.nativeBuildInputs ++ [pkgs.rust-analyzer];
      });
    });
  in {
    packages = packageOutputs;
    devshells = devShellOutputs;
  };
}
