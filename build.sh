#!/bin/sh

set -ex

wasm-pack build --target web

echo "http://127.0.0.1:8000"

http