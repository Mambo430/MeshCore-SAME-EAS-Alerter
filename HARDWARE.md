# Hardware & Antenna Setup

Selecting, installing, and testing RTL-SDR hardware.

## What You Need

### RTL-SDR Dongle (~$30)

Purpose: Receives NWS weather broadcasts on 162.5 MHz

**Recommended:**
- Nooelec - Reliable, good support
- RTL-SDR Blog - Popular, well-documented
- Generic RTL2832U - Budget option

**What to Look For:**
- RTL2832U chipset
- SMA antenna connector (not MCX)
- USB Type-A connector
- Good frequency stability reviews

**Where to Buy:** Amazon, RTL-SDR Blog Store, Nooelec.com, eBay

### Antenna (~$10-50)

**Budget (~$5-10):**
- DIY 1/4 or 1/2 wave dipole
- Copper wire construction

**Good (~$10-20):**
- Nooelec NESDR SMA antenna
- Compact and tuned for VHF

**Better (~$30-50):**
- Discone antenna
- Wide frequency range
- Outdoor mounting

**Best (~$100+):**
- Weather-sealed outdoor antenna
- Mast mounting
- Professional-grade for 24/7 operation

### Cables (~$5-10)

- **USB Cable:** Included with RTL-SDR
- **SMA Coaxial Cable:** 50-75 ohm, 10-15 feet
- **USB Extension Cable** (optional): Better antenna placement

## Physical Setup

```
RTL-SDR USB Dongle
├─ USB Cable → Computer/Raspberry Pi USB Port
└─ SMA Antenna Port → Antenna (or adapter)
```

## Identify Your Devices

```bash
# List USB devices
lsusb | grep -i "realtek\|dvb"
# Should show RTL2832

# List serial devices
ls -la /dev/ttyUSB*
# Should show /dev/ttyUSB0, /dev/ttyUSB1, etc.
```

## Find Your Frequency

US National Weather Service broadcasts on 9 frequencies:

| Channel | Frequency | Region |
|---------|-----------|--------|
| WX1 | 162.400 MHz | East US |
| WX5 | 162.500 MHz | West Coast |
| **WX7** | **162.550 MHz** | **Nationwide default** |
| WX9 | 162.600 MHz | Public Safety |

**Find local frequency:**
1. Visit https://www.weather.gov/nwr/
2. Enter your ZIP code
3. Use primary frequency (usually 162.550 MHz)

## Test Reception

```bash
# Quick signal test
rtl_fm -f 162550000 | sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power
# Output: Good >0.05, Weak 0.01-0.05, None 0.00

# Record 10-second sample
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  sox -t raw -r 48000 -b 16 -e signed -c 1 - output.wav &
sleep 10; killall rtl_fm sox

# Analyze audio
sox output.wav -n stats

# Play audio
aplay output.wav
```

## Identify RTL-SDR vs MeshCore

```bash
# Test each port
meshcli -s /dev/ttyUSB0 info  # MeshCore?
meshcli -s /dev/ttyUSB1 info  # MeshCore?
meshcli -s /dev/ttyUSB2 info  # MeshCore?

# The one that responds is your MeshCore port
# Use that for --companion-node or MESHCORE_PORT
```

## Verify RTL-SDR Works

```bash
rtl_test -t
# Should complete without errors
# Shows: "test_all passed"
```

## Installation (Linux)

**Ubuntu/Debian:**
```bash
sudo apt-get update
sudo apt-get install rtl-sdr librtlsdr-dev librtlsdr0
```

**Raspberry Pi:**
```bash
sudo apt-get update
sudo apt-get install rtl-sdr
```

## Performance Specs

- **Frequency Range:** 24 MHz - 1,766 MHz
- **Sample Rate:** 1-2.8 MHz
- **Gain:** 0-29 dB
- **Audio Output:** 16-bit PCM mono at 48 kHz
- **Range:** ~40 miles from NWR station (line-of-sight)

## Troubleshooting Hardware

**Device not detected:**
```bash
lsusb | grep -i realtek
# If nothing shown: bad cable, wrong port, or dongle unpowered
```

**No signal received:**
1. Verify frequency: `https://www.weather.gov/nwr/`
2. Check antenna connection and placement
3. Try different USB port
4. Increase gain: `rtl_fm -f 162550000 -g 29`

**Check permissions:**
```bash
sudo usermod -a -G plugdev $USER
# Log out and log back in
```

**Unblock device (if blacklisted):**
```bash
sudo modprobe -r dvb_usb_rtl28xxu
```

## Maintenance

**Monthly:** `rtl_test -t` to verify device

**6 months:** Inspect antenna for damage

**Annually:** Replace outdoor antenna if needed

---

For configuration, see [CONFIGURATION.md](CONFIGURATION.md)
For troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
