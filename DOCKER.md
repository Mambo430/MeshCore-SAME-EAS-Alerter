# Docker & Deployment Guide

Deploy using Docker (recommended) or native installation.

## Docker Quick Start (Recommended) ⭐

**Everything runs in ONE command:**

```bash
docker-compose up
```

That's it! The container automatically:
- ✅ Starts the RTL-SDR tuner
- ✅ Connects to MeshCore node
- ✅ Listens for SAME/EAS alerts
- ✅ Creates channels automatically

## Configuration

All settings are environment variables in `docker-compose.yml`:

```yaml
environment:
  RTL_FREQUENCY: "162550000"      # Your frequency in Hz
  MESHCORE_PORT: "/dev/ttyUSB1"   # Serial port
  ALERT_CHANNEL: "#weather"       # Alert channel
  TEST_CHANNEL: "#testing"        # Test channel
  LOG_LEVEL: "info"               # debug, info, warn, error
  AUTO_CREATE: "true"             # Auto-create channels
```

### Finding Your Frequency

**Visit:** https://www.weather.gov/nwr/ (enter your ZIP code)

**Common frequencies:**
- **162.400 MHz** = `162400000` (East US)
- **162.550 MHz** = `162550000` (Nationwide - most common) ⭐
- **162.600 MHz** = `162600000` (Public Safety)

### Changing Configuration

**To change frequency:**
```yaml
RTL_FREQUENCY: "162400000"  # Edit this in docker-compose.yml
```

Then restart:
```bash
docker-compose down
docker-compose up
```

**To change channels:**
```yaml
ALERT_CHANNEL: "#weather"      # Channel for real alerts
TEST_CHANNEL: "#testing"       # Channel for test messages
AUTO_CREATE: "true"            # Automatically create channels
```

**To enable debug logging:**
```yaml
LOG_LEVEL: "debug"
```

## Prerequisites

- Docker 20.10+ and Docker Compose 1.29+
- MeshCore node connected to USB (e.g., `/dev/ttyUSB1`)
- RTL-SDR receiver connected and working
- Linux system

### Install Docker

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install docker.io docker-compose
sudo usermod -aG docker $USER  # Optional: run without sudo
newgrp docker                   # Activate group
```

**Raspberry Pi OS:**
```bash
curl -fsSL https://get.docker.com -o get-docker.sh
sudo sh get-docker.sh
sudo usermod -aG docker $USER
newgrp docker
```

**Verify installation:**
```bash
docker --version && docker-compose --version
```

## Managing the Container

### Start
```bash
docker-compose up                # Start and show logs
docker-compose up -d             # Start in background
```

### View Logs
```bash
docker-compose logs -f           # Real-time logs
docker-compose logs --tail 50    # Last 50 lines
docker-compose logs > log.txt    # Save to file
```

### Stop
```bash
docker-compose down              # Stop container
docker-compose stop              # Stop (don't remove)
```

### Restart
```bash
docker-compose restart           # Restart without rebuild
docker-compose down && docker-compose up  # Full restart
```

### Rebuild
```bash
docker-compose up --build        # Rebuild image
docker-compose build --no-cache  # Force fresh build
```

## Troubleshooting

### "No RTL-SDR device detected"

**Causes:**
1. RTL-SDR not connected to USB
2. Device mapping in docker-compose.yml is wrong
3. Host system USB permissions issue

**Fix:**
```bash
# Check if device is connected
lsusb | grep -i realtek

# Check device mapping
docker-compose logs | grep "RTL-SDR"

# Fix docker-compose.yml
devices:
  - /dev/bus/usb:/dev/bus/usb
  - /dev/ttyUSB0:/dev/ttyUSB0  # RTL-SDR (if on ttyUSB0)
  - /dev/ttyUSB1:/dev/ttyUSB1  # MeshCore (if on ttyUSB1)
