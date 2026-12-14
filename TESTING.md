# Testing & Verification

Verify hardware, build, and functionality.

## Hardware Pre-Flight Checklist

Before running any tests, verify your hardware:

```bash
# 1. RTL-SDR detected
lsusb | grep -i "realtek\|dvb"
# Should show: Realtek Semiconductor RTL2832U

# 2. RTL-SDR working
rtl_test -t
# Should show: "test passed"

# 3. MeshCore connected
ls -la /dev/ttyUSB*
# Should show /dev/ttyUSB0, /dev/ttyUSB1, etc.

# 4. MeshCore responding
meshcli -s /dev/ttyUSB1 info
# Should show node information
```

## Basic Functionality Tests

### Test 1: Binary Help
```bash
./target/release/MeshCore-SAME-EAS-Alerter --help
```

Expected: Shows all command-line options and exits without errors.

### Test 2: Channel Name Validation

**Hashtag channel:**
```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --alert-channel "#weather" \
  --companion-node /dev/null \
  --log-level debug 2>&1 | head -20
```

Expected: Attempts connection (fails on /dev/null, which is normal).

**Numeric channel:**
```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --alert-channel 0 \
  --companion-node /dev/null \
  --log-level debug 2>&1 | head -20
```

Expected: Same behavior as hashtag test.

### Test 3: Auto-Create Channels

```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#test-weather" \
  --test-channel "#test-testing" \
  --auto-create-channels \
  --log-level info
```

Expected:
- Connects to MeshCore
- Logs channel creation
- Run for 5 seconds then `Ctrl+C`
- Verify channels exist: `meshcli -s /dev/ttyUSB1 channels`

### Test 4: Real Alert Processing

With rtl_fm running and piping to alerter:

```bash
# Terminal 1: RTL-SDR stream
rtl_fm -f 162550000 -s 48000 -r 48000

# Terminal 2: Run alerter
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --log-level info
```

Expected:
- Logs show "Connected to MeshCore"
- Logs show "Listening for SAME/EAS alerts"
- When alerts are broadcast, logs show decode results
- Messages appear in `#weather` channel

## Unit Tests

Run the built-in Rust unit tests:

```bash
cargo test
```

Expected output:
- All tests pass
- Shows test names and results

## Docker Testing

### Test 1: Build Succeeds

```bash
docker-compose build
```

Expected: Build completes without errors.

### Test 2: Container Starts

```bash
docker-compose up -d
sleep 3
docker-compose logs | head -50
```

Expected:
- Container runs
- No immediate errors
- Shows configuration and startup messages

### Test 3: Container Stops Cleanly

```bash
docker-compose down
```

Expected: Container stops without errors.

## Manual System Test (End-to-End)

1. **Start RTL-SDR stream:**
   ```bash
   rtl_fm -f 162550000 -s 48000 -r 48000
   ```

2. **In another terminal, start alerter:**
   ```bash
   ./target/release/MeshCore-SAME-EAS-Alerter \
     --companion-node /dev/ttyUSB1 \
     --alert-channel "#weather" \
     --auto-create-channels \
     --log-level info
   ```

3. **Watch for real alerts:**
   - Monitor logs for SAME/EAS decodes
   - Check channel for messages
   - Wait for actual NWS broadcasts (can take hours)

4. **Or send test message manually:**
   ```bash
   meshcli -s /dev/ttyUSB1 message send weather "Test: MeshCore SAME/EAS Alerter working"
   ```

## Verification Checklist

- [ ] Hardware detected (RTL-SDR and MeshCore)
- [ ] `rtl_test -t` passes
- [ ] `--help` works
- [ ] Binary runs with test arguments
- [ ] Channels created with `--auto-create-channels`
- [ ] Docker builds without errors
- [ ] Docker container starts and logs show no errors
- [ ] Can send test message via meshcli
- [ ] Real alerts received and formatted correctly (if testing during active NWS broadcasts)

---

For configuration help, see [CONFIGURATION.md](CONFIGURATION.md)
For troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
  --log-level debug 2>&1 | head -20
```

**Expected:** Attempts to connect (will fail on /dev/null, which is expected)

**Invalid channel (should fail gracefully):**
```bash
./target/release/MeshCore-SAME-EAS-Alerter \
  --alert-channel "###" \
  --port /dev/null 2>&1 | grep -i "invalid\|error\|empty"
```

**Expected:** Shows error message about invalid channel

---

### Test 3: Script Help
```bash
bash ./meshcore-same-eas-alerter.sh --help
```

**Expected output:**
- Shows usage information
- Shows environment variables
- Exits without errors
- Does not start services

---

## Integration Tests

### Test 4: RTL-SDR Signal Detection

**Record 5 seconds of audio:**
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  sox -t raw -r 48000 -b 16 -e signed -c 1 - output.wav &

sleep 5
killall rtl_fm sox

# Check audio level
sox output.wav -n stats
```

