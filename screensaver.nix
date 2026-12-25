{ lib, rustPlatform, lld }:
rustPlatform.buildRustPackage {
  pname = "lull-screensaver";
  version = (lib.importTOML ./Cargo.toml).package.version;
  src = lib.fileset.toSource {
    root = ./.;
    fileset = lib.fileset.unions [ ./.cargo ./Cargo.toml ./Cargo.lock ./scripts ./src ./web ];
  };
  cargoLock.lockFile = ./Cargo.lock;
  nativeBuildInputs = [ lld ];
  buildPhase = "sh scripts/build-web.sh --screensaver";
  doCheck = false;
  installPhase = "cp -r dist $out";
}
