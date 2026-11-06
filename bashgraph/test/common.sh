#!/usr/bin/env bash
APP="${APP:-myapp}"
ENV="${ENV:-staging}"

log() {
    echo "[$(date +%H:%M:%S)] $*"
}

die() {
    log "ERROR: $*" >&2
    exit 1
}

require_cmd() {
    command -v "$1" >/dev/null || die "missing command: $1"
}
