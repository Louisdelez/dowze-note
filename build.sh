#!/usr/bin/env bash
# Dowze Note — 根目录统一构建脚本（macOS / Linux，Git Bash 上部分可用）。
#
# 自动检测宿主环境，按目标安装缺失的编译工具（Rust 目标、cmake、wasm-bindgen、
# pdfium、Linux 系统库、Android JDK/SDK 组件、server 本地 PostgreSQL 等），
# 然后执行 build / check / test / run / package / setup / clean。
#
# 用法：./build.sh --help        查看全部目标、动作与选项
# 兼容 macOS 自带的 bash 3.2（不使用关联数组、mapfile 等 bash 4 语法）。

set -euo pipefail

ROOT="$(cd "$(dirname "$0")" && pwd)"
cd "$ROOT"

# 把 cargo install / 预编译工具常用目录放到 PATH 最前，保证刚安装的工具优先被找到。
for _dir in "$HOME/.cargo/bin" "$HOME/.local/bin"; do
  case ":$PATH:" in
    *":$_dir:"*) ;;
    *) if [ -d "$_dir" ]; then PATH="$_dir:$PATH"; fi ;;
  esac
done
unset _dir
export PATH

# ---------------------------------------------------------------- 输出与执行辅助

if [ -t 1 ] && [ -z "${NO_COLOR:-}" ]; then
  C_RESET=$'\033[0m'
  C_BLUE=$'\033[1;34m'
  C_YELLOW=$'\033[1;33m'
  C_RED=$'\033[1;31m'
else
  C_RESET=''
  C_BLUE=''
  C_YELLOW=''
  C_RED=''
fi

log()  { printf '%s==>%s %s\n' "$C_BLUE" "$C_RESET" "$*"; }
info() { printf '    %s\n' "$*"; }
warn() { printf '%swarning:%s %s\n' "$C_YELLOW" "$C_RESET" "$*" >&2; }
die()  { printf '%serror:%s %s\n' "$C_RED" "$C_RESET" "$*" >&2; exit 1; }

have() { command -v "$1" >/dev/null 2>&1; }

run_cmd() {
  if [ "$DRY_RUN" = 1 ]; then
    printf '    [dry-run] %s\n' "$*"
    return 0
  fi
  "$@"
}

