{
  description = "A basic flake providing a devShell";

  inputs = {
    nixpkgs.url = "github:nixos/nixpkgs?ref=nixos-unstable";
  };

  outputs = { nixpkgs, ... }: {
    devShells = builtins.mapAttrs (system: pkgs: {
      default = pkgs.mkShell {
        LD_LIBRARY_PATH = "$LD_LIBRARY_PATH:${with pkgs;
          lib.makeLibraryPath [
            wayland
            libxkbcommon
            fontconfig
            vulkan-loader
          ]}";

        
        packages = with pkgs; [
          clippy
          cargo
          rust-analyzer
        ];
      };
    }) nixpkgs.legacyPackages;
  };
}