**Expected output:**
- Shows RMS and Peak Power
- RMS Power > 0.00 (at least some signal)
- Good signal: 0.05-0.3 or higher
- Weak signal: 0.01-0.05
- No signal: 0.00

**Strong signal test (verify antenna working):**
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  sox -t raw -r 48000 -b 16 -e signed -c 1 - -n power
```

**Expected:** Continuous power output showing signal level

---

### Test 5: MeshCore Channel Operations

**List existing channels:**
```bash
meshcli -s /dev/ttyUSB1 channels
```

**Create test channel:**
```bash
meshcli -s /dev/ttyUSB1 channel create testchannel
# Or with hashtag:
meshcli -s /dev/ttyUSB1 channel create weather
```

**Verify channel created:**
```bash
meshcli -s /dev/ttyUSB1 channels
```

**Expected:** New channel appears in list

**Send test message:**
```bash
meshcli -s /dev/ttyUSB1 message send testchannel "Test message from alerter"
```

**Read messages:**
```bash
meshcli -s /dev/ttyUSB1 read testchannel
```

**Expected:** Message appears with timestamp

---

### Test 6: Docker Build

```bash
cd /home/spiritual/MeshCore-SAME-EAS-Alerter
docker-compose build --no-cache
```

**Expected:**
- Build completes without errors
- Final image is ready
- No "failed to get" or network errors

**If build fails:** See [Docker troubleshooting](DOCKER.md#build-fails-network-error-or-cannot-fetch-dependency)

---

### Test 7: Docker Run (Basic)

**Run without audio (should handle gracefully):**
```bash
docker compose run --rm meshcore-alerter --help
```

**Expected output:**
- Shows help message
- Exits cleanly
- No errors

**Run with TTY check:**
```bash
docker compose run --rm meshcore-alerter \
  --companion-node /dev/null \
  --log-level debug 2>&1 | head -20
```

**Expected:** Attempts to connect (will fail on /dev/null, which is expected)

---

### Test 8: Docker Run with Audio

**Using test tone:**
```bash
# Generate 10 seconds of test audio
sox -n -t raw -r 48000 -b 16 -e signed -c 1 test.raw \
  synth 10 sine 500

# Pipe to container
cat test.raw | docker compose run -T meshcore-alerter \
  --companion-node /dev/null \
  --log-level info
```

**Expected:** Container processes audio without errors

**Using actual RTL-SDR (if available):**
```bash
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  timeout 10 docker compose run -T meshcore-alerter \
  --companion-node /dev/ttyUSB1 \
  --alert-channel "#weather" \
  --test-channel "#testing"
```

**Expected:** Receives audio, processes it, connects to MeshCore

---

## System Tests

### Test 9: Script Execution

**Run with defaults:**
```bash
timeout 5 bash ./meshcore-same-eas-alerter.sh
```

**Expected:** 
- Starts without errors
- Shows configuration being used
- Attempts to start (will timeout, which is expected)

**Run with custom environment:**
```bash
export ALERT_CHANNEL="#emergency"
export TEST_CHANNEL="#warnings"
timeout 5 bash ./meshcore-same-eas-alerter.sh
```

**Expected:** Shows custom configuration

---

### Test 10: System Service

**Install service:**
```bash
sudo cp meshcore-same-eas-alerter.service /etc/systemd/system/
sudo systemctl daemon-reload
```

**Check service file:**
```bash
cat /etc/systemd/system/meshcore-same-eas-alerter.service
```

**Expected:** Shows valid systemd service configuration

**Start service:**
```bash
sudo systemctl start meshcore-same-eas-alerter
```

**Check status:**
```bash
sudo systemctl status meshcore-same-eas-alerter
```

**Expected:**
- Status shows "active (running)" or "inactive (dead)"
- No errors

**View logs:**
```bash
sudo journalctl -fu meshcore-same-eas-alerter
```

**Expected:** Shows application startup and runtime logs

**Stop service:**
```bash
sudo systemctl stop meshcore-same-eas-alerter
sudo systemctl status meshcore-same-eas-alerter
# Should show "inactive (dead)"
```

---

## End-to-End Test

### Complete Flow Test

```bash
# 1. Clear everything
docker-compose down
sudo systemctl stop meshcore-same-eas-alerter 2>/dev/null

# 2. Build fresh
docker-compose build --no-cache

# 3. Start Docker container
docker-compose up -d

# 4. Verify running
docker-compose logs | head -20