# run_in <目录> <命令...>：在指定目录执行命令（dry-run 时只打印）。
run_in() {
  local dir="$1" rel
  shift
  rel="$dir"
  case "$rel" in
    "$ROOT") rel="." ;;
    "$ROOT"/*) rel="${rel#$ROOT/}" ;;
  esac
  if [ "$DRY_RUN" = 1 ]; then
    printf '    [dry-run] (cd %s && %s)\n' "$rel" "$*"
    return 0
  fi
  ( cd "$dir" && "$@" )
}

sha256_file() {
  if have shasum; then
    shasum -a 256 "$1" | awk '{print $1}'
  elif have sha256sum; then
    sha256sum "$1" | awk '{print $1}'
  else
    printf ''
  fi
}

# ---------------------------------------------------------------- 全局状态

OS=""
ARCH=""
HOST_TRIPLE=""
PKG_MANAGER=""
SUDO=""

ACTION=""
PROFILE=""
ABI=""
IOS_MODE="sim"
TARGETS=""
LIST_ONLY=0
WITH_WASM_OPT=0
JOBS=""
DRY_RUN=0
INSTALL=1

usage() {
  cat <<'EOF'
Dowze Note 统一构建脚本

用法:
  ./build.sh [目标...] [动作] [选项]
  ./build.sh --list

目标（可写多个；默认 desktop）:
  desktop    桌面应用（macOS / Windows / Linux；Slint + Skia）
  web        Web / PWA（wasm32-unknown-unknown + wasm-bindgen）
  android    Android APK / AAB（cargo xtask，无需 Gradle）
  ios        iPad / iPhone（默认做无需 Xcode 的检查；构建需要 Xcode）
  engine     共用引擎 workspace（engine/）
  server     同步服务端（server/）
  crates     根 workspace 的 dowze-note-core 与 dowze-note-import
  all        当前宿主可用的全部目标

动作（默认 build；也可用 --build/--check/--test/--run/--package/--clean/--setup）:
  build      编译
  check      编译检查（cargo check 或平台自带检查脚本）
  test       运行测试
  run        运行（desktop / web 静态服务器 / android 设备 / server / ios 模拟器）
  package    打包（desktop: .app 或平台打包脚本；web: dist；android: AAB；ios: IPA）
  setup      只检测并安装该目标所需工具，不编译
  clean      清理该目标的 target 目录

选项:
  -r, --release        使用 release 配置（默认 release：desktop build/run/package、
                       web build/run/package、ios package、android package；其余为 debug）
  -d, --debug          使用 debug 配置
      --abi LIST       Android ABI，逗号分隔（默认 arm64-v8a,x86_64）
      --ios-mode MODE  iOS 构建模式：sim（默认）| device | ipa
      --with-wasm-opt  Web 构建时安装 binaryen 的 wasm-opt（可选，默认不安装）
      --target LIST    以逗号分隔指定目标（也可直接写成位置参数）
  -j, --jobs N         并行编译任务数（CARGO_BUILD_JOBS）
      --no-install     缺少工具时报错，不自动安装
      --dry-run        只打印将要执行的命令与安装步骤，不实际执行
      --list           显示当前环境检测结果与可用目标
  -h, --help           显示本帮助

自动准备的工具与环境（缺失时）:
  - Rust stable（rustup）与各目标需要的 rustup target
  - cmake（whisper.cpp 等 C/C++ 依赖）
  - Linux 桌面/引擎系统依赖（apt / dnf / pacman / apk）
  - wasm-bindgen-cli（版本取自 apps/dowze-note-web/Cargo.toml，下载后校验 SHA-256）
  - pdfium（引擎测试与 Android 按 ABI 下载到 engine/crates/nb-pdf/vendor/）
  - Android：Rust 目标、JDK 17、pdfium；SDK 组件在找到 sdkmanager 时自动安装
  - macOS 上 server 测试/运行：按 server/README.md 初始化并启动 server/.pgdata（端口 55432）

示例:
  ./build.sh                          # 桌面 release 编译
  ./build.sh desktop --test           # 桌面测试（debug）
  ./build.sh web --release            # 完整 Web 构建 → apps/dowze-note-web/dist
  ./build.sh web --setup              # 只安装 wasm 目标与 wasm-bindgen-cli
  ./build.sh engine --test            # 引擎全量测试（自动准备 pdfium）
  ./build.sh android --release        # 打 release APK（arm64-v8a + x86_64）
  ./build.sh android --debug --abi x86_64   # 仅 x86_64 调试 APK（模拟器）
  ./build.sh ios                      # 无需 Xcode 的 iOS 检查
  ./build.sh server --test            # 服务端测试（macOS 自动启动本地 PostgreSQL）
  ./build.sh all --dry-run            # 查看全部目标将执行的步骤
EOF
}

# ---------------------------------------------------------------- 环境检测

detect_environment() {
  local uname_s uname_m _pm
  uname_s="$(uname -s 2>/dev/null || echo unknown)"
  uname_m="$(uname -m 2>/dev/null || echo unknown)"
  case "$uname_s" in
    Darwin) OS=macos ;;
    Linux) OS=linux ;;
    MINGW*|MSYS*|CYGWIN*) OS=windows ;;
    *) OS=unknown ;;
  esac
  case "$uname_m" in
    arm64|aarch64) ARCH=arm64 ;;
    x86_64|amd64) ARCH=x86_64 ;;
    *) ARCH="$uname_m" ;;
  esac

  PKG_MANAGER=""
  SUDO=""
  if [ "$OS" = macos ]; then
    if have brew; then PKG_MANAGER=brew; fi
  elif [ "$OS" = linux ]; then
    for _pm in apt-get dnf pacman apk; do
      if have "$_pm"; then PKG_MANAGER="$_pm"; break; fi
    done
    if [ "$(id -u)" != 0 ] && have sudo; then SUDO=sudo; fi
  elif [ "$OS" = windows ]; then
    if have winget; then PKG_MANAGER=winget
    elif have choco; then PKG_MANAGER=choco
    fi
  fi

  HOST_TRIPLE=""
  if have rustc; then
    HOST_TRIPLE="$(rustc -vV 2>/dev/null | sed -n 's/^host: //p' || true)"
  fi
  if [ -z "$HOST_TRIPLE" ]; then
    case "$OS-$ARCH" in
      macos-arm64) HOST_TRIPLE=aarch64-apple-darwin ;;
      macos-x86_64) HOST_TRIPLE=x86_64-apple-darwin ;;
      linux-arm64) HOST_TRIPLE=aarch64-unknown-linux-gnu ;;
      linux-x86_64) HOST_TRIPLE=x86_64-unknown-linux-gnu ;;
      windows-x86_64) HOST_TRIPLE=x86_64-pc-windows-msvc ;;
      windows-arm64) HOST_TRIPLE=aarch64-pc-windows-msvc ;;
    esac
  fi
}

android_sdk_path() {
  local sdk=""
  if [ -n "${ANDROID_HOME:-}" ]; then
    sdk="$ANDROID_HOME"
  elif [ -n "${ANDROID_SDK_ROOT:-}" ]; then
    sdk="$ANDROID_SDK_ROOT"
  else
    case "$OS" in
      macos) sdk="$HOME/Library/Android/sdk" ;;
      linux) sdk="$HOME/Android/Sdk" ;;
      windows) sdk="$HOME/AppData/Local/Android/Sdk" ;;
      *) sdk="$HOME/Library/Android/sdk" ;;
    esac
  fi
  printf '%s\n' "$sdk"
}

android_ndk_dir() {
  local sdk="$1" d=""
  if [ -n "${ANDROID_NDK_ROOT:-}" ] && [ -d "${ANDROID_NDK_ROOT:-}" ]; then
    printf '%s\n' "$ANDROID_NDK_ROOT"
    return 0
  fi
  if [ -d "$sdk/ndk" ]; then
    d="$(ls -1 "$sdk/ndk" 2>/dev/null | sort | tail -1 || true)"
    if [ -n "$d" ]; then
      printf '%s\n' "$sdk/ndk/$d"
      return 0
    fi
  fi
  return 0
}

host_pdfium_platform() {
  case "$OS-$ARCH" in
    macos-arm64) printf 'mac-arm64\n' ;;
    macos-x86_64) printf 'mac-x64\n' ;;
    linux-x86_64) printf 'linux-x64\n' ;;
    linux-arm64) printf 'linux-arm64\n' ;;
    windows-x86_64) printf 'win-x64\n' ;;
    windows-arm64) printf 'win-arm64\n' ;;
    *) printf '\n' ;;
  esac
}

port_open() {
  if have nc; then
    nc -z -w 1 "$1" "$2" >/dev/null 2>&1
  elif have python3; then
    python3 -c 'import socket,sys
s=socket.socket(); s.settimeout(1)
sys.exit(0 if s.connect_ex((sys.argv[1], int(sys.argv[2]))) == 0 else 1)' "$1" "$2" >/dev/null 2>&1
  else
    return 1
  fi
}

postgres_running() {
  port_open 127.0.0.1 55432
}

find_jdk17() {
  local cand line
  for cand in "${JAVA_HOME:-}" \
    /opt/homebrew/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home \
    /opt/homebrew/opt/openjdk@17 \
    /usr/local/opt/openjdk@17/libexec/openjdk.jdk/Contents/Home \
    /usr/local/opt/openjdk@17 \
    /usr/lib/jvm/*; do
    if [ -z "$cand" ] || [ ! -x "$cand/bin/javac" ]; then continue; fi
    line="$("$cand/bin/javac" -version 2>&1 | sed -n 1p || true)"
    case "$line" in
      javac\ 17.*)
        printf '%s\n' "$cand"
        return 0
        ;;
    esac
  done
  return 0
}

find_pg_bin() {
  local d=""
  for d in /opt/homebrew/opt/postgresql@17/bin /usr/local/opt/postgresql@17/bin; do
    if [ -x "$d/pg_ctl" ] && [ -x "$d/initdb" ]; then
      printf '%s\n' "$d"
      return 0
    fi
  done
  if have pg_ctl; then
    d="$(dirname "$(command -v pg_ctl)")"
    if [ -x "$d/initdb" ]; then
      printf '%s\n' "$d"
      return 0
    fi
  fi
  return 0
}

# ---------------------------------------------------------------- 工具安装

# 安装系统包：自动按包管理器过滤已安装项，幂等。
install_packages() {
  local p missing=""
  if [ $# -eq 0 ]; then return 0; fi
  if [ "$INSTALL" = 0 ]; then
    die "缺少依赖：$*（--no-install 禁止自动安装）"
  fi
  case "$PKG_MANAGER" in
    brew)
      for p in "$@"; do
        if ! brew list --versions "$p" >/dev/null 2>&1; then missing="$missing $p"; fi
      done
      if [ -z "$missing" ]; then info "依赖已安装：$*"; return 0; fi
      log "brew install$missing"
      run_cmd env HOMEBREW_NO_AUTO_UPDATE=1 HOMEBREW_NO_INSTALL_CLEANUP=1 brew install $missing
      ;;
    apt-get)
      for p in "$@"; do
        if ! dpkg -s "$p" >/dev/null 2>&1; then missing="$missing $p"; fi
      done
      if [ -z "$missing" ]; then info "依赖已安装：$*"; return 0; fi
      if [ -z "$SUDO" ] && [ "$(id -u)" != 0 ]; then
        die "安装$missing 需要 root 或 sudo"
      fi
      log "apt-get install$missing"
      run_cmd $SUDO apt-get update
      run_cmd $SUDO apt-get install -y $missing
      ;;
    dnf)
      for p in "$@"; do
        if ! rpm -q "$p" >/dev/null 2>&1; then missing="$missing $p"; fi
      done
      if [ -z "$missing" ]; then info "依赖已安装：$*"; return 0; fi
      if [ -z "$SUDO" ] && [ "$(id -u)" != 0 ]; then
        die "安装$missing 需要 root 或 sudo"
      fi
      log "dnf install$missing"
      run_cmd $SUDO dnf install -y $missing
      ;;
    pacman)
      for p in "$@"; do
        if ! pacman -Q "$p" >/dev/null 2>&1; then missing="$missing $p"; fi
      done
      if [ -z "$missing" ]; then info "依赖已安装：$*"; return 0; fi
      if [ -z "$SUDO" ] && [ "$(id -u)" != 0 ]; then
        die "安装$missing 需要 root 或 sudo"
      fi
      log "pacman -S$missing"
      run_cmd $SUDO pacman -S --needed --noconfirm $missing
      ;;
    apk)
      for p in "$@"; do
        if ! apk info -e "$p" >/dev/null 2>&1; then missing="$missing $p"; fi
      done
      if [ -z "$missing" ]; then info "依赖已安装：$*"; return 0; fi
      log "apk add$missing"
      run_cmd $SUDO apk add $missing
      ;;
    winget|choco)
      for p in "$@"; do
        case "$p" in
          cmake)
            if [ "$PKG_MANAGER" = winget ]; then
              run_cmd winget install -e --id Kitware.CMake --accept-package-agreements --accept-source-agreements
            else
              run_cmd choco install cmake -y
            fi
            ;;
          binaryen)
            if [ "$PKG_MANAGER" = winget ]; then
              run_cmd winget install -e --id WebAssembly.Binaryen --accept-package-agreements --accept-source-agreements
            else
              run_cmd choco install binaryen -y
            fi
            ;;
          *) die "Windows 上请手动安装：$p" ;;
        esac
      done
      ;;
    *)
      die "未识别的包管理器，无法自动安装：$*。请手动安装后重试。"
      ;;
  esac
  hash -r 2>/dev/null || true
}

install_rustup() {
  local tmp="${TMPDIR:-/tmp}/dowze-rustup-init.$$.sh"
  if [ "$DRY_RUN" = 1 ]; then
    printf '    [dry-run] curl https://sh.rustup.rs | sh -s -- -y --no-modify-path\n'
    return 0
  fi
  if have curl; then
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs -o "$tmp"
  elif have wget; then
    wget -qO "$tmp" https://sh.rustup.rs
  else
    die "需要 curl 或 wget 才能安装 rustup"
  fi
  sh "$tmp" -y --no-modify-path
  rm -f "$tmp"
  export PATH="$HOME/.cargo/bin:$PATH"
  hash -r 2>/dev/null || true
}

# ensure_rust <最低次版本号>：如 85 表示要求 Rust >= 1.85。
ensure_rust() {
  local min="${1:-85}" ver major minor
  if ! have cargo || ! have rustc; then
    if [ "$INSTALL" = 0 ]; then
      die "未找到 Rust 工具链（cargo/rustc）。请安装 Rust：https://rustup.rs"
    fi
    log "未找到 Rust，安装 rustup 与 stable 工具链"
    install_rustup
    export PATH="$HOME/.cargo/bin:$PATH"
    hash -r 2>/dev/null || true
    if [ "$DRY_RUN" = 0 ]; then
      if ! have cargo || ! have rustc; then
        die "Rust 工具链安装失败（请检查网络后重试，或手动安装：https://rustup.rs）"
      fi
    fi
  fi
  if [ "$DRY_RUN" = 1 ] && ! have rustc; then return 0; fi
  if ! have rustc; then die "未找到 rustc"; fi
  ver="$(rustc --version | awk '{print $2}')"
  major="$(printf '%s' "$ver" | cut -d. -f1)"
  minor="$(printf '%s' "$ver" | cut -d. -f2)"
  if [ "$major" -lt 1 ] || { [ "$major" -eq 1 ] && [ "$minor" -lt "$min" ]; }; then
    warn "rustc $ver 低于该目标要求的 1.$min"
    if [ "$INSTALL" = 1 ] && have rustup; then
      log "升级 Rust stable 工具链（rustup update stable）"
      run_cmd rustup update stable
      hash -r 2>/dev/null || true
    elif [ "$DRY_RUN" = 0 ]; then
      die "请升级 Rust 到 1.$min 或更高版本（rustup update stable）"
    fi
  fi
  info "Rust：$(rustc --version)"
}

ensure_rust_target() {
  local target="$1" libdir tc
  if have rustup; then
    if rustup target list --installed 2>/dev/null | grep -qx "$target"; then
      return 0
    fi
    if [ "$INSTALL" = 0 ]; then
      die "缺少 Rust 目标 ${target}，请运行：rustup target add $target"
    fi
    log "安装 Rust 目标 $target"
    if [ "$DRY_RUN" = 1 ]; then
      run_cmd rustup target add "$target"
      return 0
    fi
    if ! rustup target add "$target"; then
      # 某些镜像（例如清华源）尚未同步新 stable 的组件，rustup 会按已安装工具链清单里的
      # 镜像地址下载并得到 404。此时改用官方源重装当前工具链并补上该目标。
      warn "rustup target add $target 失败，改用官方源（static.rust-lang.org）补装"
      tc="$(rustup show active-toolchain 2>/dev/null | awk '{print $1}' || true)"
      if [ -z "$tc" ]; then tc=stable; fi
      if ! env RUSTUP_DIST_SERVER=https://static.rust-lang.org \
        rustup toolchain install "$tc" --target "$target" --profile minimal --no-self-update; then
        die "安装 Rust 目标 $target 失败。可设置 RUSTUP_DIST_SERVER=https://static.rust-lang.org 后运行：rustup toolchain install stable --target $target"
      fi
    fi
    if ! rustup target list --installed 2>/dev/null | grep -qx "$target"; then
      die "安装 Rust 目标 $target 失败（rustup target list --installed 中未出现）"
    fi
    return 0
  fi
  if have rustc; then
    libdir="$(rustc --print target-libdir --target "$target" 2>/dev/null || true)"
    if [ -n "$libdir" ] && [ -d "$libdir" ]; then return 0; fi
  fi
  die "缺少 Rust 目标 ${target}，且未找到 rustup；请安装 rustup 后运行：rustup target add $target"
}

ensure_compiler() {
  if [ "$OS" = macos ]; then
    if ! xcode-select -p >/dev/null 2>&1; then
      die "未找到 Xcode Command Line Tools。请运行：xcode-select --install"
    fi
    if ! have cc && ! have clang; then
      die "未找到 C 编译器。请运行：xcode-select --install"
    fi
  elif [ "$OS" = linux ]; then
    if ! have cc && ! have gcc && ! have clang; then
      case "$PKG_MANAGER" in
        apt-get) install_packages build-essential ;;
        dnf) install_packages gcc gcc-c++ make ;;
        pacman) install_packages base-devel ;;
        apk) install_packages build-base ;;
        *) die "未找到 C 编译器，请安装 gcc/clang 与 make" ;;
      esac
    fi
  fi
  return 0
}

ensure_cmake() {
  if have cmake; then
    info "cmake：$(cmake --version 2>/dev/null | sed -n 1p || true)"
    return 0
  fi
  if [ "$INSTALL" = 0 ]; then
    die "未找到 cmake（whisper.cpp 等 C/C++ 依赖需要它）。macOS: brew install cmake；Ubuntu: sudo apt-get install cmake"
  fi
  log "安装 cmake"
  install_packages cmake
  if [ "$DRY_RUN" = 0 ] && ! have cmake; then
    die "cmake 安装失败或不在 PATH 中"
  fi
}

ensure_linux_desktop_deps() {
  if [ "$OS" != linux ]; then return 0; fi
  case "$PKG_MANAGER" in
    apt-get)
      install_packages libasound2-dev libpulse-dev libfontconfig1-dev libfreetype-dev \
        libxkbcommon-dev libwayland-dev libx11-dev libxcursor-dev libxrandr-dev libxi-dev \
        libdbus-1-dev libgtk-3-dev libxdo-dev libayatana-appindicator3-dev pkg-config \
        build-essential cmake
      ;;
    dnf)
      install_packages alsa-lib-devel pulseaudio-libs-devel fontconfig-devel freetype-devel \
        libxkbcommon-devel wayland-devel libX11-devel libXcursor-devel libXrandr-devel \
        libXi-devel dbus-devel gtk3-devel xdotool-devel libappindicator-gtk3-devel \
        pkgconf-pkg-config gcc gcc-c++ make cmake
      ;;
    pacman)
      install_packages alsa-lib libpulse fontconfig freetype2 libxkbcommon wayland libx11 \
        libxcursor libxrandr libxi dbus gtk3 xdotool libayatana-appindicator pkgconf \
        base-devel cmake
      ;;
    *)
      warn "未识别的 Linux 包管理器；请手动安装桌面构建依赖（libasound2-dev、libgtk-3-dev、libxdo-dev 等，见 docs/BUILD.md）"
      ;;
  esac
  return 0
}

ensure_linux_engine_deps() {
  if [ "$OS" != linux ]; then return 0; fi
  case "$PKG_MANAGER" in
    apt-get) install_packages libasound2-dev libfontconfig1-dev pkg-config build-essential cmake ;;
    dnf) install_packages alsa-lib-devel fontconfig-devel pkgconf-pkg-config gcc gcc-c++ make cmake ;;
    pacman) install_packages alsa-lib fontconfig pkgconf base-devel cmake ;;
    apk) install_packages alsa-lib-dev fontconfig-dev pkgconf build-base cmake ;;
    *) warn "未识别的 Linux 包管理器；请手动安装 libasound2-dev、libfontconfig1-dev、pkg-config、cmake" ;;
  esac
  return 0
}

# ---- Web：wasm-bindgen-cli

wasm_bindgen_required_version() {
  sed -n 's/^wasm-bindgen *= *"=\([0-9][0-9.]*\)".*/\1/p' "$ROOT/apps/dowze-note-web/Cargo.toml" | sed -n 1p
}

