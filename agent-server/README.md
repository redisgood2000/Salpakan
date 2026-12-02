# Salpakan OpenHands Agent Server

This Railway service runs the official OpenHands Agent Server package in its own container. It is separate from the FastAPI bridge and the Android application.

## Railway configuration

- Root directory: `/agent-server`
- Dockerfile: `Dockerfile`
- Healthcheck: `/health`
- Private network endpoint: `openhands-agent`
- Persistent volume mount: `/data`
- Required variables:
  - `OH_SESSION_API_KEYS_0`: long random session API key
  - `OH_SECRET_KEY`: stable encryption key
- Railway supplies `PORT`.

The entrypoint seeds `/data/workspace/project` from the public integration branch, then creates a local-only agent work branch. It never checks out or pushes to `main`.

## Isolation boundary

Railway provides a separate service container and persistent volume. This initial deployment uses the Agent Server's in-container workspace rather than DockerWorkspace because DockerWorkspace needs a Docker daemon, which is not assumed to be available inside a Railway service. Do not place production credentials, signing keys, or Firebase service-account files in this workspace. Treat code executed by the agent as untrusted and keep the service dedicated to this project.

For stronger per-task kernel isolation, move execution to a dedicated VM or supported sandbox runtime before granting the agent access to sensitive repositories or credentials.
