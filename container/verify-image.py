#!/usr/bin/env python3
"""Inspect classic Docker exports and produce a fixed-compression OCI archive."""
import gzip
import hashlib
import io
import json
from pathlib import Path
import sys
import tarfile

from image_layers import EPOCH, apply_layer, clamp_layer, describe_layer


MAX_BYTES = 512 * 1024 * 1024
LAYER = "application/vnd.oci.image.layer.v1.tar"
IMAGE = "application/vnd.oci.image.manifest.v1+json"
INDEX = "application/vnd.oci.image.index.v1+json"


def digest(data):
    return "sha256:" + hashlib.sha256(data).hexdigest()


def encode(data):
    return json.dumps(data, sort_keys=True, separators=(",", ":")).encode()


def blob_path(identity):
    return "blobs/" + identity.replace(":", "/")


def read_blob(archive, descriptor):
    identity = descriptor["digest"]
    data = archive.extractfile(blob_path(identity)).read()
    if digest(data) != identity or len(data) != descriptor["size"]:
        raise ValueError(f"blob mismatch {identity}")
    return data


def write_manifest(path, records):
    with path.open("wb") as stream:
        for record in records:
            stream.write(encode(record) + b"\n")


def append(archive, name, data):
    info = tarfile.TarInfo(name)
    info.mode = 0o644
    info.size = len(data)
    archive.addfile(info, io.BytesIO(data))


def normalized_layer(data, directory, number):
    original = describe_layer(data)
    normalized = clamp_layer(data)
    records = describe_layer(normalized)
    # Check the transform itself, including all non-time PAX keys and whiteouts.
    def without_times(items):
        return [dict({key: value for key, value in item.items() if key not in ("mtime", "pax")},
                     pax={key: value for key, value in item.get("pax", {}).items() if key != "mtime"})
                for item in items]
    if without_times(original) != without_times(records):
        raise ValueError(f"layer {number} normalization changed non-time metadata")
    write_manifest(directory / f"layer-{number:02}.jsonl", records)
    return normalized, records


def export_image(source, directory, tag):
    if source.stat().st_size > MAX_BYTES:
        raise ValueError("Docker archive exceeds the production size bound")
    directory.mkdir()
    filesystem = {}
    with (tarfile.open(source) as archive,
          tarfile.open(directory / "runtime.oci.tar", "w", format=tarfile.PAX_FORMAT) as out,
          tarfile.open(directory / "load.docker.tar", "w", format=tarfile.PAX_FORMAT) as local):
        index = json.load(archive.extractfile("index.json"))
        [entry] = index["manifests"]
        if entry["mediaType"] != IMAGE or set(entry.get("annotations", ())) - {
            "io.containerd.image.name", "org.opencontainers.image.ref.name"
        }:
            raise ValueError("unexpected manifest or metadata; attestations are not stripped")
        raw_manifest = read_blob(archive, entry)
        manifest = json.loads(raw_manifest)
        config = json.loads(read_blob(archive, manifest["config"]))
        raw_ids = config["rootfs"]["diff_ids"]
        if config["created"] != "2026-11-24T12:15:10Z":
            raise ValueError(f"unexpected BuildKit epoch {EPOCH}")
        if raw_ids != [layer["digest"] for layer in manifest["layers"]]:
            raise ValueError("uncompressed layer digests differ from config")

        layers = []
        diff_ids = []
        written = set()
        for number, descriptor in enumerate(manifest["layers"], 1):
            if descriptor["mediaType"] != LAYER:
                raise ValueError("expected classic Docker's uncompressed layer")
            data, records = normalized_layer(read_blob(archive, descriptor), directory, number)
            apply_layer(filesystem, records)
            diff_id = digest(data)
            diff_ids.append(diff_id)
            compressed = gzip.compress(data, compresslevel=6, mtime=0)
            identity = digest(compressed)
            if diff_id not in written:
                append(local, blob_path(diff_id), data)
                append(out, blob_path(identity), compressed)
                written.add(diff_id)
            layers.append(dict(descriptor, mediaType=LAYER + "+gzip",
                               digest=identity, size=len(compressed)))
        config["rootfs"]["diff_ids"] = diff_ids
        config_bytes = encode(config)
        config_id = digest(config_bytes)
        config_descriptor = dict(manifest["config"], digest=config_id, size=len(config_bytes))
        append(local, blob_path(config_id), config_bytes)
        append(local, "manifest.json", encode([{
            "Config": blob_path(config_id), "RepoTags": [tag],
            "Layers": [blob_path(layer_id) for layer_id in diff_ids]
        }]))
        append(out, blob_path(config_id), config_bytes)
        packed_manifest = encode(dict(manifest, config=config_descriptor, layers=layers))
        identity = digest(packed_manifest)
        append(out, blob_path(identity), packed_manifest)
        packed_index = encode({"schemaVersion": 2, "mediaType": INDEX, "manifests": [{
            "mediaType": IMAGE, "digest": identity, "size": len(packed_manifest),
            "platform": {"os": "linux", "architecture": "amd64"}
        }]})
        append(out, "index.json", packed_index)
        append(out, "oci-layout", b'{"imageLayoutVersion":"1.0.0"}')
    (directory / "config.json").write_bytes(config_bytes)
    write_manifest(directory / "filesystem.jsonl", (filesystem[key] for key in sorted(filesystem)))
    with (directory / "runtime.oci.tar").open("rb") as stream:
        archive_digest = hashlib.file_digest(stream, "sha256").hexdigest()
    (directory / "identity.json").write_bytes(encode({
        "config": config_id, "oci_manifest": identity,
        "oci_index": digest(packed_index), "oci_tar": archive_digest,
        "diff_ids": diff_ids, "compressed_layers": [layer["digest"] for layer in layers]
    }) + b"\n")


if __name__ == "__main__":
    if len(sys.argv) != 4:
        sys.exit("usage: verify-image.py DOCKER_ARCHIVE NEW_OUTPUT_DIR LOAD_TAG")
    export_image(Path(sys.argv[1]), Path(sys.argv[2]), sys.argv[3])
