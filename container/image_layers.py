"""Canonical layer metadata, including Docker whiteouts."""
from decimal import Decimal
import hashlib
import io
import posixpath
import tarfile


EPOCH = 1795522510


def describe_layer(data):
    records = []
    with tarfile.open(fileobj=io.BytesIO(data), mode="r:") as layer:
        for member in layer:
            path = posixpath.normpath(member.name)
            item = {
                "path": path,
                "type": member.type.decode(),
                "mode": member.mode,
                "uid": member.uid,
                "gid": member.gid,
                "uname": member.uname,
                "gname": member.gname,
                "mtime": member.pax_headers.get("mtime", member.mtime),
            }
            if member.isreg():
                item["sha256"] = hashlib.file_digest(layer.extractfile(member), "sha256").hexdigest()
            if member.issym() or member.islnk():
                item["target"] = member.linkname
            if member.isdev():
                item["device"] = [member.devmajor, member.devminor]
            if member.pax_headers:
                item["pax"] = member.pax_headers
            records.append(item)
    return records


def apply_layer(filesystem, records):
    for item in records:
        path = item["path"]
        parent, name = posixpath.split(path)
        if name == ".wh..wh..opq":
            prefix = parent + "/" if parent else ""
            for removed in tuple(key for key in filesystem if key.startswith(prefix)):
                del filesystem[removed]
        elif name.startswith(".wh."):
            target = posixpath.join(parent, name[4:])
            for removed in tuple(key for key in filesystem
                                 if key == target or key.startswith(target + "/")):
                del filesystem[removed]
    for item in records:
        if not posixpath.basename(item["path"]).startswith(".wh."):
            filesystem[item["path"]] = item


def clamp_layer(data):
    """Normalize a classic Docker layer without merging or dropping entries."""
    output = io.BytesIO()
    changed = False
    with (tarfile.open(fileobj=io.BytesIO(data), mode="r:") as source,
          tarfile.open(fileobj=output, mode="w", format=tarfile.PAX_FORMAT) as target):
        for member in source:
            timestamp = member.pax_headers.get("mtime", member.mtime)
            if Decimal(str(timestamp)) > EPOCH:
                changed = True
                member.mtime = EPOCH
                if "mtime" in member.pax_headers:
                    member.pax_headers["mtime"] = str(EPOCH)
            target.addfile(member, source.extractfile(member) if member.isreg() else None)
    return output.getvalue() if changed else data
