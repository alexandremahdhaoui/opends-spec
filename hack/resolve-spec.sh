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

MODULE="${1:?module path required}"
SPEC_REL="${2:?spec path within module required}"
DEST="${3:-.forge/spec-cache}"

die() { echo "resolve-spec: $*" >&2; exit 1; }

find_workspace_file() {
    dir=$(pwd)
    while [ "$dir" != "/" ]; do
        if [ -f "$dir/workspace.yaml" ]; then
            printf '%s\n' "$dir/workspace.yaml"
            return 0
        fi
        dir=$(dirname "$dir")
    done
    return 1
}

WS_FILE=$(find_workspace_file) || die "no workspace.yaml found walking up from $(pwd)"
WS_DIR=$(dirname "$WS_FILE")

read_module_key() {
    key="$1"
    awk -v mod="$MODULE" -v key="$key" '
        $0 ~ "^  " mod ":[[:space:]]*$" { inblock = 1; next }
        inblock && /^  [^ ]/            { inblock = 0 }
        inblock && $1 == key ":"        { print $2; exit }
    ' "$WS_FILE"
}

LOCAL_PATH=$(read_module_key "path")
VERSION=$(read_module_key "version")

mkdir -p "$DEST"
BASENAME=$(basename "$SPEC_REL")

if [ -n "$LOCAL_PATH" ] && [ -d "$WS_DIR/$LOCAL_PATH" ]; then
    SRC="$WS_DIR/$LOCAL_PATH/$SPEC_REL"
    [ -f "$SRC" ] || die "workspace.yaml maps $MODULE to $LOCAL_PATH but $SRC is missing"

    cp "$SRC" "$DEST/$BASENAME"
    printf 'source=local\npath=%s\nresolved=%s\n' \
        "$SRC" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$DEST/.source"
    echo "resolve-spec: $MODULE -> local $SRC"
    exit 0
fi

[ -n "$VERSION" ] || die "$MODULE has no local path and no version tag in workspace.yaml"

OWNER_REPO=$(printf '%s\n' "$MODULE" | sed 's|^github.com/||')

TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT

git clone --quiet --depth 1 --branch "$VERSION" \
    "git@github.com:$OWNER_REPO.git" "$TMP/repo" 2>/dev/null \
    || die "fetching $MODULE at $VERSION failed. Is the tag pushed?"

[ -f "$TMP/repo/$SPEC_REL" ] || die "$SPEC_REL not found in $MODULE at $VERSION"

cp "$TMP/repo/$SPEC_REL" "$DEST/$BASENAME"
printf 'source=remote-ssh\nrepo=git@github.com:%s.git\nversion=%s\nresolved=%s\n' \
    "$OWNER_REPO" "$VERSION" "$(date -u +%Y-%m-%dT%H:%M:%SZ)" > "$DEST/.source"
echo "resolve-spec: $MODULE -> remote ssh $OWNER_REPO@$VERSION"
