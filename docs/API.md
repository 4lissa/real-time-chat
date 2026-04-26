# API — instanT chat

## Base URL

```id="2p1z3w"
http://localhost:8080
```

---

## Authentication

The API uses two tokens:

| Token         | Type | Lifetime   |
| ------------- | ---- | ---------- |
| Access token  | JWT  | 15 minutes |
| Refresh token | UUID | 7 days     |

* The access token is sent in requests
* The refresh token is stored in the database and can be revoked

### Using the access token

All protected routes require this header:

```id="g7x1af"
Authorization: Bearer <access_token>
```

### Token refresh

If a request returns `401`, the client calls:

```id="y2kq8l"
POST /auth/refresh
```

to get a new access token.

---

## Response Format

All responses are JSON.

**Success:**

```json id="2r8n5m"
{ ... }
```

**Error:**

```json id="r9v2l1"
{ "error": "message" }
```

### Status codes

* `200` OK
* `201` Created
* `204` No Content
* `400` Bad Request
* `401` Unauthorized
* `403` Forbidden
* `404` Not Found
* `409` Conflict
* `422` Validation Error
* `500` Internal Server Error

---

## Auth

### POST `/auth/signup`

Create a new user.

**Body:**

```json id="d2x9q3"
{
  "username": "string",
  "email": "string",
  "password": "string"
}
```

**Response:**

```json id="n7p4t1"
{
  "id": "uuid",
  "username": "string",
  "email": "string",
  "created_at": "date"
}
```

---

### POST `/auth/login`

Login and get tokens.

**Body:**

```json id="z6u8e2"
{
  "email": "string",
  "password": "string"
}
```

**Response:**

```json id="k5m3c8"
{
  "access_token": "string",
  "refresh_token": "string",
  "user": {
    "id": "uuid",
    "username": "string",
    "email": "string"
  }
}
```

---

### POST `/auth/logout`

Invalidate the refresh token.

**Auth required**

```json id="f4b7w9"
{
  "refresh_token": "string"
}
```

**Response:** `204`

---

### POST `/auth/refresh`

Get a new access token.

```json id="c8v2r5"
{
  "refresh_token": "string"
}
```

**Response:**

```json id="p3d6x1"
{
  "access_token": "string"
}
```

---

## User

### GET `/me`

Get current user.

**Auth required**

```json id="u1k9e7"
{
  "id": "uuid",
  "username": "string",
  "email": "string",
  "created_at": "date"
}
```

---

## Servers

### POST `/servers`

Create a server (user becomes owner).

**Auth required**

```json id="b2n6m8"
{
  "name": "string",
  "description": "string"
}
```

---

### GET `/servers`

List user servers.

**Auth required**

---

### GET `/servers/:server_id`

Get server details.

**Auth required**

---

### PUT `/servers/:server_id`

Update server.

**Auth required**
Role: `admin` or `owner`

---

### DELETE `/servers/:server_id`

Delete server.

**Auth required**
Role: `owner`

---

### POST `/servers/:server_id/invitations`

Create invite code.

**Auth required**
Role: `admin` or `owner`

---

### POST `/servers/join`

Join server with code.

```json id="q1s8t4"
{
  "code": "string"
}
```

---

### DELETE `/servers/:server_id/leave`

Leave server.

**Auth required**

Owner cannot leave.

---

### GET `/servers/:server_id/members`

List members.

---

### PUT `/servers/:server_id/members/:user_id`

Update role.

**Owner only**

---

### POST `/servers/:server_id/transfer/:user_id`

Transfer ownership.

**Owner only**

---

## Channels

### POST `/servers/:server_id/channels`

Create channel.

**Auth required**
Role: `admin` or `owner`

---

### GET `/servers/:server_id/channels`

List channels.

---

### GET `/channels/:channel_id`

Get channel.

---

### PUT `/channels/:channel_id`

Update channel.

**Role: `admin` or `owner`**

---

### DELETE `/channels/:channel_id`

Delete channel.

**Role: `admin` or `owner`**

---

## Messages

### POST `/channels/:channel_id/messages`

Send message.

```json id="m7v2c6"
{
  "content": "string"
}
```

---

### GET `/channels/:channel_id/messages`

Get message history.

---

### PUT `/messages/:message_id`

Edit message.

**Only owner of message**

---

### DELETE `/messages/:message_id`

Delete message.

* Own message
* or admin / owner

---

## WebSocket

### GET `/ws?token=<access_token>`

Open a WebSocket connection.

* Token is passed in query
* Used for real-time events

See `SOCKET_DOC.md` for event details.