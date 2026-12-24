#!/bin/sh

# Copyright 2026 Alexandre Mahdhaoui
#
# Licensed under the Apache License, Version 2.0 (the "License");
# you may not use this file except in compliance with the License.
# You may obtain a copy of the License at
#
#     http://www.apache.org/licenses/LICENSE-2.0
#
# Unless required by applicable law or agreed to in writing, software
# distributed under the License is distributed on an "AS IS" BASIS,
# WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
# See the License for the specific language governing permissions and
# limitations under the License.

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
