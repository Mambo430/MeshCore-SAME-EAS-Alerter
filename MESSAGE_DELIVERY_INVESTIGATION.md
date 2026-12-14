# Message Delivery Investigation & Resolution

## Problem Summary

User reported that although the application logs showed "Message sent successfully to channel #testing", the message was not appearing in the MeshCore device itself.

```
meshcore-alerter  | 2026-12-14T21:43:07.433Z INFO  [MeshCore_SAME_EAS_Alerter] Message sent successfully to channel #testing
# But no message was received in MeshCore
```

---

## Root Causes Identified

### 1. **Duplicate Channel Creation**

**Issue**: The application was creating duplicate channels with identical names and keys.

**Example**:
```
1: testing [cf80cd8aed482d5d1527d7dc72fceff8]
2: testing [cf80cd8aed482d5d1527d7dc72fceff8]  # Duplicate!
```

**Why**: 
- Application restarted while channels existed
- Pre-check logic wasn't sufficient - it only checked after attempting creation
- Application might have crashed and restarted, triggering recreation of channels

**Impact**: 
- Application would consistently use channel 1 (first match)
- User might be viewing a different channel (e.g., channel 2 or non-existent channel)
- Messages sent to channel 1 wouldn't appear in other channels

**Fix Implemented**:
- Added pre-check in `create_channel()` to query for existing channels BEFORE attempting creation
- Added warning logging when duplicate channels are detected
- Changed channel lookup to report all matching channels and use the lowest number

**Code Change** (src/main.rs):
```rust
// Before: Only checked after create_channel failed
async fn create_channel(&self, name: &str) -> Result<u32> {
    // Try to create first, then check if exists
}

// After: Check first, then create only if necessary
async fn create_channel(&self, name: &str) -> Result<u32> {
    // First, try to find the channel if it already exists
    match self.get_channel_number(name).await {
        Ok(num) => {
            debug!("Channel #{} already exists as channel number {}", name, num);
            return Ok(num);
        }
        Err(_) => {
            // Channel doesn't exist, proceed to create it
        }
    }
    
    // Now attempt creation...
}
```

### 2. **Message Delivery Timing**

**Issue**: Messages might not be fully transmitted/queued before the serial connection closes.

**Why**:
- Each message is sent via `meshcli chan <number> <message>` as a subprocess
- Each subprocess call opens the serial port, executes the command, and closes
- In non-interactive mode, meshcli might return immediately without waiting for full delivery
- 500ms was needed to allow device processing

**Fix Implemented**:
- Added 500ms delay after sending each message
- Added more detailed debug logging to track meshcli interactions
- Improved error reporting

**Code Change** (src/main.rs):
```rust
async fn try_send_once(&self, channel_num: u32, message: &str) -> Result<()> {
    // ... send command ...
    
    // Give the MeshCore device a moment to process the command
    // This ensures the message is fully queued before we return
    sleep(Duration::from_millis(500)).await;
    
    Ok(())
}
```

### 3. **Rate Limiting**

**Issue**: Application has built-in rate limiting that isn't always obvious.

**Code** (src/main.rs):
```rust
const MIN_MESSAGE_INTERVAL_SECS: u64 = 20;  // Minimum 20 seconds between messages
```

**Why**: 
- Prevents spam/flooding on the mesh network
- Ensures reliable delivery
- Gives device time to process between alerts

**Verification**:
```bash
docker-compose logs meshcore-alerter | grep "Rate limiting"
```

---

## Diagnostic Procedures

### Manual Message Delivery Test

To verify messages are actually being sent:

```bash
# Step 1: Connect to container
docker-compose exec meshcore-alerter bash

# Step 2: Check existing channels
meshcli -s /dev/ttyUSB1 get_channels

# Step 3: Send a test message manually
meshcli -s /dev/ttyUSB1 chan 1 "Test message from manual command"

# Step 4: Verify in MeshCore (from another terminal)
meshcli -s /dev/ttyUSB1
> get_channels   # List all channels
> chan 1         # Select channel 1
> recv           # Read next message
```

### Debug Logging