```

### "Cannot connect to MeshCore"

**Causes:**
1. MeshCore device not connected
2. Wrong serial port in docker-compose.yml
3. MeshCore not powered on

**Fix:**
```bash
# Check connected devices
ls -l /dev/ttyUSB*

# If only one device, adjust docker-compose.yml:
devices:
  - /dev/bus/usb:/dev/bus/usb
  - /dev/ttyUSB0:/dev/ttyUSB0  # This is your MeshCore

# Then change in environment:
MESHCORE_PORT: "/dev/ttyUSB0"
```

### Container crashes on startup

**Check logs:**
```bash
docker-compose logs | tail -100
```

**Common causes:**
- Invalid RTL_FREQUENCY value
- Missing device mappings
- MeshCore not responding

### High CPU usage

**Reduce by:**
1. Lowering LOG_LEVEL to "warn"
2. Adjusting resource limits in docker-compose.yml
3. Filtering by location codes (see CONFIGURATION.md)

## Docker Deployment Options

### Standard Build (Debian, 200MB)

```bash
docker-compose up
```

Uses `Dockerfile` with Debian Bookworm base.

**Pros:**
- More compatible
- Easier to debug
- More system utilities available

**Cons:**
- Larger image size (200MB)
- Slightly more resource usage

### Minimal Build (Alpine, 30MB)

```bash
docker build -f Dockerfile.alpine -t meshcore-alerter-alpine .
docker run -d \
  --device /dev/bus/usb:/dev/bus/usb \
  --device /dev/ttyUSB1:/dev/ttyUSB1 \
  --privileged \
  -e RTL_FREQUENCY=162550000 \
  -e MESHCORE_PORT=/dev/ttyUSB1 \
  -e ALERT_CHANNEL="#weather" \
  --name meshcore-alerter \
  meshcore-alerter-alpine
```

**Pros:**
- Tiny image size (30MB)
- Fast startup
- Minimal resource usage

**Cons:**
- Less compatible
- Harder to debug
- Fewer tools available

## Running Multiple Instances

**Docker Compose - Run multiple alerters on different frequencies:**

```yaml
services:
  alerter-weather:
    build: .
    container_name: meshcore-weather-alerts
    devices:
      - /dev/bus/usb:/dev/bus/usb
      - /dev/ttyUSB0:/dev/ttyUSB0
      - /dev/ttyUSB1:/dev/ttyUSB1
    environment:
      RTL_FREQUENCY: "162550000"  # Weather
      MESHCORE_PORT: "/dev/ttyUSB1"
      ALERT_CHANNEL: "#weather"

  alerter-public-safety:
    build: .
    container_name: meshcore-public-alerts
    devices:
      - /dev/bus/usb:/dev/bus/usb
      - /dev/ttyUSB2:/dev/ttyUSB2
      - /dev/ttyUSB3:/dev/ttyUSB3
    environment:
      RTL_FREQUENCY: "162600000"  # Public Safety
      MESHCORE_PORT: "/dev/ttyUSB3"
      ALERT_CHANNEL: "#public-safety"
```

## Security

The Docker container includes security best practices:

```yaml
security_opt:
  - no-new-privileges:true        # Prevent privilege escalation
  
# Minimal device access:
devices:
  - /dev/bus/usb                  # Only USB bus
  - /dev/ttyUSB1                  # Only specific serial port
  
# Resource limits:
deploy:
  resources:
    limits:
      cpus: '0.5'                 # Max CPU
      memory: 128M                # Max memory
```

## Advanced Usage

### Custom Command Arguments

Edit the Docker entrypoint to pass additional arguments:

```bash
# Modify entrypoint to include location filtering:
rtl_fm -f "$RTL_FREQUENCY" -s "$RTL_SAMPLE_RATE" -r "$RTL_SAMPLE_RATE" 2>&1 | \
    /app/MeshCore-SAME-EAS-Alerter \
        --port "$MESHCORE_PORT" \
        --alert-channel "$ALERT_CHANNEL" \
        --locations 006001,006003    # Only these locations
        --log-level "$LOG_LEVEL"
