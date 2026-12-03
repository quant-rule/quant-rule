#!/bin/sh
# Stop dockerd inside the lab node for the manager power-off case.
set -eu

pkill -TERM dockerd >/dev/null 2>&1 || true
pkill -TERM containerd >/dev/null 2>&1 || true

i=0
while docker info >/dev/null 2>&1; do
    i=$((i + 1))
    if [ "$i" -ge 30 ]; then
        pkill -KILL dockerd >/dev/null 2>&1 || true
        pkill -KILL containerd >/dev/null 2>&1 || true
        break
    fi
    sleep 1
done

# `docker info` can fail while dockerd/containerd are still shutting down.
# Wait for the processes to exit so the next start command does not see a
# stale daemon and return before the real one is gone.
i=0
while pgrep -x dockerd >/dev/null 2>&1 || pgrep -x containerd >/dev/null 2>&1; do
    i=$((i + 1))
    if [ "$i" -ge 30 ]; then
        pkill -KILL dockerd >/dev/null 2>&1 || true
        pkill -KILL containerd >/dev/null 2>&1 || true
        break
    fi
    sleep 1
done
