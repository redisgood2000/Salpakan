# Salpakan OpenHands Agent Bridge

A small FastAPI service that connects Salpakan's development workflow to a self-hosted OpenHands Agent Server. It is developer tooling; it is not included in the Android APK.

## Architecture

```text
Developer / future Salpakan Dev Console
        |
        | X-Bridge-Key
        v
Salpakan Agent Bridge (FastAPI)
        |
        | X-Session-API-Key
        v
OpenHands Agent Server (REST + WebSocket)
        |
        v
Isolated OpenHands workspace / Salpakan checkout
        |
        +--> inspect Kotlin + Gradle project
        +--> implement game features
        +--> run Gradle tests/build
        +--> report changes for human review
```

The bridge deliberately does not expose arbitrary shell execution or accept a repository path from an untrusted client. Configure the OpenHands workspace on the Agent Server side and keep it scoped to a disposable checkout/branch.

## Quick start

1. Start OpenHands Agent Server according to the [official Agent Server guide](https://docs.openhands.dev/sdk/arch/agent-server). Configure a model and a workspace containing a **separate Salpakan checkout**.
2. Copy `.env.example` to `.env` and set both secrets.
3. Start the bridge:

```bash
docker compose -f docker-compose.agent.yml up --build
```

Or run locally:

```bash
cd agent-bridge
python -m venv .venv
# Windows: .venv\\Scripts\\activate
# macOS/Linux: source .venv/bin/activate
pip install -r requirements.txt
uvicorn app.main:app --host 127.0.0.1 --port 8787
```

4. Check `http://127.0.0.1:8787/health` and `http://127.0.0.1:8787/docs`.

## API

All `/api/*` endpoints require `X-Bridge-Key`.

- `GET /health` — bridge liveness (does not imply OpenHands is online).
- `GET /api/agent/health` — checks the configured OpenHands Agent Server.
- `GET /api/agent/conversations/search` — lists/searches conversations.
- `POST /api/agent/conversations` — forwards the OpenHands conversation-creation JSON body.
- `GET /api/agent/conversations/{conversation_id}` — reads a conversation.
- `POST /api/agent/conversations/{conversation_id}/events` — forwards a message/event body.
- `GET /api/agent/conversations/{conversation_id}/events` — reads conversation events.

Request bodies for OpenHands operations are passed through to the Agent Server so the bridge stays compatible with its versioned OpenAPI contract. See the Agent Server's `/docs` endpoint for exact schemas.

Example health check:

```bash
curl http://127.0.0.1:8787/api/agent/health \
  -H "X-Bridge-Key: replace-with-a-long-random-secret"
```

## Security boundaries

- Bind the bridge to localhost for development; do not publish it directly to the internet.
- Use a long random bridge key and a separate OpenHands session API key.
- Set `OH_SECRET_KEY` and `OH_SESSION_API_KEYS_0` on OpenHands Agent Server.
- Use a disposable Git branch/workspace; never point an autonomous agent at your only working copy.
- Do not put GitHub tokens, Firebase service-account keys, signing keys, or production secrets in the agent workspace.
- Keep production deployment, merging, Firebase rule changes, and release signing behind human approval.
- The bridge has no endpoint for arbitrary shell commands, filesystem paths, or deployment.

## Prototype limitations

This is the integration boundary and connectivity prototype. It does not yet implement automatic GitHub branch creation, diff approval UI, Android game-rule tests, or deployment. Those should be added after the Agent Server connection and model configuration are verified.
