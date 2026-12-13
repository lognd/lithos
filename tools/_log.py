"""The logging layer of the tools/ scripts: the one place that binds a logger to a std stream.

A tool calls `get(name)` and logs; findings and reports go to stdout as bare lines (the tools/ report
format: one finding per line, a final SUMMARY line). This module is the `[log] modules` entry that
grimble LOG001 exempts once configured; every other tools/ file only logs.
"""
import logging
import sys


def get(name):
    """A logger that writes bare INFO lines to stdout, configured once per name."""
    log = logging.getLogger(name)
    if not log.handlers:
        h = logging.StreamHandler(sys.stdout)
        h.setFormatter(logging.Formatter('%(message)s'))
        log.addHandler(h)
        log.setLevel(logging.INFO)
        log.propagate = False
    return log
