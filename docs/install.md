# Install and rebuild ASL

## Native build

Follow the [README quickstart](../README.md#install-and-run) for the native command adapter. For the pure Rust library, run `cargo build --locked`. That build uses no independent Shirudo checkout. The shell tools require the release adapter built with `native-shirudo`.

## Docker

Use Bash, Git, curl, GNU coreutils, Docker Engine and Docker Buildx on a Linux amd64 host. The build downloads pinned Git and image inputs. The package downloader tries the Ubuntu mirror and the dated Ubuntu snapshot, accepting only bytes matching the checked-in SHA-256 inventory. Keep the bundle for future rebuilds.

```bash
git clone https://github.com/DaronPopov/agent-security-layer.git
cd agent-security-layer
bundle="$PWD/target/asl-packages"
mkdir -p "$PWD/target"
container/prepare-packages.sh "$bundle"
```

The downloader expects a new bundle directory. If it reports an unavailable locked package, obtain a verified copy of the bundle or retry acquisition using a new directory.

Build the production image from committed `HEAD`.

```bash
(
  set -euo pipefail
  image=asl:local-production
  bundle="$PWD/target/asl-packages"

  git archive --format=tar HEAD |
    docker buildx build --no-cache --load \
      --platform linux/amd64 --network=host \
      --target production \
      --build-context "packages=$bundle" \
      --build-arg SOURCE_DATE_EPOCH=1795522510 \
      -f container/Dockerfile -t "$image" -

  ASL_PRODUCTION_IMAGE="$image" container/run.sh production authority observe
  bash container/test.sh "$image"
)
```

Build networking is separate from execution. The launcher runs the image with the stock confinement and resource ceilings described in [container deployment](architecture/container.md).

### Replace an old local image

`docker image ls asl` shows the local tags. If you want to remove the test image before repeating the build, run `docker image rm asl:local-production`. Docker can reject removal if a container still references the image. The `--no-cache` build already reruns the build steps, so cache pruning is unnecessary.

### Replay canonical OCI archives

Use the existing exporter for three independent no-cache solves per target. It also needs Python 3 and jq. Its output directory must be new, and the script expects its fixed `asl:pass131-<target>-{raw,release}-<n>` tags to be free. Check disk space for the intermediate layers and archives.

```bash
out=$(mktemp -d)
bundle="$PWD/target/asl-packages"
container/reproduce.sh HEAD "$bundle" "$out/production" production
container/reproduce.sh HEAD "$bundle" "$out/qualification" qualification
```

The exporter compares canonical layer inventories, digests, config, manifest, index and the complete OCI archive. See the [qualification summary](qualification.md) for measured scope and the separate memory-lock image.
