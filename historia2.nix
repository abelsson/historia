{ pkgs ? import <nixpkgs> {} }:

pkgs.rustPlatform.buildRustPackage {
  pname = "historia";
  version = "0.1.0";

  src = pkgs.lib.cleanSource ./.;

  cargoHash = "sha256-RMSRrAfqpXqKu0y+r2EeLnBlJDvK3qAlZNEE1NdKStk=";

  nativeBuildInputs = with pkgs; [
    pkg-config
  ];

  meta = with pkgs.lib; {
    description = "Shell history manager with fuzzy search";
    license = licenses.mit;
    mainProgram = "historia";
  };
}
