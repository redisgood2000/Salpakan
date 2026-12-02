#!/bin/sh
set -eu

PROJECT_DIR="/data/workspace/project"
mkdir -p /data/workspace

# Seed a disposable workspace from the integration branch only once.
# The persistent volume preserves the checkout and conversation state.
if [ ! -d "$PROJECT_DIR/.git" ]; then
  git clone --depth 1 --branch feature/openhands-agent-bridge \
    https://github.com/redisgood2000/Salpakan.git "$PROJECT_DIR"
  git -C "$PROJECT_DIR" switch -c agent/openhands-validation
fi

cd /data
exec python -m openhands.agent_server --host 0.0.0.0 --port "${PORT:-8000}"
