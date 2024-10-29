# Specify versions
ARG RUST_VERSION=1.82.0
ARG DEBIAN_VERSION=bookworm

# Get base image
FROM --platform=linux/amd64 rust:${RUST_VERSION}-${DEBIAN_VERSION}

# Install clippy
RUN rustup component add clippy
RUN rustup component add rustfmt