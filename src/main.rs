use anyhow::{anyhow, Context, Result};
use byteorder::{NativeEndian, ReadBytesExt};
use csv::ReaderBuilder;
use log::{LevelFilter, debug, info, warn, error};
use rust_embed::RustEmbed;
use clap::Parser;
use sameold::{Message, SameReceiverBuilder, SignificanceLevel};
use serde::Deserialize;
use simple_logger::SimpleLogger;
use std::collections::{HashMap};
use std::io::{self};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::time::sleep;
use std::process::{Command, Stdio};
use strum::EnumMessage;

// ============================================================================
// CONSTANTS
// ============================================================================

#[allow(dead_code)]
const DEFAULT_ALERT_CHANNEL: u32 = 0;
const MESSAGE_CHUNK_SIZE: usize = 140;
const MIN_MESSAGE_INTERVAL_SECS: u64 = 20;
const RETRY_DELAY_SECS: u64 = 5;
const RETRY_ATTEMPTS: u32 = 3;
const AGC_MIN_GAIN: f32 = 1.0 / (i16::MAX as f32);
const AGC_MAX_GAIN: f32 = 1.0 / 200.0;
const AGC_BANDWIDTH: f32 = 0.05;
const SQUELCH_OPEN_POWER: f32 = 0.10;
const SQUELCH_CLOSE_POWER: f32 = 0.05;
const PREAMBLE_MAX_ERRORS: u32 = 2;
const CHANNEL_RANGE_MIN: u32 = 0;
const CHANNEL_RANGE_MAX: u32 = 39;
const CHANNEL_CHECK_INTERVAL_SECS: u64 = 60; // Used in connection health check

// ============================================================================
// EMBEDDED ASSETS
// ============================================================================

#[derive(RustEmbed)]
#[folder = "src"]
struct Asset;

// ============================================================================
// TYPES & STRUCTURES
// ============================================================================

#[derive(Debug, Deserialize)]
struct Record {
    code: String,
    county: String,
    state: String,
}

/// Represents a channel specification - either a numeric channel or a named channel
#[derive(Debug, Clone)]
enum ChannelSpec {
    Numeric(u32),
    Named(String),
}

impl ChannelSpec {
    /// Parse a channel specification from a string
    /// Accepts formats: "0", "#alerts", "#weather-warnings"
    fn parse(input: &str) -> Result<Self> {
        if input.starts_with('#') {
            let name = input[1..].to_string();
            if name.is_empty() {
                return Err(anyhow!("Channel name cannot be empty after #"));
            }
            Ok(ChannelSpec::Named(name))
        } else {
            let num: u32 = input.parse()
                .context(format!("Invalid channel number: '{}'. Must be 0-39 or a channel name starting with #", input))?;
            if !(CHANNEL_RANGE_MIN..=CHANNEL_RANGE_MAX).contains(&num) {
                return Err(anyhow!("Channel number must be between {} and {}, got {}", 
                    CHANNEL_RANGE_MIN, CHANNEL_RANGE_MAX, num));
            }
            Ok(ChannelSpec::Numeric(num))
        }
    }

    fn display(&self) -> String {
        match self {
            ChannelSpec::Numeric(n) => n.to_string(),
            ChannelSpec::Named(name) => format!("#{}", name),
        }
    }
}

/// Configuration for connection to MeshCore node
#[derive(Debug, Clone)]
struct ConnectionConfig {
    host: Option<String>,
    port: Option<String>,
}

impl ConnectionConfig {
    fn new(host: Option<String>, port: Option<String>) -> Self {
        ConnectionConfig { host, port }
    }

    /// Build arguments for meshcli command based on connection config
    fn apply_to_command(&self, cmd: &mut Command) {
        if let Some(ref host) = self.host {
            cmd.arg("-t").arg(host);
        }
        if let Some(ref port) = self.port {
            cmd.arg("-s").arg(port);
        }
    }
}