```

### Environment from File

Create `.env` file:
```
RTL_FREQUENCY=162550000
MESHCORE_PORT=/dev/ttyUSB1
ALERT_CHANNEL=#weather
LOG_LEVEL=info
```

Then:
```bash
docker-compose --env-file .env up
```

### Docker Network

For connecting to remote MeshCore:

```yaml
environment:
  MESHCORE_PORT: "192.168.1.100:4242"  # TCP connection
```

Then restart:
```bash
docker-compose down && docker-compose up
```

## See Also

- [CONFIGURATION.md](CONFIGURATION.md) - Detailed config options
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md) - Fix common issues
- [HARDWARE.md](HARDWARE.md) - RTL-SDR setup and antenna info
- [README.md](README.md) - Project overview
  --device /dev/ttyUSB1 \
  -e ALERT_CHANNEL="#weather" \
  meshcore-alerter
```

## Customizing Docker Configuration

Edit `docker-compose.yml`:

```yaml
command: >
  --companion-node /dev/ttyUSB1
  --alert-channel #weather
  --test-channel #testing
  --locations 006001,006003
  --auto-create-channels
  --log-level info
```

Then restart:
```bash
docker-compose down && docker-compose up -d
```

## Docker Troubleshooting

**Build fails with network error:**
```bash
docker-compose build --no-cache
```

**Permission denied on USB devices:**
```bash
sudo usermod -aG dialout $USER
newgrp dialout
```

**Container runs but no alerts:**
- Verify rtl_fm is piping audio correctly
- Check logs: `docker-compose logs | grep -i error`
- Verify channel exists or use `--auto-create-channels`

**Container exits immediately:**
- Normal behavior without audio input
- Ensure rtl_fm is sending audio to stdin

## Native Deployment

### Prerequisites

```bash
sudo apt-get update
sudo apt-get install rtl-sdr python3-pip build-essential
pip3 install meshcore-cli
```

### Build

```bash
git clone https://github.com/Mambo430/MeshCore-SAME-EAS-Alerter.git
cd MeshCore-SAME-EAS-Alerter
cargo build --release
```

### Run

```bash
# Terminal 1: RTL-SDR audio stream
rtl_fm -f 162550000 -s 48000 -r 48000

# Terminal 2: Run alerter
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --auto-create-channels
```

Or using environment variables:

```bash
export MESHCORE_PORT=/dev/ttyUSB1
export ALERT_CHANNEL="#weather"
bash ./meshcore-same-eas-alerter.sh
```

## Monitoring

**Docker logs:**
```bash
docker-compose logs -f                    # Real-time
docker-compose logs --tail 50             # Last 50 lines
docker-compose logs > logs.txt            # Save to file
```

**Native process:**
```bash
ps aux | grep MeshCore-SAME-EAS-Alerter
```

## Performance

| Metric | Value |
|--------|-------|
| **Startup** | 2-5 seconds |
| **Memory** | 5-15MB |
| **CPU (idle)** | <1% |
| **Image size** | 30MB (Alpine) or 200MB (Debian) |

## Removal/Cleanup

**Docker:**
```bash
docker-compose down
docker rmi meshcore-alerter:latest
```

**Native:**
```bash
# Just delete the directory
rm -rf /home/spiritual/MeshCore-SAME-EAS-Alerter
```

---

For configuration options, see [CONFIGURATION.md](CONFIGURATION.md)
For troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
sudo sh get-docker.sh
sudo usermod -aG docker $USER
newgrp docker
```

## Building

### Option 1: Build with Docker Compose (Easiest)
```bash
docker-compose build
```

### Option 2: Build Manually
```bash
docker build -t meshcore-alerter:latest .
```

### Option 3: Build Without Cache
```bash
docker-compose build --no-cache
```

### Option 4: Build Specific Architecture
```bash
# For ARM64 (Raspberry Pi, AWS Graviton)
docker build --platform linux/arm64 -t meshcore-alerter:arm64 .

