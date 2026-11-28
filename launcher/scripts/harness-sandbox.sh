#!/usr/bin/env bash
#
# The sandbox home of a real harness run (docs/specs/configuration-evaluation.md,
# "Sandbox home for real harness runs"). SOURCED, never executed:
#
#   sandbox_label=harness-smoke   # the prefix of each message
#   fail() { ...; exit 1; }       # the caller's failure
#   source "$root/scripts/harness-sandbox.sh"
#
# harness-smoke.sh, claude-code-trial.sh, codex-trial.sh and
# gemini-cli-trial.sh share it, so the opt-in tasks isolate a real harness in
# one way. Ravel reads its settings from
# $HOME/.config/ravel and has no override, and a harness run receives the
# caller's HOME. The sandbox home therefore holds the settings and the
# configuration script. It reuses exactly one path from the real home: the
# sign-in store of the harness. A link is no read, because the harness opens
# its own store.

if [[ -n "${RAVEL_HARNESS_SANDBOX_SOURCED:-}" ]]; then
  return 0
fi
RAVEL_HARNESS_SANDBOX_SOURCED=1

sandbox_label="${sandbox_label:-harness-sandbox}"

owner_home="${HOME:?HOME is unset}"
owner_home_physical="$(cd "$owner_home" && pwd -P)" || fail "HOME ($owner_home) is not a directory"

