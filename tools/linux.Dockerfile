# ConvX build environment based on CutOut. Build on Linux x64.
FROM ubuntu:22.04

ENV DEBIAN_FRONTEND=noninteractive
# Match the Node line the lockfiles were produced with.
ENV NODE_VERSION=v22.22.3

RUN apt-get update && apt-get install -y --no-install-recommends \
      python3 build-essential curl wget file pkg-config ca-certificates git \
      libssl-dev \
      libgtk-3-dev libwebkit2gtk-4.1-dev libayatana-appindicator3-dev \
      libsoup-3.0-dev libjavascriptcoregtk-4.1-dev librsvg2-dev \
      libxdo-dev patchelf xz-utils \
      rpm cpio libfuse2 \
    && rm -rf /var/lib/apt/lists/*

# Ubuntu 22.04's nodejs is far too old for Vite 8, so take the official tarball.
RUN curl -fsSL "https://nodejs.org/dist/${NODE_VERSION}/node-${NODE_VERSION}-linux-x64.tar.xz" \
      | tar -xJ -C /usr/local --strip-components=1 \
    && node --version && npm --version

RUN curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \
      | sh -s -- -y --default-toolchain stable --profile minimal
ENV PATH=/root/.cargo/bin:/usr/local/bin:$PATH

# AppImage bundling downloads linuxdeploy itself; do not rely on FUSE in a
# container (the build script also exports APPIMAGE_EXTRACT_AND_RUN=1).
ENV APPIMAGE_EXTRACT_AND_RUN=1

WORKDIR /src
