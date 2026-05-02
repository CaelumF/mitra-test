```bash
for f in toImport/out/*.outbox.json; do
  # extract the actor from the outbox itself
  actor=$(jq -r '.orderedItems[0].actor' "$f")
  echo "Running cargo run -- import-posts $actor $f"
  cargo run -- import-posts "$actor" "$f" || echo "FAILED: $f"
done
```