# For ARMv7 (Raspberry Pi 32-bit)
docker build --platform linux/arm/v7 -t meshcore-alerter:armv7 .

# For AMD64 (Intel/AMD x86)
docker build --platform linux/amd64 -t meshcore-alerter:amd64 .
```

## Running

### Method 1: Docker Compose (Recommended)

**Start:**
```bash
docker-compose up -d
```

**View Logs:**
```bash
docker-compose logs -f
docker-compose logs --tail 50
docker-compose logs meshcore-alerter
```

**Stop:**
```bash
docker-compose down
```

**Restart:**
```bash
docker-compose restart
```

### Method 2: Docker Run (Direct)

**Basic:**
```bash
docker run -d \
  --name meshcore-alerter \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --auto-create-channels
```

**With RTL-SDR Audio Input:**
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  docker run -i --rm \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather"
```

**Interactive (with logging):**
```bash
docker run -it --rm \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest \
  --companion-node /dev/ttyUSB1 \
  --log-level debug
```

### Method 3: Docker Run with Compose Override

```bash
docker-compose run --rm meshcore-alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#emergency" \
  --log-level debug
```

## Configuration

### Via docker-compose.yml

Edit the `command:` section:

```yaml
command: >
  --companion-node /dev/ttyUSB1
  --alert-channel #weather
  --test-channel #testing
  --auto-create-channels
  --log-level info
```

### Via Environment Variables

```bash
# Create .env file
echo "MESHCORE_PORT=/dev/ttyUSB1" > .env
echo "ALERT_CHANNEL=#weather" >> .env
echo "TEST_CHANNEL=#testing" >> .env
echo "LOG_LEVEL=info" >> .env

# Docker Compose reads .env automatically
docker-compose up -d
```

### Via Docker Run Variables

```bash
docker run -d \
  -e MESHCORE_PORT=/dev/ttyUSB1 \
  -e ALERT_CHANNEL="#weather" \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest
```

### Available Options

| Option | Type | Default | Description |
|--------|------|---------|-------------|
| `--companion-node` | PATH | Auto | Serial port or TCP address (`/dev/ttyUSB1` or `192.168.1.10:4242`) |
| `--alert-channel` | CHANNEL | `#weather` | Where to post alerts (hashtag or number) |
| `--test-channel` | CHANNEL | `#testing` | Where to post test messages |
| `--locations` | CSV | All | Filter by FIPS codes (e.g., `006001,006003`) |
| `--rate` | NUMBER | 48000 | Audio sample rate |
| `--auto-create-channels` | FLAG | false | Create channels if missing |
| `--log-level` | LEVEL | info | Verbosity: `off`, `error`, `warn`, `info`, `debug`, `trace` |
| `--help` | - | - | Show help |

For all options, see: `docker-compose run meshcore-alerter --help`

## Audio Input

The container reads PCM audio from stdin. Typical sources:

### RTL-SDR (Recommended)

```bash
# Method 1: Pipe directly
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  docker compose run -T meshcore-alerter \
    --companion-node /dev/ttyUSB1 \
    --alert-channel "#weather" \
    --auto-create-channels

# Method 2: Save to file, then pipe
rtl_fm -f 162550000 -s 48000 -r 48000 > audio.raw 2>/dev/null
cat audio.raw | docker compose run -T meshcore-alerter --companion-node /dev/ttyUSB1
```

### Audio File

```bash
# Record audio sample
ffmpeg -f alsa -i hw:0 -t 60 audio.wav

# Convert to raw PCM
sox audio.wav -t raw -r 48000 -b 16 -e signed -c 1 audio.raw

# Pipe to container
cat audio.raw | docker compose run -T meshcore-alerter --companion-node /dev/ttyUSB1
```

### Generate Test Audio

```bash
# Create 10 second test tone at SAME frequency
sox -n -t raw -r 48000 -b 16 -e signed -c 1 test.raw \
  synth 10 sine 500

cat test.raw | docker compose run -T meshcore-alerter --companion-node /dev/ttyUSB1
```

