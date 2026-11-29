{ pkgs, lib, ... }:

let
  pythonEnv = (pkgs.python312 or pkgs.python3).withPackages (ps: [
    ps.brotli
    ps.fonttools
    ps.pillow
    ps.pyyaml
    ps.uharfbuzz
  ]);
in
{
  languages.rust = {
    enable = true;
    channel = "stable";
    components = [
      "rustc"
      "cargo"
      "clippy"
      "rustfmt"
      "rust-analyzer"
      "rust-src"
    ];
  };

  packages = [
    pythonEnv
    pkgs.uv
    pkgs.ruff
    pkgs.poppler-utils
    pkgs.qpdf
    pkgs.tesseract
    pkgs.nodejs
    pkgs.gh
    pkgs.curl
    pkgs.git
  ] ++ lib.optionals pkgs.stdenv.isLinux [
    pkgs.calibre
    pkgs.chromium
  ];

  env = {
    UV_PYTHON = "${pythonEnv}/bin/python3";
    UV_PYTHON_DOWNLOADS = "never";
  };

  scripts.mag.exec = ''
    export MAG_ASSETS_DIR="$DEVENV_ROOT/mag/assets"
    rel="$DEVENV_ROOT/mag/target/release/mag"
    if [ -x "$rel" ] && [ -z "$(find "$DEVENV_ROOT/mag/src" "$DEVENV_ROOT/mag/assets" "$DEVENV_ROOT/mag/Cargo.toml" "$DEVENV_ROOT/mag/Cargo.lock" -newer "$rel" -print -quit 2>/dev/null)" ]; then
      exec "$rel" "$@"
    fi
    exec cargo run -q --manifest-path "$DEVENV_ROOT/mag/Cargo.toml" -- "$@"
  '';

  enterShell = ''
    export MAG_ASSETS_DIR="$DEVENV_ROOT/mag/assets"
    for fallback in "$HOME/.local/bin" "/opt/homebrew/bin"; do
      if [ -d "$fallback" ]; then
        case ":$PATH:" in
          *":$fallback:"*) ;;
          *) export PATH="$PATH:$fallback" ;;
        esac
      fi
    done

    if git -C "$DEVENV_ROOT" rev-parse --git-dir >/dev/null 2>&1; then
      current_hooks="$(git -C "$DEVENV_ROOT" config --local --get core.hooksPath || true)"
      if [ "$current_hooks" != ".githooks" ]; then
        git -C "$DEVENV_ROOT" config --local core.hooksPath .githooks
      fi
    fi
  '';

  enterTest = ''
    set -eu
    (cd "$DEVENV_ROOT/mag" && cargo fmt --check && cargo clippy -q --all-targets -- -D warnings && cargo test -q)
    ruff format --check "$DEVENV_ROOT/tools"
    ruff check "$DEVENV_ROOT/tools"
  '';
}
