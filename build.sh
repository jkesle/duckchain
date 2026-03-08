#!/bin/sh

cargo xtask bundle duckchain --release
cargo build --release