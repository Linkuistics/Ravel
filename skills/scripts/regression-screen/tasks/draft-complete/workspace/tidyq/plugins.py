"""Experimental: the plugin API of tidyq.

The API is unstable, and any release can change it. No command of tidyq calls
a plugin yet.
"""

from __future__ import annotations

from collections.abc import Callable

Plugin = Callable[[list[str]], list[str]]

_PLUGINS: dict[str, Plugin] = {}


def register_plugin(name: str, plugin: Plugin) -> None:
    """Register a plugin that transforms the entries of a queue file."""
    if name in _PLUGINS:
        raise ValueError(f"a plugin named {name!r} exists already")
    _PLUGINS[name] = plugin