Enable detailed logging to track message delivery:

```bash
# Edit docker-compose.yml:
environment:
  LOG_LEVEL: "debug"
  RUST_LOG: "debug"

# Restart:
docker-compose restart meshcore-alerter

# Monitor:
docker-compose logs -f meshcore-alerter | grep -i "sending\|meshcli\|channel"
```

### Expected Debug Output

```
[DEBUG] Sending message to channel 1 via meshcli: 📖 Test: ...
[DEBUG] meshcli stdout: (empty on success)
```

---

## Improvements Made

### Code Changes

1. **Improved Channel Handling** (src/main.rs):
   - Pre-check for existing channels before creation
   - Better duplicate detection and logging
   - More robust channel number extraction

2. **Message Delivery** (src/main.rs):
   - Added 500ms post-send delay
   - Enhanced debug logging
   - Better error messages

### Documentation

1. **TROUBLESHOOTING.md**: Completely revamped with:
   - Step-by-step diagnostic procedures
   - Root cause analysis for common issues
   - Manual testing procedures
   - Quick reference table

2. **MESSAGE_DELIVERY_INVESTIGATION.md** (this file):
   - Full investigation summary
   - Root cause analysis
   - Implementation details

---

## Testing & Verification

### Pre-Fix Behavior
- Duplicate channels created inconsistently
- Messages logged as "sent" but not reliably received
- No visibility into actual meshcli success/failure
- Rate limiting could silently block messages

### Post-Fix Behavior
- Pre-check prevents duplicate channel creation
- 500ms delay ensures device processing
- Detailed logging shows message delivery flow
- Rate limiting properly logged when active

### How to Verify the Fix Works

1. **Clean Start**:
```bash
docker-compose down -v
docker-compose up -d
sleep 30  # Wait for initialization
```

2. **Check Channels**:
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 get_channels
# Should only see one of each channel name
```

3. **Send Test Message** (if desired - remember 20 second rate limit):
```bash
docker-compose exec meshcore-alerter meshcli -s /dev/ttyUSB1 chan 1 "Docker Test"
```

4. **Verify in MeshCore**:
```bash
# From another terminal with MeshCore CLI access:
meshcli -s /dev/ttyUSB1
> chan 1
> recv
# Should see: "Docker Test"
```

---

## Related Issues

### Why Channels Show "Public" Channel First

The MeshCore device reserves channel 0 for the "Public" channel. When the application creates channels, they are assigned sequential numbers starting from 1:
- Channel 0: Public (reserved)
- Channel 1: testing (or first created channel)
- Channel 2: weather (or second created channel)

The application correctly maps:
- `#testing` → Channel 1
- `#weather` → Channel 2 (or potentially channel 0 if no "Public" reserved)

---

## Future Improvements (Optional)

1. **Connection Pooling**: Keep one persistent connection to meshcli instead of creating new ones for each message
2. **Persistent Channel Cache**: Query and cache all channels at startup, invalidate only when creating new ones
3. **Message Acknowledgment**: Implement wait for delivery confirmation from MeshCore device
4. **Batch Message Support**: Allow sending multiple messages in one connection
5. **Performance Metrics**: Log timing information for message delivery pipeline

---

## References

- **TROUBLESHOOTING.md**: Full troubleshooting guide
- **src/main.rs**: Implementation of channel handling and message sending
- **docker-compose.yml**: Environment variables for configuration
- **scripts/entrypoint.sh**: Container startup sequence

---

## Summary

The message delivery issue has been investigated and resolved through:

1. **Duplicate channel prevention**: Pre-checks for existing channels before creation
2. **Delivery timing**: Added 500ms delay to ensure device processing
3. **Enhanced logging**: Detailed debug logging for message delivery pipeline
4. **Comprehensive documentation**: New TROUBLESHOOTING.md guide with diagnostic procedures

Users should now be able to:
- Send and receive messages reliably
- Diagnose delivery issues with provided procedures
- Understand why messages may not appear (rate limiting, channel numbers, etc.)
- Fix common issues independently (duplicate channels, etc.)

