# The session stream

How a client (COMMAND's Log, the node's own page) watches and types into a conversation on a node: a plain
WebSocket with one JSON message per frame. The routes are in [README.md](README.md).

## Connecting

- `GET /hub`, upgraded to a WebSocket.
- The rig key: `Authorization: Bearer <key>`, or `?access_token=<key>` (a browser cannot set the header).
- Without a valid key the upgrade gets 401 with an empty body. A wrong host gets 400 first.
- Every message is one JSON text frame. The node accepts messages up to 128 KB.

## Calls (client to node)

Each call may carry an `id` of any JSON value. The node answers every call with `{"done": <id>}`, or with
`{"done": <id>, "error": "<words>"}`. The words are written for the member to read.

```json
{"call":"attach","id":1,"session":"<id>","fromOffset":0}
{"call":"input","id":2,"session":"<id>","base64":"aGVsbG8N"}
{"call":"resize","id":3,"session":"<id>","cols":120,"rows":30}
```

- `attach`: starts the session's output from `fromOffset` (0 replays what the node kept). Events for that session flow after the answer. A second attach to the
  same session on the same connection replaces the first. There is no detach; closing the connection detaches.
- `input`: what the member typed. Standard base64, at most 64 KB after decoding.
- `resize`: the terminal's size. `cols` from 1 to 1000 and `rows` from 1 to 500.
- Anything else: `That message is not a call this node knows.`

## Events (node to client)

```json
{"event":"output","session":"<id>","generation":1,"offset":0,"base64":"..."}
{"event":"exited","session":"<id>","exitCode":0}
{"event":"lagged","session":"<id>"}
```

- `output`: at most 64 KB of raw terminal bytes. `generation` counts the starts of the session (a resume is the next one); `offset` is the place of the first byte in that start's output.
- `exited`: once per start, after the output before it. `exitCode` is null when not known.
- `lagged`: the connection fell more than 4 MB behind; the attachment is dropped until the client attaches
  again with its next expected offset.

## A revoked rig

The rig is checked again on a call when the last check is older than 30 seconds. When it
no longer holds, the call is answered with
`This rig's key is no longer accepted by this node; the connection was closed.` and the connection closes.

## Not here

- On Windows the terminal asks where the cursor is when a session starts. The node answers that once itself.
  The question stays in the kept bytes, so a terminal page that replays from offset 0 may answer it again.
  Not seen to cause harm; Linux does not ask.
