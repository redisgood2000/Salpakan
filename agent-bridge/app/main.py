from __future__ import annotations

import hmac
from typing import Any

import httpx
from fastapi import Depends, FastAPI, Header, HTTPException, Request, Response, status
from pydantic_settings import BaseSettings, SettingsConfigDict


class Settings(BaseSettings):
    model_config = SettingsConfigDict(env_file=".env", extra="ignore")

    bridge_api_key: str
    openhands_base_url: str = "http://127.0.0.1:8000"
    openhands_session_api_key: str
    http_timeout_seconds: float = 20.0


settings = Settings()
app = FastAPI(
    title="Salpakan OpenHands Agent Bridge",
    version="0.1.0",
    description="Authenticated developer-tooling gateway to an OpenHands Agent Server.",
)


async def require_bridge_key(
    x_bridge_key: str | None = Header(default=None, alias="X-Bridge-Key"),
) -> None:
    if not x_bridge_key or not hmac.compare_digest(
        x_bridge_key, settings.bridge_api_key
    ):
        raise HTTPException(
            status_code=status.HTTP_401_UNAUTHORIZED,
            detail="Missing or invalid bridge API key",
        )


def openhands_headers() -> dict[str, str]:
    return {
        "X-Session-API-Key": settings.openhands_session_api_key,
        "Accept": "application/json",
    }


def upstream_url(path: str) -> str:
    return f"{settings.openhands_base_url.rstrip('/')}/{path.lstrip('/')}"


async def forward(
    method: str,
    path: str,
    *,
    body: Any = None,
    params: dict[str, Any] | None = None,
) -> Response:
    try:
        async with httpx.AsyncClient(timeout=settings.http_timeout_seconds) as client:
            upstream = await client.request(
                method,
                upstream_url(path),
                headers=openhands_headers(),
                json=body if body is not None else None,
                params=params,
            )
    except httpx.TimeoutException as exc:
        raise HTTPException(status_code=504, detail="OpenHands Agent Server timed out") from exc
    except httpx.HTTPError as exc:
        raise HTTPException(status_code=502, detail="Cannot reach OpenHands Agent Server") from exc

    content_type = upstream.headers.get("content-type", "application/json")
    return Response(
        content=upstream.content,
        status_code=upstream.status_code,
        media_type=content_type.split(";")[0],
    )


@app.get("/health")
async def health() -> dict[str, str]:
    return {"status": "ok", "service": "salpakan-openhands-bridge", "version": "0.1.0"}


@app.get("/api/agent/health", dependencies=[Depends(require_bridge_key)])
async def agent_health() -> Response:
    return await forward("GET", "/health")


@app.get("/api/agent/conversations/search", dependencies=[Depends(require_bridge_key)])
async def search_conversations(request: Request) -> Response:
    return await forward(
        "GET",
        "/api/conversations/search",
        params=dict(request.query_params),
    )


@app.post("/api/agent/conversations", dependencies=[Depends(require_bridge_key)])
async def create_conversation(request: Request) -> Response:
    body = await request.json()
    if not isinstance(body, dict):
        raise HTTPException(status_code=400, detail="Expected a JSON object")
    return await forward("POST", "/api/conversations", body=body)


@app.get(
    "/api/agent/conversations/{conversation_id}",
    dependencies=[Depends(require_bridge_key)],
)
async def get_conversation(conversation_id: str) -> Response:
    return await forward("GET", f"/api/conversations/{conversation_id}")


@app.get(
    "/api/agent/conversations/{conversation_id}/events",
    dependencies=[Depends(require_bridge_key)],
)
async def get_events(conversation_id: str, request: Request) -> Response:
    return await forward(
        "GET",
        f"/api/conversations/{conversation_id}/events",
        params=dict(request.query_params),
    )


@app.post(
    "/api/agent/conversations/{conversation_id}/events",
    dependencies=[Depends(require_bridge_key)],
)
async def send_event(conversation_id: str, request: Request) -> Response:
    body = await request.json()
    if not isinstance(body, dict):
        raise HTTPException(status_code=400, detail="Expected a JSON object")
    return await forward(
        "POST",
        f"/api/conversations/{conversation_id}/events",
        body=body,
    )
