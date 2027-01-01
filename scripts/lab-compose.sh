#!/usr/bin/env bash
# Sourced from the repository root by the verification scripts.
lab_project() {
    if [[ "${ISHIZUE_RELEASE_LAB:-}" == 1 ]]; then
        printf '%s\n' ishizue-release-lab
    else
        printf '%s\n' arumbral-phase2a-lab
    fi
}

lab_compose() {
    if [[ "${ISHIZUE_RELEASE_LAB:-}" == 1 ]]; then
        docker compose --project-name "$(lab_project)" \
            -f compose.yaml -f compose.observability.yaml -f compose.release-candidates.yaml "$@"
    else
        docker compose "$@"
    fi
}

lab_observability_compose() {
    if [[ "${ISHIZUE_RELEASE_LAB:-}" == 1 ]]; then
        lab_compose "$@"
    else
        docker compose -f compose.yaml -f compose.observability.yaml "$@"
    fi
}
