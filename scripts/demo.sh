#!/bin/sh
set -eu

log_file="$(mktemp)"
SERVE=1 cargo run --quiet -- data/client-inbox.json /dev/null >"$log_file" 2>&1 &
app_pid=$!
cleanup() {
  kill "$app_pid" 2>/dev/null || true
  wait "$app_pid" 2>/dev/null || true
  rm -f "$log_file"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM

ready=0
for attempt in $(seq 1 50); do
  if curl -fsS http://127.0.0.1:8080/health >/dev/null 2>&1; then
    ready=1
    break
  fi
  sleep 0.2
done
if [ "$ready" -ne 1 ]; then
  cat "$log_file"
  echo "The local API did not become ready." >&2
  exit 1
fi

clear
printf '\033]0;Kelvin Inbox local demo\007'
printf 'KELVIN INBOX TRIAGE — LOCAL DEMO\n\n'
cat "$log_file"
printf '\nANALYTICS SUMMARY\n'
curl -fsS http://127.0.0.1:8080/v1/analytics/summary | python3 -c 'import json,sys; d=json.load(sys.stdin); print("Messages processed: {}".format(d["message_count"])); print("Flagged for review: {}".format(d["review_count"])); print("Categories:"); [print("  {}: {}".format(x["category"], x["count"])) for x in d["categories"]]'
printf '\nOPENRPC METHODS\n'
curl -fsS http://127.0.0.1:8080/openrpc.json | python3 -c 'import json,sys; d=json.load(sys.stdin); print("OpenRPC {}".format(d["openrpc"])); [print("  {}".format(x["name"])) for x in d["methods"]]'
printf '\nThis demo uses deterministic rules; no model calls or emails are sent.\n'
printf 'Press Ctrl-C to stop the demo.\n'
while :; do sleep 1; done
