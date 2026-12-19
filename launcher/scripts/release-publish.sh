#!/usr/bin/env bash
#
# Publish the artifacts produced by release-build.sh:
#   1. Create a GitHub Release on Linkuistics/Ravel for v<ver> and
#      upload all tarballs from target/dist/.
#   2. Add the staged book to the Pages branch (release-book.sh publish).
#   3. Copy the channel's formula into $RAVEL_TAP_DIR/Formula/, commit, push.
#
# The book comes before the tap because the tap is what lets a reader install
# the release, and the reader then looks for that release's book.
#
# Usage: release-publish.sh --check-tap
#        release-publish.sh --channel CHANNEL [--book-only | --tap-only]
# The channel selects the Ravel formula. The unversioned 2.1.0 cut also
# disables Grove in that commit. Every mode but
# --check-tap names it, so no resume has a default channel.
#
# Prerequisite: ./scripts/release-build.sh and `release-book.sh build` have
# just run successfully, and the smoke tests have passed.
# Resume modes: --book-only (after step 1), --tap-only (after step 2).
# Env: RAVEL_TAP_DIR (default ~/Development/homebrew-taps).
#
set -euo pipefail
IFS=$'\n\t'

REPO_ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
readonly REPO_ROOT
readonly DIST_DIR="$REPO_ROOT/target/dist"
# shellcheck source=scripts/release-common.sh
source "$REPO_ROOT/scripts/release-common.sh"
readonly TAP_DIR="${RAVEL_TAP_DIR:-$HOME/Development/homebrew-taps}"
handover=no

die() {
  echo "release-publish: $*" >&2
  exit 1
}

check_tap() {
  [[ -d "$TAP_DIR/.git" ]] || die "tap clone not found at $TAP_DIR (set RAVEL_TAP_DIR)"
  local tap_status
  tap_status="$(git -C "$TAP_DIR" status --porcelain)"
  [[ -z "$tap_status" ]] ||
    die "tap working tree is dirty; preserve its changes before publishing"
  if [[ -d "$TAP_DIR/.jj" ]]; then
    command -v jj >/dev/null || die "jj tap requires jj on PATH"
    jj -R "$TAP_DIR" git fetch --remote origin
    [[ -n "$(jj -R "$TAP_DIR" log --no-graph -r 'main & main@origin' -T commit_id)" ]] ||
      die "tap main differs from origin; integrate or push its work before publishing"
  else
    git -C "$TAP_DIR" symbolic-ref --quiet HEAD >/dev/null ||
      die "tap is on detached HEAD; switch to the branch intended for publication"
    local upstream tap_head upstream_head
    upstream="$(git -C "$TAP_DIR" rev-parse --abbrev-ref --symbolic-full-name '@{upstream}')" ||
      die "tap branch has no upstream; configure the intended publishing branch"
    git -C "$TAP_DIR" fetch
    tap_head="$(git -C "$TAP_DIR" rev-parse HEAD)"
    upstream_head="$(git -C "$TAP_DIR" rev-parse "$upstream")"
    [[ "$tap_head" == "$upstream_head" ]] ||
      die "tap branch differs from $upstream; integrate or push its work before publishing"
  fi
}

preflight() {
  command -v gh >/dev/null || die "gh CLI not on PATH"
  gh auth status >/dev/null 2>&1 || die "gh not authenticated; run 'gh auth login'"
  [[ -d "$DIST_DIR" ]] || die "no $DIST_DIR; run scripts/release-build.sh first"
  [[ -f "$DIST_DIR/$CHANNEL_FILE" ]] || die "no rendered formula at $DIST_DIR/$CHANNEL_FILE for CHANNEL=$CHANNEL_ID"
  compgen -G "$DIST_DIR/*.tar.xz" >/dev/null || die "no tarballs in $DIST_DIR"
  check_tap
}

# The selected channel may publish VERSION while the tap is as check_tap
# fetched it. Runs before the GitHub Release and before any tap write.
check_channel_admitted() {
  local version="$1" reason
  reason="$(channel_admits "$CHANNEL_ID" "$version" "$(tap_unversioned_version "$TAP_DIR")")" || die "$reason"
  if [[ "$version" == 2.1.0 ]]; then
    check_handover
  fi
}

