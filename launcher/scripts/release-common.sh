#!/usr/bin/env bash
#
# Shared release-pipeline definitions. SOURCED, never executed:
#
#   source "$(dirname "${BASH_SOURCE[0]}")/release-common.sh"
#
# Holds the two things release-doctor.sh and release-build.sh must agree on —
# the target list, and which Rust toolchain the build gets. They used to agree
# by comment ("must stay in sync"), and on the toolchain they did not agree at
# all, which is how a green doctor shipped a dying build twice.

if [[ -n "${RAVEL_RELEASE_COMMON_SOURCED:-}" ]]; then
  return 0
fi
RAVEL_RELEASE_COMMON_SOURCED=1

# channel_select and the channel rules, which the formula rendering needs.
# shellcheck source=scripts/release-channel.sh
source "$(dirname "${BASH_SOURCE[0]}")/release-channel.sh"

# The single source of truth for what a release builds. The native host target
# is listed explicitly even though rustup usually auto-installs it — an explicit
# check survives a partial rustup setup.
# shellcheck disable=SC2034  # consumed by the scripts that source this file
TARGETS=(
  aarch64-apple-darwin
  aarch64-unknown-linux-gnu
  x86_64-unknown-linux-gnu
)

# The checkout that holds this file.
RAVEL_RELEASE_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"

