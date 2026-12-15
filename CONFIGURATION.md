# Configuration Guide

All configuration options for MeshCore SAME/EAS Alerter.

## Environment Variables

Set these before running to customize behavior. Use with native script or systemd service.

### RTL-SDR Configuration
- **`RTL_FM_DEVICE`** - RTL-SDR device ID (default: `00000001`)
  - Use when you have multiple RTL-SDR devices
  - Example: `RTL_FM_DEVICE=00000002`

- **`RTL_FM_FREQUENCY`** - Frequency in Hz (default: `162550000` = 162.550 MHz)
  - Must be in NWS frequency range: 162.400-162.600 MHz
  - Examples:
    - WX1 (East US): `162400000`
    - WX7 (Nationwide): `162550000`
    - WX9 (Public Safety): `162600000`
  - Find your local frequency: https://www.weather.gov/nwr/

### MeshCore Connection
Choose **one** of these:

- **`MESHCORE_PORT`** - Serial port path (default: `/dev/ttyUSB1`)
  - For serial connection to MeshCore node
  - Examples: `/dev/ttyUSB0`, `/dev/ttyUSB1`, `/dev/ttyUSB2`
  - Determine which: `ls -la /dev/ttyUSB*` and `meshcli -s /dev/ttyUSB1 info`

- **`MESHCORE_HOST`** - Network address (alternative to MESHCORE_PORT)
  - For network connection to remote MeshCore node
  - Format: `IP:PORT`
  - Example: `192.168.1.100:4160`
  - If set, MESHCORE_PORT is ignored

