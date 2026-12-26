#!/bin/bash
# WasmEdge is built with the `standalone` feature, which downloads a prebuilt
# archive, so no system WasmEdge installation is required (unlike Windows).

# Install a protoc (>=3.15 required for proto3 optional fields used by containerd-client 0.8+)
brew install protobuf

# WAMR builds its C core with CMake
brew install cmake