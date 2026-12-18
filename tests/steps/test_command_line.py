"""Step definitions for the command line every program shares: pubtest's."""

from __future__ import annotations

from pytest_bdd import scenarios

scenarios("../features/command_line.feature")