wasm_bindgen_installed_version() {
  if have wasm-bindgen; then
    wasm-bindgen --version 2>/dev/null | awk '{print $2}' | sed -n 1p || true
  fi
  return 0
}

install_wasm_bindgen() {
  local want="$1" target="" tmp="" url="" expected="" actual="" bin="" binname="wasm-bindgen"
  case "$OS-$ARCH" in
    macos-arm64) target=aarch64-apple-darwin ;;
    macos-x86_64) target=x86_64-apple-darwin ;;
    linux-x86_64) target=x86_64-unknown-linux-musl ;;
    linux-arm64) target=aarch64-unknown-linux-musl ;;
    windows-x86_64) target=x86_64-pc-windows-msvc ;;
    windows-arm64) target=aarch64-pc-windows-msvc ;;
  esac
  if [ "$DRY_RUN" = 1 ]; then
    printf '    [dry-run] 下载 wasm-bindgen-cli %s 预编译包到 %s/.cargo/bin（校验 SHA-256；失败则 cargo install --locked --version %s wasm-bindgen-cli）\n' "$want" "$HOME" "$want"
    return 0
  fi
  mkdir -p "$HOME/.cargo/bin"
  if [ -n "$target" ] && have curl && have tar; then
    tmp="$(mktemp -d "${TMPDIR:-/tmp}/wasm-bindgen.XXXXXX")"
    url="https://github.com/wasm-bindgen/wasm-bindgen/releases/download/$want/wasm-bindgen-$want-$target.tar.gz"
    if curl -fL --retry 3 --connect-timeout 20 -sS -o "$tmp/pkg.tar.gz" "$url" \
      && curl -fL --retry 3 --connect-timeout 20 -sS -o "$tmp/pkg.sha256" "$url.sha256sum"; then
      expected="$(awk '{print $1; exit}' "$tmp/pkg.sha256")"
      actual="$(sha256_file "$tmp/pkg.tar.gz")"
      if [ -n "$expected" ] && [ "$expected" = "$actual" ] && tar -xzf "$tmp/pkg.tar.gz" -C "$tmp" 2>/dev/null; then
        if [ "$OS" = windows ]; then binname="wasm-bindgen.exe"; fi
        bin="$(find "$tmp" -type f -name "$binname" 2>/dev/null | sed -n 1p)"
        if [ -n "$bin" ]; then
          cp "$bin" "$HOME/.cargo/bin/$binname"
          chmod +x "$HOME/.cargo/bin/$binname"
        fi
      else
        warn "wasm-bindgen 预编译包校验或解压失败，回退到 cargo install"
      fi
    else
      warn "wasm-bindgen 预编译包下载失败，回退到 cargo install"
    fi
    rm -rf "$tmp"
    export PATH="$HOME/.cargo/bin:$PATH"
    hash -r 2>/dev/null || true
  fi
  if [ "$(wasm_bindgen_installed_version)" != "$want" ]; then
    log "使用 cargo install 安装 wasm-bindgen-cli ${want}（需要几分钟）"
    run_cmd cargo install --locked --version "$want" wasm-bindgen-cli
    hash -r 2>/dev/null || true
  fi
}