# The name of each file in ROOT's examples directory (by default this
# checkout's), in byte order. Every file there ships in share/ravel/examples,
# so no release script names a configuration language
# (docs/specs/configuration-evaluation.md, "Installed layout and delivery").
# A directory with no file fails, because that is a broken checkout.
example_names() {
  local dir="${1:-$RAVEL_RELEASE_ROOT}/crates/ravel/examples" file names=()
  for file in "$dir"/*; do
    [[ -f "$file" ]] && names+=("${file##*/}")
  done
  ((${#names[@]} > 0)) || {
    echo "release-common: $dir holds no example" >&2
    return 1
  }
  printf '%s\n' "${names[@]}" | LC_ALL=C sort
}

# Pre-product layout, retained for promotion of the original launcher. The
# configuration languages are embedded in bin/ravel; all other payload files
# are data. The examples are the files of the examples directory.
archive_manifest() {
  local names name
  names="$(example_names)" || return 1
  {
    printf '%s\n' LICENSE README.md bin/ravel share/ravel/notices/THIRD-PARTY-NOTICES.md
    while IFS= read -r name; do
      echo "share/ravel/examples/$name"
    done <<<"$names"
  } | LC_ALL=C sort
}

archive_executables() {
  echo bin/ravel
}

# Shared by task install and release-build. The caller builds the executable
# and generates notices first; failure cannot silently reuse missing inputs.
stage_installation() {
  local root="$1" binary="$2" prefix="$3" names example
  names="$(example_names "$root")" || return 1
  mkdir -p "$prefix/bin" "$prefix/share/ravel/examples" "$prefix/share/ravel/notices" || return 1
  install -m 0755 "$binary" "$prefix/bin/ravel" || return 1
  while IFS= read -r example; do
    install -m 0644 "$root/crates/ravel/examples/$example" "$prefix/share/ravel/examples/$example" || return 1
  done <<<"$names"
  install -m 0644 "$root/target/notices/THIRD-PARTY-NOTICES.md" \
    "$prefix/share/ravel/notices/THIRD-PARTY-NOTICES.md"
}

# The manifest's files and every directory holding them, directories with a
# trailing slash.
archive_layout() {
  local entry dir
  archive_manifest | while IFS= read -r entry; do
    echo "$entry"
    dir="$entry"
    while [[ "$dir" == */* ]]; do
      dir="${dir%/*}"
      echo "$dir/"
    done
  done | LC_ALL=C sort -u
}

# Pack DIR's one entry TOP into the .tar.xz ARCHIVE, carrying file contents and
# modes only. macOS's bsdtar otherwise adds an AppleDouble `._<name>` member for
# every file with an extended attribute (`com.apple.provenance` marks most of
# them) and pax headers for the attributes themselves. It hides both again when
# it reads, but GNU tar and Homebrew on Linux extract the `._` files beside the
# real ones.
pack_archive() {
  local dir="$1" top="$2" archive="$3"
  COPYFILE_DISABLE=1 tar -C "$dir" --no-xattrs -cJf "$archive" "$top"
}

# Extract ARCHIVE into DIR exactly as stored. bsdtar's tar reader folds
# AppleDouble `._` members into the file they describe unless told not to,
# which would hide the very members `pack_archive` exists to keep out.
extract_exactly() {
  local archive="$1" dir="$2" exact=()
  if tar --version 2>/dev/null | grep -q bsdtar; then
    exact=(--options '!mac-ext')
  fi
  tar -xJf "$archive" -C "$dir" ${exact[@]+"${exact[@]}"}
}

# Extract ARCHIVE and check it holds exactly TOP/, and within it exactly the
# manifest's files and their directories, each file regular and the
# executables executable. Prints what is missing, unexpected or wrong and
# returns nonzero; prints nothing on success.
assert_archive() {
  local archive="$1" top="$2" scratch status=0 entry
  scratch="$(mktemp -d)"
  if ! extract_exactly "$archive" "$scratch"; then
    echo "$archive: cannot be extracted"
    rm -rf "$scratch"
    return 1
  fi
  if [[ "$(ls -A "$scratch")" != "$top" ]]; then
    echo "$archive: top level is not exactly $top/:"
    ls -A "$scratch"
    status=1
  fi
  local expected actual
  expected="$(archive_layout)"
  actual="$(
    cd "$scratch/$top" 2>/dev/null || exit 0
    {
      find . -mindepth 1 -type d | sed 's|$|/|'
      find . -mindepth 1 ! -type d
    } | sed 's|^\./||' | LC_ALL=C sort
  )"
  while IFS= read -r entry; do
    if [[ -n "$entry" ]]; then
      echo "$archive: missing $top/$entry"
      status=1
    fi
  done < <(LC_ALL=C comm -23 <(echo "$expected") <(echo "$actual"))
  while IFS= read -r entry; do
    if [[ -n "$entry" ]]; then
      echo "$archive: unexpected $top/$entry"
      status=1
    fi
  done < <(LC_ALL=C comm -13 <(echo "$expected") <(echo "$actual"))
  while IFS= read -r entry; do
    local path="$scratch/$top/$entry"
    if [[ -L "$path" ]] || { [[ -e "$path" ]] && [[ ! -f "$path" ]]; }; then
      echo "$archive: $top/$entry is not a regular file"
      status=1
    fi
  done < <(archive_manifest)
  while IFS= read -r entry; do
    if [[ -f "$scratch/$top/$entry" && ! -x "$scratch/$top/$entry" ]]; then
      echo "$archive: $top/$entry is not executable"
      status=1
    fi
  done < <(archive_executables)
  while IFS= read -r entry; do
    if [[ "$entry" != bin/ravel && -f "$scratch/$top/$entry" && -x "$scratch/$top/$entry" ]]; then
      echo "$archive: $top/$entry is unexpectedly executable"
      status=1
    fi
  done < <(archive_manifest)
  rm -rf "$scratch"
  return "$status"
}

# Put rustup's shim directory at the FRONT of PATH, so the release build gets a
# coherent rustup toolchain rather than whatever `cargo` happens to resolve to.
#
# WHY THIS SETS RATHER THAN DIAGNOSES. The two Linux targets are rustup-managed;
# Homebrew's `rust` formula ships its own cargo *and* rustc that know nothing
# about them, and on a machine with both installed Homebrew's wins on PATH. The
# result is `error[E0463]: can't find crate for 'std'` several minutes into a
# release build. That has now cost two releases (ship-release-k25,
# observe-mid-turn-live-k31) *despite being known both times* — a remedy the
# operator must remember every time is not a remedy, so the script does it.
# The pin is announced, not silent: the doctor prints the cargo and rustc it
# settled on, and the target check below verifies the outcome rather than
# assuming it.
#
# WHY PATH AND NOT SOMETHING NARROWER. Two narrower remedies were measured and
# rejected:
#   - Resolving `CARGO="$(rustup which cargo)"` and invoking it by absolute path
#     does NOT work. cargo finds `rustc` via $RUSTC or PATH, so rustup's cargo
#     drives Homebrew's rustc and fails identically.
#   - `rustup run <toolchain> cargo …` does NOT work either. It sets only
#     $RUSTUP_TOOLCHAIN and leaves PATH untouched, so on a machine whose PATH
#     lacks the shim directory it resolves Homebrew's binaries and changes
#     nothing.
# Setting $RUSTC alone does work, but leaves a mixed toolchain (one vendor's
# cargo, another's rustc). Prepending the shim directory gives cargo, rustc and
# the cargo-* subcommands from one rustup toolchain, and honours a
# rust-toolchain.toml if this repo ever grows one.
#
# No-op when rustup is not installed; check_rust_toolchain reports the fallout.
pin_rust_toolchain() {
  local shim_dir="${CARGO_HOME:-$HOME/.cargo}/bin"
  [[ -x "$shim_dir/cargo" && -x "$shim_dir/rustc" ]] || return 0
  if [[ "$(command -v cargo || true)" != "$shim_dir/cargo" ]]; then
    PATH="$shim_dir:$PATH"
    export PATH
    hash -r 2>/dev/null || true
  fi
}

# The directory pin_rust_toolchain prefers — also what the doctor reports
# against, so "is this rustup's?" is asked in exactly one place.
rustup_shim_dir() {
  printf '%s\n' "${CARGO_HOME:-$HOME/.cargo}/bin"
}

# The rustc the build will actually compile with. cargo consults $RUSTC first
# and PATH second, so this mirrors cargo's own resolution — asking `rustup`
# instead is what made the doctor green while the build died.
resolved_rustc() {
  if [[ -n "${RUSTC:-}" ]]; then
    printf '%s\n' "$RUSTC"
  else
    command -v rustc || true
  fi
}

# True when $1 (a rustc) has a std for target $2.
#
# `--print target-libdir` is pure path arithmetic off the sysroot: it prints a
# path for any *recognised* target whether or not it is installed. So the probe
# is the directory's existence, not the command's exit status — and that test
# reproduces the E0463 boundary exactly (Homebrew's rustc: dir missing for both
# Linux targets; rustup's: present).
target_std_installed() {
  local rustc="$1" target="$2" libdir
  libdir="$("$rustc" --print target-libdir --target "$target" 2>/dev/null)" || return 1
  [[ -n "$libdir" && -d "$libdir" ]]
}

# A tagged build runs at Git HEAD in a clean working copy. Local archives
# include pending jj edits, so a changed working copy requires a new build.
archive_revision() {
  if [[ "$(cd "$1" && pwd -P)" == "$(cd "$RAVEL_RELEASE_ROOT" && pwd -P)/target/dist" ]]; then
    git -C "$RAVEL_RELEASE_ROOT" rev-parse HEAD
  else
    (cd "$RAVEL_RELEASE_ROOT" && jj log --no-pager --no-graph -r @ -T commit_id)
  fi
}

# Keep the last standalone version and checksums for installed readers. Drop
# the old dependency, installer and caveats. Date retries from the same commit.
render_disabled_grove() {
  local revision="$1" output="$2" date
  date="$(promotion_deprecation_date "$RAVEL_RELEASE_ROOT" "$revision")" || return 1
  [[ "$date" =~ ^[0-9]{4}-[0-9]{2}-[0-9]{2}$ ]] || return 1
  git -C "$RAVEL_RELEASE_ROOT" show "$revision:looper/testing/grove-22.15.0/grove.rb" |
    sed '/^  depends_on /,$d' >"$output" || return 1
  # https://github.com/Homebrew/brew/blob/7.0.21/docs/Deprecating-Disabling-and-Removing.md
  cat >>"$output" <<EOF
  disable! date: "$date",
           because: "now ships in Ravel. Follow the migration instructions at https://github.com/Linkuistics/Ravel/releases/tag/v2.1.0",
           replacement_formula: "linkuistics/taps/ravel"

  def install
    odie "Grove now ships in Ravel. See https://github.com/Linkuistics/Ravel/releases/tag/v2.1.0"
  end
end
EOF
}

# Render exactly the current three archives as the formula of CHANNEL. Callers
# supply a temporary output and expose it only after validation; publication
# compares this to its formula. The channel has no default. Rendering maps the
# channel only; channel_admits decides whether the channel may publish.
render_archive_formula() {
  local dir="$1" version="$2" template="$3" output="$4" channel="${5:-}" target archive sha placeholder reason
  reason="$(channel_select "$channel")" || {
    echo "$reason" >&2
    return 1
  }
  channel_select "$channel"
  cp "$template" "$output" || return 1
  sed -i.bak "s|@VERSION@|$version|g; s|@CLASS@|$CHANNEL_CLASS|g" "$output" || return 1
  if [[ -n "$CHANNEL_KEG_ONLY" ]]; then
    sed -i.bak "s|^@KEG_ONLY@\$|$CHANNEL_KEG_ONLY|" "$output" || return 1
  else
    sed -i.bak '/^@KEG_ONLY@$/d' "$output" || return 1
  fi
  for target in "${TARGETS[@]}"; do
    archive="$dir/ravel-v$version-$target.tar.xz"
    [[ -f "$archive" ]] || {
      echo "missing $archive" >&2
      return 1
    }
    if [[ "${6:?supply the build revision or legacy for pre-product promotion}" == legacy ]]; then
      assert_archive "$archive" "ravel-v$version-$target" || return 1
    else
      assert_product_archive "$archive" "$6" || return 1
    fi
    sha="$(shasum -a 256 "$archive" | cut -d' ' -f1)" || return 1
    placeholder="$(printf '%s' "$target" | tr '[:lower:]-' '[:upper:]_')"
    sed -i.bak "s|@SHA_${placeholder}@|$sha|g" "$output" || return 1
  done
  if grep -n '@[A-Z_0-9]*@' "$output" >&2; then
    echo 'unresolved formula template placeholders' >&2
    return 1
  fi
  rm -f "$output.bak"
}

# GitHub's successful view is also true for drafts and partially uploaded assets.
published_release_complete() {
  local version="$1" publication expected
  expected="$(printf 'ravel-v%s-%s.tar.xz\n' "$version" aarch64-apple-darwin "$version" aarch64-unknown-linux-gnu "$version" x86_64-unknown-linux-gnu | jq -Rsc 'split("\n")[:-1] | sort')" || return 1
  publication="$(gh release view "v$version" --repo Linkuistics/Ravel --json isDraft,assets)" || return 1
  jq -e --argjson expected "$expected" '.isDraft == false and ([.assets[].name] | sort) == $expected and all(.assets[]; .size > 0)' <<<"$publication" >/dev/null
}

# Keep the verified set together locally. These hashes cover the programs and
# generated notices too. A retry must use the original set or rebuild it all.
record_archives() {
  local dir="$1" revision="$2" archive digest
  shift 2
  {
    printf '%s\n' "$revision"
    for archive in "$@"; do
      digest="$(shasum -a 256 <"$archive")" || return 1
      printf '%s %s\n' "${digest%% *}" "${archive##*/}"
    done
  } >"$dir/archive-checksums.partial" || return 1
  mv "$dir/archive-checksums.partial" "$dir/archive-checksums"
}

assert_product_archive() {
  local archive="$1" revision="$2" record="${1%/*}/archive-checksums" digest
  digest="$(shasum -a 256 <"$archive")" || return 1
  if [[ -L "$archive" || ! -f "$record" || -L "$record" || -z "$revision" ]] ||
    ! awk -v rev="$revision" -v name="${archive##*/}" -v sha="${digest%% *}" '
      NR == 1 { valid = ($0 == rev); next }
      $2 == name { count++; matches = ($1 == sha) }
      END { exit !(valid && count == 1 && matches) }
    ' "$record"; then
    echo "archive or source revision mismatch for $archive. Rebuild the set from $revision." >&2
    return 1
  fi
}