/// Handles sending messages with rate limiting and retry logic
struct MessageSender {
    last_message_time: Option<Instant>,
    conn_config: ConnectionConfig,
    auto_create_channels: bool,
    region_scope: Option<String>,
    // Map channel names to their numeric IDs
    channel_map: Arc<Mutex<HashMap<String, u32>>>,
}

impl MessageSender {
    fn new(
        conn_config: ConnectionConfig,
        auto_create_channels: bool,
        region_scope: Option<String>,
    ) -> Self {
        MessageSender {
            last_message_time: None,
            conn_config,
            auto_create_channels,
            region_scope,
            channel_map: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Ensure a named channel exists, creating it if necessary and auto_create_channels is enabled
    async fn ensure_channel_exists(&self, name: &str) -> Result<u32> {
        // Check if we already have this channel mapped
        {
            let channel_map = self.channel_map.lock().unwrap();
            if let Some(&channel_num) = channel_map.get(name) {
                return Ok(channel_num);
            }
        }

        if !self.auto_create_channels {
            info!("Channel #{} will be used (auto-create disabled, assuming it exists)", name);
            // If auto-create is disabled, we can't determine the channel number, return error
            return Err(anyhow!("Channel #{} not found and auto-create is disabled", name));
        }

        // Try to create the channel and get its number
        let channel_num = self.create_channel(name).await?;

        // Record the mapping
        {
            let mut channel_map = self.channel_map.lock().unwrap();
            channel_map.insert(name.to_string(), channel_num);
        }

        info!("Channel #{} created successfully as channel number {}", name, channel_num);
        Ok(channel_num)
    }

    /// Create a named channel and return its channel number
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

        let mut cmd = Command::new("meshcli");
        self.conn_config.apply_to_command(&mut cmd);

        // Use add_channel command which is the standard way to create channels
        // Always prefix with # to ensure channels are created as hashtag channels
        let channel_name = if name.starts_with('#') {
            name.to_string()
        } else {
            format!("#{}", name)
        };
        cmd.arg("add_channel").arg(&channel_name);

        let output = cmd.output()
            .context("Failed to execute meshcli for channel creation")?;

        // Parse the response to get the channel number
        // The response format is typically: "<number>: <name> [<key>]"
        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        // Try to extract channel number from output first
        // Format could be: "1: testing [cf80cd8aed482d5d1527d7dc72fceff8]"
        for line in stdout.lines().chain(stderr.lines()) {
            if line.contains(name) && line.contains(':') {
                // Try to extract number at the beginning
                if let Some(colon_pos) = line.find(':') {
                    if let Ok(num) = line[..colon_pos].trim().parse::<u32>() {
                        return Ok(num);
                    }
                }
            }
        }

        // If we couldn't parse the response, try to query the channel list
        // This handles the case where a channel was created but we couldn't parse the response
        self.get_channel_number(name).await
    }

    /// Query the device to get a channel number by name
    async fn get_channel_number(&self, name: &str) -> Result<u32> {
        let mut cmd = Command::new("meshcli");
        self.conn_config.apply_to_command(&mut cmd);

        cmd.arg("get_channels");

        let output = cmd.output()
            .context("Failed to execute meshcli for channel query")?;

        let stdout = String::from_utf8_lossy(&output.stdout);

        // Parse response format: "0: Public [8b3387e9c5cdea6ac9e5edbaa115cd72]"
        //                        "1: #testing [cf80cd8aed482d5d1527d7dc72fceff8]"
        let mut found_channels = Vec::new();
        
        // Normalize the search name (remove # if present for matching)
        let search_name = name.trim_start_matches('#');
        
        for line in stdout.lines() {
            // Extract the channel name from the line
            // Format: "<number>: <name> [<key>]"
            if let Some(colon_pos) = line.find(':') {
                let after_colon = &line[colon_pos + 1..].trim();
                // The name might have a # prefix
                let channel_name = after_colon.split_whitespace().next().unwrap_or("");
                let normalized_channel_name = channel_name.trim_start_matches('#');
                
                // Match if the names are equal (with or without #)
                if normalized_channel_name == search_name {
                    if let Ok(num) = line[..colon_pos].trim().parse::<u32>() {
                        found_channels.push((num, line.to_string()));
                    }
                }
            }
        }

        if found_channels.is_empty() {
            return Err(anyhow!("Channel #{} not found", name));
        }

        if found_channels.len() > 1 {
            warn!("Found {} channels with name #{}: {:?}", found_channels.len(), name, 
                  found_channels.iter().map(|(n, _)| n).collect::<Vec<_>>());
            warn!("Using channel number {}", found_channels[0].0);
        }

        Ok(found_channels[0].0)
    }

    /// Send a message to the specified channel with automatic retry and rate limiting
    async fn send_message(
        &mut self,
        channel: &ChannelSpec,
        message: &str,
    ) -> Result<()> {
        // Ensure named channels exist first and get their channel number
        let channel_num = match channel {
            ChannelSpec::Numeric(num) => *num,
            ChannelSpec::Named(name) => self.ensure_channel_exists(name).await?,
        };

        // Rate limiting: enforce minimum interval between messages
        if let Some(last_time) = self.last_message_time {
            let elapsed = last_time.elapsed();
            if elapsed < Duration::from_secs(MIN_MESSAGE_INTERVAL_SECS) {
                let wait_time = Duration::from_secs(MIN_MESSAGE_INTERVAL_SECS) - elapsed;
                debug!("Rate limiting: waiting {:?} before next message", wait_time);
                sleep(wait_time).await;
            }
        }

        // Attempt to send with retries
        for attempt in 1..=RETRY_ATTEMPTS {
            match self.try_send_once(channel_num, message).await {
                Ok(()) => {
                    self.last_message_time = Some(Instant::now());
                    info!("Message sent successfully to channel {}", channel.display());
                    return Ok(());
                }
                Err(e) if attempt < RETRY_ATTEMPTS => {
                    warn!("Attempt {}/{} failed: {}. Retrying in {:?}...", 
                        attempt, RETRY_ATTEMPTS, e, Duration::from_secs(RETRY_DELAY_SECS));
                    sleep(Duration::from_secs(RETRY_DELAY_SECS)).await;
                }
                Err(e) => {
                    return Err(anyhow!("Failed to send message after {} attempts: {}", RETRY_ATTEMPTS, e));
                }
            }
        }

        Ok(())
    }

    /// Try to send a message once
    async fn try_send_once(&self, channel_num: u32, message: &str) -> Result<()> {
        let mut cmd = self.channel_message_command(channel_num, message);

        debug!(
            "Sending message to channel {} via meshcli: {}",
            channel_num, message
        );

        let output = cmd.output().context("Failed to execute meshcli")?;

        let stdout = String::from_utf8_lossy(&output.stdout);
        let stderr = String::from_utf8_lossy(&output.stderr);

        if !output.status.success() {
            debug!("meshcli stdout: {}", stdout);
            debug!("meshcli stderr: {}", stderr);
            return Err(anyhow!("meshcli failed: {}", stderr));
        }

        // Give the MeshCore device a moment to process the command
        // This ensures the message is fully queued before we return
        sleep(Duration::from_millis(500)).await;

        debug!("meshcli response: {}", stdout);
        Ok(())
    }

    fn channel_message_command(&self, channel_num: u32, message: &str) -> Command {
        let mut cmd = Command::new("meshcli");
        self.conn_config.apply_to_command(&mut cmd);

        if let Some(scope) = &self.region_scope {
            cmd.arg("scope").arg(scope);
        }

        cmd.arg("chan").arg(channel_num.to_string()).arg(message);
        cmd
    }
}

// ============================================================================
// ARGUMENT PARSING & VALIDATION
// ============================================================================

#[derive(Parser, Debug, Clone)]
#[command(long_about = None)]
struct Args {
    /// Channel to which alerts are sent
    /// Accepts: numeric (0-39) or named (#channel-name)
    #[arg(long, short, default_value = "0")]
    alert_channel: String,