ensure_wasm_bindgen() {
  local want got
  want="$(wasm_bindgen_required_version)"
  if [ -z "$want" ]; then want="0.2.130"; fi
  got="$(wasm_bindgen_installed_version)"
  if [ "$got" = "$want" ]; then
    info "wasm-bindgen：$got"
    return 0
  fi
  if [ -n "$got" ]; then warn "wasm-bindgen $got 版本不匹配（需要 ${want}），准备安装 $want"; fi
  if [ "$INSTALL" = 0 ]; then
    die "缺少 wasm-bindgen-cli ${want}（当前：${got:-未安装}）。请运行：cargo install wasm-bindgen-cli --version $want --locked"
  fi
  log "安装 wasm-bindgen-cli $want"
  install_wasm_bindgen "$want"
  if [ "$DRY_RUN" = 0 ]; then
    got="$(wasm_bindgen_installed_version)"
    if [ "$got" != "$want" ]; then
      die "wasm-bindgen-cli $want 安装失败（当前：${got:-未找到}）"
    fi
    info "wasm-bindgen：$got"
  fi
}

ensure_wasm_opt() {
  if [ "$WITH_WASM_OPT" != 1 ]; then
    if ! have wasm-opt; then
      info "wasm-opt：未安装（可选；Web 构建会自动跳过体积优化，--with-wasm-opt 可自动安装）"
    fi
    return 0
  fi
  if have wasm-opt; then
    info "wasm-opt：$(wasm-opt --version 2>&1 | sed -n 1p || true)"
    return 0
  fi
  if [ "$INSTALL" = 0 ]; then
    warn "未安装 wasm-opt（binaryen），构建将跳过体积优化"
    return 0
  fi
  log "安装 wasm-opt（binaryen）"
  install_packages binaryen
  if [ "$DRY_RUN" = 0 ] && ! have wasm-opt; then
    warn "wasm-opt 安装后仍不可用，构建将跳过体积优化"
  fi
}

# ---- pdfium

