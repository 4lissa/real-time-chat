# Architecture — instanT chat

## Overview

instanT chat is a real-time chat application built with a classic three-tier architecture:

```
Frontend (Next.js)
        ↓
Backend (Rust / Axum)
        ↓
Database (PostgreSQL)
```

* The REST API is used for all standard actions (create, read, update, delete)
* WebSockets are used for real-time features like messages, presence and typing
* Persistent data is stored in PostgreSQL
* Real-time data (online users, typing) is kept in memory

---

## Backend Architecture

### General structure

The backend follows a layered architecture:

```
routes → dto → handlers → services → repositories → models
```

Each layer has a clear role:

* **routes**: define endpoints and apply middleware (auth, CORS)
* **dto**: validate incoming data (email, password, etc.)
* **handlers**: receive requests and call services
* **services**: contain the main business logic (permissions, rules)
* **repositories**: interact with the database (SQLx queries)
* **models**: represent database entities

This separation helps keep the code clean and easier to maintain.

---

### Shared state

```rust
struct AppState {
    pool: PgPool,
    jwt_secret: String,
    ws: Arc<WsState>,
}
```

* Shared across the app using `Arc`
* Used by both HTTP handlers and WebSocket logic

---

### Validation

There are two levels of validation:

* **DTO validation** → checks format → returns `422`
* **Service validation** → checks permissions / existence → returns `403` or `404`

---

### Error handling

Errors are handled with a central `AppError` enum:

* 400 BadRequest
* 401 Unauthorized
* 403 Forbidden
* 404 NotFound
* 409 Conflict
* 422 ValidationError
* 500 InternalError

All errors return:

```json
{ "error": "message" }
```

---

## WebSocket System

### What it does

WebSockets are used for:

* sending messages in real time
* showing who is online
* displaying typing indicators

---

### How it works

* Clients connect to `/ws?token=<jwt>`
* Each connection is handled by an async task
* Users subscribe to servers to receive updates

---

### Internal logic

* Each server has a broadcast channel
* When something happens (message, update), it is sent to all users in that server

To avoid conflicts:

* messages are first collected in a queue
* then sent through a single WebSocket writer

---

### Shared state

```rust
struct WsState {
    channels: DashMap<server_id, broadcast::Sender<WsEvent>>,
    presence: DashMap<server_id, DashMap<user_id, usize>>,
    connections: DashMap<user_id, usize>,
}
```

* `channels`: used to broadcast events
* `presence`: tracks online users per server
* `connections`: tracks number of open tabs per user

---

### Presence

* A user is online if at least one tab is open
* Multiple tabs are handled correctly
* Events:

  * `user_online`
  * `user_offline`

---

### Typing

* The client sends a typing event
* The server broadcasts it
* The frontend removes it after a few seconds

---

## Frontend Architecture

### Structure

```
lib/api → hooks → store → providers → components
```

* `lib/api`: HTTP requests + auth handling
* `hooks`: logic used by components
* `store`: global state (Zustand)
* `providers`: WebSocket handling
* `components`: UI

---

### State

Main stores:

* authStore
* serverStore
* channelStore
* messageStore
* realtimeStore (presence + typing)

---

### Important detail

Store updates are designed to avoid duplicates.

Example:

* a message is added optimistically
* then received again via WebSocket
* it is only stored once

---

### WebSocket Provider

Handles:

* connection
* reconnection
* subscriptions
* token refresh
* errors

---

## Data flow example

### Sending a message

```
User → UI
    → HTTP request
    → Optimistic update
    → Backend saves message
    → WebSocket broadcast
    → All clients update
```

---

## Database

Main entities:

* Users
* Servers
* Channels
* Messages
* Server members (with roles)

Rules:

* One owner per server
* Unique channel name per server
* Messages linked to users and channels

---

## Technical choices

* Rust + Axum: performance and safety
* SQLx: async database queries
* DashMap: shared state for WebSocket
* Tokio broadcast: send events to multiple users
* Zustand: simple frontend state management
* JWT + refresh tokens: authentication