    /// Channel to which test messages are sent
    /// If not provided, test messages will be ignored
    #[arg(long, short)]
    test_channel: Option<String>,

    /// Network address with port of device (format: IP:PORT)
    #[arg(long)]
    host: Option<String>,

    /// Serial port for device connection (e.g., /dev/ttyUSB0)
    #[arg(long)]
    port: Option<String>,

    /// Audio sample rate (default: 48000)
    #[arg(long, short, default_value_t = 48000)]
    rate: u32,

    /// Location codes to filter for (comma-separated)
    /// Leave empty to accept all locations
    #[arg(long, short, value_delimiter = ',', default_value = None, required = false)]
    locations: Vec<String>,

    /// Log level (off, error, warn, info, debug, trace)
    #[arg(long, default_value = "info")]
    log_level: String,

    /// Automatically create channels if they don't exist
    #[arg(long)]
    auto_create_channels: bool,

    /// Optional MeshCore region scope for outgoing channel messages
    #[arg(long)]
    region_scope: Option<String>,
}

impl Args {
    /// Validate all arguments and return validated configuration
    fn validate(&self) -> Result<ValidatedConfig> {
        // Parse and validate channels
        let alert_channel = ChannelSpec::parse(&self.alert_channel)
            .context("Invalid alert channel specification")?;

        let test_channel = if let Some(ref test_ch) = self.test_channel {
            Some(ChannelSpec::parse(test_ch)
                .context("Invalid test channel specification")?)
        } else {
            None
        };

        // Validate host format if provided
        if let Some(ref host) = self.host {
            validate_host_format(host)
                .context("Invalid host format")?;
        }

        // Validate port path if provided
        if let Some(ref port) = self.port {
            validate_port_path(port)
                .context("Invalid port specification")?;
        }

        // Validate sample rate
        if self.rate < 8000 || self.rate > 192000 {
            return Err(anyhow!("Sample rate must be between 8000 and 192000, got {}", self.rate));
        }

        // Validate location codes format
        for loc in &self.locations {
            validate_location_code(loc)
                .context(format!("Invalid location code: {}", loc))?;
        }

        // Parse log level
        let log_level = parse_log_level(&self.log_level)
            .context("Invalid log level")?;

        let region_scope = self
            .region_scope
            .as_deref()
            .map(str::trim)
            .filter(|scope| !scope.is_empty())
            .map(str::to_owned);

        Ok(ValidatedConfig {
            alert_channel,
            test_channel,
            conn_config: ConnectionConfig::new(self.host.clone(), self.port.clone()),
            sample_rate: self.rate,
            location_filters: self.locations.clone(),
            log_level,
            auto_create_channels: self.auto_create_channels,
            region_scope,
        })
    }
}

/// Validated configuration after all checks pass
#[derive(Debug, Clone)]
struct ValidatedConfig {
    alert_channel: ChannelSpec,
    test_channel: Option<ChannelSpec>,
    conn_config: ConnectionConfig,
    sample_rate: u32,
    location_filters: Vec<String>,
    log_level: LevelFilter,
    #[allow(dead_code)]
    auto_create_channels: bool, // Will be used in Milestone 4
    region_scope: Option<String>,
}

// ============================================================================
// VALIDATION FUNCTIONS
// ============================================================================

fn validate_host_format(host: &str) -> Result<()> {
    // Basic validation: should contain IP and port separated by colon
    let parts: Vec<&str> = host.split(':').collect();
    if parts.len() != 2 {
        return Err(anyhow!("Host must be in format IP:PORT, got '{}'", host));
    }

    // Try to parse port as number
    parts[1].parse::<u16>()
        .context(format!("Invalid port number in host: '{}'", parts[1]))?;

    Ok(())
}

fn validate_port_path(port: &str) -> Result<()> {
    if !port.starts_with("/dev/") {
        return Err(anyhow!("Port must be a valid device path starting with /dev/, got '{}'", port));
    }
    Ok(())
}

fn validate_location_code(code: &str) -> Result<()> {
    // Location codes should be numeric (optionally with leading prefix)
    if code.len() < 4 || code.len() > 6 {
        return Err(anyhow!("Location code should be 4-6 characters, got '{}'", code));
    }
    if !code.chars().all(|c| c.is_ascii_digit()) {
        return Err(anyhow!("Location code should contain only digits, got '{}'", code));
    }
    Ok(())
}

fn parse_log_level(level_str: &str) -> Result<LevelFilter> {
    match level_str.to_lowercase().as_str() {
        "off" => Ok(LevelFilter::Off),
        "error" => Ok(LevelFilter::Error),
        "warn" | "warning" => Ok(LevelFilter::Warn),
        "info" => Ok(LevelFilter::Info),
        "debug" => Ok(LevelFilter::Debug),
        "trace" => Ok(LevelFilter::Trace),
        _ => Err(anyhow!("Invalid log level '{}'. Valid options: off, error, warn, info, debug, trace", level_str)),
    }
}

// ============================================================================
// CSV LOCATION LOADING
// ============================================================================

/// Load location codes from embedded CSV file
async fn load_location_map() -> Result<HashMap<String, (String, String)>> {
    let mut map = HashMap::new();

    let csv_data = Asset::get("sameCodes.csv")
        .ok_or_else(|| anyhow!("Failed to load sameCodes.csv from embedded assets"))?;

    let csv_str = std::str::from_utf8(csv_data.data.as_ref())
        .context("sameCodes.csv is not valid UTF-8")?;

    let mut rdr = ReaderBuilder::new()
        .has_headers(false)
        .from_reader(csv_str.as_bytes());

    for (line_num, result) in rdr.deserialize().enumerate() {
        let record: Record = result
            .context(format!("Failed to parse line {} of sameCodes.csv", line_num + 1))?;
        map.insert(record.code, (record.county, record.state));
    }

    if map.is_empty() {
        return Err(anyhow!("Location map is empty - CSV may be malformed"));
    }

    info!("Loaded {} location codes from CSV", map.len());
    Ok(map)
}

/// Look up location information by code
fn lookup_location(map: &HashMap<String, (String, String)>, code: &str) -> Option<String> {
    let lookup_code = format!("0{}", &code[1..]);
    map.get(&lookup_code).map(|(county, _state)| {
        let mut location = String::new();

        // Determine region within county based on first digit
        // https://www.weather.gov/nwr/sameenz
        match code.chars().next().unwrap_or('0') {
            '0' => {}
            '1' => location.push_str("Northwest "),
            '2' => location.push_str("North "),
            '3' => location.push_str("Northeast "),
            '4' => location.push_str("West "),
            '5' => location.push_str("Central "),
            '6' => location.push_str("East "),
            '7' => location.push_str("Southwest "),
            '8' => location.push_str("South "),
            '9' => location.push_str("Southeast "),
            _ => {}
        }

        location.push_str(county);
        location
    })
}

// ============================================================================
// CONNECTION MANAGEMENT
// ============================================================================

/// Verify connection to MeshCore node
async fn verify_node_connection(config: &ConnectionConfig) -> Result<()> {
    let mut cmd = Command::new("meshcli");
    config.apply_to_command(&mut cmd);
    cmd.stdout(Stdio::piped()).stderr(Stdio::piped());

    let output = cmd.output()
        .context("Failed to execute meshcli for connection check")?;

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    if !output.status.success() || stdout.contains("Error") {
        return Err(anyhow!("Failed to connect to MeshCore node.\nStdout: {}\nStderr: {}", stdout, stderr));
    }

    if !stdout.contains("Interactive mode") {
        return Err(anyhow!("Unexpected response from meshcli: {}", stdout));
    }

    info!("Successfully connected to MeshCore node");
    Ok(())
}

// ============================================================================
// MESSAGE FORMATTING & CHUNKING
// ============================================================================

/// Format a message prefix based on alert significance
fn format_message_prefix(significance: SignificanceLevel) -> &'static str {
    match significance {
        SignificanceLevel::Test => "📖 Test: ",
        SignificanceLevel::Statement => "📟 Statement: ",
        SignificanceLevel::Emergency => "🚨 Emergency: ",
        SignificanceLevel::Watch => "⚠️ Watch: ",
        SignificanceLevel::Warning => "🚨 Warning: ",
        SignificanceLevel::Unknown => "🚨 Alert: ",
    }
}

