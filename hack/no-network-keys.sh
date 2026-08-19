#!/bin/sh
set -eu

SPEC=spec/opends.v1.yaml

BANNED='host|port|url|uri|endpoint|proxy|token|allowlist|allowed_hosts|session|api_key|server|timeout_http'

if grep -inE "name:.*($BANNED)" "$SPEC"; then
    echo "" >&2
    echo "opends needs no network. A config key naming a host or a port or a" >&2
    echo "token means something is about to open a socket." >&2
    echo "" >&2
    echo "If a key above is a false positive, rename it." >&2
    exit 1
fi

echo "no network keys in $SPEC"
