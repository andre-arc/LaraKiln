#!/bin/sh
# Stands in for `php` in CI: prints the route:list --json recorded from the PHP Chirper app.
cat "$(dirname "$0")/chirper-routes.json"