/// Split message into chunks that fit within the character limit
/// Breaks on word boundaries to avoid splitting words
fn chunk_message(text: &str, max_len: usize) -> Vec<String> {
    if text.len() <= max_len {
        return vec![text.to_string()];
    }

    let mut chunks = Vec::new();
    let mut current_chunk = String::new();

    for word in text.split(' ') {
        if current_chunk.is_empty() {
            current_chunk = word.to_string();
        } else if current_chunk.len() + 1 + word.len() <= max_len {
            current_chunk.push(' ');
            current_chunk.push_str(word);
        } else {
            if !current_chunk.is_empty() {
                chunks.push(current_chunk.clone());
            }
            current_chunk = word.to_string();
        }
    }

    if !current_chunk.is_empty() {
        chunks.push(current_chunk);
    }

    chunks
}

// ============================================================================
// LOCATION FILTERING
// ============================================================================

/// Process alert locations and check against location filter
fn process_alert_locations(
    location_codes: Vec<&str>,
    location_map: &HashMap<String, (String, String)>,
    location_filter: &[String],
) -> Result<LocationProcessingResult> {
    let mut locations_found = Vec::new();

    for code in &location_codes {
        if let Some(location) = lookup_location(location_map, code) {
            locations_found.push(location);
        } else {
            debug!("Location code not found in map: {}", code);
        }
    }

    // Check if alert matches location filter
    if !location_filter.is_empty() && !locations_found.is_empty() {
        let has_match = location_codes.iter().any(|code| location_filter.contains(&code.to_string()));

        if !has_match {
            debug!("Alert locations {:?} do not match filter {:?}", locations_found, location_filter);
            return Ok(LocationProcessingResult {
                should_skip: true,
                location_string: String::new(),
            });
        }
    }

    let location_string = if locations_found.is_empty() {
        String::new()
    } else {
        let label = if locations_found.len() == 1 { "Location" } else { "Locations" };
        format!(", {}: {}", label, locations_found.join(", "))
    };

    Ok(LocationProcessingResult {
        should_skip: false,
        location_string,
    })
}

