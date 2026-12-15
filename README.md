# MeshCore SAME/EAS Alerter

<div align="center">

[![License: MIT](https://img.shields.io/badge/License-MIT-yellow.svg)](https://opensource.org/licenses/MIT)
[![Language: Rust](https://img.shields.io/badge/Language-Rust-orange.svg)](https://www.rust-lang.org/)
[![Docker Support](https://img.shields.io/badge/Docker-Supported-blue.svg)](https://www.docker.com/)

[National Weather Service](https://www.weather.gov/) • [Emergency Alert System](https://www.fema.gov/emergency-managers/practitioners/integrated-public-alert-warning-system/public/emergency-alert-system) • [MeshCore Network](https://meshcore.co.uk)

</div>

---

## 📡 Overview

The **MeshCore SAME/EAS Alerter** is a high-performance Rust application that receives SAME/EAS (Specific Area Message Encoding / Emergency Alert System) warnings broadcast by the National Weather Service and automatically forwards them to a MeshCore network.

### Key Features

✅ **Real-time Alert Processing** - Instantly captures and processes SAME/EAS broadcasts  
✅ **Hashtag Channel Support** - Use friendly names like `#weather` and `#testing` instead of channel numbers  
✅ **Auto-Channel Creation** - Automatically creates MeshCore channels if they don't exist  
✅ **Multiple Connection Methods** - Serial port or TCP/IP connections  
✅ **Location Filtering** - Filter alerts by county/location codes  
✅ **Docker Support** - Deploy anywhere with one command  
✅ **No WiFi Required** - Works on local mesh networks only  
✅ **Low Resource Usage** - Minimal CPU and memory footprint  
✅ **Comprehensive Logging** - Track all alerts and system events  

### What It Does

1. **Receives** SAME/EAS broadcasts via RTL-SDR radio receiver at 162.40-162.55 MHz
2. **Decodes** the SAME/EAS message format and location codes
3. **Filters** alerts based on your configured location codes
4. **Sends** alerts to your MeshCore network via serial port or TCP connection
5. **Creates** channels automatically (#weather, #testing, etc.)
6. **Logs** all activity for monitoring and debugging

---

## 🚀 Quick Start (2 Minutes)

### Prerequisites

- Docker & Docker Compose installed
- RTL-SDR dongle connected to your computer
- MeshCore Companion node connected to `/dev/ttyUSB1`

### Installation & Run

```bash
# 1. Clone repository
git clone https://github.com/Mambo430/MeshCore-SAME-EAS-Alerter.git
cd MeshCore-SAME-EAS-Alerter

# 2. Set your frequency in docker-compose.yml
# Visit https://www.weather.gov/nwr/ to find your local frequency
# Default is 162.550 MHz (162550000 Hz) - most common nationwide
# Edit docker-compose.yml and change RTL_FREQUENCY to your frequency in Hz

# 3. Start!
docker-compose up
```

**That's it!** The container automatically:
- Detects RTL-SDR and MeshCore devices
- Connects to your MeshCore node
- Creates #weather and #testing channels
- Begins listening for SAME/EAS alerts

---

## 📚 Documentation

| Document | Purpose |
|----------|---------|
| **[DEPLOYMENT.md](DEPLOYMENT.md)** | Complete deployment guide (Docker & native) |
| **[CONFIGURATION.md](CONFIGURATION.md)** | All configuration options and environment variables |
| **[HARDWARE.md](HARDWARE.md)** | Hardware setup (RTL-SDR, antennas, connections) |
| **[TESTING.md](TESTING.md)** | Hardware testing and verification procedures |
| **[TROUBLESHOOTING.md](TROUBLESHOOTING.md)** | Diagnose and fix common issues |

---

## 🎯 Configuration Quick Reference

### Environment Variables (docker-compose.yml)

```yaml
environment:
  RTL_FREQUENCY: "162550000"      # Your frequency in Hz (find at weather.gov/nwr/)
  RTL_SAMPLE_RATE: "48000"        # Audio sample rate (default is fine)
  MESHCORE_PORT: "/dev/ttyUSB1"   # Serial port to MeshCore node
  ALERT_CHANNEL: "#weather"       # Channel for real weather alerts
  TEST_CHANNEL: "#testing"        # Channel for test messages
  LOG_LEVEL: "info"               # Logging level: off, error, warn, info, debug, trace
  AUTO_CREATE: "true"             # Automatically create channels if they don't exist
```

### Common Frequencies

Find your local frequency at: **https://www.weather.gov/nwr/** (enter your ZIP code)

| Region | Frequency | Hz |
|--------|-----------|-----|
| East US | 162.400 MHz | `162400000` |
| Nationwide | 162.550 MHz | `162550000` ⭐ (most common) |
| Public Safety | 162.600 MHz | `162600000` |

---

## 🔧 Docker Commands

```bash
# Start in foreground (see all logs)
docker-compose up

# Start in background
docker-compose up -d

# View logs
docker-compose logs -f

# Stop
docker-compose down

# Restart with new configuration
docker-compose restart

# Rebuild after code changes
docker-compose up --build

# View specific service logs
docker-compose logs -f meshcore-alerter
```

---

## 📋 System Architecture

The alerter consists of two main processes running in a single container:

1. **rtl_fm** - RTL-SDR tuner that receives and demodulates the radio signal
2. **MeshCore-SAME-EAS-Alerter** - Main application that decodes and processes alerts

```
RTL-SDR Device
    ↓
rtl_fm (audio stream)
    ↓
MeshCore-SAME-EAS-Alerter (decode SAME/EAS)
    ↓
meshcli (send via serial port)
    ↓
MeshCore Device → Channels (#weather, #testing, etc.)
```

---

## 🛠️ Advanced Usage

### Native Installation (Linux)

For advanced users who want to run directly on the host system without Docker:

See **[DEPLOYMENT.md](DEPLOYMENT.md)** for native installation instructions.

### Custom Location Filtering

To only receive alerts for specific locations:

```yaml
environment:
  LOCATIONS: "012057,012081,012101"  # Comma-separated location codes
```

Get location codes from your alerts or at: https://www.weather.gov/

### Network Connection (Alternative to Serial)

To connect via TCP/IP instead of serial port:

```yaml
environment:
  MESHCORE_HOST: "192.168.1.100:5000"  # IP:PORT of MeshCore node
```

---

## 🐛 Troubleshooting

**RTL-SDR not detected?**  
→ Check [TROUBLESHOOTING.md](TROUBLESHOOTING.md) - RTL-SDR Device Not Detected

**Messages not appearing in MeshCore?**  
→ See [TROUBLESHOOTING.md](TROUBLESHOOTING.md) - Messages Not Appearing in MeshCore

**Can't decode SAME/EAS?**  
→ Verify your frequency and antenna at [HARDWARE.md](HARDWARE.md)

**Container won't start?**  
→ Check logs with `docker-compose logs` and see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)

---

## 📊 Testing

### Quick Test

Send a test message manually to verify everything works:

```bash
# Inside the container
docker-compose exec meshcore-alerter bash -c "
  meshcli -s /dev/ttyUSB1 chan 1 'Test'
"
```

You should see an auto-reply "ACK at Apollo Beach, FL" in your MeshCore node.

For comprehensive testing procedures, see **[TESTING.md](TESTING.md)**.

---

## 📄 License

This project is licensed under the **MIT License** - see [LICENSE](LICENSE) file for details.

---

## 🔗 Resources

- **MeshCore Project** - https://meshcore.co.uk
- **NWS Weather Radio** - https://www.weather.gov/nwr/
- **Emergency Alert System** - https://www.fema.gov/emergency-managers/practitioners/integrated-public-alert-warning-system/public/emergency-alert-system
- **SAME/EAS Format** - https://en.wikipedia.org/wiki/Specific_Area_Message_Encoding
- **RTL-SDR Resources** - https://www.rtl-sdr.com/

---

## 💡 Contributing

Found a bug or have a feature request? Please open an issue on GitHub.

Contributions are welcome! Please ensure your code follows Rust conventions and includes tests.

---

## ⚠️ Disclaimer

This software is provided as-is. While it has been tested, emergency alert systems are critical infrastructure. **Always maintain backup alert systems** and test thoroughly in your environment before relying on this for production use.
