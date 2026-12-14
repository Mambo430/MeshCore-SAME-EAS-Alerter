# Quick Start

Get running in 5 minutes (Docker) or 10 minutes (native).

## 2-Minute Docker Setup (Recommended)

**Terminal 1 - Start RTL-SDR audio stream:**
```bash
# IMPORTANT: Set YOUR local frequency (find at https://www.weather.gov/nwr/)
rtl_fm -f 162550000 -s 48000 -r 48000
# Replace 162550000 with your frequency (most common: 162550000)
```

**Terminal 2 - Start container:**
```bash
cd /home/spiritual/MeshCore-SAME-EAS-Alerter
docker-compose up -d
docker-compose logs -f
```

Runs with defaults: `#weather` channel, `#testing` for tests, MeshCore on `/dev/ttyUSB1`.

**To change frequency:** Just modify the `-f` value in the rtl_fm command above.

## Prerequisites

- **RTL-SDR dongle** (~$30) with VHF antenna
- **MeshCore Companion node** on USB (e.g., `/dev/ttyUSB1`)
- **Linux system** (Ubuntu, Debian, Raspberry Pi, etc.)

## Setup Comparison

| Method | Time | Complexity | Best For |
|--------|------|-----------|----------|
| **Docker** | 2 min | Simple | Most users, production |
| **Native** | 5-10 min | Medium | Development, testing |

## Docker

```bash
docker-compose up -d           # Start
docker-compose logs -f         # View logs
docker-compose down            # Stop
```

## Native

```bash
# Install dependencies
sudo apt-get install rtl-sdr python3-pip
pip3 install meshcore-cli

# Build
cargo build --release

# Terminal 1: Start RTL-SDR audio stream
rtl_fm -f 162550000 -s 48000 -r 48000

# Terminal 2: Run alerter
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --auto-create-channels
```

## Verify It Works

```bash
# Check hardware
lsusb | grep -i realtek              # RTL-SDR detected?
rtl_test -t                          # RTL-SDR working?
ls -la /dev/ttyUSB*                  # Ports visible?
meshcli -s /dev/ttyUSB1 info        # MeshCore responding?

# Check application
docker-compose logs | grep -i connected  # Docker running?
meshcli -s /dev/ttyUSB1 channels     # Channels created?
```

## Configuration

**Docker:** Edit `command:` in docker-compose.yml, then `docker-compose down && docker-compose up -d`

**Native:** Use CLI flags or environment variables

```bash
# CLI flags
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --auto-create-channels \
  --log-level info

# Environment variables
export MESHCORE_PORT=/dev/ttyUSB1
export ALERT_CHANNEL="#weather"
bash ./meshcore-same-eas-alerter.sh
```

## Find Your Local Frequency

Visit https://www.weather.gov/nwr/ and enter your ZIP code. Most common: **162.550 MHz** (WX7).

Common frequencies:
- WX1: 162.400 MHz
- WX5: 162.500 MHz
- **WX7: 162.550 MHz** (nationwide)
- WX9: 162.600 MHz

## Common Issues

| Issue | Solution |
|-------|----------|
| Permission denied on `/dev/ttyUSB1` | `sudo chmod 666 /dev/ttyUSB1` |
| Cannot connect to MeshCore | Verify: `meshcli -s /dev/ttyUSB1 info` |
| RTL-SDR not detected | Check `lsusb` and install drivers: `sudo apt-get install rtl-sdr` |
| Channels not created | Add `--auto-create-channels` flag |

## Next Steps

- **Full Configuration** → [CONFIGURATION.md](CONFIGURATION.md)
- **Troubleshooting** → [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
- **Hardware Setup** → [HARDWARE.md](HARDWARE.md)
- **Testing** → [TESTING.md](TESTING.md)
