#!/usr/bin/env bash
# Tagged-mode admission runs in a disposable source fixture; builds are refused
# at cargo's expensive boundary, never reaching runtime fetch or publication.
set -euo pipefail
IFS=$'\n\t'
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
scratch="$(mktemp -d)"
trap 'rm -rf "$scratch"' EXIT
export GIT_AUTHOR_NAME='Release Test' GIT_COMMITTER_NAME='Release Test'
export GIT_AUTHOR_EMAIL='release@example.invalid' GIT_COMMITTER_EMAIL='release@example.invalid'
mkdir -p "$scratch/repo/launcher/scripts" "$scratch/repo/launcher/target/dist" "$scratch/bin"
cp "$root/scripts/release-build.sh" "$root/scripts/release-common.sh" "$root/scripts/release-channel.sh" "$scratch/repo/launcher/scripts/"
printf '/target/\n' >"$scratch/repo/launcher/.gitignore"
printf '#!/bin/sh\nexit 0\n' >"$scratch/repo/launcher/scripts/release-doctor.sh"
chmod +x "$scratch/repo/launcher/scripts/release-doctor.sh"
printf 'preserve dist\n' >"$scratch/repo/launcher/target/dist/old"
mkdir -p "$scratch/repo/looper" "$scratch/repo/launcher/target/tools/cargo-about/bin"
for component in "$scratch/repo/"{launcher,looper}; do
  mkdir -p "$component/.cargo" "$component/crates"
  touch "$component/"{.cargo/config.toml,crates/fixture,LICENSE,Cargo.toml,Cargo.lock}
done
touch "$scratch/repo/launcher/about.toml" "$scratch/repo/launcher/scripts/notices.sh"
# shellcheck disable=SC2016 # the fixture reads its own --manifest-path
printf '#!/bin/sh\necho "- $(basename "$(dirname "$3")") fixture"\n' >"$scratch/repo/launcher/target/tools/cargo-about/bin/cargo-about"
chmod +x "$scratch/repo/launcher/target/tools/cargo-about/bin/cargo-about"
git init -q "$scratch/repo"
git -C "$scratch/repo" add .
git -C "$scratch/repo/launcher" commit -qm fixture
export CARGO_HOME="$scratch/no-rustup"
cat >"$scratch/bin/cargo" <<'SH'
#!/bin/sh
case "$1" in
  pkgid) echo "path+file:///fixture#ravel@${RELEASE_TEST_VERSION:-0.1.0}" ;;
  fetch) exit 0 ;;
  build) echo 'build-boundary' >&2; exit 73 ;;
  *) exit 87 ;;
esac
SH
cat >"$scratch/bin/task" <<'SH'
#!/bin/sh
exit 0
SH
cat >"$scratch/bin/mise" <<'SH'
#!/bin/sh
[ "$1" = exec ] && [ "$2" = -C ] && [ "$4" = -- ] || exit 88
shift 4
exec "$@"
SH
chmod +x "$scratch/bin/"*
export PATH="$scratch/bin:$PATH"
fail() {
  echo "FAIL: $*" >&2
  exit 1
}
for mode in untagged dirty wrong-version; do
  if [[ "$mode" == dirty ]]; then
    git -C "$scratch/repo/launcher" tag v0.1.0
    touch "$scratch/repo/launcher/unrelated"
  fi
  if [[ "$mode" == wrong-version ]]; then rm "$scratch/repo/launcher/unrelated"; fi
  if (cd "$scratch/repo/launcher" && RELEASE_TEST_VERSION=0.0.0 bash scripts/release-build.sh --channel unversioned) >"$scratch/output" 2>&1; then fail "build admitted $mode"; fi
  case "$mode" in
    untagged) grep -Fq 'not tagged' "$scratch/output" ;;
    dirty) grep -Fq 'dirty' "$scratch/output" ;;
    wrong-version) grep -Fq 'version differ' "$scratch/output" ;;
  esac
  [[ "$(cat "$scratch/repo/launcher/target/dist/old")" == 'preserve dist' ]]
done
# The release build names its channel. Omission and an unknown value refuse
# before target/dist is cleared, and no channel has a default.
for args in '' '--channel' '--channel stable' '--channel unversioned extra'; do
  IFS=' ' read -ra words <<<"$args"
  if (cd "$scratch/repo/launcher" && bash scripts/release-build.sh ${words[@]+"${words[@]}"}) >"$scratch/output" 2>&1; then fail "build admitted arguments '$args'"; fi
  grep -Eq 'usage: release-build.sh --channel CHANNEL|unknown release channel' "$scratch/output" || fail "build refused '$args' without naming the channel"
  [[ "$(cat "$scratch/repo/launcher/target/dist/old")" == 'preserve dist' ]]
done
# A channel that cannot carry the tag's major refuses before the build.
if (cd "$scratch/repo/launcher" && bash scripts/release-build.sh --channel versioned-2) >"$scratch/output" 2>&1; then fail 'build admitted versioned-2 for v0.1.0'; fi
grep -Fq 'publishes only major 2, not 0.1.0' "$scratch/output"
! grep -Fq 'build-boundary' "$scratch/output" || fail 'the channel refusal came after the build'
[[ "$(cat "$scratch/repo/launcher/target/dist/old")" == 'preserve dist' ]]
if (cd "$scratch/repo/launcher" && bash scripts/release-build.sh --channel unversioned) >"$scratch/output" 2>&1; then fail 'build swallowed cargo failure'; fi
grep -Fq 'building ravel v0.1.0' "$scratch/output"
grep -Fq 'build-boundary' "$scratch/output"
[[ ! -e "$scratch/repo/launcher/target/dist/old" ]]
[[ -z "$(find "$scratch/repo/launcher/target/dist" -name '*.tar.xz' -print)" ]]
echo 'release build admission tests: all passed'
