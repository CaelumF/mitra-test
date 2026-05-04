#!/bin/bash
# Helper script for importing into Mitra
# Usage: ./import.sh [local_username]

USER_ARG=$1

DIR="$(dirname "$0")"

process_user() {
  local handle="$1"
  [ -n "$handle" ] || return
  
  local actor_file="$DIR/$handle.actor.json"
  
  # Group files by handle to ensure concurrency is per user
  for f in "$DIR/$handle".outbox.json; do
    [ -e "$f" ] || continue
    
    # Extract actor ID from the file
    local actor
    actor=$(grep -o '"id": "[^"]*/outbox"' "$f" | head -n1 | sed 's/"id": "//;s/\/outbox"//')

    if [ -z "$USER_ARG" ]; then
      echo "--- Importing user $handle (Actor: $actor) ---"
      if [ -f "$actor_file" ]; then
         echo "Importing actor profile for $handle"
         mitra import-object "$actor_file" --no-fetch --local 2>/dev/null || true
      fi
      mitra import-posts "$actor" "$f"
    else
      echo "--- Importing posts from $handle into local user $USER_ARG ---"
      mitra import-posts "$USER_ARG" "$f"
    fi
  done
}

export -f process_user
export USER_ARG
export DIR

# Find all unique handles and process 100 of them at a time
find "$DIR" -maxdepth 1 -name "*.outbox.json" | \
  sed "s|.*/||; s/\.outbox\.json$//" | \
  sort -u | \
  xargs -n 1 -P 50 bash -c 'process_user "$1"' _