check_handover() {
  local tip scratch
  [[ "$CHANNEL_ID" == unversioned ]] || die 'Ravel 2.1.0 requires CHANNEL=unversioned'
  tip="$(tap_remote_commit "$TAP_DIR")"
  scratch="$(mktemp -d)"
  if ! render_disabled_grove "$(git -C "$REPO_ROOT" rev-parse HEAD)" "$scratch/grove.rb" ||
    ! cmp -s "$scratch/grove.rb" "$DIST_DIR/grove.rb"; then
    rm -rf "$scratch"
    die 'missing or changed grove.rb. Render the formulae again from the tagged archives'
  fi
  rm -rf "$scratch"
  [[ "$(tap_formula_text "$TAP_DIR" ravel@2.rb | formula_version)" == 2.0.0 ]] ||
    die 'expected ravel@2 at 2.0.0. Reconcile the tap before publication'
  if cmp -s <(git -C "$TAP_DIR" show "$tip:Formula/ravel.rb") "$DIST_DIR/ravel.rb" &&
    cmp -s <(git -C "$TAP_DIR" show "$tip:Formula/grove.rb") "$DIST_DIR/grove.rb"; then
    handover=complete
    return
  fi
  if [[ "$(tap_unversioned_version "$TAP_DIR")" != 2.0.0 ]] ||
    ! cmp -s <(git -C "$TAP_DIR" show "$tip:Formula/grove.rb") "$REPO_ROOT/../looper/testing/grove-22.15.0/grove.rb"; then
    die 'expected Ravel 2.0.0 and the final Grove 22.15.0 formula. Reconcile the tap before publication'
  fi
  handover=pending
}

read_version() {
  git -C "$REPO_ROOT" describe --tags --exact-match HEAD | sed 's/^v//'
}

verify_tag_matches_artifacts() {
  local version="$1"
  [[ "$version" =~ ^[0-9]+\.[0-9]+\.[0-9]+$ && "$version" != 0.0.0 ]] || die "not a release version: $version"
  [[ -z "$(git -C "$REPO_ROOT" status --porcelain)" ]] || die 'source tree is dirty; return to the exact release revision'
  local scratch count
  count="$(find "$DIST_DIR" -maxdepth 1 -name '*.tar.xz' | wc -l | tr -d ' ')"
  [[ "$count" == 3 ]] || die 'expected exactly three archives; rebuild and smoke before publishing'
  scratch="$(mktemp -d)"
  if ! render_archive_formula "$DIST_DIR" "$version" "$REPO_ROOT/scripts/templates/ravel.rb.tmpl" "$scratch/$CHANNEL_FILE" "$CHANNEL_ID" "$(git -C "$REPO_ROOT" rev-parse HEAD)" ||
    ! cmp -s "$scratch/$CHANNEL_FILE" "$DIST_DIR/$CHANNEL_FILE"; then
    rm -rf "$scratch"
    die 'current-tag archives or formula mismatch; rebuild and smoke before publishing'
  fi
  rm -rf "$scratch"
}

create_github_release() {
  local version="$1"
  local tag="v${version}"
  local notes="$DIST_DIR/release-notes.md"
  awk -v heading="## $tag" '
    $0 == heading { section=1; next }
    section && /^## / { exit }
    section { print }
  ' "$REPO_ROOT/CHANGELOG.md" >"$notes"
  grep -q '[^[:space:]]' "$notes" || die "no changelog notes found for $tag"
  echo "release-publish: creating GitHub Release $tag"
  gh release create "$tag" \
    --verify-tag \
    --repo Linkuistics/Ravel \
    --title "Release $tag" \
    --notes-file "$notes" \
    "$DIST_DIR/ravel-v$version-aarch64-apple-darwin.tar.xz" \
    "$DIST_DIR/ravel-v$version-aarch64-unknown-linux-gnu.tar.xz" \
    "$DIST_DIR/ravel-v$version-x86_64-unknown-linux-gnu.tar.xz"
}