ensure_pdfium() {
  local platform="$1" dir lib
  dir="$ROOT/engine/crates/nb-pdf/vendor/pdfium/$platform"
  case "$platform" in
    android-*|linux-*) lib="$dir/lib/libpdfium.so" ;;
    mac-*|ios-*) lib="$dir/lib/libpdfium.dylib" ;;
    win-*) lib="$dir/bin/pdfium.dll" ;;
    *) lib="$dir/lib/libpdfium.dylib" ;;
  esac
  if [ -f "$lib" ]; then
    info "pdfium（${platform}）：已就绪"
    return 0
  fi
  if [ "$INSTALL" = 0 ]; then
    die "缺少 pdfium（${platform}），请运行：engine/crates/nb-pdf/scripts/fetch-pdfium.sh $platform"
  fi
  log "下载 pdfium（${platform}）"
  run_cmd bash "$ROOT/engine/crates/nb-pdf/scripts/fetch-pdfium.sh" "$platform"
  if [ "$DRY_RUN" = 0 ] && [ ! -f "$lib" ]; then
    die "pdfium 下载失败（${platform}）；可手动运行 engine/crates/nb-pdf/scripts/fetch-pdfium.sh $platform"
  fi
}

# ---- Android

android_abis_csv() {
  if [ -n "$ABI" ]; then
    printf '%s\n' "$ABI"
  else
    printf '%s\n' 'arm64-v8a,x86_64'
  fi
}

abi_pdfium_platform() {
  case "$1" in
    arm64-v8a|arm64|aarch64) printf 'android-arm64\n' ;;
    x86_64|x64) printf 'android-x64\n' ;;
    *) die "未知 Android ABI：$1（支持 arm64-v8a、x86_64）" ;;
  esac
}

ensure_android_target() {
  case "$1" in
    arm64-v8a|arm64|aarch64) ensure_rust_target aarch64-linux-android ;;
    x86_64|x64) ensure_rust_target x86_64-linux-android ;;
    *) die "未知 Android ABI：$1（支持 arm64-v8a、x86_64）" ;;
  esac
}

