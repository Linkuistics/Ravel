#!/usr/bin/env bash
# Exercise the actual Homebrew installer, cleaner, linker and test sandbox.
set -euo pipefail
IFS=$'\n\t'
cd "$(dirname "${BASH_SOURCE[0]}")/.."
root="$PWD"
[[ $# == 1 || $# == 2 ]]
archives="$(cd "${1:?supply an absolute archive directory}" && pwd -P)"
candidate="$(cd "$archives/../.." && pwd -P)"
[[ "$(uname -sm)" == 'Darwin arm64' ]]
[[ "$archives" == "$candidate/target/archives" || "$archives" == "$candidate/target/dist" ]]
# shellcheck source=scripts/release-common.sh
source "$candidate/scripts/release-common.sh"
revision="$(archive_revision "$archives")"
mkdir -p "$HOME/.cache"
work="$(mktemp -d "$HOME/.cache/ravel-brew.XXXXXX")"
trap 'chmod -R u+w "$work"; rm -rf "$work"' EXIT
prefix="$work/prefix"
tap="$prefix/Library/Taps/linkuistics/homebrew-taps/Formula"
mkdir -p "$prefix/bin" "$prefix/Cellar" "$tap" "$work"/{home,tmp,cache/downloads}
render_archive_formula "$archives" 2.1.0 "$root/scripts/templates/ravel.rb.tmpl" "$tap/ravel.rb" unversioned "$revision"
render_disabled_grove "$revision" "$tap/grove.rb"
for entry in ravel.rb grove.rb; do cmp "$tap/$entry" "$archives/$entry"; done

repository="$(brew --repository)"
if [[ $# == 2 ]]; then
  old_formula="${OLD_RAVEL_FORMULA:-$(brew --cellar)/ravel/2.0.0/.brew/ravel.rb}"
  downloads="${OLD_DOWNLOADS:-$(brew --cache)/downloads}"
  [[ "$old_formula" == /* && "$downloads" == /* ]]
fi
cp "$repository/bin/brew" "$prefix/bin/"
cp -R "$repository/Library/Homebrew" "$prefix/Library/"
git init -q "$prefix"
private_env() {
  env -i HOME="$work/home" PATH="$prefix/bin:/usr/bin:/bin:/usr/sbin:/sbin" \
    HOMEBREW_TEMP="$work/tmp" HOMEBREW_CACHE="$work/cache" HOMEBREW_NO_AUTO_UPDATE=1 \
    HOMEBREW_NO_ANALYTICS=1 HOMEBREW_NO_INSTALL_FROM_API=1 HOMEBREW_NO_INSTALL_CLEANUP=1 \
    "$@"
}
private_brew() { private_env "$prefix/bin/brew" "$@"; }
cd "$work"
[[ "$(private_brew --prefix)" == "$prefix" && "$(private_brew --cellar)" == "$prefix/Cellar" ]]
# Only this disposable HOME trusts the test tap.
# https://github.com/Homebrew/brew/blob/7.0.21/docs/Tap-Trust.md
private_brew trust linkuistics/taps
if private_brew install linkuistics/taps/grove >grove.log 2>&1; then
  echo 'unexpected standalone Grove installation' >&2
  exit 1
fi
cat grove.log
grep -Fq 'https://github.com/Linkuistics/Ravel/releases/tag/v2.1.0' grove.log
grep -Fq 'linkuistics/taps/ravel' grove.log
archive=ravel-v2.1.0-aarch64-apple-darwin.tar.xz
cache="$(private_brew --cache --build-from-source linkuistics/taps/ravel)"
[[ "$cache" == "$work/cache/downloads/"*--"$archive" ]]
cp "$archives/$archive" "$cache"
mkdir extracted
extract_exactly "$archives/$archive" "$work/extracted"
if [[ $# == 2 ]]; then
  echo "Rehearsing $2 in $prefix"
  # Keep dependency checks local. This tap needs no core formulae.
  mkdir -p "$prefix/Library/Taps/homebrew/homebrew-core/Formula"
  private_env "$(command -v python3)" -I -u "$root/scripts/release-upgrade.py" \
    "$2" "$archives" "$old_formula" "$downloads" "$revision" \
    "$(command -v claude)" "$(command -v codex)"
else
  private_brew install --build-from-source linkuistics/taps/ravel
fi
private_brew test linkuistics/taps/ravel
keg="$prefix/Cellar/ravel/2.1.0"
bash "$root/scripts/installed-record.sh" "$keg" "$prefix/share/ravel/skills"
python3 -I "$candidate/scripts/release-payload.py" verify "$revision" "$keg"
for command in ravel grove grove-llm; do
  [[ "$prefix/bin/$command" -ef "$keg/bin/$command" ]]
  cmp "$keg/bin/$command" "extracted/${archive%.tar.xz}/bin/$command"
  "$prefix/bin/$command" --version
done
if [[ $# == 1 ]]; then
  python3 -I "$root/../skills/scripts/check-release-payload.py" --installed "$keg" "$prefix"
fi
