# Quick Start Guide

Get your MeshCore SAME/EAS Alerter running in **2 minutes** with one command.

## Prerequisites

- Docker & Docker Compose installed
- RTL-SDR dongle connected to your computer
- MeshCore Companion node connected to `/dev/ttyUSB1`
- Internet connection (for initial Docker image build)

## Find Your Frequency (1 Minute)

Before starting, find your local NWS weather alert frequency:

1. Visit: **https://www.weather.gov/nwr/**
2. Enter your ZIP code
3. Note the **primary frequency** (usually 162.550 MHz)
4. Convert to Hz (multiply by 1,000,000):
   - **162.550 MHz** → `162550000` Hz (most common nationwide)
   - 162.400 MHz → `162400000` Hz (East US)
   - 162.600 MHz → `162600000` Hz (Public Safety)

## Setup (One-Time)

1. **Clone the repository**
   ```bash
   git clone https://github.com/Mambo430/MeshCore-SAME-EAS-Alerter.git
   cd MeshCore-SAME-EAS-Alerter
   ```

2. **Edit `docker-compose.yml`** to set your frequency:
   
   Open `docker-compose.yml` and change the frequency value in the `environment:` section:
   
   ```yaml
   environment:
     RTL_FREQUENCY: "162550000"  # ← Change this to your frequency in Hz
   ```

3. **Build the Docker image:**
   ```bash
   docker-compose build
   ```

## Run (One Command!)

```bash
docker-compose up
```

**That's it!** The container will:
- ✅ Automatically start the RTL-SDR tuner
- ✅ Connect to your MeshCore node
- ✅ Listen for SAME/EAS alerts on your frequency
- ✅ Relay alerts to `#weather` and `#testing` channels

You'll see output like:
```
╔════════════════════════════════════════════════════════════╗
║     MeshCore SAME/EAS Alerter - Starting Up              ║
╚════════════════════════════════════════════════════════════╝

RTL-SDR Configuration:
  Frequency: 162.550 MHz (162550000 Hz)
  Sample Rate: 48000 Hz

MeshCore Configuration:
  Port: /dev/ttyUSB1
  Alert Channel: #weather
  Test Channel: #testing
  
✓ RTL-SDR device detected
Listening for SAME/EAS alerts...
```

## Stop

Press **Ctrl+C** to stop the container.

## Common Frequencies

| Region | Frequency | Hz Value | 
|--------|-----------|----------|
| East US | 162.400 MHz | 162400000 |
| Upper Midwest | 162.425 MHz | 162425000 |
| Great Lakes | 162.450 MHz | 162450000 |
| Midwest | 162.475 MHz | 162475000 |
| West Coast | 162.500 MHz | 162500000 |
| Hawaii/Alaska | 162.525 MHz | 162525000 |
| **Nationwide** ⭐ | **162.550 MHz** | **162550000** |
| Secondary | 162.575 MHz | 162575000 |
| Public Safety | 162.600 MHz | 162600000 |

## Change Your Settings

Edit the `environment:` section in `docker-compose.yml`:

```yaml
environment:
  RTL_FREQUENCY: "162550000"      # Your frequency in Hz
  RTL_SAMPLE_RATE: "48000"        # Usually 48000
  MESHCORE_PORT: "/dev/ttyUSB1"   # Serial port
  ALERT_CHANNEL: "#weather"       # Alert channel
  TEST_CHANNEL: "#testing"        # Test channel
  LOG_LEVEL: "info"               # debug, info, warn, error
  AUTO_CREATE: "true"             # Auto-create channels
```

Then restart:
```bash
docker-compose down
docker-compose up
```

## Troubleshooting

**No alerts coming through?**
- ✓ Verify frequency at https://www.weather.gov/nwr/
- ✓ Check channel names use `#` format: `#weather` not `weather`
- ✓ Make sure RTL-SDR is connected (you'll see a warning if not)

**Can't find RTL-SDR?**
- Run `rtl_test -t` to verify RTL-SDR is working
- Check it appears in `lsusb | grep -i realtek`
- Make sure USB permissions are correct

**MeshCore connection issues?**
- Test MeshCore: `meshcli -s /dev/ttyUSB1 info`
- Verify serial port is correct (default `/dev/ttyUSB1`)
- Check port permissions: `ls -la /dev/ttyUSB1`

**Still stuck?** See **TROUBLESHOOTING.md** for more help.

## Advanced Configuration

For all available options and advanced setup, see **CONFIGURATION.md**.

For Docker-specific deployment options, see **DOCKER.md**.

## Need Help?

- **Quick reference:** See this file
- **All configuration options:** [CONFIGURATION.md](CONFIGURATION.md)
- **Docker deployment guide:** [DOCKER.md](DOCKER.md)
- **Hardware setup guide:** [HARDWARE.md](HARDWARE.md)
- **Testing & verification:** [TESTING.md](TESTING.md)
- **Troubleshooting:** [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
- **Main documentation:** [README.md](README.md)
