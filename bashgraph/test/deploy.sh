#!/usr/bin/env bash
set -euo pipefail

source common.sh

build() {
    log "Building $APP"
    git rev-parse --short HEAD > VERSION
    docker build -t "$APP:$(cat VERSION)" .
}

test_app() {
    log "Running tests"
    cargo test --quiet || die "tests failed"
}

push() {
    log "Pushing image"
    docker push "$APP:$(cat VERSION)"
}

deploy() {
    log "Deploying to $ENV"
    ./scripts/migrate.sh "$ENV"
    kubectl set image "deployment/$APP" "$APP=$APP:$(cat VERSION)"
    kubectl rollout status "deployment/$APP" | tee rollout.log
}

main() {
    require_cmd docker
    require_cmd kubectl
    build
    test_app
    push
    deploy
    log "Done"
}

main "$@"