ensure_android_sdk() {
  local sdk sdkmanager="" missing="" cand comp ndk has_bt v major
  sdk="$(android_sdk_path)"
  if [ ! -d "$sdk" ]; then
    die "未找到 Android SDK（${sdk}）。请安装 Android SDK 并设置 ANDROID_HOME（见 apps/dowze-note-android/README.md）"
  fi
  export ANDROID_HOME="$sdk"
  for cand in "$sdk/cmdline-tools/latest/bin/sdkmanager" "$sdk/cmdline-tools/bin/sdkmanager" "$sdk/tools/bin/sdkmanager"; do
    if [ -x "$cand" ]; then sdkmanager="$cand"; break; fi
  done
  if [ ! -d "$sdk/platforms/android-35" ]; then missing="$missing platforms;android-35"; fi
  has_bt=0
  if [ -d "$sdk/build-tools" ]; then
    for cand in "$sdk"/build-tools/*; do
      if [ ! -d "$cand" ]; then continue; fi
      v="$(basename "$cand")"
      major="${v%%.*}"
      case "$major" in
        ''|*[!0-9]*) continue ;;
      esac
      if [ "$major" -ge 35 ]; then has_bt=1; fi
    done
  fi
  if [ "$has_bt" = 0 ]; then missing="$missing build-tools;35.0.0"; fi
  if [ ! -x "$sdk/platform-tools/adb" ]; then missing="$missing platform-tools"; fi
  ndk="$(android_ndk_dir "$sdk")"
  if [ -z "$ndk" ]; then missing="$missing ndk;27.2.12479018"; fi

  if [ -n "$missing" ]; then
    if [ "$INSTALL" = 1 ] && [ -n "$sdkmanager" ]; then
      log "安装 Android SDK 组件：$missing"
      for comp in $missing; do
        run_cmd "$sdkmanager" "$comp"
      done
      ndk="$(android_ndk_dir "$sdk")"
    else
      die "Android SDK 缺少组件：${missing}。请用 sdkmanager 安装：sdkmanager \"platforms;android-35\" \"build-tools;35.0.0\" \"platform-tools\" \"ndk;27.2.12479018\""
    fi
  fi
  if [ -n "$ndk" ]; then export ANDROID_NDK_ROOT="$ndk"; fi
  info "Android SDK：$sdk"
  if [ -n "$ndk" ]; then info "Android NDK：$ndk"; fi
}

ensure_jdk17() {
  local jdk cand line
  jdk="$(find_jdk17)"
  if [ -z "$jdk" ] && [ "$INSTALL" = 1 ]; then
    log "安装 JDK 17"
    case "$PKG_MANAGER" in
      brew) install_packages openjdk@17 ;;
      apt-get) install_packages openjdk-17-jdk-headless ;;
      dnf) install_packages java-17-openjdk-devel ;;
      pacman) install_packages jdk17-openjdk ;;
      *)
        if [ "$DRY_RUN" = 1 ]; then
          info "[dry-run] 请安装 JDK 17（macOS: brew install openjdk@17；Ubuntu: sudo apt-get install openjdk-17-jdk-headless）"
        else
          die "未找到 JDK 17，请手动安装（macOS: brew install openjdk@17；Ubuntu: sudo apt-get install openjdk-17-jdk-headless）"
        fi
        ;;
    esac
    jdk="$(find_jdk17)"
  fi
  if [ -z "$jdk" ] && [ "$DRY_RUN" = 0 ]; then
    if [ -n "${JAVA_HOME:-}" ] && [ -x "${JAVA_HOME:-}/bin/javac" ]; then
      line="$("$JAVA_HOME/bin/javac" -version 2>&1 | sed -n 1p || true)"
      warn "未找到 JDK 17，沿用现有 JAVA_HOME（${JAVA_HOME}）：$line"
      return 0
    fi
    die "未找到 JDK 17（构建 Android 需要）。macOS：brew install openjdk@17；Ubuntu：sudo apt-get install openjdk-17-jdk-headless"
  fi
  if [ -n "$jdk" ]; then
    export JAVA_HOME="$jdk"
    line="$("$jdk/bin/javac" -version 2>&1 | sed -n 1p || true)"
    info "JDK：${line}（${jdk}）"
  fi
  return 0
}

ensure_postgres() {
  local mode="$1" pgbin="" pgdata="$ROOT/server/.pgdata" db
  if [ "$mode" = test ] && [ -n "${DOWZE_NOTE_TEST_DATABASE_URL:-}" ]; then
    info "使用 DOWZE_NOTE_TEST_DATABASE_URL（跳过本地 PostgreSQL 检查）"
    return 0
  fi
  if [ "$mode" = run ] && [ -n "${DATABASE_URL:-}" ]; then
    info "使用 DATABASE_URL（跳过本地 PostgreSQL 检查）"
    return 0
  fi
  if postgres_running; then
    info "PostgreSQL：127.0.0.1:55432 已运行"
    return 0
  fi
  if [ "$INSTALL" = 0 ]; then
    die "PostgreSQL 未运行（127.0.0.1:55432 不可达）。请按 server/README.md 启动本地 PostgreSQL，或设置 DOWZE_NOTE_TEST_DATABASE_URL（测试）/ DATABASE_URL（运行）。"
  fi
  if [ "$DRY_RUN" = 1 ]; then
    info "[dry-run] 将在 server/.pgdata 初始化并启动本地 PostgreSQL（端口 55432），并创建 dowze_note / encre 数据库"
    return 0
  fi
  if [ "$OS" != macos ]; then
    die "PostgreSQL 未运行（127.0.0.1:55432 不可达）。请按 server/README.md 启动本地 PostgreSQL（或使用 docker compose），或设置 DOWZE_NOTE_TEST_DATABASE_URL / DATABASE_URL。"
  fi
  pgbin="$(find_pg_bin)"
  if [ -z "$pgbin" ]; then
    log "安装 postgresql@17（server 本地测试数据库）"
    install_packages postgresql@17
    pgbin="$(find_pg_bin)"
  fi
  if [ -z "$pgbin" ]; then
    die "postgresql@17 安装失败，请按 server/README.md 手动配置 PostgreSQL"
  fi
  if [ ! -f "$pgdata/PG_VERSION" ]; then
    log "初始化 server/.pgdata（用户 dowze_note，trust 认证，端口 55432）"
    mkdir -p "$pgdata"
    LC_ALL=C "$pgbin/initdb" -D "$pgdata" -U dowze_note --auth=trust -E UTF8 --locale=C
    cat >> "$pgdata/postgresql.conf" <<'PGCONF'
port = 55432
listen_addresses = '127.0.0.1'
unix_socket_directories = ''
max_connections = 300
PGCONF
  fi
  log "启动 PostgreSQL（server/.pgdata，端口 55432）"
  if ! LC_ALL=C "$pgbin/pg_ctl" -D "$pgdata" -l "$pgdata/server.log" start >/dev/null 2>&1; then
    if ! postgres_running; then
      if [ -f "$pgdata/server.log" ]; then cat "$pgdata/server.log" >&2; fi
      die "PostgreSQL 启动失败（日志：$pgdata/server.log）"
    fi
  fi
  local i=0
  while [ "$i" -lt 30 ]; do
    if postgres_running; then break; fi
    sleep 1
    i=$((i + 1))
  done
  if ! postgres_running; then
    if [ -f "$pgdata/server.log" ]; then cat "$pgdata/server.log" >&2; fi
    die "PostgreSQL 未能在 127.0.0.1:55432 启动（日志：$pgdata/server.log）"
  fi
  for db in dowze_note encre; do
    "$pgbin/createdb" -h 127.0.0.1 -p 55432 -U dowze_note "$db" >/dev/null 2>&1 || true
  done
  info "PostgreSQL：127.0.0.1:55432 已启动（server/.pgdata）"
}

# ---------------------------------------------------------------- 清理与列表

clean_dir() {
  local target="$1"
  case "$target" in
    "$ROOT"/*) ;;
    *) die "拒绝清理仓库之外的路径：$target" ;;
  esac
  if [ ! -e "$target" ]; then
    info "已干净：${target#$ROOT/}"
    return 0
  fi
  log "清理 ${target#$ROOT/}"
  run_cmd rm -rf "$target"
}

print_env() {
  local want got sdk ndk jdk
  printf 'Dowze Note 构建环境检测\n'
  printf '  系统          : %s (%s)\n' "$OS" "$ARCH"
  if have rustc; then
    printf '  rustc         : %s\n' "$(rustc --version 2>/dev/null || true)"
  else
    printf '  rustc         : 未安装\n'
  fi
  if have cargo; then
    printf '  cargo         : %s\n' "$(command -v cargo)"
  else
    printf '  cargo         : 未安装\n'
  fi
  if have rustup; then
    printf '  rustup        : %s\n' "$(rustup --version 2>/dev/null | sed -n 1p || true)"
    printf '  Rust targets  : %s\n' "$(rustup target list --installed 2>/dev/null | tr '\n' ' ' || true)"
  else
    printf '  rustup        : 未安装\n'
  fi
  if have cmake; then
    printf '  cmake         : %s\n' "$(cmake --version 2>/dev/null | sed -n 1p || true)"
  else
    printf '  cmake         : 未安装\n'
  fi
  if [ "$OS" = macos ]; then
    if xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1; then
      printf '  Xcode         : %s（iOS SDK 可用）\n' "$(xcodebuild -version 2>/dev/null | sed -n 1p || true)"
    elif xcode-select -p >/dev/null 2>&1; then
      printf '  Xcode         : 仅 Command Line Tools（%s）\n' "$(xcode-select -p)"
    else
      printf '  Xcode         : 未安装\n'
    fi
  fi
  want="$(wasm_bindgen_required_version)"
  if [ -z "$want" ]; then want="0.2.130"; fi
  got="$(wasm_bindgen_installed_version)"
  if [ "$got" = "$want" ]; then
    printf '  wasm-bindgen  : %s\n' "$got"
  elif [ -n "$got" ]; then
    printf '  wasm-bindgen  : %s（需要 %s）\n' "$got" "$want"
  else
    printf '  wasm-bindgen  : 未安装（需要 %s）\n' "$want"
  fi
  if have wasm-opt; then
    printf '  wasm-opt      : %s\n' "$(wasm-opt --version 2>&1 | sed -n 1p || true)"
  else
    printf '  wasm-opt      : 未安装（可选）\n'
  fi
  sdk="$(android_sdk_path)"
  if [ -d "$sdk" ]; then
    printf '  Android SDK   : %s\n' "$sdk"
    ndk="$(android_ndk_dir "$sdk")"
    if [ -n "$ndk" ]; then
      printf '  Android NDK   : %s\n' "$ndk"
    else
      printf '  Android NDK   : 未找到\n'
    fi
  else
    printf '  Android SDK   : 未找到（%s）\n' "$sdk"
  fi
  jdk="$(find_jdk17)"
  if [ -n "$jdk" ]; then
    printf '  JDK 17        : %s\n' "$jdk"
  else
    printf '  JDK 17        : 未找到\n'
  fi
  if postgres_running; then
    printf '  PostgreSQL    : 127.0.0.1:55432 运行中\n'
  else
    printf '  PostgreSQL    : 127.0.0.1:55432 未运行\n'
  fi
  printf '\n可用目标：desktop web android ios engine server crates all（默认 desktop）\n'
}

# ---------------------------------------------------------------- 各目标

run_desktop() {
  local act="$1" prof="$2" dir="$ROOT/apps/dowze-note-desktop"
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 85
  ensure_compiler
  ensure_cmake
  ensure_linux_desktop_deps
  case "$act" in
    setup)
      info "桌面构建环境就绪"
      ;;
    build)
      if [ "$prof" = release ]; then run_in "$dir" cargo build --release; else run_in "$dir" cargo build; fi
      ;;
    check)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo check --all-targets --release
      else
        run_in "$dir" cargo check --all-targets
      fi
      ;;
    test)
      if [ "$prof" = release ]; then run_in "$dir" cargo test --release; else run_in "$dir" cargo test; fi
      ;;
    run)
      if [ "$prof" = release ]; then run_in "$dir" cargo run --release; else run_in "$dir" cargo run; fi
      ;;
    package)
      if [ "$OS" = macos ]; then
        run_in "$dir" cargo build --release
        run_in "$dir" ./scripts/bundle-macos.sh
      elif [ "$OS" = linux ]; then
        run_in "$dir" ./packaging/linux/package.sh
      elif [ "$OS" = windows ]; then
        if have pwsh; then
          run_in "$dir" pwsh -NoProfile -File packaging/windows/package.ps1
        else
          die "Windows 打包需要 PowerShell 7（pwsh）：pwsh apps/dowze-note-desktop/packaging/windows/package.ps1"
        fi
      else
        die "当前系统不支持桌面打包"
      fi
      ;;
    clean)
      clean_dir "$dir/target"
      ;;
    *)
      die "desktop 不支持动作：${act}（可用 build / check / test / run / package / setup / clean）"
      ;;
  esac
}

run_web() {
  local act="$1" prof="$2" dir="$ROOT/apps/dowze-note-web" webprof
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 85
  case "$act" in
    setup)
      ensure_rust_target wasm32-unknown-unknown
      ensure_wasm_bindgen
      ensure_wasm_opt
      ;;
    check)
      ensure_rust_target wasm32-unknown-unknown
      if [ "$prof" = release ]; then
        run_in "$dir" cargo check --target wasm32-unknown-unknown --release
      else
        run_in "$dir" cargo check --target wasm32-unknown-unknown
      fi
      ;;
    build|package|run)
      ensure_rust_target wasm32-unknown-unknown
      ensure_wasm_bindgen
      ensure_wasm_opt
      if [ "$prof" = release ]; then webprof=wasm-release; else webprof=dev; fi
      log "Web 构建配置：$webprof"
      run_in "$dir" env PROFILE="$webprof" ./build.sh
      if [ "$act" = run ]; then
        if ! have python3; then
          die "未找到 python3，无法启动本地静态服务器；请手动执行：cd apps/dowze-note-web/dist && python3 -m http.server 8093"
        fi
        log "本地服务：http://127.0.0.1:8093/（Ctrl+C 结束）"
        run_in "$dir/dist" python3 -m http.server 8093 --bind 127.0.0.1
      fi
      ;;
    clean)
      clean_dir "$dir/target"
      ;;
    test)
      die "web 目标没有单元测试；请用 ./build.sh web --check 或 --build"
      ;;
    *)
      die "web 不支持动作：${act}（可用 build / check / test / run / package / setup / clean）"
      ;;
  esac
}

run_android() {
  local act="$1" prof="$2" dir="$ROOT/apps/dowze-note-android" abis abi sub
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 92
  ensure_compiler
  case "$act" in
    check)
      run_in "$dir" cargo check -p dexgen -p dowze-note-android-core -p xtask
      return 0
      ;;
    test)
      run_in "$dir" cargo test -p dexgen -p dowze-note-android-core -p xtask
      return 0
      ;;
    setup|build|package|run) ;;
    *)
      die "android 不支持动作：${act}（可用 build / check / test / run / package / setup / clean）"
      ;;
  esac
  ensure_android_sdk
  ensure_jdk17
  abis="$(android_abis_csv)"
  for abi in $(printf '%s' "$abis" | tr ',' ' '); do
    ensure_android_target "$abi"
  done
  case "$act" in
    setup)
      for abi in $(printf '%s' "$abis" | tr ',' ' '); do
        ensure_pdfium "$(abi_pdfium_platform "$abi")"
      done
      info "Android 构建环境就绪"
      return 0
      ;;
    build|package|run)
      for abi in $(printf '%s' "$abis" | tr ',' ' '); do
        ensure_pdfium "$(abi_pdfium_platform "$abi")"
      done
      if [ "$act" = package ]; then sub=aab; else sub=apk; fi
      set -- "$sub"
      if [ "$prof" = release ]; then set -- "$@" --release; fi
      if [ -n "$ABI" ]; then set -- "$@" --abi "$ABI"; fi
      run_in "$dir" cargo xtask "$@"
      if [ "$act" = run ]; then
        run_in "$dir" cargo xtask install
        run_in "$dir" cargo xtask run
      fi
      return 0
      ;;
    *)
      die "android 不支持动作：${act}（可用 build / check / test / run / package / setup / clean）"
      ;;
  esac
}

run_ios() {
  local act="$1" prof="$2" dir="$ROOT/apps/dowze-note-ios" mode
  if [ "$OS" != macos ]; then
    die "ios 目标只能在 macOS 上构建"
  fi
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 92
  ensure_compiler
  ensure_cmake
  case "$act" in
    setup)
      ensure_rust_target aarch64-apple-ios
      ensure_rust_target aarch64-apple-ios-sim
      ensure_rust_target x86_64-apple-ios
      info "iOS 检查环境就绪（完整构建还需要 Xcode）"
      ;;
    check)
      ensure_rust_target aarch64-apple-ios
      ensure_rust_target aarch64-apple-ios-sim
      ensure_rust_target x86_64-apple-ios
      run_in "$dir" ./scripts/check-ios.sh
      ;;
    test)
      run_in "$dir" cargo test -p dowze-note-ios-core
      ;;
    build|run|package)
      if ! xcrun --sdk iphoneos --show-sdk-path >/dev/null 2>&1; then
        die "未找到 iOS SDK（需要完整 Xcode）。可先运行：./build.sh ios --check"
      fi
      mode="$IOS_MODE"
      if [ "$act" = package ]; then mode=ipa; fi
      case "$mode" in
        sim)
          if [ "$ARCH" = arm64 ]; then
            ensure_rust_target aarch64-apple-ios-sim
          else
            ensure_rust_target x86_64-apple-ios
          fi
          ;;
        device|ipa) ensure_rust_target aarch64-apple-ios ;;
        *) die "未知 --ios-mode：${mode}（可用 sim / device / ipa）" ;;
      esac
      if [ "$act" = package ]; then
        run_in "$dir" ./scripts/build-ios.sh ipa
      else
        set -- "$mode"
        if [ "$act" = build ]; then set -- "$@" --no-run; fi
        if [ "$prof" = release ]; then set -- "$@" --release; fi
        run_in "$dir" ./scripts/build-ios.sh "$@"
      fi
      ;;
    clean)
      clean_dir "$dir/target"
      ;;
    *)
      die "ios 不支持动作：${act}（可用 check / test / build / run / package / setup / clean）"
      ;;
  esac
}

run_engine() {
  local act="$1" prof="$2" dir="$ROOT/engine" pf
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 85
  ensure_compiler
  ensure_cmake
  ensure_linux_engine_deps
  case "$act" in
    setup)
      info "引擎构建环境就绪"
      ;;
    build)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo build --workspace --release
      else
        run_in "$dir" cargo build --workspace
      fi
      ;;
    check)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo check --workspace --all-targets --release
      else
        run_in "$dir" cargo check --workspace --all-targets
      fi
      ;;
    test)
      pf="$(host_pdfium_platform)"
      if [ -n "$pf" ]; then
        ensure_pdfium "$pf"
        export PDFIUM_DYNAMIC_LIB_PATH="$ROOT/engine/crates/nb-pdf/vendor/pdfium/$pf/lib"
      fi
      if [ "$prof" = release ]; then
        run_in "$dir" cargo test --workspace --release
      else
        run_in "$dir" cargo test --workspace
      fi
      ;;
    clean)
      clean_dir "$dir/target"
      ;;
    run|package)
      die "engine 不支持动作：${act}（可用 build / check / test / setup / clean）"
      ;;
    *)
      die "engine 不支持动作：${act}（可用 build / check / test / setup / clean）"
      ;;
  esac
}

run_server() {
  local act="$1" prof="$2" dir="$ROOT/server"
  if [ "$act" = clean ]; then
    clean_dir "$dir/target"
    return 0
  fi
  ensure_rust 88
  ensure_compiler
  case "$act" in
    setup)
      info "服务端构建环境就绪"
      ;;
    build)
      if [ "$prof" = release ]; then run_in "$dir" cargo build --release; else run_in "$dir" cargo build; fi
      ;;
    check)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo check --all-targets --release
      else
        run_in "$dir" cargo check --all-targets
      fi
      ;;
    test)
      ensure_postgres test
      if [ "$prof" = release ]; then run_in "$dir" cargo test --release; else run_in "$dir" cargo test; fi
      ;;
    run)
      ensure_postgres run
      if [ "$prof" = release ]; then run_in "$dir" cargo run --release; else run_in "$dir" cargo run; fi
      ;;
    package)
      run_in "$dir" cargo build --release --bins
      ;;
    clean)
      clean_dir "$dir/target"
      ;;
    *)
      die "server 不支持动作：${act}（可用 build / check / test / run / package / setup / clean）"
      ;;
  esac
}

run_crates() {
  local act="$1" prof="$2" dir="$ROOT"
  if [ "$act" = clean ]; then
    clean_dir "$ROOT/target"
    return 0
  fi
  ensure_rust 85
  case "$act" in
    setup)
      info "根 workspace 构建环境就绪"
      ;;
    build)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo build --release -p dowze-note-core -p dowze-note-import
      else
        run_in "$dir" cargo build -p dowze-note-core -p dowze-note-import
      fi
      ;;
    check)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo check --release --all-targets -p dowze-note-core -p dowze-note-import
      else
        run_in "$dir" cargo check --all-targets -p dowze-note-core -p dowze-note-import
      fi
      ;;
    test)
      if [ "$prof" = release ]; then
        run_in "$dir" cargo test --release -p dowze-note-core -p dowze-note-import
      else
        run_in "$dir" cargo test -p dowze-note-core -p dowze-note-import
      fi
      ;;
    clean)
      clean_dir "$ROOT/target"
      ;;
    run|package)
      die "crates 不支持动作：${act}（可用 build / check / test / setup / clean）"
      ;;
    *)
      die "crates 不支持动作：${act}（可用 build / check / test / setup / clean）"
      ;;
  esac
}

# ---------------------------------------------------------------- 参数解析与调度

set_action() {
  local a="$1"
  case "$a" in
    prepare|deps) a=setup ;;
  esac
  if [ -n "$ACTION" ] && [ "$ACTION" != "$a" ]; then
    die "只允许一个动作（已有 '$ACTION'，又收到 '$a'）"
  fi
  ACTION="$a"
}

parse_args() {
  local arg
  while [ $# -gt 0 ]; do
    arg="$1"
    case "$arg" in
      -h|--help) usage; exit 0 ;;
      --list) LIST_ONLY=1 ;;
      -r|--release) PROFILE=release ;;
      -d|--debug) PROFILE=debug ;;
      --no-install) INSTALL=0 ;;
      --dry-run) DRY_RUN=1 ;;
      --with-wasm-opt) WITH_WASM_OPT=1 ;;
      --abi)
        if [ $# -lt 2 ]; then die "--abi 需要一个参数（如 x86_64 或 arm64-v8a,x86_64）"; fi
        ABI="$2"
        shift
        ;;
      --abi=*) ABI="${arg#--abi=}" ;;
      --ios-mode)
        if [ $# -lt 2 ]; then die "--ios-mode 需要一个参数（sim | device | ipa）"; fi
        IOS_MODE="$2"
        shift
        ;;
      --ios-mode=*) IOS_MODE="${arg#--ios-mode=}" ;;
      -t|--target)
        if [ $# -lt 2 ]; then die "--target 需要一个参数"; fi
        TARGETS="$TARGETS $(printf '%s' "$2" | tr ',' ' ')"
        shift
        ;;
      --target=*) TARGETS="$TARGETS $(printf '%s' "${arg#--target=}" | tr ',' ' ')" ;;
      -j|--jobs)
        if [ $# -lt 2 ]; then die "--jobs 需要一个数字参数"; fi
        JOBS="$2"
        shift
        ;;
      --jobs=*) JOBS="${arg#--jobs=}" ;;
      --build) set_action build ;;
      --check) set_action check ;;
      --test) set_action test ;;
      --run) set_action run ;;
      --package) set_action package ;;
      --clean) set_action clean ;;
      --setup) set_action setup ;;
      build|check|test|run|package|clean|setup|prepare|deps) set_action "$arg" ;;
      --*)
        die "未知选项：${arg}（运行 ./build.sh --help 查看用法）"
        ;;
      -*)
        die "未知选项：${arg}（运行 ./build.sh --help 查看用法）"
        ;;
      *)
        TARGETS="$TARGETS $(printf '%s' "$arg" | tr ',' ' ')"
        ;;
    esac
    shift
  done
}

expand_all() {
  local list="desktop web engine server crates" sdk
  if [ "$OS" = macos ]; then list="$list ios"; fi
  sdk="$(android_sdk_path)"
  if [ -d "$sdk" ]; then list="$list android"; fi
  printf '%s\n' "$list"
}

normalize_targets() {
  local raw="$1" result="" t expanded t2
  for t in $raw; do
    case "$t" in
      all) expanded="$(expand_all)" ;;
      pwa) expanded=web ;;
      macos) expanded=desktop ;;
      core) expanded=crates ;;
      *) expanded="$t" ;;
    esac
    for t2 in $expanded; do
      case "$t2" in
        desktop|web|android|ios|engine|server|crates) result="$result $t2" ;;
        *) die "未知目标：${t}（运行 ./build.sh --help 查看可用目标）" ;;
      esac
    done
  done
  printf '%s\n' "$result"
}

target_action() {
  if [ -n "$ACTION" ]; then
    printf '%s\n' "$ACTION"
    return 0
  fi
  case "$1" in
    ios) printf 'check\n' ;;
    *) printf 'build\n' ;;
  esac
}

# 输出 release 或 debug；未显式指定时按“目标:动作”取默认配置。
profile_for() {
  local t="$1" a="$2"
  if [ -n "$PROFILE" ]; then
    printf '%s\n' "$PROFILE"
    return 0
  fi
  case "$t:$a" in
    desktop:build|desktop:run|desktop:package) printf 'release\n' ;;
    web:build|web:run|web:package) printf 'release\n' ;;
    ios:package) printf 'release\n' ;;
    android:package) printf 'release\n' ;;
    *) printf 'debug\n' ;;
  esac
}

main() {
  local t act prof targets
  detect_environment
  parse_args "$@"
  if [ "$LIST_ONLY" = 1 ]; then
    print_env
    exit 0
  fi
  case "$ACTION" in
    ''|build|check|test|run|package|clean|setup) ;;
    *) die "未知动作：${ACTION}（可用 build / check / test / run / package / clean / setup）" ;;
  esac
  case "$IOS_MODE" in
    sim|device|ipa) ;;
    *) die "未知 --ios-mode：${IOS_MODE}（可用 sim / device / ipa）" ;;
  esac
  if [ -n "$JOBS" ]; then
    case "$JOBS" in
      *[!0-9]*) die "--jobs 需要正整数，收到：$JOBS" ;;
      ''|0) die "--jobs 需要正整数，收到：$JOBS" ;;
    esac
    export CARGO_BUILD_JOBS="$JOBS"
  fi

  targets="$(normalize_targets "${TARGETS:-desktop}")"
  if [ -z "$targets" ]; then die "没有可用的目标"; fi
  for t in $targets; do
    act="$(target_action "$t")"
    prof="$(profile_for "$t" "$act")"
    log "目标：$t · 动作：$act · 配置：$prof"
    case "$t" in
      desktop) run_desktop "$act" "$prof" ;;
      web) run_web "$act" "$prof" ;;
      android) run_android "$act" "$prof" ;;
      ios) run_ios "$act" "$prof" ;;
      engine) run_engine "$act" "$prof" ;;
      server) run_server "$act" "$prof" ;;
      crates) run_crates "$act" "$prof" ;;
    esac
  done
  log "完成"
}

main "$@"
