# Troubleshooting & FAQs

Solutions for common issues. For hardware setup, see [HARDWARE.md](HARDWARE.md).

## MeshCore Connection Failed

**Problem**: "Cannot connect to MeshCore" or "Error connecting to serial port"

```bash
# Find correct device
ls -la /dev/ttyUSB*

# Test each device
meshcli -s /dev/ttyUSB0 info
meshcli -s /dev/ttyUSB1 info
meshcli -s /dev/ttyUSB2 info
# One should respond with node information

# Add to dialout group if permission denied
sudo usermod -a -G dialout $USER
# Log out and log back in

# Fix: use correct device in --companion-node or MESHCORE_PORT
```

## No Signal Detected

**Problem**: "Power: 0" in audio test or no SAME/EAS messages

```bash
# Test receiving at your frequency
rtl_fm -f 162550000 | sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power
# Output: Good >0.05, Weak 0.01-0.05, None 0.00

# If no power:
# 1. Verify frequency: https://www.weather.gov/nwr/
# 2. Check antenna connection
# 3. Try different USB port
# 4. Try higher gain
rtl_fm -f 162550000 -g 29 | sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power

# Test all frequencies
for freq in 162400000 162425000 162450000 162475000 162500000 162525000 162550000 162575000 162600000; do
  echo "Testing $freq:"
  timeout 1 rtl_fm -f $freq 2>/dev/null | sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power
done
```

See [HARDWARE.md](HARDWARE.md) for detailed hardware troubleshooting.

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