## Logs and Monitoring

### View Logs

```bash
# Real-time logs
docker-compose logs -f

# Last 50 lines
docker-compose logs --tail 50

# Single container
docker logs meshcore-alerter

# Follow with timestamps
docker logs -f --timestamps meshcore-alerter
```

### Save Logs to File

```bash
# Capture to file
docker-compose logs > alerter-logs.txt

# Continuous logging
docker-compose logs -f 2>&1 | tee alerter-logs.txt
```

### Monitor Resource Usage

```bash
# CPU and memory
docker stats meshcore-alerter

# Full details
docker inspect meshcore-alerter
```

## Troubleshooting

### "Permission denied" on /dev/ttyUSB1

**Problem:** Container can't access USB device
```bash
docker: Error response from daemon: error gathering device information while adding device "/dev/ttyUSB1": permission denied
```

**Solution:**
```bash
# Fix permissions
sudo chmod 666 /dev/ttyUSB1

# Or add user to dialout group (permanent)
sudo usermod -aG dialout $USER
newgrp dialout

# Reconnect device
sudo rmmod usbserial_ch341
# Remove/reconnect cable, then:
ls -la /dev/ttyUSB*
```

### Container Exits Immediately

**Problem:** Container starts then stops
```bash
docker logs meshcore-alerter
# Shows: "Waiting for audio input..."
```

**Solution:** This is expected without audio input. Provide audio:
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  docker compose run -T meshcore-alerter \
    --companion-node /dev/ttyUSB1
```

### "Cannot connect to MeshCore"

**Problem:** Connection refused or timeout
```bash
error: failed to connect to companion node
```

**Solution:**
```bash
# 1. Verify device exists
ls -la /dev/ttyUSB1

# 2. Test MeshCore connection outside container
meshcli -s /dev/ttyUSB1 info

# 3. Try different port
ls -la /dev/ttyUSB*  # List all USB devices

# 4. Restart MeshCore node
# Power cycle the Companion node

# 5. Update docker-compose.yml with correct port
```

### "Failed to create channel"

**Problem:** Cannot create `#weather` channel automatically
```bash
error: failed to auto-create channel #weather
```

**Solution:**
```bash
# 1. Verify --auto-create-channels is enabled
grep "auto-create-channels" docker-compose.yml

# 2. Verify MeshCore connection is working
docker exec meshcore-alerter meshcli -s /dev/ttyUSB1 channels

# 3. Manually create channel
docker exec meshcore-alerter meshcli -s /dev/ttyUSB1 channel create weather

# 4. Restart container
docker-compose restart
```

### High Memory or CPU Usage

**Problem:** Container using more resources than expected

**Solution:** Limit resources in docker-compose.yml:
```yaml
services:
  meshcore-alerter:
    deploy:
      resources:
        limits:
          cpus: '0.5'      # 50% of one CPU
          memory: 128M     # 128 MB RAM
        reservations:
          cpus: '0.25'
          memory: 64M
```

Restart after editing:
```bash
docker-compose down && docker-compose up -d
```

### "No such device" for /dev/ttyUSB1

**Problem:** Device file not present

**Solution:**
```bash
# 1. Check what USB devices are connected
lsusb
# Should show RTL2832U and/or CH341 (or similar)

# 2. List serial devices
ls -la /dev/ttyUSB*
ls -la /dev/ttyACM*

# 3. If only one device, use correct one
docker-compose down
# Edit docker-compose.yml, change /dev/ttyUSB1 to /dev/ttyUSB0
docker-compose up -d
```

### Build Fails: "Network error" or "Cannot fetch dependency"

**Problem:** Docker can't reach GitHub during build
```
error: failed to get `meshcore_companion` as a dependency
unable to update https://github.com/Duncaen/meshcore-rs
failed to resolve address for github.com
```

**Solution:**

1. **Wait for network** (may be transient)
```bash
sleep 30
docker-compose build --no-cache
```

