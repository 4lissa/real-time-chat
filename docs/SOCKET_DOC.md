# WebSocket — instanT chat

## Overview

instanT chat uses a single WebSocket connection per client to handle all real-time features.

This includes:

* messages
* online presence
* typing indicators
* server updates

All messages are sent as JSON.

---

## Connection

### Endpoint

```id="z8r2k1"
ws://localhost:8080/ws?token=<access_token>
```

* The token is checked when the connection is created
* If the token is invalid, the connection is refused (`401`)
* After that, the connection stays active (no re-check during the session)

---

## How it works

* Each client opens one WebSocket connection
* The client can subscribe to multiple servers
* The server sends events only for the servers the client is subscribed to

---

## Client → Server Messages

All messages have a `type` field.

---

### Subscribe

Start receiving events for a server.

```json id="s1p9x4"
{
  "type": "Subscribe",
  "server_id": "uuid"
}
```

When subscribing:

* the server starts sending events for this server
* the client receives a `presence_snapshot` (current online users)

---

### Unsubscribe

Stop receiving events for a server.

```json id="j3m7w2"
{
  "type": "Unsubscribe",
  "server_id": "uuid"
}
```

---

### TypingStart

Indicates the user is typing in a channel.

```json id="d6q4n8"
{
  "type": "TypingStart",
  "server_id": "uuid",
  "channel_id": "uuid"
}
```

* The server forwards this to other users
* The client limits how often this is sent (to avoid spam)

---

### Ping

Keep the connection alive.

```json id="v2k8r5"
{
  "type": "Ping"
}
```

Server response:

```json id="b9w1c7"
{
  "type": "pong"
}
```

---

## Server → Client Events

All events include a `type` field.

---

### Server events

#### `server_updated`

```json id="a4n7p2"
{
  "type": "server_updated",
  "server_id": "uuid",
  "name": "string"
}
```

#### `server_deleted`

```json id="c5m8q1"
{
  "type": "server_deleted",
  "server_id": "uuid"
}
```

---

### Member events

#### `member_joined`

```json id="r7v2t9"
{
  "type": "member_joined",
  "server_id": "uuid",
  "user_id": "uuid",
  "username": "string",
  "role": "member | admin | owner"
}
```

#### `member_left`

```json id="k1x3z6"
{
  "type": "member_left",
  "server_id": "uuid",
  "user_id": "uuid"
}
```

#### `role_updated`

```json id="h8p4s2"
{
  "type": "role_updated",
  "server_id": "uuid",
  "user_id": "uuid",
  "role": "admin | member"
}
```

---

### Channel events

#### `channel_created`

```json id="g3y7m9"
{
  "type": "channel_created",
  "server_id": "uuid",
  "channel_id": "uuid",
  "name": "string"
}
```

#### `channel_updated`

```json id="u9l2d4"
{
  "type": "channel_updated",
  "server_id": "uuid",
  "channel_id": "uuid",
  "name": "string"
}
```

#### `channel_deleted`

```json id="n6f8k1"
{
  "type": "channel_deleted",
  "server_id": "uuid",
  "channel_id": "uuid"
}
```

---

### Message events

#### `message_sent`

```json id="w2e6c3"
{
  "type": "message_sent",
  "server_id": "uuid",
  "channel_id": "uuid",
  "message_id": "uuid",
  "user_id": "uuid",
  "username": "string",
  "content": "string",
  "created_at": "date"
}
```

#### `message_updated`

```json id="q5h1v7"
{
  "type": "message_updated",
  "server_id": "uuid",
  "channel_id": "uuid",
  "message_id": "uuid",
  "content": "string"
}
```

#### `message_deleted`

```json id="z4b8n2"
{
  "type": "message_deleted",
  "server_id": "uuid",
  "channel_id": "uuid",
  "message_id": "uuid"
}
```

---

### Presence events

#### `presence_snapshot`

Sent when the client subscribes to a server.

```json id="m8t2c5"
{
  "type": "presence_snapshot",
  "server_id": "uuid",
  "user_ids": ["uuid"]
}
```

#### `user_online`

```json id="x7p3k9"
{
  "type": "user_online",
  "server_id": "uuid",
  "user_id": "uuid"
}
```

#### `user_offline`

```json id="d2n9f6"
{
  "type": "user_offline",
  "server_id": "uuid",
  "user_id": "uuid"
}
```

---

### Typing events

#### `typing_start`

```json id="s6j4v1"
{
  "type": "typing_start",
  "server_id": "uuid",
  "channel_id": "uuid",
  "user_id": "uuid",
  "username": "string"
}
```

Typing is temporary and disappears automatically after a few seconds.

---

## Presence behavior

* A user is online if at least one tab is connected
* Multiple tabs are handled correctly
* Events:

  * first connection → `user_online`
  * last connection → `user_offline`

---

## Typing behavior

* The client sends typing events regularly (not every keystroke)
* The server forwards them
* The frontend removes them automatically after a short delay

---

## Reconnection (frontend)

The client reconnects automatically if the connection is lost.

Delays:

* 1s → 2s → 4s → 8s → 16s → 30s max

Before reconnecting:

* the client checks if the token is still valid
* if not, the user is redirected to login

After reconnect:

* subscriptions are restored automatically
* pending messages are sent