struct LocationProcessingResult {
    should_skip: bool,
    location_string: String,
}

// ============================================================================
// MAIN PROGRAM
// ============================================================================

#[tokio::main]
async fn main() -> Result<()> {
    // Parse and validate arguments
    let args = Args::parse();
    let config = args.validate()?;

    // Initialize logging
    SimpleLogger::new()
        .with_level(LevelFilter::Off)
        .with_module_level("MeshCore_SAME_EAS_Alerter", config.log_level)
        .init()
        .ok();

    info!("=== MeshCore SAME/EAS Alerter Starting ===");
    debug!("Configuration: {:?}", args);

    // Check for stdin input
    if atty::is(atty::Stream::Stdin) {
        return Err(anyhow!("No input provided to stdin. Please pipe RTL FM output to this program.\n\
                           Example: rtl_fm -f 162550000 -s 48000 -r 48000 | MeshCore-SAME-EAS-Alerter"));
    }

    // Verify connection to node
    verify_node_connection(&config.conn_config).await?;

    // Load location data
    let location_map = load_location_map().await?;

    // Create message sender with rate limiting and channel management
    let mut sender = MessageSender::new(
        config.conn_config.clone(),
        config.auto_create_channels,
        config.region_scope.clone(),
    );

    // Start background connection monitor
    let monitor_config = config.conn_config.clone();
    let _health_check_handle = tokio::spawn(async move {
        loop {
            sleep(Duration::from_secs(CHANNEL_CHECK_INTERVAL_SECS)).await;
            match verify_node_connection(&monitor_config).await {
                Ok(_) => {
                    debug!("Connection health check passed");
                }
                Err(e) => {
                    warn!("Connection health check failed: {}. Will retry next interval.", e);
                }
            }
        }
    });

    // Log configuration
    info!("Alert channel: {}", config.alert_channel.display());
    if let Some(ref test_ch) = config.test_channel {
        info!("Test channel: {}", test_ch.display());
    } else {
        info!("Test alerts will be ignored");
    }
    if !config.location_filters.is_empty() {
        info!("Location filter active: {:?}", config.location_filters);
    }
    info!(
        "MeshCore region scope: {}",
        config.region_scope.as_deref().unwrap_or("unscoped")
    );

    // Set up audio stream from stdin
    let stdin = io::stdin();
    let stdin_handle = stdin.lock();
    let mut reader = Box::new(io::BufReader::new(stdin_handle));

    // Create SAME/EAS receiver
    let mut receiver = SameReceiverBuilder::new(config.sample_rate)
        .with_agc_gain_limits(AGC_MIN_GAIN, AGC_MAX_GAIN)
        .with_agc_bandwidth(AGC_BANDWIDTH)
        .with_squelch_power(SQUELCH_OPEN_POWER, SQUELCH_CLOSE_POWER)
        .with_preamble_max_errors(PREAMBLE_MAX_ERRORS)
        .build();

    // Create audio source from stdin
    let audio_source = std::iter::from_fn(|| reader.read_i16::<NativeEndian>().ok());

    info!("Monitoring for SAME/EAS alerts...");

    // Process incoming SAME/EAS messages
    for msg in receiver.iter_messages(audio_source.map(|sa| sa as f32)) {
        match msg {
            Message::StartOfMessage(hdr) => {
                let evt = hdr.event();
                info!("Received SAME message: {:?}", hdr);

                // Determine which channel and whether to skip
                let (target_channel, _should_skip) = match evt.significance() {
                    SignificanceLevel::Test => {
                        if let Some(ref test_ch) = config.test_channel {
                            (test_ch.clone(), false)
                        } else {
                            info!("Ignoring test alert (no test channel configured)");
                            continue;
                        }
                    }
                    _ => (config.alert_channel.clone(), false),
                };

                // Build message
                let mut message = format_message_prefix(evt.significance()).to_string();
                message.push_str(&evt.to_string());
                message.push_str(" - Issued By: ");
                message.push_str(hdr.originator().get_detailed_message().unwrap_or("Unknown"));

                // Handle location information
                let location_codes: Vec<&str> = hdr.location_str_iter().collect();

                if hdr.is_national() {
                    message.push_str(" [NATIONWIDE ALERT]");
                    info!("Processing nationwide alert");
                } else if !location_codes.is_empty() {
                    // Process and filter locations
                    match process_alert_locations(location_codes, &location_map, &config.location_filters) {
                        Ok(result) => {
                            if result.should_skip {
                                info!("Alert filtered by location criteria");
                                continue;
                            }
                            message.push_str(&result.location_string);
                        }
                        Err(e) => {
                            warn!("Error processing locations: {}", e);
                        }
                    }
                }

                info!("Sending alert: {}", message);

                // Split into chunks and send
                let chunks = chunk_message(&message, MESSAGE_CHUNK_SIZE);
                for (idx, chunk) in chunks.iter().enumerate() {
                    if idx > 0 {
                        sleep(Duration::from_secs(1)).await; // Small delay between chunks
                    }

                    if let Err(e) = sender.send_message(&target_channel, chunk).await {
                        error!("Failed to send message chunk {}: {}", idx + 1, e);
                    }
                }
            }
            Message::EndOfMessage => {
                debug!("End of SAME message");
            }
        }
    }

    warn!("Program stopped - no longer monitoring for alerts");
    Ok(())
}

