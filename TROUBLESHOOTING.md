# MeshCore SAME/EAS Alerter - Troubleshooting Guide

This guide helps diagnose and resolve common issues with the MeshCore SAME/EAS Alerter.

## Table of Contents

1. [Application Won't Start](#application-wont-start)
2. [RTL-SDR Device Not Detected](#rtl-sdr-device-not-detected)
3. [No SAME Alerts Being Received](#no-same-alerts-being-received)
4. [Messages Not Appearing in MeshCore](#messages-not-appearing-in-meshcore)
5. [Connection Issues](#connection-issues)
6. [Duplicate Channels](#duplicate-channels)
7. [Performance Issues](#performance-issues)

---

## Application Won't Start

### Problem: Container exits immediately or fails to start

**Docker Error**: `failed to solve: process "/bin/sh -c cargo build --release" did not complete successfully`

**Solution**:
1. Check internet connectivity: `ping github.com`
2. Ensure Docker has internet access
3. Try rebuilding: `docker-compose down -v && docker-compose up --build`
4. Check Docker logs: `docker-compose logs meshcore-alerter`

**GLIBC Compatibility Issue** (error: `GLIBC_2.39 not found`):
- Occurs when builder and runtime Debian versions don't match
- **Solution**: Dockerfile uses matching Debian versions (both bookworm)
- Verify in Dockerfile: builder should use `rust:bookworm`, runtime `debian:bookworm-slim`

### Problem: "Successfully connected" but no alerts received

**Possible Causes**:
- RTL-SDR not receiving signals
- Frequency is incorrect
- Sample rate mismatch
- Application crashed silently

**Solution**:
```bash
# Check application logs
docker-compose logs meshcore-alerter

# Monitor in real-time
docker-compose logs -f meshcore-alerter

# Check for errors (exit code should be 0)
docker-compose ps
```

---

## RTL-SDR Device Not Detected

### Problem: "WARNING: No RTL-SDR device detected"

**Possible Causes**:
1. RTL-SDR not connected to USB
2. Device not passed to container
3. Driver not installed on host
4. Permission denied

**Solution**:

**Step 1**: Verify device is connected on host
```bash
# On host machine
lsusb | grep Realtek  # or look for "0bda:2838"
rtl_test  # Should show signal strength without errors
```

**Step 2**: Check Docker mappings in `docker-compose.yml`
```yaml
devices:
  - /dev/bus/usb:/dev/bus/usb  # Correct
  - /dev/ttyUSB0:/dev/ttyUSB0  # MeshCore only, not needed for RTL-SDR
```

**Step 3**: Verify inside container
```bash
docker-compose exec meshcore-alerter rtl_test
# Should output: Found 1 device(s)
```

**Step 4**: Check permissions
```bash
# Host: ensure user is in `plugdev` or `dialout` group
groups $USER
# If not: sudo usermod -a -G plugdev,dialout $USER
# Then log out and log back in
```

**Step 5**: Restart container
```bash
docker-compose down
docker-compose up -d
docker-compose logs meshcore-alerter
```

---

## No SAME Alerts Being Received

### Problem: Container running but no "Received SAME message" in logs

**Possible Causes**:
1. Frequency is wrong - no signals at that frequency
2. RTL-SDR tuner (`rtl_fm`) crashed
3. Sample rate mismatch
4. No SAME broadcasts active in your area
5. Signal too weak

**Solution**:

**Step 1**: Verify frequency
```bash
# Check what frequency alerter is using
docker-compose logs meshcore-alerter | grep "Frequency:"
# Should show: "Frequency: 162.550 MHz" or your configured frequency

# SAME/EAS frequencies:
# 162.400, 162.425, 162.450, 162.475, 162.500, 162.525, 162.550 MHz
# 162.575, 162.600 MHz

# For other regions, check: https://www.weather.gov/nwr/
```

**Step 2**: Verify RTL-FM is running inside container
```bash
docker-compose exec meshcore-alerter ps aux | grep rtl_fm
# Should see: rtl_fm -f 162550000 -s 48000 -r 48000
```

**Step 3**: Test frequency manually
```bash
# In container
docker-compose exec meshcore-alerter bash
rtl_fm -f 162550000 -s 48000 -r 48000  # Ctrl+C to stop
# Listen for audio (or pipe to audio player)
```

**Step 4**: Check signal strength
```bash
# Signal quality should be visible in rtl_fm output
# Look for agc_gain values and signal levels
docker-compose logs -f meshcore-alerter | grep -i "agc\|squelch\|gain"
```

**Step 5**: Test with real SAME broadcasts
- EAS test messages are broadcast every Wednesday at 10 AM local time (USA)
- Or trigger a test with: `echo 'ZCZC-EAS-RWT-...' | ...` (requires SAME message format)

---

## Messages Not Appearing in MeshCore

### Problem: Logs show "Message sent successfully" but message doesn't appear in channel

**Root Causes & Solutions**:

#### **Issue 1: Multiple Messages Sent Too Quickly**

The application enforces a **20-second minimum interval** between messages to prevent spam.

```rust
const MIN_MESSAGE_INTERVAL_SECS: u64 = 20;
```

**Solution**: Wait at least 20 seconds between sending test alerts.

**Verification**:
```bash
docker-compose logs meshcore-alerter | grep "Rate limiting"
```

#### **Issue 2: Duplicate Channels**

If channels with the same name exist, the application uses the first one found, which might not be the channel you're viewing.

**Check for duplicates**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels
# Example output showing duplicates:
# 1: testing [cf80cd8aed482d5d1527d7dc72fceff8]
# 2: testing [cf80cd8aed482d5d1527d7dc72fceff8]
```

**Fix**:
```bash
# Remove duplicate channels (keep the lower number)
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 remove_channel 2

# Verify only one remains
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels
```

#### **Issue 3: Device Not Synchronized**

The MeshCore device might not be displaying messages that were sent while it was initializing.

**Solution**:
1. Wait 30 seconds after container starts before testing
2. Send a test message manually:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 chan 1 "Test message from Docker"
```
3. Check if it appears in MeshCore CLI:
```bash
# In a separate terminal, on the MeshCore device:
meshcli -s /dev/ttyUSB1
> get_channels
> recv  # Read next message
```

#### **Issue 4: Message Delivery Timing**

Messages are sent via subprocess calls to `meshcli`, which opens/closes the serial connection for each message. The application now waits 500ms after sending to ensure the device processes the message.

**Verify message was actually sent**:
```bash
# Enable debug logging
docker-compose down
# Edit docker-compose.yml, change LOG_LEVEL to "debug"
docker-compose up -d
docker-compose logs -f meshcore-alerter | grep -i "sending\|meshcli"
```

**Expected output**:
```
[DEBUG] Sending message to channel 1 via meshcli: 📖 Test: ...
[DEBUG] meshcli response: (empty or success message)
```

#### **Issue 5: Channel Numbers vs Names**

MeshCore routing is **always by numeric channel ID**, not name. The application maps `#weather` → `0`, `#testing` → `1`, etc.

**Verify mapping**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels
# Note the numeric IDs (0, 1, 2, etc.)

# Check application's channel mapping
docker-compose logs meshcore-alerter | grep "created successfully"
# Should show: "Channel #testing created successfully as channel number 1"
```

**Manual test**:
```bash
# Send to channel 0 (Public)
meshcli -s /dev/ttyUSB1 chan 0 "Public message test"

# Send to channel 1 (Testing)
meshcli -s /dev/ttyUSB1 chan 1 "Testing channel message"

# Verify
meshcli -s /dev/ttyUSB1 get_channels
meshcli -s /dev/ttyUSB1 chan 1
meshcli -s /dev/ttyUSB1 recv
```

---

## Connection Issues

### Problem: "No response from meshcore node"

**Causes**:
1. Serial port not found
2. Wrong baud rate
3. Device not responding
4. Multiple processes trying to use same port

**Solution**:

**Step 1**: Verify serial port
```bash
# On host
ls -la /dev/ttyUSB*
# Should show: /dev/ttyUSB0 and/or /dev/ttyUSB1

# In container
docker-compose exec meshcore-alerter ls -la /dev/ttyUSB*
```

**Step 2**: Check port configuration
```yaml
# docker-compose.yml should have:
environment:
  MESHCORE_PORT: "/dev/ttyUSB1"  # Adjust if different
```

**Step 3**: Verify no conflicts
```bash
# Check if any process is holding the port
lsof /dev/ttyUSB1  # On host

# Or reset the port
sudo stty -F /dev/ttyUSB1 115200
```

**Step 4**: Test connection manually
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 infos
# Should show device info
```

### Problem: "Connected to MeshCore but then disconnects"

**Causes**:
- Application crashes after connecting
- Timeout on serial communication
- MeshCore device resets

**Solution**:
```bash
# Check full logs for errors
docker-compose logs meshcore-alerter | grep -i "error\|failed\|panic"

# Check if application process is still running
docker-compose exec meshcore-alerter ps aux
# Should see: /app/MeshCore-SAME-EAS-Alerter

# If not running, check container logs for crash reason
docker-compose logs --tail 100 meshcore-alerter
```

---

## Duplicate Channels

### Problem: Multiple channels with same name created

**Why it happens**:
- Application restarted while channels existed
- Pre-check logic was insufficient
- Race conditions during initialization

**Detection**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels | grep "testing"
# If you see multiple lines with "testing", you have duplicates
```

**Fix**:
1. **Identify which to keep** (usually the lower number):
```bash
# Channel 1 is typically the original, channel 2+ are duplicates
```

2. **Remove duplicates**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 remove_channel 2
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 remove_channel 3
# Repeat for any other duplicates
```

3. **Verify**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels
# Should only show one channel per name
```

4. **Restart application**:
```bash
docker-compose restart meshcore-alerter
```

**Prevention**:
- The application now pre-checks for existing channels before creating
- Duplicates should not be created with the latest version
- If duplicates still appear, report as a bug with logs

---

## Performance Issues

### Problem: High CPU usage or memory consumption

**Solution**:

**Check resource usage**:
```bash
docker stats meshcore-alerter
# Monitor CPU % and memory usage
```

**Expected normal values**:
- **CPU**: 0.1-0.5% (idle), 1-5% (processing alerts)
- **Memory**: 50-100 MB
- **If higher**: May indicate a memory leak or infinite loop

**Troubleshoot**:
1. Check logs for errors: `docker-compose logs meshcore-alerter`
2. Restart container: `docker-compose restart meshcore-alerter`
3. Check rtl_fm process: `docker-compose exec meshcore-alerter ps aux | grep rtl_fm`
4. Monitor in real-time: `docker-compose logs -f meshcore-alerter`

### Problem: Slow message delivery

**Causes**:
- High network latency
- MeshCore device busy
- Many messages queued

**Solution**:
1. Check message queue: `docker-compose logs meshcore-alerter | grep -i "queue\|waiting"`
2. The 20-second rate limiting is intentional to prevent spam
3. Messages are sent sequentially, not in parallel

---

## Getting Help

If issues persist after troubleshooting:

1. **Collect comprehensive logs**:
```bash
docker-compose logs meshcore-alerter > logs.txt
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels >> logs.txt
```

2. **Check for GitHub issues**: Search existing issues first

3. **Report with**:
   - Full error messages
   - Container logs (redact sensitive info)
   - `docker-compose logs` output
   - Configuration (frequency, channels, port)
   - Hardware details (RTL-SDR model, MeshCore device type)

---

## Common Quick Fixes

| Symptom | Quick Fix |
|---------|-----------|
| Container won't start | `docker-compose down -v && docker-compose up --build` |
| No RTL-SDR detected | Verify device connected: `rtl_test` on host |
| No messages received | Wait 30 seconds after startup; check frequency |
| Messages not in MeshCore | Manual test: `meshcli chan 1 "test"` in container |
| Connection errors | Verify: `meshcli -s /dev/ttyUSB1 infos` |
| Duplicate channels | `meshcli remove_channel <number>` for extras |
| Rate limiting | Wait 20+ seconds between test messages |


## Alerts Not Posting to MeshCore

**Problem**: Alerts decoded but not posted to channels

```bash
# Check channels exist
meshcli -s /dev/ttyUSB1 channels

# If missing, create them
meshcli -s /dev/ttyUSB1 channel create weather
meshcli -s /dev/ttyUSB1 channel create testing

# Or enable auto-create
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --auto-create-channels
```

**Channel name format:**
```bash
# Named channels MUST start with #
--alert-channel "#weather"      # Correct ✓
--alert-channel "weather"       # Wrong ✗
--alert-channel 0               # Numeric also works ✓
```

**Test posting manually:**
```bash
meshcli -s /dev/ttyUSB1 message send weather "Test message"
```

**Enable debug logging:**
```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --log-level debug
```

## Permission Denied on /dev/ttyUSB

```bash
# Fix immediately
sudo chmod 666 /dev/ttyUSB0
sudo chmod 666 /dev/ttyUSB1

# Fix permanently
sudo usermod -aG dialout $USER
# Log out and back in
```

## Script Won't Start

**Problem**: "Command not found" or "No such file"

```bash
# Make script executable
chmod +x ./meshcore-same-eas-alerter.sh

# Verify binary exists
ls -la target/release/MeshCore-SAME-EAS-Alerter

# If missing, build it
cargo build --release

# Check dependencies installed
which rtl_fm meshcli
# If missing:
sudo apt-get install rtl-sdr
pip3 install meshcore-cli
```

## Docker Build Fails

**Problem**: "Failed to solve" or "network failure" during build

```bash
# Rebuild with fresh downloads
docker-compose build --no-cache

# Check internet connection
ping 8.8.8.8

# Check Docker network
docker network ls

# Try again (may be temporary)
docker-compose build
```

## Docker Container Exits Immediately

This is **normal** without audio input from rtl_fm.

The container needs audio piped to stdin:
```bash
# Terminal 1: RTL-SDR stream
rtl_fm -f 162550000 -s 48000 -r 48000

# Terminal 2: Run container
docker-compose up -d
docker-compose logs -f
```

Or configure docker-compose.yml to run rtl_fm inside:
```yaml
command: sh -c "rtl_fm -f 162550000 -s 48000 -r 48000 | /app/MeshCore-SAME-EAS-Alerter ..."
```

## High CPU Usage

**Problem**: Application using 50%+ CPU constantly

```bash
# 1. Reduce RTL-SDR gain
rtl_fm -f 162550000 -g 15 -s 48000 -r 48000 | ./target/release/MeshCore-SAME-EAS-Alerter ...
# Adjust -g from 0-29

# 2. Reduce logging
--log-level error    # Only errors
--log-level warn     # Warnings + errors

# 3. Check MeshCore connection is healthy
meshcli -s /dev/ttyUSB1 info

# 4. Monitor CPU usage
top -p $(pgrep MeshCore-SAME-EAS-Alerter)
```

## Service Won't Auto-Start on Boot

```bash
# Check if enabled
sudo systemctl is-enabled meshcore-same-eas-alerter
# Should output: enabled

# If not, enable it
sudo systemctl enable meshcore-same-eas-alerter

# Check status
sudo systemctl status meshcore-same-eas-alerter

# View logs
sudo journalctl -u meshcore-same-eas-alerter -n 20
```

## Channels Not Auto-Creating

**Problem**: Specified channels don't exist even with --auto-create-channels

```bash
# Verify flag is set
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --auto-create-channels
  --log-level debug

# Watch logs for channel creation messages
# If still not creating, check MeshCore connection
meshcli -s /dev/ttyUSB1 info
meshcli -s /dev/ttyUSB1 channel create weather  # Test manual creation
```

## Unicode/Character Issues in Messages

**Problem**: Alerts show garbled text in MeshCore

```bash
# Verify locale settings
locale
# Should include UTF-8

# Set if missing
export LANG=en_US.UTF-8
export LC_ALL=en_US.UTF-8

# Restart application
```

## Sporadic "Connection Lost" Messages

**Problem**: Application frequently reconnects

```bash
# Check USB cable is secure
# Try different USB port
# Verify MeshCore power is stable
# Monitor with higher logging
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --log-level debug 2>&1 | grep -i "connect\|error"
```

## Can't Upgrade from Old Version

```bash
# Clean build
cargo clean
cargo build --release

# Or rebuild Docker image
docker-compose build --no-cache
```

## Debug Information Collection

For reporting issues, gather:

```bash
# System info
uname -a
lsb_release -a

# Hardware connected
lsusb
ls -la /dev/ttyUSB*

# Help output
./target/release/MeshCore-SAME-EAS-Alerter --help

# MeshCore status
meshcli info
meshcli -s /dev/ttyUSB1 info

# Audio test
rtl_test -t
rtl_fm -f 162550000 | sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power

# Application logs
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --log-level debug 2>&1 | head -100

# Save all to file
{
  echo "=== System ==="
  uname -a
  echo "=== USB Devices ==="
  lsusb
  echo "=== Serial Ports ==="
  ls -la /dev/ttyUSB*
  echo "=== RTL Test ==="
  rtl_test -t
  echo "=== MeshCore ==="
  meshcli -s /dev/ttyUSB1 info
} > debug-info.txt
```

## Still Need Help?

1. **Check [HARDWARE.md](HARDWARE.md)** for hardware-specific issues
2. **Check [CONFIGURATION.md](CONFIGURATION.md)** for configuration options
3. **Enable debug logging:** `--log-level debug`
4. **Review logs carefully** for specific error messages
5. **Report issue** to GitHub with debug info above

---

For configuration options, see [CONFIGURATION.md](CONFIGURATION.md)
For hardware setup, see [HARDWARE.md](HARDWARE.md)
For deployment options, see [DOCKER.md](DOCKER.md)
