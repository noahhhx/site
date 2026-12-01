---
name: release
description: Cut a release of this site so a new container image is pushed to ghcr.io/noahhhx/site. Use when asked to release, tag, publish, or push a new image.
---

# Releasing the site

Publishing a GitHub release triggers `.github/workflows/release.yml`. That workflow
builds the Dockerfile and pushes `ghcr.io/noahhhx/site:<version>` and `:latest`.
Tags use the format `vX.Y.Z`. The workflow drops the `v` from the image tag.

## Steps

1. **Check the state.** `main` must be clean and match `origin/main`:

   ```sh
   git fetch --tags -q
   git status -sb
   git log --oneline "$(git tag --sort=-v:refname | head -1)"..origin/main
   ```

   If there are no new commits since the last tag, stop and tell the user.
   If the user has unpushed commits, ask before pushing them.

2. **Wait for CI on the commit you will release.** The `Build` workflow runs on
   every push to `main`:

   ```sh
   gh run list -w Build -b main -L 1
   gh run watch <run-id> --exit-status
   ```

   If it fails, stop and report the failure. Don't release.

3. **Pick the next version.** Bump the patch number of the latest tag
   (`git tag --sort=-v:refname | head -1`), unless the user asks for another version.

4. **Create the release:**

   ```sh
   gh release create vX.Y.Z --target main --title vX.Y.Z --generate-notes
   ```

   Set `--target` to `main` or a **full** 40-character SHA. The API rejects a
   short SHA (HTTP 422: "target_commitish is invalid").

5. **Watch the run for this release.** Filter by the new tag so you don't pick
   up an older run:

   ```sh
   gh run list -w Release -L 5 --json databaseId,headBranch \
     -q '.[] | select(.headBranch=="vX.Y.Z") | .databaseId'
   gh run watch <run-id> --exit-status
   gh run view <run-id> --log | grep -m2 -oE 'ghcr.io/noahhhx/site:[^" ]+'
   ```

6. **Report** the release URL and the image tags that were pushed.