push_formula_to_tap() {
  local version="$1" changed files=("Formula/$CHANNEL_FILE")
  if [[ "$handover" == complete ]] || { [[ "$handover" == no ]] &&
    cmp -s <(tap_formula_text "$TAP_DIR" "$CHANNEL_FILE") "$DIST_DIR/$CHANNEL_FILE"; }; then
    echo "release-publish: tap already holds the requested formulae"
    return 0
  fi
  echo "release-publish: pushing Formula/$CHANNEL_FILE to $TAP_DIR"
  if [[ -d "$TAP_DIR/.jj" ]]; then
    jj -R "$TAP_DIR" new main
  fi
  mkdir -p "$TAP_DIR/Formula"
  cp "$DIST_DIR/$CHANNEL_FILE" "$TAP_DIR/Formula/$CHANNEL_FILE"
  if [[ "$handover" == pending ]]; then
    cp "$DIST_DIR/grove.rb" "$TAP_DIR/Formula/grove.rb"
    files=(Formula/grove.rb Formula/ravel.rb)
  fi
  changed="$(git -C "$TAP_DIR" status --porcelain --untracked-files=all | cut -c4-)"
  [[ "$changed" == "$(printf '%s\n' "${files[@]}")" ]] ||
    die "unexpected tap changes for $CHANNEL_FORMULA: $changed"
  if [[ -d "$TAP_DIR/.jj" ]]; then
    jj -R "$TAP_DIR" describe -m "$CHANNEL_FORMULA v${version}"
    jj -R "$TAP_DIR" bookmark set main -r @
    jj -R "$TAP_DIR" new main
    tap_push "$TAP_DIR"
  else
    git -C "$TAP_DIR" add "${files[@]}"
    git -C "$TAP_DIR" commit -m "$CHANNEL_FORMULA v${version}"
    git -C "$TAP_DIR" push
  fi
}

verify_published_archives() {
  local version="$1" scratch target name
  published_release_complete "$version" || die 'GitHub release is incomplete; resume uploads before tap publication'
  scratch="$(mktemp -d)"
  if ! gh release download "v$version" --repo Linkuistics/Ravel --dir "$scratch" --pattern '*.tar.xz'; then
    rm -rf "$scratch"
    die 'could not verify uploaded archives; tap left untouched'
  fi
  for target in "${TARGETS[@]}"; do
    name="ravel-v$version-$target.tar.xz"
    if ! cmp -s "$scratch/$name" "$DIST_DIR/$name"; then
      rm -rf "$scratch"
      die "published $name differs from validated local archive; tap left untouched"
    fi
  done
  rm -rf "$scratch"
}

# The book for this release is on the Pages branch, whole.
publish_book() {
  "$REPO_ROOT/scripts/release-book.sh" publish "v$1"
}

usage() {
  die "usage: scripts/release-publish.sh --check-tap | --channel CHANNEL [--book-only | --tap-only]"
}

main() {
  local mode='' channel='' channel_given=0 reason
  while (($#)); do
    case "$1" in
      --check-tap | --book-only | --tap-only)
        [[ -z "$mode" ]] || usage
        mode="$1"
        shift
        ;;
      --channel)
        (($# >= 2)) || usage
        channel="$2"
        channel_given=1
        shift 2
        ;;
      *) usage ;;
    esac
  done
  if [[ "$mode" == --check-tap ]]; then
    ((channel_given == 0)) || usage
    check_tap
    return
  fi
  reason="$(channel_select "$channel")" || die "$reason"
  channel_select "$channel"
  if [[ "$mode" == --book-only ]]; then
    command -v gh >/dev/null || die "gh CLI not on PATH"
    publish_book "$(read_version)"
    return
  fi
  preflight
  local version
  version="$(read_version)"
  verify_tag_matches_artifacts "$version"
  check_channel_admitted "$version"

  if [[ "$mode" == --tap-only ]]; then
    verify_published_archives "$version"
    # The tap never gets ahead of the book, on a resume either.
    "$REPO_ROOT/scripts/release-book.sh" verify "v$version"
  else
    create_github_release "$version"
    publish_book "$version"
  fi
  push_formula_to_tap "$version"

  echo
  echo "release-publish: done. Verify with:"
  echo "  scripts/release-install.sh --channel $CHANNEL_ID"
}

main "$@"