// ============================================================================
// TESTS
// ============================================================================

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_channel_spec_numeric_valid() {
        let ch = ChannelSpec::parse("5").unwrap();
        matches!(ch, ChannelSpec::Numeric(5));
    }

    #[test]
    fn test_channel_spec_numeric_invalid() {
        assert!(ChannelSpec::parse("50").is_err());
        assert!(ChannelSpec::parse("-1").is_err());
    }

    #[test]
    fn test_channel_spec_named() {
        let ch = ChannelSpec::parse("#alerts").unwrap();
        matches!(ch, ChannelSpec::Named(_));
    }

    #[test]
    fn test_channel_spec_named_empty() {
        assert!(ChannelSpec::parse("#").is_err());
    }

    #[test]
    fn test_channel_message_command_uses_region_scope_when_configured() {
        let sender = MessageSender::new(
            ConnectionConfig::new(None, Some("/dev/ttyUSB1".to_string())),
            false,
            Some("#local".to_string()),
        );
        let args: Vec<_> = sender
            .channel_message_command(2, "Alert")
            .get_args()
            .map(|arg| arg.to_str().unwrap().to_string())
            .collect();

        assert_eq!(
            args,
            vec![
                "-s",
                "/dev/ttyUSB1",
                "scope",
                "#local",
                "chan",
                "2",
                "Alert"
            ]
        );
    }

    #[test]
    fn test_channel_message_command_preserves_unscoped_send() {
        let sender = MessageSender::new(ConnectionConfig::new(None, None), false, None);
        let args: Vec<_> = sender
            .channel_message_command(2, "Alert")
            .get_args()
            .map(|arg| arg.to_str().unwrap().to_string())
            .collect();

        assert_eq!(args, vec!["chan", "2", "Alert"]);
    }

    #[test]
    fn test_message_chunking_short() {
        let msg = "Short message";
        let chunks = chunk_message(msg, 140);
        assert_eq!(chunks.len(), 1);
        assert_eq!(chunks[0], msg);
    }

    #[test]
    fn test_message_chunking_long() {
        let msg = "This is a very long message that needs to be split into multiple chunks because it exceeds the maximum character limit for a single message chunk";
        let chunks = chunk_message(msg, 50);
        assert!(chunks.len() > 1);
        for chunk in &chunks {
            assert!(chunk.len() <= 55); // Allow some buffer for word boundaries
        }
    }

    #[test]
    fn test_message_chunking_boundaries() {
        let msg = "word1 word2 word3 word4 word5";
        let chunks = chunk_message(msg, 15);
        for chunk in &chunks {
            assert!(chunk.len() <= 15);
        }
    }

    #[test]
    fn test_validate_host_format_valid() {
        assert!(validate_host_format("192.168.1.1:8080").is_ok());
    }

    #[test]
    fn test_validate_host_format_invalid() {
        assert!(validate_host_format("192.168.1.1").is_err());
        assert!(validate_host_format("192.168.1.1:invalid").is_err());
    }

    #[test]
    fn test_validate_location_code_valid() {
        assert!(validate_location_code("006085").is_ok());
        assert!(validate_location_code("0085").is_ok());
    }

    #[test]
    fn test_validate_location_code_invalid() {
        assert!(validate_location_code("123").is_err()); // Too short
        assert!(validate_location_code("12345678").is_err()); // Too long
        assert!(validate_location_code("123ab").is_err()); // Contains letters
    }

    #[test]
    fn test_parse_log_level() {
        assert!(matches!(parse_log_level("info"), Ok(LevelFilter::Info)));
        assert!(matches!(parse_log_level("debug"), Ok(LevelFilter::Debug)));
        assert!(parse_log_level("invalid").is_err());
    }
}
