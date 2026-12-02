# Salpakan OpenHands Agent Bridge

FastAPI control plane for running OpenHands SDK conversations against a separate OpenHands Agent Server. This is developer tooling; it is not included in the Android APK.

## Architecture

```text
Developer / future Dev Console
       |
       | X-Bridge-Key
       v
Salpakan Agent Bridge (FastAPI + OpenHands SDK)
       |
       | private Railway network + X-Session-API-Key
       v
OpenHands Agent Server (separate Railway container)
       |
       v
Persistent /data/workspace/project checkout
```

The bridge holds the cloud model API key and constructs SDK conversations. The Agent Server runs tools inside its own dedicated Railway container. The initial setup uses an in-container workspace, not DockerWorkspace: nested Docker requires a Docker daemon and is not assumed to be available on Railway.

## Railway deployment

Create two services in a dedicated project. Do not attach these services to production game or Ragnarok infrastructure.

**Service A — OpenHands Agent Server**
- Repository: `redisgood2000/Salpakan`
- Branch: `feature/openhands-agent-bridge`
- Root directory: `/agent-server`
- Dockerfile: `Dockerfile`
- Healthcheck path: `/health`
- Private network endpoint: `openhands-agent`
- Persistent volume mount: `/data`
- Variables:
  - `PORT=8000`
  - `OH_SESSION_API_KEYS_0` — unique random secret
  - `OH_SECRET_KEY` — unique, stable encryption secret

**Service B — Salpakan Agent Bridge**
- Same repository and branch
- Root directory: `/agent-bridge`
- Dockerfile: `Dockerfile`
- Healthcheck path: `/health`
- Public port: `8787` (protect all `/api/*` routes with the bridge key)
- Variables:
  - `BRIDGE_API_KEY` — separate unique random secret
  - `OPENHANDS_BASE_URL=http://openhands-agent.railway.internal:8000`
  - `OPENHANDS_SESSION_API_KEY` — same value as the server's `OH_SESSION_API_KEYS_0`
  - `OPENHANDS_WORKING_DIR=workspace/project`
  - `LLM_MODEL=openai/gpt-4.1` (change for your chosen cloud provider/model)
  - `LLM_API_KEY` — provider API key, stored as a Railway secret
  - `LLM_BASE_URL` — optional provider-compatible endpoint

The server's persistent volume seeds a disposable checkout from the integration branch and creates local branch `agent/openhands-validation`. It does not check out or push to `main`.

## Local development

Copy `.env.example` to `.env` and provide unique secrets. The root Compose file starts both services and creates a persistent volume:

```bash
docker compose -f docker-compose.agent.yml up --build
```

Bridge API: `http://127.0.0.1:8787`
OpenAPI docs: `http://127.0.0.1:8787/docs`

## API

All `/api/*` endpoints require `X-Bridge-Key`.

- `GET /health` — bridge liveness only.
- `GET /api/agent/health` — checks the OpenHands Agent Server.
- `POST /api/tasks` — starts one OpenHands SDK task; returns a task ID.
- `GET /api/tasks/{task_id}` — reads task state, conversation ID and recent event summaries.
- `GET /api/agent/conversations/search` — lists/searches conversations.
- `POST /api/agent/conversations` — forwards a raw Agent Server conversation-creation body.
- `GET /api/agent/conversations/{id}` — reads a conversation.
- `GET/POST /api/agent/conversations/{id}/events` — reads or sends Agent Server events.

Example task request:

```bash
curl -X POST http://127.0.0.1:8787/api/tasks \
  -H "X-Bridge-Key: $BRIDGE_API_KEY" \
  -H "Content-Type: application/json" \
  -d '{"task":"Inspect the Salpakan Kotlin source and create a concise architecture report in AGENT_VALIDATION.md. Do not commit or push."}'
```

## Security and approval model

- Keep the bridge behind a long random API key; use HTTPS for public access.
- Keep the Agent Server on Railway private networking only; do not generate a public domain for it.
- Store model and session credentials in Railway variables, never in Git.
- The Agent Server can execute commands and modify files in its workspace. Do not place production secrets, Firebase service-account keys, signing keys or unrelated repositories there.
- The bridge accepts one running task at a time and retains task state in process memory for this prototype.
- The agent has no GitHub write token and cannot push or merge changes.
- Review diffs and tests, then approve any pull request/merge/deployment yourself.

## Prototype limitations

Task state is in memory and resets when the bridge restarts. There is no UI, durable job queue, GitHub PR automation, WebSocket event streaming, per-task container isolation or automatic Android SDK installation yet. Railway deployment and real model execution must be verified after Railway resource capacity and cloud model credentials are available.
