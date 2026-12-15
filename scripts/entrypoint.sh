#!/bin/bash

# MeshCore SAME/EAS Alerter - Docker Entrypoint Script
# This script manages both RTL-SDR (rtl_fm) and the main alerter application
# inside a single Docker container.

set -e

# Color output for user-friendly messages
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
BLUE='\033[0;34m'
NC='\033[0m' # No Color

# Configuration from environment variables
RTL_FREQUENCY="${RTL_FREQUENCY:-162550000}"
RTL_SAMPLE_RATE="${RTL_SAMPLE_RATE:-48000}"
MESHCORE_PORT="${MESHCORE_PORT:-/dev/ttyUSB1}"
ALERT_CHANNEL="${ALERT_CHANNEL:-#weather}"
TEST_CHANNEL="${TEST_CHANNEL:-#testing}"
REGION_SCOPE="${REGION_SCOPE:-}"
LOG_LEVEL="${LOG_LEVEL:-info}"
AUTO_CREATE="${AUTO_CREATE:-true}"

# Validate frequency is numeric
if ! [[ "$RTL_FREQUENCY" =~ ^[0-9]+$ ]]; then
    echo -e "${RED}ERROR: RTL_FREQUENCY must be a numeric value in Hz${NC}"
    echo -e "${YELLOW}Example: 162550000 for 162.550 MHz${NC}"
    exit 1
fi

# Display startup information
echo -e "${BLUE}╔════════════════════════════════════════════════════════════╗${NC}"
echo -e "${BLUE}║     MeshCore SAME/EAS Alerter - Starting Up              ║${NC}"
echo -e "${BLUE}╚════════════════════════════════════════════════════════════╝${NC}"
echo
echo -e "${BLUE}RTL-SDR Configuration:${NC}"
echo -e "  Frequency: ${GREEN}$(awk "BEGIN {printf \"%.3f MHz\", $RTL_FREQUENCY/1000000}")${NC} (${GREEN}${RTL_FREQUENCY} Hz${NC})"
echo -e "  Sample Rate: ${GREEN}${RTL_SAMPLE_RATE} Hz${NC}"
echo
echo -e "${BLUE}MeshCore Configuration:${NC}"
echo -e "  Port: ${GREEN}${MESHCORE_PORT}${NC}"
echo -e "  Alert Channel: ${GREEN}${ALERT_CHANNEL}${NC}"
echo -e "  Test Channel: ${GREEN}${TEST_CHANNEL}${NC}"
if [ -n "$REGION_SCOPE" ]; then
    echo -e "  Region Scope: ${GREEN}${REGION_SCOPE}${NC}"
else
    echo -e "  Region Scope: ${GREEN}unscoped flood${NC}"
fi
echo -e "  Log Level: ${GREEN}${LOG_LEVEL}${NC}"
echo -e "  Auto-Create Channels: ${GREEN}${AUTO_CREATE}${NC}"
echo

# Check if device exists
if [ ! -e "$MESHCORE_PORT" ]; then
    echo -e "${YELLOW}WARNING: MeshCore device ${MESHCORE_PORT} not found${NC}"
    echo -e "${YELLOW}The container may not have access to the serial port.${NC}"
    echo -e "${YELLOW}Check your docker-compose.yml device mappings.${NC}"
    echo
fi

# Check if rtl-sdr devices are available
echo -e "${BLUE}Checking RTL-SDR devices...${NC}"

# Try multiple detection methods
DEVICE_FOUND=0

# Method 1: Try rtl_test (most reliable if device is accessible)
if rtl_test -t > /dev/null 2>&1; then
    echo -e "${GREEN}✓ RTL-SDR device detected via rtl_test${NC}"
    DEVICE_FOUND=1
else
    # Method 2: Check lsusb for RTL2838 (Realtek RTL-SDR device)
    if lsusb 2>/dev/null | grep -q "0bda:2838"; then
        echo -e "${GREEN}✓ RTL-SDR device found in USB bus${NC}"
        echo -e "${YELLOW}  Note: Device detected but may need driver initialization${NC}"
        DEVICE_FOUND=1
    else
        echo -e "${YELLOW}WARNING: No RTL-SDR device detected${NC}"
        echo -e "${YELLOW}Possible causes:${NC}"
        echo -e "${YELLOW}  1. RTL-SDR is not connected${NC}"
        echo -e "${YELLOW}  2. Device mapping in docker-compose.yml is incorrect${NC}"
        echo -e "${YELLOW}  3. Host system lacks USB access permissions${NC}"
        echo
    fi
fi

echo -e "${BLUE}Starting RTL-SDR tuner (rtl_fm)...${NC}"
# Start rtl_fm in the background, piping to the alerter application
# rtl_fm output: raw audio stream
# The alerter reads this via stdin
# Redirect stderr to stdout so we can see any errors
ALERTER_ARGS=(
    --port "$MESHCORE_PORT"
    --alert-channel "$ALERT_CHANNEL"
    --test-channel "$TEST_CHANNEL"
    --log-level "$LOG_LEVEL"
)
if [ -n "$REGION_SCOPE" ]; then
    ALERTER_ARGS+=(--region-scope "$REGION_SCOPE")
fi
if [ "$AUTO_CREATE" = "true" ]; then
    ALERTER_ARGS+=(--auto-create-channels)
fi

rtl_fm -f "$RTL_FREQUENCY" -s "$RTL_SAMPLE_RATE" -r "$RTL_SAMPLE_RATE" 2>&1 | \
    /app/MeshCore-SAME-EAS-Alerter "${ALERTER_ARGS[@]}" &

ALERTER_PID=$!

# Display startup complete message
echo -e "${BLUE}────────────────────────────────────────────────────────────${NC}"
echo -e "${GREEN}✓ All services started successfully${NC}"
echo
echo -e "${BLUE}Listening for SAME/EAS alerts...${NC}"
echo -e "  Frequency: ${GREEN}$(awk "BEGIN {printf \"%.3f MHz\", $RTL_FREQUENCY/1000000}")${NC}"
echo -e "  Channels: ${GREEN}${ALERT_CHANNEL}${NC} (alerts), ${GREEN}${TEST_CHANNEL}${NC} (testing)"
if [ -n "$REGION_SCOPE" ]; then
    echo -e "  Region scope: ${GREEN}${REGION_SCOPE}${NC}"
fi
echo
echo -e "${YELLOW}To stop: Press Ctrl+C${NC}"
echo -e "${BLUE}────────────────────────────────────────────────────────────${NC}"
echo

# Wait for the alerter process and handle signals
trap 'kill $ALERTER_PID 2>/dev/null; exit 0' SIGTERM SIGINT

wait $ALERTER_PID
EXIT_CODE=$?

echo
echo -e "${BLUE}Shutting down gracefully...${NC}"
exit $EXIT_CODE
