# Tauri Build Environment
# Note: This Dockerfile is primarily for CI/CD builds, not for running the desktop app
# Tauri apps need a display server to run, so Docker is mainly used for building

FROM rust:1.92-slim-bookworm AS builder

WORKDIR /app

# Install system dependencies for Tauri build
RUN apt-get update && apt-get install -y \
    # Build essentials
    build-essential \
    pkg-config \
    curl \
    wget \
    # GTK and WebKit dependencies
    libgtk-3-dev \
    libwebkit2gtk-4.1-dev \
    libayatana-appindicator3-dev \
    librsvg2-dev \
    # Additional dependencies
    libssl-dev \
    libsoup-3.0-dev \
    javascriptcoregtk-4.1-dev \
    # Node.js
    && curl -fsSL https://deb.nodesource.com/setup_22.x | bash - \
    && apt-get install -y nodejs \
    && rm -rf /var/lib/apt/lists/*

# Install Tauri CLI
RUN cargo install tauri-cli

# Copy frontend package files
COPY package.json package-lock.json* ./

# Install frontend dependencies
RUN npm ci

# Copy Rust manifests
COPY src-tauri/Cargo.toml src-tauri/Cargo.lock* ./src-tauri/

# Create dummy files to cache Rust dependencies
RUN mkdir -p src-tauri/src && \
    echo "fn main() {}" > src-tauri/src/main.rs && \
    echo "pub fn run() {}" > src-tauri/src/lib.rs && \
    cd src-tauri && cargo build --release && \
    rm -rf src

# Copy all source files
COPY . .

# Build the frontend
RUN npm run build

# Build Tauri app (Linux binary)
RUN cd src-tauri && cargo build --release

# The built binary will be at src-tauri/target/release/confetti
# For actual distribution, you would extract this binary or create packages

# Runtime stage for testing (requires display server)
FROM debian:bookworm-slim AS runtime

WORKDIR /app

# Install runtime dependencies
RUN apt-get update && apt-get install -y \
    libgtk-3-0 \
    libwebkit2gtk-4.1-0 \
    libayatana-appindicator3-1 \
    && rm -rf /var/lib/apt/lists/*

# Copy the built binary
COPY --from=builder /app/src-tauri/target/release/confetti /app/confetti

# Note: Running this container requires X11 forwarding or a virtual display
# Example: docker run -e DISPLAY=$DISPLAY -v /tmp/.X11-unix:/tmp/.X11-unix confetti-legacy

CMD ["./confetti"]
