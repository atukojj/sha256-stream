# Verifying CSV exports

The digest printed by this tool has the same shape as `sha256sum` output, so a
manifest of exports can be checked with familiar commands.

## Write a manifest

```
for file in exports/*.csv; do
  sha256-stream "$file" >> exports.sha256
done
```

## Check it later

```
sha256sum -c exports.sha256
```

Two notes from using this on real exports:

- The chunk size only changes read performance; the digest never depends on it.
- A file that is still being written produces a digest of the partial content,
  so close or copy it first.
