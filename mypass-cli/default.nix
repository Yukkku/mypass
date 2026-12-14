{ rustPlatform, installShellFiles, ... }:
rustPlatform.buildRustPackage {
  pname = "mypass-cli";
  version = "0.1.0";
  src = ../.;
  cargoLock.lockFile = ../Cargo.lock;
  buildAndTestSubdir = "mypass-cli";

  nativeBuildInputs = [ installShellFiles ];

  postInstall = ''
    installShellCompletion --bash --name mypass-cli ${./completions/mypass-cli.bash}
  '';
}
