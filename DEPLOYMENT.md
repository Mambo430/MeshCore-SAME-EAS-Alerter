# Deployment Guide

This guide covers both Docker and native deployment options.

## Quick Comparison

| Method | Difficulty | Setup Time | Best For |
|--------|------------|-----------|----------|
| **Docker Compose** | ⭐ Easy | 2 min | Most users, production |
| **Native Install** | ⭐⭐⭐ Hard | 30 min | Advanced users, development |

---

## 🐳 Docker Deployment (Recommended)

### Quick Start

```bash
docker-compose up
```

**That's it!** The container will:
- Detect and initialize RTL-SDR
- Connect to MeshCore
- Create channels automatically
- Begin listening for alerts

### Configuration

Edit `docker-compose.yml`:

```yaml
environment:
  RTL_FREQUENCY: "162550000"      # Your frequency in Hz
  MESHCORE_PORT: "/dev/ttyUSB1"   # Serial port
  ALERT_CHANNEL: "#weather"       # Alert channel
  TEST_CHANNEL: "#testing"        # Test channel
  REGION_SCOPE: ""                # Optional MeshCore region; empty keeps normal flooding
  LOG_LEVEL: "info"               # debug, info, warn, error
  AUTO_CREATE: "true"             # Auto-create channels
```

**Find your frequency:** https://www.weather.gov/nwr/

### Common Frequencies

- **162.400 MHz** = `162400000` (East US)
- **162.550 MHz** = `162550000` (Nationwide - most common) ⭐
- **162.600 MHz** = `162600000` (Public Safety)

### Device Mapping

The docker-compose.yml maps USB devices to the container:

```yaml
devices:
  - /dev/bus/usb:/dev/bus/usb     # Allow USB access
  - /dev/ttyUSB1:/dev/ttyUSB1     # MeshCore serial port
```

**If your devices are on different ports:**

```bash
# Check which ports
ls -l /dev/ttyUSB*

# Edit docker-compose.yml:
devices:
  - /dev/bus/usb:/dev/bus/usb
  - /dev/ttyUSB0:/dev/ttyUSB0     # First device
  - /dev/ttyUSB2:/dev/ttyUSB2     # Second device
```

### Docker Commands

```bash
# Start and show logs
docker-compose up

# Start in background
docker-compose up -d

# View logs
docker-compose logs -f

# Stop
docker-compose down

# Restart
docker-compose restart

# Rebuild after code changes
docker-compose up --build
```

---

## 🖥️ Native Installation

For advanced users who want to run directly on the host system (not Docker).

### Prerequisites

