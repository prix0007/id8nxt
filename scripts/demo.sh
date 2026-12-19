#!/bin/sh
set -eu

output_file="$(mktemp)"
log_file="$(mktemp)"
tail_pid=
clear
printf '\033]0;Kelvin Inbox processing demo\007'
printf 'KELVIN INBOX TRIAGE — LOCAL PROCESSING DEMO\n'
printf 'Running the 24-message sample with deterministic rules.\n\n'
SHOW_PROGRESS=1 DEMO_STEP_DELAY_MS=80 SERVE=1 cargo run --quiet -- data/client-inbox.json "$output_file" >"$log_file" 2>&1 &
app_pid=$!
tail -f "$log_file" &
tail_pid=$!
cleanup() {
  if [ -n "$tail_pid" ]; then
    kill "$tail_pid" 2>/dev/null || true
  fi
  kill "$app_pid" 2>/dev/null || true
  wait "$app_pid" 2>/dev/null || true
  rm -f "$output_file" "$log_file"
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

printf '\nANALYTICS SUMMARY\n'
curl -fsS http://127.0.0.1:8080/v1/analytics/summary | python3 -c 'import json,sys; d=json.load(sys.stdin); print("Messages processed: {}".format(d["message_count"])); print("Flagged for review: {}".format(d["review_count"])); print("Categories:"); [print("  {}: {}".format(x["category"], x["count"])) for x in d["categories"]]'
printf '\nOPENRPC METHODS\n'
curl -fsS http://127.0.0.1:8080/openrpc.json | python3 -c 'import json,sys; d=json.load(sys.stdin); print("OpenRPC {}".format(d["openrpc"])); [print("  {}".format(x["name"])) for x in d["methods"]]'
printf '\nThis run uses deterministic rules; no model calls or emails are sent.\n'
printf 'Press Ctrl-C to stop the demo.\n'
while :; do sleep 1; done
