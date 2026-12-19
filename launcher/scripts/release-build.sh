#!/usr/bin/env bash
#
# Build exact independent archives from a clean release tag or working copy.
# Usage: scripts/release-build.sh --channel CHANNEL | --unreleased [TARGET...]
# The release path renders and keeps only CHANNEL's formula
# (scripts/release-channel.sh); the unreleased path renders no formula.
# A target override still clears target/archives, so stale archives cannot pass.
# The working-copy workspace version determines the archive/executable version.
# Product inputs are read from one commit. Cargo outputs live only in its export.

set -euo pipefail
IFS=$'\n\t'

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
readonly ARCHIVES_DIR="$REPO_ROOT/target/archives"

# TARGETS, pin_rust_toolchain and archive checksums — shared
# with the release tests, so the tests check this build's layout.
# shellcheck source=scripts/release-common.sh
source "$REPO_ROOT/scripts/release-common.sh"

# Glibc floor for Linux targets — wide compatibility, RHEL 7-era.
readonly LINUX_GLIBC=2.17

die() {
  echo "release-build: $*" >&2
  exit 1
}

# The version every shipped crate inherits, read without a tag. `cargo pkgid`
# prints `<source>#<version>`, or `<source>#<name>@<version>` when the name
# differs from the directory.
workspace_version() {
  local id
  id="$(cargo pkgid --quiet -p ravel)" || die "cannot read ravel's package version"
  echo "${id##*[#@]}"
}

# Run each tool with its workspace's pins, in the private source export.
# In particular, neither a cached release binary nor an untracked source file
# can supply a missing output. The Looper has a different Rust toolchain.
in_workspace() {
  local component="$1"
  shift
  if [[ "$component" == launcher ]]; then
    (cd "$build/launcher" && CARGO_TARGET_DIR="$build/launcher/target" "$@")
  else
    # shellcheck disable=SC2016 # the nested shell changes to the exported workspace
    mise exec -C "$REPO_ROOT/../looper" -- bash -c '
      cd "$1" || exit 1
      shift
      export CARGO_TARGET_DIR="$PWD/target"
      exec "$@"
    ' bash "$build/looper" "$@"
  fi
}

generate_notices() {
  local command target args=()
  task --dir "$REPO_ROOT" notices:setup
  mkdir -p "$build/launcher/target/tools" "$build/looper/target/notices"
  ln -s "$REPO_ROOT/target/tools/cargo-about" "$build/launcher/target/tools/cargo-about"
  in_workspace launcher bash scripts/notices.sh generate
  in_workspace looper cargo fetch --locked
  for target in "${TARGETS[@]}"; do args+=(--target "$target"); done
  # Scan each shipped root. --workspace would include the book authoring tool.
  # https://github.com/EmbarkStudios/cargo-about/blob/0.8.4/docs/src/cli/generate/README.md
  for command in grove grove-llm; do
    in_workspace looper "$REPO_ROOT/target/tools/cargo-about/bin/cargo-about" generate \
      --manifest-path "crates/$command/Cargo.toml" --frozen --fail "${args[@]}" \
      --config ../launcher/about.toml ../launcher/scripts/templates/notices.md.hbs \
      >"$build/looper/target/notices/$command.md"
    grep -Fq -- "- $command " "$build/looper/target/notices/$command.md" ||
      die "missing notices for $command"
  done
}

build_target() {
  local target="$1" args
  case "$target" in
    *-apple-darwin) args=(build --target "$target") ;;
    *-unknown-linux-gnu) args=(zigbuild --target "$target.$LINUX_GLIBC") ;;
    *) die "unknown target: $target" ;;
  esac
  in_workspace launcher cargo "${args[@]}" --release --locked -p ravel
  in_workspace looper cargo "${args[@]}" --release --locked -p grove -p grove-llm
}

main() {
  ((BASH_VERSINFO[0] >= 4)) || die "bash 4 or later is required; found $BASH_VERSION"
  cd "$REPO_ROOT"
  # Pin the launcher. in_workspace selects the Looper toolchain separately.
  pin_rust_toolchain
  echo "release-build: cargo $(command -v cargo || echo '(not found)')"
  local revision build archives=() archive
  local release=1 out_dir="$REPO_ROOT/target/dist" version targets=() target known tag channel='' reason
  if [[ "${1:-}" == --unreleased ]]; then
    release=0
    out_dir="$ARCHIVES_DIR"
    shift
    targets=("$@")
    ((${#targets[@]} > 0)) || targets=("${TARGETS[@]}")
    for target in "${targets[@]}"; do
      for known in "${TARGETS[@]}"; do [[ "$target" == "$known" ]] && continue 2; done
      die "unknown target '$target'"
    done
    revision="$(jj log --no-pager --no-graph -r @ -T commit_id)"
    version="$(workspace_version)"
    echo "release-build: unreleased archives of the working copy at v$version"
  else
    [[ $# == 2 && "$1" == --channel ]] || die 'usage: release-build.sh --channel CHANNEL | --unreleased [TARGET...]'
    reason="$(channel_select "$2")" || die "$reason"
    channel="$2"
    [[ -z "$(git status --porcelain)" ]] || die 'working tree is dirty; return to the exact release revision'
    tag="$(git describe --tags --exact-match HEAD)" || die 'HEAD is not tagged; resume the cut before building'
    revision="$(git rev-parse HEAD)"
    version="${tag#v}"
    [[ "$tag" == "v$version" && "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$version" != 0.0.0 ]] || die "not a release tag: $tag"
    [[ "$(workspace_version)" == "$version" ]] || die 'tag and workspace version differ'
    channel_select "$channel"
    [[ -z "$CHANNEL_MAJOR" || "$(version_major "$version")" == "$CHANNEL_MAJOR" ]] ||
      die "CHANNEL=$channel publishes only major $CHANNEL_MAJOR, not $version"
    "$REPO_ROOT/scripts/release-doctor.sh"
    targets=("${TARGETS[@]}")
    echo "release-build: building ravel v$version"
  fi
  rm -rf "$out_dir"

  build="$out_dir/build"
  mkdir -p "$build"
  echo "release-build: product revision $revision"
  git -C "$REPO_ROOT/.." --no-replace-objects archive "$revision" -- \
    launcher/{Cargo.toml,Cargo.lock,.cargo,crates,LICENSE,about.toml,scripts} \
    looper/{Cargo.toml,Cargo.lock,.cargo,crates,LICENSE} | tar -xf - -C "$build"
  generate_notices
  for target in "${targets[@]}"; do
    echo "release-build: target $target"
    build_target "$target"
    archive="$build/ravel-v$version-$target.tar.xz"
    python3 -I scripts/release-payload.py pack "$revision" "$build" --target "$target" --archive "$archive"
    archives+=("$archive")
  done
  [[ "$(archive_revision "$out_dir")" == "$revision" ]] || die 'source revision changed during build'
  record_archives "$build" "$revision" "${archives[@]}"
  mv "${archives[@]}" "$build/archive-checksums" "$out_dir/"
  rm -rf "$build"

  if ((release)); then
    bash "$REPO_ROOT/scripts/release-formula.sh" "$out_dir" "$channel"
  fi

  echo
  echo "release-build: artifacts in $out_dir"
  ls -la "$out_dir"

}

main "$@"
