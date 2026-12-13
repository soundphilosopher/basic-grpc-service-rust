#!/usr/bin/env bash
# End-to-end test: start the server, call every RPC with grpcurl, assert with jq.
# Run via `mise run test:e2e` (provides grpcurl, jq, GRPC_ADDR, GRPCURL_FLAGS).
set -euo pipefail

: "${GRPC_ADDR:=127.0.0.1:50443}"
: "${GRPC_SERVICE:=basic.v1.BasicService}"
# shellcheck disable=SC2206
FLAGS=(${GRPCURL_FLAGS:--insecure})
BIN=./target/debug/basic-grpc-service-rust
LOG=$(mktemp)

pass=0 fail=0
ok()   { echo "  ✓ $1"; pass=$((pass + 1)); }
bad()  { echo "  ✗ $1"; fail=$((fail + 1)); }
check() { # check <description> <jq-filter> <json>
  if jq -e "$2" >/dev/null 2>&1 <<<"$3"; then ok "$1"; else bad "$1"; echo "$3" | head -20; fi
}
call() { grpcurl "${FLAGS[@]}" "$@"; }

cleanup() {
  [[ -n "${PID:-}" ]] && kill "$PID" 2>/dev/null && wait "$PID" 2>/dev/null || true
  if ((fail > 0)); then echo "--- server log ---"; cat "$LOG"; fi
  rm -f "$LOG"
}
trap cleanup EXIT

if call "$GRPC_ADDR" list >/dev/null 2>&1; then
  echo "error: something is already listening on $GRPC_ADDR — stop it first" >&2
  exit 1
fi

echo "▶ starting server on $GRPC_ADDR"
"$BIN" >"$LOG" 2>&1 &
PID=$!
for _ in $(seq 1 50); do
  call "$GRPC_ADDR" list >/dev/null 2>&1 && break
  kill -0 "$PID" 2>/dev/null || { echo "server exited"; cat "$LOG"; exit 1; }
  sleep 0.2
done

echo "▶ reflection"
services=$(call "$GRPC_ADDR" list)
grep -qx "$GRPC_SERVICE" <<<"$services" && ok "lists $GRPC_SERVICE" || bad "lists $GRPC_SERVICE"
methods=$(call "$GRPC_ADDR" list "$GRPC_SERVICE")
for m in Hello Talk Background; do
  grep -qx "$GRPC_SERVICE.$m" <<<"$methods" && ok "exposes $m" || bad "exposes $m"
done

echo "▶ Hello (unary)"
out=$(call -d '{"message":"e2e"}' "$GRPC_ADDR" "$GRPC_SERVICE/Hello")
check "greeting is 'Hello, e2e!'"   '.cloudEvent.protoData.greeting == "Hello, e2e!"' "$out"
check "cloudevent specVersion 1.0"  '.cloudEvent.specVersion == "1.0"' "$out"
check "cloudevent type io.basic.hello" '.cloudEvent.type == "io.basic.hello"' "$out"
check "cloudevent id is a UUID"     '.cloudEvent.id | test("^[0-9a-f-]{36}$")' "$out"

echo "▶ Talk (bidirectional stream)"
out=$(call -d @ "$GRPC_ADDR" "$GRPC_SERVICE/Talk" <<'EOM' | jq -s .
{"message": "Hello"}
{"message": "How are you?"}
{"message": "Goodbye"}
EOM
)
check "3 requests → 3 answers"      'length == 3' "$out"
check "every answer non-empty"      'all(.[]; .answer | length > 0)' "$out"

echo "▶ Background (server stream)"
n=3
out=$(call -d "{\"processes\": $n}" "$GRPC_ADDR" "$GRPC_SERVICE/Background" | jq -s 'map(.cloudEvent.protoData)')
check "1 start + $n updates + 1 final = $((n + 2)) messages" "length == $((n + 2))" "$out"
check "first state is STATE_PROCESS" '.[0].state == "STATE_PROCESS"' "$out"
check "last state is STATE_COMPLETE" '.[-1].state == "STATE_COMPLETE"' "$out"
check "final has $n responses"       ".[-1].responses | length == $n" "$out"
check "final has completedAt"        '.[-1].completedAt != null' "$out"

echo "▶ errors"
if call -d '{"nope":1}' "$GRPC_ADDR" "$GRPC_SERVICE/Hello" >/dev/null 2>&1; then
  bad "unknown field is rejected"
else
  ok "unknown field is rejected"
fi

echo
echo "passed: $pass  failed: $fail"
((fail == 0))