- Linux system (Ubuntu 20.04+, Debian 11+, or Raspberry Pi OS)
- Rust 1.70+ ([install](https://rustup.rs/))
- Python 3.8+
- RTL-SDR drivers and tools
- MeshCore Companion node

### Step 1: Install Rust

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
source $HOME/.cargo/env
rustc --version  # Verify
```

### Step 2: Install RTL-SDR Tools

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install rtl-sdr rtl-fm sox libsox-fmt-all
```

**Raspberry Pi:**
```bash
sudo apt-get update
sudo apt-get install rtl-sdr rtl-fm sox libsox-fmt-all
# May need to blacklist existing drivers
echo "blacklist dvb_usb_rtl28xxu" | sudo tee /etc/modprobe.d/rtl-sdr.conf
sudo reboot
```

### Step 3: Install MeshCore

```bash
sudo apt-get install python3-pip
pip3 install meshcore meshcore-cli
meshcli --version  # Verify
```

### Step 4: Build MeshCore SAME/EAS Alerter

```bash
git clone https://github.com/Mambo430/MeshCore-SAME-EAS-Alerter.git
cd MeshCore-SAME-EAS-Alerter
cargo build --release
```

The binary will be at `target/release/MeshCore-SAME-EAS-Alerter`

### Step 5: Running

**Find your RTL-SDR device:**
```bash
rtl_test  # Should show device info
```

**Start the alerter:**

```bash
# Simple usage
rtl_fm -f 162550000 -s 48000 -r 48000 | \
  ./target/release/MeshCore-SAME-EAS-Alerter \
  --port /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --auto-create-channels
```

**Full options:**
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 | \
  ./target/release/MeshCore-SAME-EAS-Alerter \
  --port /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --locations 006001,006003 \
  --log-level debug \
  --auto-create-channels
```

For detailed options, see [CONFIGURATION.md](CONFIGURATION.md)

### Step 6: Optional - Systemd Service (Auto-start)

Create `/etc/systemd/system/meshcore-same-eas-alerter.service`:

```ini
[Unit]
Description=MeshCore SAME/EAS Alerter
After=network.target

[Service]
Type=simple
User=meshcore
WorkingDirectory=/opt/meshcore-same-eas-alerter
ExecStart=/bin/bash -c 'rtl_fm -f 162550000 -s 48000 -r 48000 | /opt/meshcore-same-eas-alerter/target/release/MeshCore-SAME-EAS-Alerter --port /dev/ttyUSB1 --alert-channel "#weather" --test-channel "#testing" --auto-create-channels'
Restart=on-failure
RestartSec=10

[Install]
WantedBy=multi-user.target
```

Enable and start:
```bash
sudo systemctl daemon-reload
sudo systemctl enable meshcore-same-eas-alerter
sudo systemctl start meshcore-same-eas-alerter

# Check status
sudo systemctl status meshcore-same-eas-alerter

# View logs
sudo journalctl -u meshcore-same-eas-alerter -f
```

---

## 🚀 Production Deployment

### Docker - Production Best Practices

**Use restart policy:**
```yaml
restart: unless-stopped  # Auto-restart on crash
```

**Enable logging:**
```yaml
logging:
  driver: "json-file"
  options:
    max-size: "10m"
    max-file: "3"
```

**Set resource limits:**
```yaml
deploy:
  resources:
    limits:
      cpus: '0.5'      # Max 50% of one CPU
      memory: 128M     # Max 128MB
    reservations:
      cpus: '0.25'     # Minimum guaranteed
      memory: 64M
```

**Security options:**
```yaml
security_opt:
  - no-new-privileges:true
```

**Full example:**
```bash
docker-compose -f docker-compose.yml up -d
docker-compose logs -f
```

### Native - Production Best Practices

**Use systemd service** (see Step 6 above)

**Monitor with systemd:**
```bash
# Check status
systemctl status meshcore-same-eas-alerter

# View recent logs
journalctl -u meshcore-same-eas-alerter -n 50

# View real-time logs
journalctl -u meshcore-same-eas-alerter -f

# Save logs to file
journalctl -u meshcore-same-eas-alerter > /var/log/meshcore-alerter.log
```

**Set up log rotation:**
Create `/etc/logrotate.d/meshcore-same-eas-alerter`:
```
/var/log/meshcore-alerter.log {
    daily
    rotate 7
    compress
    delaycompress
    notifempty
    create 0640 meshcore meshcore
    sharedscripts
}
```

---

## 🔄 Updating

### Docker

```bash
# Pull latest code
git pull origin main

# Rebuild image
docker-compose down
docker-compose up --build

# Or use pre-built images if available
docker pull Mambo430/meshcore-same-eas-alerter:latest
docker-compose up
```

### Native

```bash
# Pull latest code
git pull origin main

# Rebuild
cargo build --release

# Restart service
sudo systemctl restart meshcore-same-eas-alerter
```

---

## 🔧 Troubleshooting Deployment

### Docker - Container won't start

```bash
# Check logs
docker-compose logs

# Common issues:
# - Invalid RTL_FREQUENCY value
# - Missing device mappings
# - MeshCore not responding
```

### Docker - Device not found

```bash
# Check USB devices
docker-compose exec meshcore-alerter lsusb

# Verify device mapping
docker-compose exec meshcore-alerter ls -l /dev/ttyUSB*
```

### Native - Build fails

```bash
# Update Rust
rustup update

# Clean and rebuild
cargo clean
cargo build --release

# Check error messages carefully
```

### Native - Service won't start

```bash
# Check service status
sudo systemctl status meshcore-same-eas-alerter

# View full logs
sudo journalctl -u meshcore-same-eas-alerter -n 100

# Test manually
./target/release/MeshCore-SAME-EAS-Alerter --help
```

---

## 📊 Monitoring

### Docker

```bash
# Monitor in real-time
docker-compose logs -f

# Check resource usage
docker stats meshcore-alerter

# View full logs history
docker-compose logs | head -100
```

### Native

```bash
# Monitor in real-time
journalctl -u meshcore-same-eas-alerter -f

# Check process status
ps aux | grep MeshCore-SAME-EAS-Alerter

# Check resource usage
top -p $(pgrep MeshCore-SAME-EAS-Alerter)
```

---

## 📋 Checklists

### Pre-Deployment Checklist

- [ ] RTL-SDR connected and tested (`rtl_test` works)
- [ ] MeshCore Companion connected and responding
- [ ] Frequency found at https://www.weather.gov/nwr/
- [ ] docker-compose.yml configured correctly (Docker) or systemd service created (native)
- [ ] All device mappings correct
- [ ] Channels will auto-create (`AUTO_CREATE: "true"` or `--auto-create-channels`)

### Post-Deployment Checklist

- [ ] Container/service started without errors
- [ ] Logs show "Successfully connected to MeshCore node"
- [ ] Logs show "Monitoring for SAME/EAS alerts..."
- [ ] Can manually send test message via MeshCore CLI
- [ ] Auto-restart works (Docker: restart, Native: systemd)
- [ ] Logs rotate or are managed (Native: logrotate)

---

## See Also

- [CONFIGURATION.md](CONFIGURATION.md) - Detailed configuration options
- [DOCKER.md](DOCKER.md) - Docker-specific troubleshooting
- [TROUBLESHOOTING.md](TROUBLESHOOTING.md) - Fix common issues
- [HARDWARE.md](HARDWARE.md) - RTL-SDR setup
- [README.md](README.md) - Project overview
