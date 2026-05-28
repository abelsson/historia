{ pkgs ? import <nixpkgs> {} }:

pkgs.rustPlatform.buildRustPackage {
  pname = "historia";
  version = "0.1.0";

  src = pkgs.lib.cleanSource ./.;

  cargoHash = "sha256-7oQ4elBNFprrTyGYc9kJyknRr53TkiFoi9tpWk9VJq0=";

  nativeBuildInputs = with pkgs; [
    pkg-config
  ];

  meta = with pkgs.lib; {
    description = "Shell history manager with fuzzy search";
    license = licenses.mit;
    mainProgram = "historia";
  };
}
