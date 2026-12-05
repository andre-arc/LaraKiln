#!/bin/sh
# End-to-end codegen check: generate the Chirper fixture into Laravel's real Rust skeleton,
# do the wiring larakiln-codegen.md asks for, then build. Usage: codegen-compile.sh <larakiln-binary> <skeleton-dir>
set -eu
larakiln=$1
app=$2
fixtures=$(cd "$(dirname "$0")/../../tool/tests/fixtures" && pwd)
inv=$(mktemp -d)/inventory.json

"$larakiln" audit "$fixtures/chirper" --out "$inv" --php "$fixtures/fake-php.sh"
"$larakiln" codegen "$inv" --rust "$app"

# Wiring, as listed in larakiln-codegen.md.
cd "$app"
printf 'pub mod chirps;\npub mod closures;\n' >> src/http/handlers/mod.rs
printf 'pub mod ported;\n' >> src/routes/mod.rs
printf 'pub mod policies;\n' >> src/lib.rs
printf 'mod chirp;\npub use chirp::Chirp;\n' >> src/models/mod.rs
# The generated routes replace the skeleton's own `/` route.
sed -i 's|    route.get("/", welcome::show);|    crate::routes::ported::routes(route);|; /use crate::http::handlers::welcome;/d' src/routes/web.rs
grep -q 'ported::routes(route)' src/routes/web.rs