# The physical form of a path. A missing tail keeps its spelling.
physical() {
  local path="$1" tail=""
  [[ "$path" == /* ]] || path="$PWD/$path"
  while [[ ! -d "$path" ]]; do
    tail="/$(basename "$path")$tail"
    path="$(dirname "$path")"
  done
  printf '%s%s' "$(cd "$path" && pwd -P)" "$tail"
}

in_owner_home() {
  local path
  [[ -n "$1" ]] || return 0 # an empty value selects the default in the real home
  path="$(physical "$1")"
  [[ "$path" == "$owner_home_physical" || "$path" == "$owner_home_physical"/* ]]
}

# The refusals come before any launch of the harness, including --version. An
# inherited value can expose a real configuration, plugin tree or sign-in that
# no link check sees. The run removes and sets none of these names, because a
# removal can select the default sign-in of another account.
sandbox_refuse_inherited() {
  local harness="$1" name
  case "$harness" in
    claude)
      for name in CLAUDE_CONFIG_DIR CLAUDE_SECURESTORAGE_CONFIG_DIR \
        CLAUDE_CODE_PLUGIN_CACHE_DIR CLAUDE_CODE_PLUGIN_DIRS CLAUDE_CODE_PLUGIN_SEED_DIR; do
        [[ -z "${!name+x}" ]] ||
          fail "the environment holds $name, which can expose a real Claude Code configuration, plugin tree or sign-in; run this task again without $name"
      done
      ;;
    codex)
      if [[ -n "${CODEX_HOME+x}" ]] && in_owner_home "$CODEX_HOME"; then
        fail "the environment holds CODEX_HOME='$CODEX_HOME', which is in the real home $owner_home and exposes its configuration, hooks, plugins and skills; run this task again without CODEX_HOME"
      fi
      ;;
    gemini)
      # Ravel overlays the .gemini of an inherited GEMINI_CLI_HOME, and Gemini
      # CLI reads its state there. The run sets its own value.
      if [[ -n "${GEMINI_CLI_HOME+x}" ]] && in_owner_home "$GEMINI_CLI_HOME"; then
        fail "the environment holds GEMINI_CLI_HOME='$GEMINI_CLI_HOME', which is in the real home $owner_home and exposes its settings, extensions, agents and skills; run this task again without GEMINI_CLI_HOME"
      fi
      ;;
  esac
}

# The absolute path of the harness program: OVERRIDE, or the program on PATH.
# Nothing launches it yet.
sandbox_program() {
  local harness="$1" program="$2"
  [[ -n "$program" ]] || program="$(command -v "$harness" || true)"
  [[ -n "$program" && -x "$program" ]] ||
    fail "no '$harness' program found on PATH; install it, or put it on PATH, before this task can make a call"
  printf '%s/%s' "$(cd "$(dirname "$program")" && pwd)" "$(basename "$program")"
}

# Create the sandbox under TMPDIR and link the one sign-in store. It sets
# store, sandbox, home, work, bin, config_dir and sandbox_env, and a trap that
# removes $sandbox at exit. A caller that keeps evidence replaces the trap.
#
# macOS keeps the Claude Code sign-in in the login keychain, which Claude Code
# finds through HOME. Linux keeps it in the file .claude/.credentials.json.
# Codex keeps it in .codex/auth.json, and Gemini CLI keeps its Google sign-in
# in .gemini/oauth_creds.json. The sandbox owns the rest of .claude,
# .claude.json, the rest of .codex and the rest of .gemini.
sandbox_create() {
  local harness="$1" prefix="$2" links link tmp
  case "$harness" in
    claude)
      if [[ "$(uname -s)" == Darwin ]]; then store=Library/Keychains; else store=.claude/.credentials.json; fi
      ;;
    codex) store=.codex/auth.json ;;
    gemini) store=.gemini/oauth_creds.json ;;
  esac
  [[ -e "$owner_home/$store" ]] ||
    fail "no sign-in store at $owner_home/$store; sign in to $harness as the owner and run this task again"

  tmp="${TMPDIR:-/tmp}"
  sandbox="$(mktemp -d "${tmp%/}/$prefix.XXXXXX")"
  trap 'rm -rf "$sandbox"' EXIT # rm removes a link, never its target
  home="$sandbox/home" work="$sandbox/work" bin="$sandbox/bin"
  mkdir -p "$home/.config/ravel" "$work" "$bin" "$sandbox/tmp" "$(dirname "$home/$store")"
  ln -s "$owner_home/$store" "$home/$store"

  # Before the first launch, list every link in the sandbox home. The list
  # holds only the path of the table for this harness.
  links="$(cd "$home" && find . -type l | sed 's|^\./||' | LC_ALL=C sort)"
  while IFS= read -r link; do
    printf '%s: link %s -> %s\n' "$sandbox_label" "$link" "$(readlink "$home/$link")"
  done <<<"$links"
  [[ "$links" == "$store" ]] || fail "the sandbox home holds the links '$(tr '\n' ' ' <<<"$links")', not only $store"

  # The effective configuration directory of the harness. A Codex run sets
  # CODEX_HOME to the sandbox .codex, and a Gemini CLI run sets
  # GEMINI_CLI_HOME to the sandbox home, whose .gemini Gemini CLI reads. A
  # Claude Code run keeps the default.
  case "$harness" in
    claude) config_dir="$home/.claude" ;;
    codex)
      config_dir="$home/.codex"
      [[ -z "${CODEX_HOME+x}" ]] ||
        printf '%s: the inherited CODEX_HOME %s is outside the real home; this run uses the sandbox .codex\n' "$sandbox_label" "$CODEX_HOME"
      ;;
    gemini)
      config_dir="$home/.gemini"
      [[ -z "${GEMINI_CLI_HOME+x}" ]] ||
        printf '%s: the inherited GEMINI_CLI_HOME %s is outside the real home; this run uses the sandbox home\n' "$sandbox_label" "$GEMINI_CLI_HOME"
      ;;
  esac
  printf '%s: configuration directory %s\n' "$sandbox_label" "$config_dir"

  sandbox_env=(HOME="$home" TMPDIR="$sandbox/tmp")
  [[ "$harness" != codex ]] || sandbox_env+=(CODEX_HOME="$config_dir")
  [[ "$harness" != gemini ]] || sandbox_env+=(GEMINI_CLI_HOME="$home")
  sandbox_harness="$harness"
}

# After each launch, each linked path must still be the same link. A harness
# can replace the link with a file when it refreshes a token.
check_links() {
  [[ -L "$home/$store" && "$(readlink "$home/$store")" == "$owner_home/$store" ]] ||
    fail "$sandbox_harness replaced the sign-in link $home/$store, probably when it refreshed a token; the real store can hold a revoked token, so sign in to $sandbox_harness again in the real home and run this task again"
}

# Run with the sandbox home, and with no API key in the environment, so that
# the call proves the sign-in and bills nothing else. No inherited
# GEMINI_CLI_TRUST_WORKSPACE trusts a folder that the run leaves untrusted. The task may run inside a
# harness session of a driver, where the environment holds the channel of that
# session. RAVEL_EXIT_FILE would take the result of the nested session to it,
# and RAVEL_CONFIG_RUN makes start-session refuse as config_reentry_refused.
#
# A Claude Code run also drops each other inherited CLAUDE* name. Inside a
# Claude Code session they name that session: its identity, its effort and its
# messaging socket. The refusals above already cover the names that select a
# configuration or a sign-in, so no removal here selects another account.
sandboxed() {
  local name
  local -a unset_args=(-u ANTHROPIC_API_KEY -u ANTHROPIC_AUTH_TOKEN -u OPENAI_API_KEY -u CODEX_API_KEY
    -u GEMINI_API_KEY -u GOOGLE_API_KEY -u GOOGLE_GENAI_USE_VERTEXAI -u GOOGLE_APPLICATION_CREDENTIALS
    -u GEMINI_CLI_TRUST_WORKSPACE -u RAVEL_EXIT_FILE -u RAVEL_CONFIG_RUN)
  if [[ "$sandbox_harness" == claude ]]; then
    for name in $(compgen -e); do
      [[ "$name" != CLAUDE* ]] || unset_args+=(-u "$name")
    done
  fi
  env "${unset_args[@]}" "${sandbox_env[@]}" "$@"
}

# The first line of `PROGRAM --version` in the sandbox.
sandbox_version() {
  local program="$1" version
  version="$(cd "$work" && sandboxed "$program" --version 2>&1 | head -n 1)" || fail "$program --version failed"
  check_links
  printf '%s' "$version"
}

# Check that the harness is signed in from the sandbox, and that Claude Code
# reports the sandbox configuration directory. Gemini CLI 0.71.1 has no status
# command, so a nonempty sign-in store is all that the check can see without
# a model call. The first launch shows a sign-in that the server refuses.
sandbox_signed_in() {
  local program="$1" signed_in=0 auth reported
  case "$sandbox_harness" in
    claude)
      auth="$(cd "$work" && sandboxed "$program" auth status 2>/dev/null)" && signed_in=1
      if [[ "$signed_in" == 1 ]]; then
        reported="$(jq -r '.configDirectory // empty' <<<"$auth" 2>/dev/null || true)"
        [[ -n "$reported" && "$(physical "$reported")" == "$(physical "$config_dir")" ]] ||
          fail "Claude Code reports the configuration directory '$reported', not the sandbox $config_dir"
      fi
      ;;
    codex) (cd "$work" && sandboxed "$program" login status >/dev/null 2>&1) && signed_in=1 ;;
    gemini) [[ -s "$home/$store" ]] && signed_in=1 ;;
  esac
  check_links
  [[ "$signed_in" == 1 ]] ||
    fail "$sandbox_harness has no sign-in; sign in to $sandbox_harness as the owner and run this task again"
}
