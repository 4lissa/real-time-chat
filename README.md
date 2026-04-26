# instanT chat — Real Time Chat Application

A Discord-like real-time chat application that supports multi-server, multi-channel messaging with live presence, typing indicators, and full role-based permissions.

---

## Features

- **Authentication** — Signup, login, logout, JWT access token + UUID refresh token
- **Servers** — Create, update, delete servers; invite users via code; transfer ownership
- **Channels** — Per-server text channels managed by admins/owners
- **Messages** — Send, edit, delete messages with persistent history
- **Real-time** — WebSocket-based live events: messages, presence, typing, member updates
- **Roles** — Three-tier permission system: `owner`, `admin`, `member`
- **Presence** — Per-server online tracking, multi-tab safe (ref-counted)
- **Typing indicators** — Channel-scoped, auto-expiring after 5 seconds

---

## Tech Stack

| Layer | Technology |
|-------|------------|
| Backend | Rust, Axum 0.7 |
| Auth | JWT (jsonwebtoken 9), bcrypt 0.15 |
| Database | PostgreSQL via SQLx 0.8 |
| Async runtime | Tokio 1 |
| WebSocket state | DashMap 5, Tokio broadcast/mpsc channels |
| Frontend | Next.js 15, React 19, TypeScript |
| State management | Zustand 5 |
| Styling | TailwindCSS |
| Icons | lucide-react |
| Dev DB | Docker + PostgreSQL |

---

## Installation

### Prerequisites

- Rust (stable toolchain)
- Node.js ≥ 18
- Docker & Docker Compose
- `sqlx-cli` (`cargo install sqlx-cli --features postgres`)

---

### 1. Database

```bash
docker compose up -d
```

The compose file starts a PostgreSQL instance. Configure connection via environment variables (see below).

```bash
# Run migrations
sqlx migrate run
```

---

### 2. Backend

```bash
cd backend
cp .env.example .env  # fill in values
cargo run
```

The server starts on `http://localhost:8080`.

---

### 3. Frontend

```bash
cd frontend
cp .env.example .env.local  # fill in values
npm install
npm run dev
```

The client starts on `http://localhost:3000`.

---

## Environment Variables

### Backend (`.env`)

| Variable | Description |
|----------|-------------|
| `DATABASE_URL` | Full PostgreSQL connection URL |
| `POSTGRES_USER` | DB username |
| `POSTGRES_PASSWORD` | DB password |
| `POSTGRES_DB` | DB name |
| `JWT_SECRET` | Secret key for signing JWTs |
| `PORT` | HTTP server port (default: `8080`) |

### Frontend (`.env.local`)

| Variable | Description |
|----------|-------------|
| `NEXT_PUBLIC_API_URL` | Backend REST base URL (e.g. `http://localhost:8080`) |
| `NEXT_PUBLIC_WS_URL` | WebSocket base URL (e.g. `ws://localhost:8080`) |

---

## Running the Full Stack

```bash
# Terminal 1 — database
docker compose up -d

# Terminal 2 — backend
cd backend && cargo run

# Terminal 3 — frontend
cd frontend && npm run dev
```

Open [http://localhost:3000](http://localhost:3000).

---

## Architecture Overview

```
┌─────────────────────────────────────────────────┐
│                  Next.js Client                 │
│  Zustand stores · hooks · WebSocketProvider     │
└───────────────────┬─────────────────────────────┘
                    │ REST (HTTP/JSON) + WebSocket
┌───────────────────▼─────────────────────────────┐
│               Rust / Axum Backend               │
│  handlers → services → repositories             │
│  WsState (DashMap, broadcast channels)          │
└───────────────────┬─────────────────────────────┘
                    │ SQLx async queries
┌───────────────────▼─────────────────────────────┐
│                  PostgreSQL                     │
└─────────────────────────────────────────────────┘
```

For detailed architecture documentation, see [`ARCHITECTURE.md`](./docs/ARCHITECTURE.md).  
For the full API reference, see [`API.md`](./docs/API.md).  
For WebSocket event documentation, see [`SOCKET_DOC.md`](./docs/SOCKET_DOC.md).