# 5. Send test via rtl_fm
rtl_fm -f 162550000 -s 48000 -r 48000 2>/dev/null | \
  timeout 20 cat | \
  docker compose exec -T meshcore-alerter \
  bash -c 'timeout 15 /app/MeshCore-SAME-EAS-Alerter --companion-node /dev/null --log-level debug' || true

# 6. Check channels
meshcli -s /dev/ttyUSB1 channels

# 7. Verify #weather channel exists
meshcli -s /dev/ttyUSB1 channels | grep weather

# 8. Send test message
meshcli -s /dev/ttyUSB1 message send weather "Test from alerter"

# 9. Read message
meshcli -s /dev/ttyUSB1 read weather
```

**Expected:**
- Container builds and runs
- Channels created successfully
- Test message appears in channel
- No errors in logs

---

## Performance Tests

### Test 11: Resource Usage

**Check CPU and memory:**
```bash
docker stats meshcore-alerter --no-stream
```

**Expected:**
- CPU: < 10% normally, < 50% during heavy audio processing
- Memory: < 100 MB

**Check after long run:**
```bash
# Start container
docker-compose up -d

# Let it run for 10 minutes
sleep 600

# Check resource usage
docker stats meshcore-alerter --no-stream

# Logs (check for errors)
docker-compose logs | tail -50
```

**Expected:** No memory leaks, stable resource usage

---

### Test 12: Network Stability

**Test network connection to remote MeshCore:**
```bash
# If using TCP/IP connection
./target/release/MeshCore-SAME-EAS-Alerter \
  --companion-node 192.168.1.100:4242 \
  --alert-channel "#weather" \
  --log-level debug 2>&1 | head -20
```

**Expected:**
- Connects or times out gracefully
- Shows connection attempt in logs
- Handles disconnection gracefully

---

## Automated Test Script

Create a test script for quick validation:

```bash
cat > run_tests.sh << 'TEST_SCRIPT'
#!/bin/bash
set -e

echo "=== MeshCore SAME/EAS Alerter Test Suite ==="

# Test 1: Help
echo -n "Test 1: Binary help... "
./target/release/MeshCore-SAME-EAS-Alerter --help > /dev/null 2>&1 && echo "✓ PASS" || echo "✗ FAIL"

# Test 2: Docker build
echo -n "Test 2: Docker build... "
docker-compose build --no-cache > /dev/null 2>&1 && echo "✓ PASS" || echo "✗ FAIL"

# Test 3: Docker run
echo -n "Test 3: Docker run... "
docker-compose run --rm meshcore-alerter --help > /dev/null 2>&1 && echo "✓ PASS" || echo "✗ FAIL"

# Test 4: RTL-SDR
echo -n "Test 4: RTL-SDR detection... "
lsusb | grep -i "realtek\|dvb" > /dev/null 2>&1 && echo "✓ PASS" || echo "✗ SKIP (hardware not found)"

# Test 5: MeshCore connection
echo -n "Test 5: MeshCore connection... "
meshcli -s /dev/ttyUSB1 info > /dev/null 2>&1 && echo "✓ PASS" || echo "✗ FAIL"

echo "=== Tests Complete ==="
TEST_SCRIPT

chmod +x run_tests.sh
./run_tests.sh
```

---

## Continuous Testing

### Monitor Production Deployment

```bash
# Check logs every 5 seconds
watch -n 5 'docker-compose logs --tail 10'

# Or continuous follow
docker-compose logs -f

# Alert on errors
docker-compose logs -f | grep -i "error\|failed\|critical"
```

---

## Test Results Reporting

After running all tests, create a summary:

```bash
cat > TEST_RESULTS.md << 'RESULTS'
# Test Results - [DATE]

## Pre-Flight
- [ ] RTL-SDR detected
- [ ] RTL-SDR functional
- [ ] MeshCore connected
- [ ] MeshCore responding

## Unit Tests
- [ ] Binary help
- [ ] Channel validation
- [ ] Script help

## Integration Tests
- [ ] RTL-SDR audio
- [ ] MeshCore channels
- [ ] Docker build
- [ ] Docker run

## System Tests
- [ ] Script execution
- [ ] System service

## End-to-End
- [ ] Full flow working

## Performance
- [ ] CPU usage acceptable
- [ ] Memory usage acceptable
- [ ] No memory leaks

## Notes
[Document any issues or observations]
RESULTS

cat TEST_RESULTS.md
```

---

For quick start, see [QUICKSTART.md](QUICKSTART.md)
For detailed troubleshooting, see [TROUBLESHOOTING.md](TROUBLESHOOTING.md)
For configuration options, see [CONFIGURATION.md](CONFIGURATION.md)
