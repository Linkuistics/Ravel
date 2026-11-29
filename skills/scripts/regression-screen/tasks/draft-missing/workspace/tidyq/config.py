"""The configuration of tidyq."""

from __future__ import annotations

import tomllib
from dataclasses import dataclass
from pathlib import Path

DEFAULT_PATH = Path.home() / ".config" / "tidyq" / "config.toml"
SETTINGS = ("sort", "dedupe", "keep_comments")


class ConfigError(Exception):
    """A configuration that tidyq cannot use."""


@dataclass(frozen=True)
class Config:
    sort: bool = True
    dedupe: bool = True
    keep_comments: bool = True


def load_config(path: Path | None) -> Config:
    """Read the configuration file.

    Without an explicit path, tidyq reads DEFAULT_PATH, and an absent default
    file gives the default settings. An explicit path must name a file.
    """
    explicit = path is not None
    target = path if path is not None else DEFAULT_PATH
    if not target.exists():
        if explicit:
            raise ConfigError(f"no configuration file at {target}")
        return Config()
    try:
        data = tomllib.loads(target.read_text(encoding="utf-8"))
    except tomllib.TOMLDecodeError as error:
        raise ConfigError(f"{target} is not valid TOML: {error}") from error
    for key, value in data.items():
        if key not in SETTINGS:
            raise ConfigError(f"unknown setting {key!r} in {target}")
        if not isinstance(value, bool):
            raise ConfigError(f"setting {key!r} must be true or false")
    return Config(**data)