### Channel Configuration
- **`ALERT_CHANNEL`** - Channel for weather alerts (default: `#weather`)
  - Supports numeric (0-39) or named (#channel-name) format
  - Examples: `#weather`, `#alerts`, `#nws`, `0`, `5`
  - **Must start with # for named channels**

- **`TEST_CHANNEL`** - Channel for test messages (default: `#testing`)
  - Set to empty string to disable test messages
  - Example: `TEST_CHANNEL=""`

- **`REGION_SCOPE`** - Optional MeshCore flood scope for outgoing channel messages
  - Leave empty (default) to use normal unscoped flooding
  - Set to a configured MeshCore region name, such as `#local`
  - Applies to alert and test messages, including every chunk of a long alert
  - The region must be configured on repeaters along the route

### Processing Options
- **`AUTO_CREATE_CHANNELS`** - Auto-create channels if missing (default: `true`)
  - Values: `true`, `false`, `1`, `0`
  - If false, channels must exist before alerts can be posted
  - Example: `AUTO_CREATE_CHANNELS=false`

### Logging & Performance
- **`LOG_LEVEL`** - Logging verbosity (default: `info`)
  - Levels: `off`, `error`, `warn`, `info`, `debug`, `trace`
  - `off` - No output except errors
  - `error` - Only errors
  - `warn` - Warnings and errors
  - `info` - General information (recommended)
  - `debug` - Detailed debugging information
  - `trace` - Very detailed tracing
  - Example: `LOG_LEVEL=debug`

### Application Override
- **`ALERTER_BIN`** - Custom binary location
  - Default: auto-detect (./target/release → /usr/local/bin → /usr/bin)
  - Example: `ALERTER_BIN=/opt/meshcore/MeshCore-SAME-EAS-Alerter`

## CLI Arguments

Pass these directly to the binary. Use when deploying with Docker or systemd.

### Format
```bash
./target/release/MeshCore-SAME-EAS-Alerter [OPTIONS]
```

### Connection Arguments
```
--port <PATH>        Serial port for MeshCore (e.g., /dev/ttyUSB1)
--host <IP:PORT>     Network address for MeshCore (e.g., 192.168.1.100:4160)
                     Use either --port or --host, not both
```

### Channel Arguments
```
--alert-channel <NAME>    Channel for alerts
                          Accepts: numeric (0-39) or named (#channel-name)
                          Default: 0
                          Examples: 5, "#weather", "#alerts"

--test-channel <NAME>     Channel for test messages
                          If not provided, test messages are ignored
                          Default: not set
                          Examples: 1, "#testing", "#tests"

--region-scope <NAME>     Optional MeshCore flood scope for outgoing messages
                          Omit this option for normal unscoped flooding
                          Example: "#local"
```

### Processing Arguments
```
--auto-create-channels    Flag to automatically create channels
                          No value needed - just include the flag
                          Default: not set (channels must exist)
```

### Audio Arguments
```
--rate <HZ>              Audio sample rate from rtl_fm
                         Default: 48000 Hz
                         Common: 48000 (most compatible)
```

### Filtering Arguments
```
--locations <CODES>      Comma-separated FIPS county codes to monitor
                         If not set, all locations are accepted
                         Example: "12086,12021,12033"
                         (These are Florida counties - look up your FIPS codes)
```

### Logging Arguments
```
--log-level <LEVEL>      Logging verbosity
                         Accepts: off, error, warn, info, debug, trace
                         Default: info
```

### Help
```
--help, -h               Display help message and exit
```

## Configuration Examples

### Example 1: Native Script with Environment Variables
```bash
export RTL_FM_FREQUENCY=162400000
export MESHCORE_PORT=/dev/ttyUSB0
export ALERT_CHANNEL="#weather-east"
export REGION_SCOPE="#local"
export LOG_LEVEL=debug
bash ./meshcore-same-eas-alerter.sh
```

### Example 2: Native Binary with CLI Arguments
```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --port /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing" \
  --auto-create-channels \
  --log-level info
```

### Example 3: Docker with Environment Variables
```bash
export RTL_FM_FREQUENCY=162550000
export MESHCORE_PORT=/dev/ttyUSB1
export ALERT_CHANNEL="#weather"
bash ./meshcore-same-eas-alerter.sh
```

### Example 4: Systemd Service with Environment File
Create `/etc/systemd/system/meshcore-same-eas-alerter.service.d/override.conf`:
```ini
[Service]
Environment="RTL_FM_FREQUENCY=162400000"
Environment="ALERT_CHANNEL=#weather-local"
Environment="LOG_LEVEL=debug"
```

Then reload:
```bash
sudo systemctl daemon-reload
sudo systemctl restart meshcore-same-eas-alerter
```

### Example 5: Multiple Instances (Different Frequencies)
Create separate service files:
```bash
# Service 1: Primary frequency
/etc/systemd/system/meshcore-alerter-primary.service
Environment="RTL_FM_FREQUENCY=162550000"
Environment="ALERT_CHANNEL=#weather"

# Service 2: Secondary frequency
/etc/systemd/system/meshcore-alerter-secondary.service
Environment="RTL_FM_FREQUENCY=162400000"
Environment="ALERT_CHANNEL=#weather-alt"
```

## Frequency Reference

### US National Weather Service (NWS) Frequencies

| Channel | Frequency | Region | Notes |
|---------|-----------|--------|-------|
| WX1 | 162.400 MHz | East US, Caribbean | Popular in Northeast |
| WX2 | 162.425 MHz | Upper Midwest | Used in some areas |
| WX3 | 162.450 MHz | Great Lakes, Northeast | Secondary for some areas |
| WX4 | 162.475 MHz | Midwest | Used in some areas |
| WX5 | 162.500 MHz | West Coast, Mountain | Western US |
| WX6 | 162.525 MHz | Hawaii, Alaska | Remote areas |
| WX7 | 162.550 MHz | **Nationwide default** | **Most common** |
| WX8 | 162.575 MHz | Secondary nationwide | Backup frequency |
| WX9 | 162.600 MHz | Public Safety | Emergency services |

**Find your local frequency:** https://www.weather.gov/nwr/

## Default Values

| Setting | Default | Environment Variable | CLI Argument |
|---------|---------|----------------------|--------------|
| RTL-SDR Device ID | 00000001 | `RTL_FM_DEVICE` | (none - set before running) |
| Frequency | 162.550 MHz | `RTL_FM_FREQUENCY` | (none - set before running) |
| MeshCore Port | /dev/ttyUSB1 | `MESHCORE_PORT` | `--port` |
| MeshCore Host | (none) | `MESHCORE_HOST` | `--host` |
| Alert Channel | 0 | `ALERT_CHANNEL` | `--alert-channel` |
| Test Channel | (none) | `TEST_CHANNEL` | `--test-channel` |
| Region Scope | (none; unscoped) | `REGION_SCOPE` | `--region-scope` |
| Auto-create Channels | false | `AUTO_CREATE_CHANNELS` | `--auto-create-channels` |
| Sample Rate | 48000 Hz | (none) | `--rate` |
| Location Filter | (none) | (none) | `--locations` |
| Log Level | info | `LOG_LEVEL` | `--log-level` |

## Configuration Priority

When both environment variable and CLI argument are provided:
**CLI argument takes precedence over environment variable**

Example:
```bash
export ALERT_CHANNEL="#default-channel"
./target/release/MeshCore-SAME-EAS-Alerter --alert-channel "#override-channel"
# Result: Uses #override-channel
```

## Validation

The application validates all configuration on startup:

- **Port**: Must exist and be readable
- **Frequency**: Must be between 24-1766 MHz
- **Channel names**: Must start with # for named channels, or be 0-39 for numeric
- **Log level**: Must be one of: off, error, warn, info, debug, trace
- **Sample rate**: Must be positive integer

If validation fails, the application will display an error message and exit.

## Testing Configuration

```bash
# Check if config is valid without running
./target/release/MeshCore-SAME-EAS-Alerter \
  --port /dev/null \
  --alert-channel "#weather" \
  --log-level info
# If it starts and doesn't error, config is valid
```

---

For deployment methods, see [DEPLOYMENT.md](DEPLOYMENT.md)
For troubleshooting configuration issues, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