2. **Use network:host** (if on Linux with direct internet)
```bash
docker build --network=host -t meshcore-alerter .
```

3. **Pre-cache dependencies** (without internet during build)
```bash
# On system with internet:
cargo vendor
# Commit vendor/ directory to repo

# Then build with vendor:
docker build --build-arg CARGO_REGISTRY_DOWNLOAD_DIR=/build/vendor -t meshcore-alerter .
```

4. **Build on host, copy binary** (fastest for offline)
```bash
# On system with internet and Rust installed:
cargo build --release

# Copy binary to container:
docker build -f Dockerfile.binary -t meshcore-alerter .
```

## Advanced Usage

### Persistent Volume for Logs

```yaml
# docker-compose.yml
services:
  meshcore-alerter:
    volumes:
      - ./logs:/var/log/meshcore-alerter
    command: >
      --companion-node /dev/ttyUSB1
      --log-level info
      --log-file /var/log/meshcore-alerter/alerts.log
```

Create logs directory:
```bash
mkdir -p logs
docker-compose up -d
```

### Network Mode (Remote MeshCore)

```bash
docker run -d \
  --name meshcore-alerter \
  meshcore-alerter:latest \
  --companion-node 192.168.1.100:4242 \
  --alert-channel "#weather" \
  --auto-create-channels
```

### Docker Compose with Multiple Services

```yaml
version: '3.8'
services:
  rtl_fm:
    image: ubuntu:22.04
    command: >
      bash -c "apt-get update && apt-get install -y rtl-sdr &&
      rtl_fm -f 162550000 -s 48000 -r 48000"
    devices:
      - /dev/bus/usb  # RTL-SDR device

  meshcore-alerter:
    build: .
    depends_on:
      - rtl_fm
    devices:
      - /dev/ttyUSB1  # MeshCore device
    command: >
      --companion-node /dev/ttyUSB1
      --alert-channel "#weather"
      --auto-create-channels
```

## Security Considerations

### Access Control

```bash
# Run as non-root (if supported)
docker run -d \
  --user 1000:1000 \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest
```

### Network Isolation

```bash
# Run on isolated network
docker network create meshcore-network

docker-compose -f docker-compose.yml up -d
# (automatically uses meshcore-network if defined in compose file)

# Or manually:
docker run -d \
  --network meshcore-network \
  --device /dev/ttyUSB1 \
  meshcore-alerter:latest
```

### Environment Variables

```bash
# Never put secrets in Dockerfile or docker-compose.yml
# Use .env file (add to .gitignore)
echo "MESHCORE_PASSWORD=secret123" > .env

# docker-compose reads .env automatically
docker-compose up -d
```

## Performance Tips

### Reduce Image Size

Use Alpine Linux base (in Dockerfile):
```dockerfile
FROM alpine:3.18
# Smaller base = faster pull and startup
# ~50 MB instead of 300+ MB
```

### Faster Startup

Pre-build and cache:
```bash
docker build -t meshcore-alerter:cached .
# First run: slow
# Second run: instant (uses cache)
```

### Lower CPU Usage

Adjust sample rate if appropriate:
```yaml
command: >
  --companion-node /dev/ttyUSB1
  --rate 16000  # Lower sample rate = lower CPU
```

## Maintenance

### Update Container

```bash
# Pull latest base images
docker-compose pull

# Rebuild with latest code
docker-compose build --pull

# Restart
docker-compose down && docker-compose up -d
```

### Clean Up Old Images

```bash
# Remove unused images
docker image prune

# Remove all old versions
docker image prune -a
```

### Monitor Disk Usage

```bash
# See image and container sizes
docker system df

# Clean everything unused
docker system prune
```

---

For native installation, see [DEPLOYMENT.md](DEPLOYMENT.md)
For configuration options, see [CONFIGURATION.md](CONFIGURATION.md)
For troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
For hardware setup, see [HARDWARE.md](HARDWARE.md)
