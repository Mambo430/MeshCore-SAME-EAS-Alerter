# Multi-stage build for MeshCore SAME/EAS Alerter
# Stage 1: Builder
FROM rust:latest AS builder

WORKDIR /app

# Copy project files
COPY Cargo.toml Cargo.lock ./
COPY src/ ./src/

# Build release binary
RUN cargo build --release

# Stage 2: Runtime
FROM debian:trixie-slim

# Install runtime dependencies including Python, pip, and rtl-sdr tools
RUN apt-get update && apt-get install -y --no-install-recommends \
    python3 \
    python3-pip \
    rtl-sdr \
    libusb-1.0-0 \
    sox \
    libsox-fmt-all \
    && rm -rf /var/lib/apt/lists/*

# Install meshcore-cli (which provides meshcli)
RUN pip3 install meshcore meshcore-cli --break-system-packages

# Create app directory
WORKDIR /app

# Copy binary from builder
COPY --from=builder /app/target/release/MeshCore-SAME-EAS-Alerter /app/

# Copy startup script
COPY scripts/entrypoint.sh /app/entrypoint.sh
RUN chmod +x /app/entrypoint.sh

# Create non-root user
RUN useradd -m -u 1000 meshcore && chown -R meshcore:meshcore /app

# Add user to dialout group for USB device access
RUN usermod -a -G dialout meshcore

# Use the non-root user
USER meshcore

# Default startup script
ENTRYPOINT ["/app/entrypoint.sh"]

# Labels for metadata
LABEL maintainer="MeshCore SAME/EAS Alerter Team"
LABEL description="MeshCore SAME/EAS Alert Receiver - Containerized with RTL-SDR"
LABEL version="2.0"
