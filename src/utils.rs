use crate::{utils::CustomError::MSPCChannelDropError, *};

// TODO: potentially get rid of 'Box' statements to reduce overhead for recoverable errors...let's see if it matters...
// maybe implement backrun rebates? (https://www.helius.dev/docs/sending-transactions/backrun-rebates#rust)
// check that the mint's freezing authority is revoked


// HTTP Backend codes for REGION:
// Tokyo--> "tyo"
// Singapore--> "sg"
// Amsterdam--> "ams"
// Frankfurt--> "fra"
// London--> "lon"
// Newark--> "ewr"
// Salt Lake City--> "slc"

pub const REGION: &str= "ewr"; 

pub const ROLE: &str= "sniper-trader-EC2";
pub const TRUST_POLICY: &str= "{\"Version\": \"2012-10-17\",
                              \"Statement\": [{
                                    \"Effect\": \"Allow\",
                                    \"Principal\": {\"Service\": \"ec2.amazonaws.com\"},
                                    \"Action\": \"sts:AssumeRole\"}]}";

pub const HEADROOM: usize= 10000000;
pub const LOG_LEVEL: LevelFilter= LevelFilter::DEBUG;
pub const TRIES: u64= 3; // max stall of 6 secs is far shorter than the time a blockhash lives
pub const ADMIN_URL: &str= "https://admin-api.helius.xyz";
pub const HELIUS_DEVNET: &str= "https://devnet.helius-rpc.com";
pub const HELIUS_MAINNET: &str= "https://beta.helius-rpc.com"; // gatekeeper, replace with "https://mainnet.helius-rpc.com" 
                                                               // if it doesn't work
// pub const HELIUS_SWQOS: &str= "-sender.helius-rpc.com/fast?swqos_only=true&mev-protect=true";
pub const HELIUS_WSS: &str= "wss://beta.helius-rpc.com"; // gatekeeper 
pub const HELIUS_SENDER: &str= "-sender.helius-rpc.com/fast?mev-protect=true";
pub const HELIUS_SENDER_TIP: u64= 5000000; // min of 1000000 lamports (0.001 SOL)
pub const HELIUS_PING: &str= "-sender.helius-rpc.com/ping";
pub const HELIUS_PING_FREQUENCY: u64= 5;
pub const LAMPORTS: f64= 1000000000.0;
pub const MICROLAMPORTS: f64= 1000000.0;
pub const FALL_CUP: u64= 30000;
pub const FALL_CU: u64= 600000;
pub const CLOSES_PER_TX: usize= 20;

pub const SOL_MINT: Address= Address::from_str_const("So11111111111111111111111111111111111111112");
pub const PUMP_FUN_PID: Address= Address::from_str_const("6EF8rrecthR5Dkzon8Nwu78hRvfCKubJ14M5uBEwF6P");
pub const PUMP_SWAP_PID: Address= Address::from_str_const("pAMMBay6oceH9fJKBRHGP5D4bD4sWpmSwMn52FMfXEA");
pub const PUMP_FUN_BUY_DISCRIMINATOR: &[u8]= &[102, 6, 61, 18, 1, 218, 235, 234];
pub const PUMP_FUN_SELL_DISCRIMINATOR: &[u8]= &[51, 230, 133, 164, 1, 127, 131, 173];
pub const PUMP_SWAP_BUY_EXACT_QUOTE_IN_V2_DISCRIMINATOR: &[u8]= &[194, 171, 28, 70, 104, 77, 91, 47];
                                            
pub const PUMP_SWAP_SYSTEM_PROGRAM: Address= Address::from_str_const("11111111111111111111111111111111");
pub const PUMP_SWAP_FEE_CONFIG: Address= Address::from_str_const("5PHirr8joyTMp9JMm6nW7hNDVyEYdkzDqazxPD7RaTjx");
pub const PUMP_SWAP_GLOBAL_CONFIG: Address= Address::from_str_const("ADyA8hdefvWN2dbGGWFotbzWxrAvLW83WG6QCVXvJKqw");

pub const TOKEN_LEGACY_PID: Address= Address::from_str_const("TokenkegQfeZyiNwAJbNbGKPFXCWuBvf9Ss623VQ5DA");
pub const TOKEN_2022_PID: Address= Address::from_str_const("TokenzQdBNbLqP5VEhdkAS6EPFLC1PHnBqCXEpPxuEb");

pub type WssWrite= SplitSink<WebSocketStream<MaybeTlsStream<TcpStream>>, tung_Message>;
pub type WssRead= SplitStream<WebSocketStream<MaybeTlsStream<TcpStream>>>;

static BUYBACK_FEE_ACCOUNTS: Set<&'static str>= phf_set! {
    "5YxQFdt3Tr9zJLvkFccqXVUwhdTWJQc1fFg2YPbxvxeD",
    "9M4giFFMxmFGXtc3feFzRai56WbBqehoSeRE5GK7gf7",
    "GXPFM2caqTtQYC2cJ5yJRi9VDkpsYZXzYdwYpGnLmtDL",
    "3BpXnfJaUTiwXnJNe7Ej1rcbzqTTQUvLShZaWazebsVR",
    "5cjcW9wExnJJiqgLjq7DEG75Pm6JBgE1hNv4B2vHXUW6",
    "EHAAiTxcdDwQ3U4bU6YcMsQGaekdzLS3B5SmYo46kJtL",
    "5eHhjP8JaYkz83CWwvGU2uMUXefd3AazWGx4gpcuEEYD",
    "A7hAgCzFw14fejgCp387JUJRMNyz4j89JKnhtKU8piqW"
};

static TIP_ACCOUNTS: Set<&'static str>= phf_set! {
    "4ACfpUFoaSD9bfPdeu6DBt89gB6ENTeHBXCAi87NhDEE",
    "D2L6yPZ2FmmmTKPgzaMKdhu6EWZcTpLy1Vhx8uvZe7NZ",
    "9bnz4RShgq1hAnLnZbP8kbgBg1kEmcJBYQq3gQbmnSta",
    "5VY91ws6B2hMmBFRsXkoAAdsPHBJwRfBht4DXox3xkwn",
    "2nyhqdwKcJZR2vcqCyrYsaPVdAnFoJjiksCXJ7hfEYgD",
    "2q5pghRs6arqVjRvT5gfgWfWcHWmw1ZuCzphgd5KfWGJ",
    "wyvPkWjVZz1M8fHQnMMCDTQDbkManefNNhweYk5WkcF",
    "3KCKozbAaF75qEU33jtzozcJ29yJuaLJTy2jFdzUY8bT",
    "4vieeGHPYPG2MmyPRcYjdiDmmhN3ww7hsFNap8pVN3Ey",
    "4TQLFNWK8AovT1gFvda5jfw2oJeRMKEmw7aH6MGBJ3or"
};

#[derive(Debug, Clone, Default)] // since Vec<u8> ins't copy, we must always pass it to functions with &
pub struct WalletAccountDataStruct {
    pub data: Vec<u8>,
    pub executable: bool,
    pub jup_used: bool,
    pub lamports: u64,
    pub spl_lamports: f64,
    pub token_legacy_addresses: Vec<Address>,
    pub token_2022_addresses: Vec<Address>,
    pub owner: Address,
    pub rentepoch: u64
}

#[derive(Debug, Clone, Default)]
pub struct TokenAccountDataStruct {
    data: Vec<u8>,
    executable: bool,
    amount: u64,
    decimals: u8,
    mint: Address,
    freeze_authority: bool,
    state: u64,
    delegate: Address,
    owner: Address,
    rentepoch: u64,
    mint_authority: Address
}

#[derive(Debug, Copy, Clone)]
pub struct BondingCurveData {
    discriminator: Option<u64>, 
    virtual_token_reserves: Option<u64>,
    virtual_sol_reserves: Option<u64>,
    real_token_reserves: Option<u64>,
    real_sol_reserves: Option<u64>,
    token_total_supply: Option<u64>,
    complete: Option<bool>,
    creator: Address,
    is_mayhem_mode: Option<bool>,
    is_cashback_coin: Option<bool>,
    quote_mint: Address
}

#[derive(Debug, PartialEq)]
pub enum InstanceStats {
    X2gdLarge,
    R6gLarge,
}

impl InstanceStats {
    pub fn cost(&self, seconds: f64)-> String { // borrowed since 'cost' will consume the value
        match self {
            InstanceStats::X2gdLarge=> format!("{:.2}", (seconds/ 3600.0)* 0.0167),
            InstanceStats::R6gLarge=> format!("{:.2}", (seconds/ 3600.0)* 0.1008)
        }
    
    // add more stat operations here 

    }
}

#[derive(Debug)]
pub enum AccountDataTypes {
    TokenType(TokenAccountDataStruct),
    WalletType(WalletAccountDataStruct),
}

#[derive(Debug)]
pub enum CustomError {
    MSPCChannelDropError,
    WebsocketDropError,
    HTTPBuildError,
    CloneError,
    SerializeError,
    InsufficientBytesError,
    UnpackError,
    ProgramAddressError(Address),
    AccountDataError(Address),
    IsCashbackCoin(Address),
    ClientError(u16),
    HeaderNameError(String),
    HeaderValueError(String),
    PDADeriveError(String),
    BondingCurveAttributeError(String),
    TransResolveError(Address),
    TransDeadlineError(Signature),
    NoRetriesLeftError(u64, String),
    TransAmountError(f64, u8),
    TransFailure(Signature, TransactionError),
    SenderTransError(String, String),
    WrongAccountTypeError(Address, String),
    PoolMismatch(Address, Address, Address),
    PoolReservesError(Address, f64, Address)
}

impl fmt_Display for CustomError {
    fn fmt(&self, f: &mut Formatter<'_>)-> fmt::Result {
       match self {
           CustomError::MSPCChannelDropError=> write!(f, ""),
           CustomError::WebsocketDropError=> write!(f, ""),
           CustomError::HTTPBuildError=> write!(f, "Could not create build HTTP client"),
           CustomError::CloneError=> write!(f, "Could not clone request"),
           CustomError::SerializeError=> write!(f, "Could not serialize or deserialize object"),
           CustomError::UnpackError=> write!(f, "Could not unpack attribute from account data"),
           CustomError::InsufficientBytesError=> write!(f, "Bonding curve did not contain enough bytes to deserialize"), 
           CustomError::ClientError(status)=> write!(f, "Unrecoverable client side error (code {})", status),
           CustomError::HeaderNameError(key)=> write!(f, "Invalid header name \"{}\"", key),
           CustomError::HeaderValueError(val)=> write!(f, "Invalid header value \"{}\"", val),
           CustomError::PDADeriveError(val)=> write!(f, "Could not derive the PDA for \"{}\"", val), 
           CustomError::BondingCurveAttributeError(field)=> write!(f, "Bonding curve data missing the attribute \"{}\"", field),
           CustomError::TransDeadlineError(sig)=> write!(f, "Transaction {} was not confirmed in time", sig),
           CustomError::TransResolveError(addy)=> write!(f, "Could not resolve critical parameter for transaction of {}", addy),
           CustomError::NoRetriesLeftError(tries, url)=> write!(f, 
                            "Exhausted all {} retry attempts against \"{}\"", tries, url),
           CustomError::WrongAccountTypeError(mint, tipe)=> write!(f, "{} should be a {}, and it is not", mint, tipe),
           CustomError::TransFailure(sign, error)=> write!(f, "Transaction {} failed on chain: {}", sign, error),
           CustomError::SenderTransError(code, msg)=> write!(f, "Unrecoverable \"sendTransaction\" Sender error with code {} and message: {}", code, msg),
           CustomError::ProgramAddressError(mint)=> write!(f, "Could not find associated program address for this mint: {}", mint),
           CustomError::AccountDataError(mint)=> write!(f, "Could not retrieve account data for this mint: {}", mint),
           CustomError::PoolMismatch(pewl, base, quote)=> write!(f, "Pool {} does not trade {} against {}", pewl, base, quote),
           CustomError::IsCashbackCoin(pewl)=> write!(f, "Pool {} is a cashback pool, and buy_v2 instructions fail on those", pewl),
           CustomError::TransAmountError(amt, dec)=> write!(f, "Amount {} is too small for a quote with {} decimals", amt, dec),
           CustomError::PoolReservesError(pewl, amt, quote)=> write!(f, "Pool {} would give 0 tokens for {} of {}", pewl, amt, quote)
       }
    }
}

impl std_Error for CustomError {} // don't have to define source, since "context" keeps the real error underneath 

pub fn trimnw(s: &str)-> &str {
    let s: &str= s.trim_matches(|c: char| c.is_whitespace() || c== '\0');
    s
}

pub fn hello()-> () {
    println!("Hello world! I am utils!")
}

pub fn create_writer(name: &str, append: bool)-> Result<Writer<File>> {
    let mut new: OpenOptions= OpenOptions::new();
    let options: &mut OpenOptions= new.write(true).create(true);
    if append {options.append(true); ()} else {options.truncate(true); ()};
    let file: File= options.open(name)?;

    Ok(csv::Writer::from_writer(file))
    
}

pub fn create_logger(name: Option<&str>)-> Result<()> {
    let filename: &str= match name {Some(x)=> x, None=> ""};
    let dform: &[BorrowedFormatItem<'_>]= format_description!("[hour]:[minute]:[second]");

    let format: format::Format<format::Compact, LocalTime<&[BorrowedFormatItem<'_>]>>
                = format().compact().with_ansi(true).with_level(true)
                                .with_timer(LocalTime::new(dform))
                                .with_source_location(false)
                                .with_line_number(true);
                                                        
    let fmt_layer: Layer<Registry, format::PrettyFields, 
                   format::Format<format::Compact, LocalTime<&[BorrowedFormatItem<'_>]>>, 
                   BoxMakeWriter>= 
                   if filename.is_empty() {
                            let file: File= File::create_new(filename)
                                                       .expect("Could not create log file");
                        Layer::<Registry>::default().event_format(format)
                            .with_writer(BoxMakeWriter::new(file))
                            .with_span_events(FmtSpan::CLOSE)
                            .fmt_fields(PrettyFields::new())} 
                   else {
                        Layer::<Registry>::default().event_format(format)
                            .with_writer(BoxMakeWriter::new(stdout))
                            .fmt_fields(PrettyFields::new())};

    set_global_default(Registry::default().with(fmt_layer).with(LOG_LEVEL))?;

    Ok(())
}

// mspc allows you to recieve messages from the stream without ending the function with smth like "return msg"
pub async fn wss_session(sink: &mut WssWrite, stream: &mut WssRead, frequency: Duration, msg: &str, mspc_sender: Sender<Bytes>)-> Result<()> {
    sink.send(tung_Message::Text(msg.into())).await?;
    let mut deadline: Instant= Instant::now()+ frequency;
    let mut awaiting_pong: bool= false;
    let to: Duration= Duration::from_millis(101);
    loop {
        match timeout_at(deadline.into(), stream.next()).await {
            Ok(Some(Ok(m)))=> {match m {tung_Message::Text(cont)=> {debug!("Recieved a text message");
                                                                                        match mspc_sender.send_timeout(cont.into(), to).await {
                                                                                            Ok(_)=> (),
                                                                                            Err(SendTimeoutError::Timeout(_))=> warn!("Reciever buffer is full after timeout, dropping message"),
                                                                                            Err(SendTimeoutError::Closed(_))=> {error!("Reciever has been closed, attempting to reopen");
                                                                                                                                return Ok(())}
                                                                                        }},
                                                 tung_Message::Binary(cont)=> {debug!("Recieved a binary message");
                                                                                      match mspc_sender.send_timeout(cont, to).await {
                                                                                            Ok(_)=> (),
                                                                                            Err(SendTimeoutError::Timeout(_))=> warn!("Reciever buffer is full after timeout, dropping message"),
                                                                                            Err(SendTimeoutError::Closed(_))=> {error!("Reciever has been closed, attempting to reopen");
                                                                                                                                return Ok(())}
                                                                                        }},
                                                 tung_Message::Close(_)=> {error!("Recieved a close message. Websocket shutting down");
                                                                           return Err(CustomError::WebsocketDropError.into())}
                                                 tung_Message::Pong(_)=> {info!("Pong recieved!");
                                                                          awaiting_pong= false},
                                                  _=> ()}},
            Ok(Some(Err(e)))=> {error!("Unable to read message due to error: {}", e); 
                                       return Err(CustomError::WebsocketDropError.into())},
            Ok(None)=> {error!("Unable to receive message."); 
                        return Err(CustomError::WebsocketDropError.into())}
            Err(_)=> {if awaiting_pong {error!("Pong not recieved before timeout. Websocket connection is likely dropped.");
                                        return Err(CustomError::WebsocketDropError.into())};
                                        info!("Sending ping...");
                                        awaiting_pong= true;
                                        sink.send(tung_Message::Ping(Bytes::new())).await?;
                                        deadline+= frequency}}
                                    }
}


// use interval here instead of sleep because sleep can accumulate time drift per cycle, interval gaurantees a consistent schedule

pub async fn wss_connector(addr: &str, conndl: Option<Duration>, config: Option<WebSocketConfig>, 
    nagle: bool, connector: Option<Connector>)-> Result<(WssWrite, WssRead)> {
    let conndl: Duration= conndl.unwrap_or_else(|| Duration::from_secs(15));
    let (stream, _)= 
        match timeout(conndl, connect_async_tls_with_config(addr, config, nagle, connector)).await {
                    Ok(Ok(x))=> x,
                    Ok(Err(e))=> {bail!("Could not connect to the websocket. Error: {}", e)},
                    Err(elap)=> {bail!("Websocket connection timeout. Error: {}", elap)}
                };
    
    let (mut write, mut read)= stream.split();

    Ok((write, read))
    
}

// bail!(e) = return Err(e.into()) if the error is generic, i.e. of type std::io::Error and not custom
// pub async fn wss_connector(addr: &str, interests: Vec<Interest>)-> Result<WSSSplit> {
//     let mut stream: TcpStream= match TcpStream::connect(addr).await {
//             Ok(x)=> x,
//             Err(e)=> bail!(e)}; 
//     info!("Websocket handshake successful! Connected to {:?}", stream.peer_addr());
//     let readin: Interest= Interest::READABLE; let writin: Interest= Interest::WRITABLE;
//     let deadline: Instant= Instant::now()+ Duration::from_secs(30);
//     while Instant::now()< deadline {
//         let ready: Ready= stream.ready(readin | writin).await?;
//         if ready.is_empty() {continue}
//         if ready.is_error() {
//             if let Some(e)= stream.take_error()? {
//                 bail!(e)
//             }
//         }
//         let (mut read, mut write)= stream.split();
//         if interests== [readin] {
//             if ready.is_readable() {
//                 info!("Websocket is readable!");
//                 return Ok(WSSSplit::ReadHalf(read))
//             }
//         } else if interests== [writin] {
//             if ready.is_writable() {
//                 info!("Websocket is writable!");
//                 return Ok(WSSSplit::WriteHalf(write))
//             }
//         } else if interests== [readin, writin] {
//             if ready.is_writable() && ready.is_readable() {
//                 info!("Websocket is writable and readable!");
//                 return Ok(WSSSplit::WriteandRead((read, write)))
//             }
//         } else {bail!("You did not specify the interests vector correctly")}
//         sleep(Duration::from_millis(100)).await

    
//     }

// bail!("Websocket condition does not match the given interests")
    
// }

pub async fn req_wrapper(url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>,
                                built: Option<&req_Client>)-> Result<req_Response> {
    
    let client: &req_Client= match built {
        Some(x)=> x,
        None=> &req_Client::builder().timeout(Duration::from_secs(30))
                                            .build().with_context(|| CustomError::HTTPBuildError)?
    };
    let mut request: RequestBuilder= client.request(method, &url);

    if let Some(vec_of_maps)= headers {
        let mut headermap: HeaderMap= HeaderMap::new();
        for hash in vec_of_maps {
            for (key, val) in hash {
                let h_name: HeaderName= HeaderName::from_bytes(key.to_lowercase().as_bytes())
                            .with_context(|| CustomError::HeaderNameError(key))?;
                let h_val: HeaderValue= HeaderValue::from_str(&val)
                            .with_context(|| CustomError::HeaderValueError(val))?;
                headermap.insert(h_name, h_val);
            }
        }
        request= request.headers(headermap);

    }

    if let Some(json)= &json {  
        request= request.json(json);
    }

    if let Some(form)= &form { // no "form" method on RequestBuilder, so we got to do this manually
        let parsed_array: String= serde_urlencoded::to_string(form).with_context(|| CustomError::SerializeError)?; // SerializeError
        request= request.header("Content-Type", "application/x-www-form-urlencoded").body(parsed_array);
    }

    let mut last_err: Option<Error>= None;
    for i in 1..=TRIES {
        // info!("Submitting request to \"{}\", attempt {}", &url, i); // security risk 
        info!("Submitting request, attempt {}", i);
        let attempt: RequestBuilder= request.try_clone().with_context(|| CustomError::CloneError)?; // CloneError
        match attempt.send().await {
            Ok(resp)=> match resp.error_for_status() {
                                            Ok(resp)=> return Ok(resp),
                                            Err(e)=> {let status: u16= e.status().map(|s| s.as_u16()).unwrap_or_else(|| 0);
                                                             let e_lite: reqwest::Error= e.without_url();
                                                             match status {
                                                                429=> {error!("API calls have been rate-limited (code {}). Retrying...", status);
                                                                       last_err= Some(e_lite.into());
                                                                        sleep(Duration::from_secs(i.try_into().unwrap_or_else(|_| 3))).await;
                                                                        continue},
                                                                400..=499=> return Err(e_lite).with_context(|| CustomError::ClientError(status)),                      
                                                                _=> {error!("Internal server error (code {}). Retrying...", status);
                                                                     last_err= Some(e_lite.into());
                                                                     sleep(Duration::from_secs(i.try_into().unwrap_or_else(|_| 3))).await;
                                                                     continue},
                                                                }
                                                            }
                                                        },                         
            Err(e)=> {let e_lite: reqwest::Error= e.without_url();
                             error!("Failed to send request: {}", e_lite);
                             last_err= Some(e_lite.into());
                             sleep(Duration::from_secs(i.try_into().unwrap_or_else(|_| 3))).await;
                             continue
                             }
            };
        }
    
    Err(last_err.unwrap_or_else(|| anyhow!("No request attempts were made"))) 
        .with_context(|| CustomError::NoRetriesLeftError(TRIES, url.split('?').next().unwrap_or_else(|| "").to_string()))
}

pub async fn blocking_req_handling(built: Option<&req_Client>, url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>)-> 
                                Result<serde_json::Value> {
    match req_wrapper(url.into(), method, headers, form, json, built).await {
            Ok(x)=> match x.json().await {Ok(x)=> Ok(x),
                                                    Err(e)=> Err(e)
                                                        .with_context(|| CustomError::SerializeError)}
            Err(e)=> match e.downcast_ref::<CustomError>() {Some(CustomError::NoRetriesLeftError(..) | CustomError::ClientError(_))
                                                                   => panic!("{}. Killing program.", e),
                                                                   None=> panic!("Unknown error: {}", e),
                                                                   _=> Err(e)}
    }
}

pub async fn nonblocking_req_handling(built: Option<&req_Client>, url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>)-> 
                                Result<serde_json::Value> {
    match req_wrapper(url, method, headers, form, json, built).await {
        Ok(x)=> match x.json().await {Ok(x)=> Ok(x),
                                                Err(e)=> Err(e.without_url())
                                                    .with_context(|| CustomError::SerializeError)}
        Err(e)=> {match e.downcast_ref::<CustomError>() {Some(CustomError::NoRetriesLeftError(..))=> error!("Request wrapper ran out of retries. Error: {}", e),
                                                               Some(_)=> (),
                                                               None=> error!("Unknown error: {}", e)}; Err(e)}
    }
}

pub async fn query_credits(api: &str, project: &str)-> Result<f64> {
    let mut headers: HashMap<String, String>= HashMap::new();
    headers.insert("X-Api-Key".to_string(), api.to_string());

    let req_response: serde_json::Value= nonblocking_req_handling(None, format!("{}/v0/admin/projects/{}/usage", ADMIN_URL,
                                                            project), Method::GET, Some(vec![headers]),
                                                            None, None).instrument(
                                                            debug_span!("query_credits")).into_inner().await?;
    
    let credits: f64= req_response.get("creditsUsed").and_then(|x| x.as_f64()).unwrap_or_else(|| {
                                                                 error!("could not find \"creditsRemaining\" 
                                                                 in the json response. Credit estimate will 
                                                                 be inaccurate"); 0.0});
    
    // info!("You have {} credits...", credits);
    // sleep(Duration::from_secs(5)).await;
    Ok(credits)
}

pub async fn get_pool_post_migration(mint: Address, quote_mint: Address)-> Result<Address> {
    let pool_authority: Address = Address::find_program_address(&[b"pool-authority", mint.as_ref()], &PUMP_FUN_PID).0;
    let pool: Address= Address::find_program_address(&[b"pool", &(0 as u16).to_le_bytes(), pool_authority.as_ref(), mint.as_ref(), quote_mint.as_ref()],
                                                                                 &PUMP_SWAP_PID).0;
    Ok(pool)
}

pub async fn get_event_authority_post_migration()-> Result<Address> {
    let event_authority: Address= Address::find_program_address(&[b"__event_authority"], &PUMP_SWAP_PID).0;
    Ok(event_authority)
}

pub async fn get_user_vol_accum_post_migration(wallet: &Keypair)-> Result<Address> {
    let user_volume_accum: Address= Address::find_program_address(&[b"user_volume_accumulator", wallet.pubkey().as_ref()], &PUMP_SWAP_PID).0;
    Ok(user_volume_accum)
}

pub async fn get_token_account_data_from_wallet(wallet: Address, client: &RpcClient)-> 
                                Result<HashMap<Address, Vec<RpcKeyedAccount>>> {
    let mut token_map: HashMap<Address, Vec<RpcKeyedAccount>>= HashMap::new();
    for pid in [TOKEN_LEGACY_PID, TOKEN_2022_PID] {
        let mut token_acc_data: Vec<RpcKeyedAccount>= Vec::new();
        let token_accounts: Response<Vec<RpcKeyedAccount>>= client.get_token_accounts_by_owner_with_commitment(&wallet, 
             TokenAccountsFilter::ProgramId(pid), CommitmentConfig::confirmed()).await?;
        for keyedacc in token_accounts.value {
            token_acc_data.push(keyedacc)
        };
        token_map.insert(pid, token_acc_data);
        
    }

    Ok(token_map)

}

pub async fn get_addys_from_token_accounts(token_data: &HashMap<Address, Vec<RpcKeyedAccount>>)
        -> Result<HashMap<Address, Vec<Address>>> {
    let mut new_token_data: HashMap<Address, Vec<Address>>= HashMap::new();
    for (key, val ) in token_data {
        new_token_data.insert(*key, val.iter()
        .map(|x| Address::from_str(&x.pubkey).map_err(|e| Error::from(e)))
        .collect::<Result<Vec<Address>>>()?);
    }

    Ok(new_token_data)
}

pub async fn get_mints_from_token_accounts(token_data: &HashMap<Address, Vec<RpcKeyedAccount>>)
         -> Result<HashMap<Address, Vec<Address>>> {
    let mut new_token_data: HashMap<Address, Vec<Address>>= HashMap::new();
    for (key, val ) in token_data {
        let mints: Vec<Address>= val.iter()
            .map(|x| {let data: Value= serde_json::to_value(&x.account.data)?;
                                        let mint: &str= data.get("parsed")
                                                .and_then(|x| x.get("info"))
                                                .and_then(|x| x.get("mint")).and_then(|x| x.as_str())
                                                .with_context(|| "Could not retrieve mint from RpcKeyedAccount")?;
                                        Address::from_str(mint).map_err(|e| Error::from(e))})
                                        .collect::<Result<Vec<Address>>>()?;
        new_token_data.insert(*key, mints);
                                    }
        Ok(new_token_data)
}

pub async fn get_acc_data(jup_api: Option<&str>, account: Address, client: &RpcClient)-> Result<AccountDataTypes> {
    let acc_data: Account= client.get_account(&account).await
                            .with_context(|| CustomError::AccountDataError(account))?;
    if [TOKEN_LEGACY_PID, TOKEN_2022_PID].contains(&acc_data.owner) {
        // StateWithExtensions unpacks both token programs, including Token-2022 accounts and mints that carry extensions
        let token_acc: state::Account= StateWithExtensions::<state::Account>::unpack(&acc_data.data)
                            .with_context(|| CustomError::UnpackError)?.base;
        // decimals and the authorities live on the mint account, not on the token account, so the mint gets its own fetch
        let mint_acc: Account= client.get_account(&token_acc.mint).await
                            .with_context(|| CustomError::AccountDataError(token_acc.mint))?;
        let mint_state: state::Mint= StateWithExtensions::<state::Mint>::unpack(&mint_acc.data)
                            .with_context(|| CustomError::UnpackError)?.base;
        let acc_struct: TokenAccountDataStruct= TokenAccountDataStruct {
            amount: token_acc.amount,
            decimals: mint_state.decimals,
            mint: token_acc.mint,
            freeze_authority: mint_state.freeze_authority.is_some(),
            mint_authority: mint_state.mint_authority.unwrap_or_else(|| Address::default()),
            state: token_acc.state as u64, // 0 = Uninitialized, 1 = Initialized, 2 = Frozen
            delegate: token_acc.delegate.unwrap_or_else(|| Address::default()),
 
            data: acc_data.data,
            executable: acc_data.executable,
            owner: acc_data.owner,
            rentepoch: acc_data.rent_epoch};
            // TODO: Add delegated amount to the struct if needed
            // Note: no "mint authority" means the token supply is fixed and no "freeze authority" means that selling can't be halted by creators
 
            Ok(AccountDataTypes::TokenType(acc_struct))
 
    } else {
        let token_data: HashMap<Address, Vec<RpcKeyedAccount>>= get_token_account_data_from_wallet(account, client).await?;
        let addys: HashMap<Address, Vec<Address>>= get_addys_from_token_accounts(&token_data).await?;
        let acc_struct: WalletAccountDataStruct= WalletAccountDataStruct {
            data: acc_data.data,
            executable: acc_data.executable,
            lamports: acc_data.lamports,
            // fetch price using jup.ag price API, which is fine for non-latency sensitive ops
            jup_used: {match jup_api {Some(_)=> true, None=> false}},
            spl_lamports: {match jup_api {Some(api)=> {let mut amount: f64= 0.0;
                           let header: HashMap<String, String>= HashMap::from([("X-Api-Key".to_string(), api.to_string())]);
                           let mut mints: Vec<String>= get_mints_from_token_accounts(&token_data).await?
                                        .into_values().flatten().map(|x| x.to_string()).collect();
                           mints.sort(); 
                           mints.dedup();
                           let mut balances: HashMap<String, f64>= HashMap::new();
                           for accounts in token_data.values() {
                               for acc in accounts {
                                   let acc_json: Value= serde_json::to_value(&acc.account.data)?;
                                   let info: &Value= &acc_json["parsed"]["info"];
                                   if let (Some(m), Some(bal))= (info["mint"].as_str(),
                                            info["tokenAmount"]["uiAmountString"].as_str().and_then(|x| x.parse::<f64>().ok())) {
                                       *balances.entry(m.to_string()).or_insert(0.0)+= bal;
                                   }
                               }
                           }
                           for mint_chunk in mints.chunks(49) { 
                                let url: String= format!("https://api.jup.ag/price/v3?ids={},{}", SOL_MINT, mint_chunk.join(","));
                                let mut req_response: Value= nonblocking_req_handling(None, url, Method::GET, Some(vec![header.clone()]),
                                                 None, None).await?;
                                let req_obj: &mut serde_json::Map<String, Value>= req_response.as_object_mut()
                                                            .with_context(|| "Jup.ag price response was not a json")?;
                                let sol_key: String= SOL_MINT.to_string();
                                let sol_price: f64= req_obj.remove(&sol_key).and_then(|mut x| x.get_mut("usdPrice")
                                                .map(|x| x.take())).and_then(|x| x.as_f64())
                                                .with_context(|| format!("Missing or non-numeric USD price for {}", SOL_MINT))?;
                                for (mint, val) in req_obj.into_iter() {
                                    // tokens without a reliable price can be null or missing so skip them instead of failing the whole call
                                    let Some(token_price)= val.get("usdPrice").and_then(|x| x.as_f64()) else {
                                        debug!("No USD price for {}, leaving it out of the total", mint);
                                        continue};
                                    let token_amount: f64= *balances.get(mint) // FIX: from the account data
                                                                 .with_context(|| format!("No balance found for {}", mint))?;
                                amount+= (token_price/ sol_price)* token_amount* LAMPORTS}}; // FIX: * LAMPORTS, the field is spl_lamports
                                amount},
                                None=> 0.0}},
            owner: acc_data.owner,
            rentepoch: acc_data.rent_epoch,
            token_legacy_addresses: match addys.get(&TOKEN_LEGACY_PID) {
                                                    Some(add)=> add.clone(),
                                                    None=> Vec::<Address>::new()},
            token_2022_addresses: match addys.get(&TOKEN_2022_PID) {
                                                    Some(add)=> add.clone(),
                                                    None=> Vec::<Address>::new()}
        };
 
        Ok(AccountDataTypes::WalletType(acc_struct))}
}

pub async fn get_wall_acc_with_handling(account: Address, client: &RpcClient)-> Result<WalletAccountDataStruct> {
    let mast_acc: WalletAccountDataStruct= match get_acc_data(None, account, client).await {
         Ok(data)=> {match data {AccountDataTypes::TokenType(_)
                                                   => return Err(CustomError::WrongAccountTypeError(account, "wallet account".into()).into()),
                                                   AccountDataTypes::WalletType(x)=> x}},
         Err(e)=> return Err(e).with_context(|| CustomError::AccountDataError(account))};
         // TODO: Structure more errors like this; add context but don't throw away the original err msg
    
    Ok(mast_acc)
}

pub async fn get_token_acc_with_handling(account: Address, client: &RpcClient)-> Result<TokenAccountDataStruct> {
    let mast_acc: TokenAccountDataStruct= match get_acc_data(None, account, client).await {
         Ok(data)=> {match data {AccountDataTypes::WalletType(_)
                                                   => return Err(CustomError::WrongAccountTypeError(account, "token account".into()).into()),
                                                   AccountDataTypes::TokenType(x)=> x}},
         Err(e)=> return Err(e).with_context(|| CustomError::AccountDataError(account))};
    
    Ok(mast_acc)
}

pub async fn check_cost(trans: Transaction, method: &str, client: RpcClient, 
                                                writer: &mut Option<Writer<File>>)-> Result<()> {
    let fee: u64= client.get_fee_for_message(&trans.message).await
                                            .unwrap_or_else(|e| {error!("Could not get the transaction fee, 
                                                                               fee estimate will be inaccurate: {}", e);
                                                                                0})/ LAMPORTS as u64;
    info!("The base fee for the {} method is {} SOL", method, fee);
    if let Some(file_writer)= writer {
        file_writer.write_record(&[method.to_string(), fee.to_string()])?;
        file_writer.flush()?;
    };

    Ok(())
}

// token: None --> plain SOL, "amount" is in lamports and comes out of mover's wallet
pub async fn token_transfer(mover: &Keypair, taker: Address, client: &RpcClient, amount: u64,
                                        token: Option<(Address, &TokenAccountDataStruct)>)-> Result<()> {
    let instrs: Vec<message::Instruction>= match token {
        Some((source, mint_data))=> {
            let mint: Address= mint_data.mint;
            let pid: Address= mint_data.owner;
            let taker_token_address: Address= get_associated_token_address_with_program_id(&taker, &mint, &pid);
            let create_instr: message::Instruction= create_associated_token_account_idempotent(&mover.pubkey(), &taker,
                                                                                            &mint, &pid);
            let instr: message::Instruction= transfer_checked(&pid, &source, &mint,
                                        &taker_token_address, &mover.pubkey(),
                                                     &[], amount, mint_data.decimals)?;
            vec![create_instr, instr]
        },
        None=> vec![transfer(&mover.pubkey(), &taker, amount)]
    };
    let blockhash: Hash= client.get_latest_blockhash().await?;
    let transaction: Transaction= Transaction::new_signed_with_payer(&instrs, Some(&mover.pubkey()), &[mover], blockhash);

    client.send_and_confirm_transaction(&transaction).await?;
    Ok(())
}

pub async fn close_token_accounts_in_wallet(mover: &Keypair, taker: Address, client: &RpcClient)-> Result<()> {
    let token_map: HashMap<Address, Vec<RpcKeyedAccount>>= get_token_account_data_from_wallet(mover.pubkey(), client).await?;
    for (pid, vec_of_adds) in token_map {
        let mut instr_vec: Vec<message::Instruction>= Vec::new();
        for add in vec_of_adds {
            let token_acc: Address= Address::from_str(&add.pubkey)?;
            let acc_data: AccountDataTypes= match get_acc_data(None, token_acc, client).await {
                Ok(x)=> x,
                Err(e)=> {error!("Could not read token account {}, error {}", token_acc, e);
                                        continue}
            };
            match acc_data {
                AccountDataTypes::TokenType(data)=> {
                    if data.state== 2 {
                        warn!("Token account {} is frozen so it cannot be moved, skipping...", token_acc);
                        continue
                    };
                    // Wrapped SOL accounts can be closed with a balance
                    if data.amount!= 0 && data.mint!= SOL_MINT {
                        match token_transfer(mover, taker, client, data.amount, Some((token_acc, &data))).await {
                            Ok(_)=> (),
                            Err(e)=> {error!("Could not move the tokens out of {}, error {}, skipping...", token_acc, e);
                                             continue}
                        }
                    };
                },
                AccountDataTypes::WalletType(_)=> {warn!("Ran into a non-token address: {}", token_acc);
                                                   continue} 
            };
            // we need to check since a "close_account" instruction will fail if there is a nonzero token balance in the account
            let instr: message::Instruction= close_account(&pid, &token_acc,
                                        &taker, &mover.pubkey(),
                                        &[])?;
            instr_vec.push(instr)
        }

        for chunk in instr_vec.chunks(CLOSES_PER_TX) {
            let mut transaction: Transaction= Transaction::new_with_payer(chunk, Some(&mover.pubkey()));
            let blockhash: Hash= client.get_latest_blockhash().await?;
            transaction.try_sign(&[mover], blockhash)?;
            client.send_and_confirm_transaction(&transaction).await?;
        }
    }

    Ok(())
}

pub async fn get_cup_cul(api: &str, gatekeeper: &RpcClient, trans: Transaction)-> Result<(u64, u64)> {
    let header: HashMap<String, String>= HashMap::from([("X-Api-Key".to_string(), api.to_string())]);
    let trans_64: String= STANDARD.encode(serialize(&trans).with_context(|| CustomError::SerializeError)?);
    let cup_params: HashMap<&str, Value>= HashMap::from([("jsonrpc", json!("2.0")), 
                                                             ("id", json!("1")), 
                                                             ("method", json!("getPriorityFeeEstimate")),
                                                             ("params", json!([{"transaction": trans_64}]))]);
    let cup_req_response: serde_json::Value= nonblocking_req_handling(None, HELIUS_MAINNET.into(), Method::POST, Some(vec![header]),
                                                     None, Some(cup_params)).await?;
    let cup: u64= cup_req_response.get("result").and_then(|x| x.get("priorityFeeEstimate")).and_then(|x| x.as_f64())
                        .map(|x| x.ceil() as u64).unwrap_or_else(|| {error!("Could not find compute unit price in {}, defaulting to {} microlamports per CU",
                                   cup_req_response.get("error").unwrap_or_else(|| &cup_req_response), FALL_CUP);
                            FALL_CUP});
    let config= RpcSimulateTransactionConfig {commitment: CommitmentConfig::confirmed().into(),
                                                                        encoding: UiTransactionEncoding::Base64.into(),
                                                                        replace_recent_blockhash: true,
                                                                        sig_verify: false,
                                                                        min_context_slot: None,
                                                                        accounts: None,
                                                                        inner_instructions: false};
    let result: Response<RpcSimulateTransactionResult>= gatekeeper.simulate_transaction_with_config(&trans, config).await?;
    let units: u64= result.value.units_consumed.unwrap_or_else(|| {error!("Could not get compute units consumed,
                                                                          defaulting to {} CUs", FALL_CU); FALL_CU});
    Ok((cup, ((units as f64)* 1.1).ceil() as u64))

}

pub async fn pinger(built: &req_Client, complete: Zoned)-> Result<()> {
    while Zoned::now()< complete {
        let url= format!("http://{}{}", REGION, HELIUS_PING);
        nonblocking_req_handling(Some(built), url.clone(), Method::GET, None, None, None).await
                    .unwrap_or_else(|e| {error!("Could not send ping: {}", e); json!(null)});
        debug!("Sending a ping to {}...", url);
        sleep(Duration::from_secs(HELIUS_PING_FREQUENCY)).await;
    }

    Ok(())
}

// price= virtual sol reserves/ virtual token reserves
pub async fn get_bonding_curve_data(mint: Address, client: &RpcClient)-> Result<BondingCurveData> {
    let (pump_address, _): (Address, u8)= Address::try_find_program_address(&[b"bonding-curve", mint.as_ref()], 
                                                            &PUMP_FUN_PID)
                                                            .with_context(|| CustomError::ProgramAddressError(mint))?;
    let account_data: Vec<u8>= client.get_account_data(&pump_address).await
                                                    .with_context(|| CustomError::AccountDataError(mint))?;

    if account_data.len()< 115 {
        return Err(CustomError::InsufficientBytesError.into())
    }

    let data: BondingCurveData= BondingCurveData {
        discriminator: account_data.get(..8).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        virtual_token_reserves: account_data.get(8..16).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        virtual_sol_reserves: account_data.get(16..24).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        real_token_reserves: account_data.get(24..32).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        real_sol_reserves: account_data.get(32..40).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        token_total_supply: account_data.get(40..48).and_then(|x: &[u8]| x.try_into().ok()).map(|x: [u8; 8]| u64::from_le_bytes(x)),
        complete: account_data.get(48).and_then(|&x| match x {1=> Some(true),
                                                                              0=> Some(false),
                                                                              _=> None}),
        creator: {let theguy: Address= Address::try_from(account_data.get(49..81)
                                                    .with_context(|| CustomError::InsufficientBytesError)?)
                                                    .unwrap_or_else(|_| Address::default());
                  debug!("The creator of this coin is {}", theguy);
                  theguy},
        is_mayhem_mode: account_data.get(81).and_then(|&x| match x {1=> Some(true),
                                                                              0=> Some(false),
                                                                              _=> None}),
        is_cashback_coin: account_data.get(82).and_then(|&x| match x {1=> Some(true),
                                                                              0=> Some(false),
                                                                              _=> None}),
        quote_mint: {let quote: Address= Address::try_from(account_data.get(83..115)
                                                    .with_context(|| CustomError::InsufficientBytesError)?)
                        .unwrap_or_else(|_| SOL_MINT);
                    quote}
        };

        Ok(data)
}
// if still on bonding curve, use instr "buy_v3" otherwise use pumpswap "buy_v2"
// pub async fn send_transaction_pre_migration(api: &str, action: &str, client: &RpcClient, amount: f64,
//                    slippage: f64, payer: &Keypair, sender: Address, token_data: TokenAccountDataStruct)-> Result<()>
// TODO: Change to regular "buy" since the "buy_v2" instruction can't handle cashback coins

// actions: "BUY" or "SELL"
// "buy_exact_quote_in_v2" is meant to limit the spending budget, while "buy_v2" is meant to limit the amount received (goes for v1 too)
// so we use "buy_exact_quote_in_v2" here 
pub async fn send_transaction_post_migration(api: &str, action: &str, gatekeeper: &RpcClient, sender: &req_Client, amount: f64, elapsed: Duration,
                slippage: f64, payer: &Keypair, _sender: Address, token_data: TokenAccountDataStruct)-> Result<()> {
    let url: String= format!("http://{}{}&api-key={}", REGION, HELIUS_SENDER, api);
    // the docs don't say that you can attach the api key as a header, so we have to do this instead 
    // let mut headers: HashMap<String, String>= HashMap::new();
    // headers.insert("X-Api-Key".to_string(), api.to_string());
    let max_time: Duration= Duration::from_secs(30); 
    let elapsed: Duration= if elapsed> max_time {info!("Changing the trading deadline to 30 seconds"); max_time} else {elapsed};
    if action== "BUY" {
        let ownpub: Address= payer.pubkey();
        let base_mint: Address= token_data.mint;
        let quote_mint: Address= get_bonding_curve_data(base_mint, gatekeeper).await?.quote_mint;
        let tip_account: Address= Address::from_str(TIP_ACCOUNTS.iter().choose(& mut rng())
                                    .unwrap_or_else(|| {info!("Couldn't choose random tip account, going with the first entry in set");
                                                        &"4ACfpUFoaSD9bfPdeu6DBt89gB6ENTeHBXCAi87NhDEE"}))?;
        let pool: Address= get_pool_post_migration(base_mint, quote_mint).await
                                    .with_context(|| CustomError::PDADeriveError("pool".into()))?;
        // PDA, so we can't use ""get_acc_data" method here yet
        let pool_data: Vec<u8>= gatekeeper.get_account_data(&pool).await
                                    .with_context(|| CustomError::AccountDataError(pool))?; 
        if pool_data.len()< 203 {
            return Err(CustomError::InsufficientBytesError.into())
        };
        // Pool layout: 8 discriminator, 1 bump, 2 index, 32 creator, then base_mint, quote_mint, lp_mint, pool_base_token_account,
        // pool_quote_token_account (32 bytes each), 8 lp_supply, 32 coin_creator, 1 is_mayhem_mode, 1 is_cashback_coin, 16 virtual_quote_reserves
        let pool_base_mint: Address= Address::try_from(&pool_data[43..75]).map_err(|_| CustomError::UnpackError)?;
        let pool_quote_mint: Address= Address::try_from(&pool_data[75..107]).map_err(|_| CustomError::UnpackError)?;
        let pool_base_vault: Address= Address::try_from(&pool_data[139..171]).map_err(|_| CustomError::UnpackError)?;
        let pool_quote_vault: Address= Address::try_from(&pool_data[171..203]).map_err(|_| CustomError::UnpackError)?;
        // older, shorter pool layouts don't have these two, and virtual_quote_reserves is 0 on every pool today
        let is_cashback: bool= pool_data.get(244)== Some(&1);
        let virtual_quote: i128= pool_data.get(245..261).and_then(|x: &[u8]| x.try_into().ok())
                                    .map(|x: [u8; 16]| i128::from_le_bytes(x)).unwrap_or_else(|| 0);
 
        if pool_base_mint!= base_mint || pool_quote_mint!= quote_mint {
            return Err(CustomError::PoolMismatch(pool, base_mint, quote_mint).into())
        };
        if is_cashback {
            error!("{} is a cashback coin, skipping...", pool_base_mint);
            return Err(CustomError::IsCashbackCoin(pool).into())
        };
        let accs: Vec<Option<Account>>= gatekeeper.get_multiple_accounts(&[base_mint, quote_mint, pool_base_vault, pool_quote_vault]).await
                                    .with_context(|| CustomError::AccountDataError(pool))?;
        let [Some(base_mint_acc), Some(quote_mint_acc), Some(base_vault_acc), Some(quote_vault_acc)]= accs.as_slice() else {
            return Err(CustomError::AccountDataError(pool).into())
        };
        let base_pid: Address= base_mint_acc.owner;
        let quote_pid: Address= quote_mint_acc.owner;
        // decimals is byte 44 of a mint (4 + 32 mint authority, 8 supply), for both token programs
        let quote_decimals: u8= quote_mint_acc.data.get(44).copied().with_context(|| CustomError::UnpackError)?;
        // the amount is at bytes 64..72 of a token account, for both token programs
        let base_reserves: u64= base_vault_acc.data.get(64..72).and_then(|x: &[u8]| x.try_into().ok())
                                    .map(|x: [u8; 8]| u64::from_le_bytes(x)).with_context(|| CustomError::UnpackError)?;
        let quote_vault_amount: u64= quote_vault_acc.data.get(64..72).and_then(|x: &[u8]| x.try_into().ok())
                                    .map(|x: [u8; 8]| u64::from_le_bytes(x)).with_context(|| CustomError::UnpackError)?;
 
        // both args are u64 in the smallest units of each token, and the quote's decimals are not always 9
        let spend: u64= (amount* (10 as f64).powi(quote_decimals as i32)) as u64;
        if spend== 0 {
            return Err(CustomError::TransAmountError(amount, quote_decimals).into())
        };
        // constant product on the effective quote reserves (vault + virtual_quote_reserves), fees ignored
        let eff_quote: u128= ((quote_vault_amount as i128)+ virtual_quote).max(0) as u128;
        let out: u128= (base_reserves as u128)* (spend as u128)/ (eff_quote+ spend as u128);
        let keep_bps: u128= (10000 as u128).saturating_sub((slippage* 100.0) as u128);
        let min_out: u64= (out* keep_bps/ 10000) as u64;
        if min_out== 0 {
            return Err(CustomError::PoolReservesError(pool, amount, quote_mint).into())
        };
 
        let mut buy_data: Vec<u8>= Vec::with_capacity(24);
        buy_data.extend_from_slice(PUMP_SWAP_BUY_EXACT_QUOTE_IN_V2_DISCRIMINATOR);
        buy_data.extend_from_slice(&spend.to_le_bytes()); // spendable_quote_in
        buy_data.extend_from_slice(&min_out.to_le_bytes()); // min_base_amount_out
 
        let event_auth: Address= get_event_authority_post_migration().await
                                    .with_context(|| CustomError::PDADeriveError("event authority".into()))?;
        let uva: Address= get_user_vol_accum_post_migration(payer).await
                                    .with_context(|| CustomError::PDADeriveError("user vol accum".into()))?;
        let buyback_reci: Address= match BUYBACK_FEE_ACCOUNTS.iter().choose_stable(&mut rng()) {
            Some(x)=> Address::from_str(*x)?,
            None=> Address::from_str("A7hAgCzFw14fejgCp387JUJRMNyz4j89JKnhtKU8piqW")? // could be any of them
        };
 
        let wallet_base_token_account: Address= get_associated_token_address_with_program_id(&ownpub, &base_mint, &base_pid);
        let wallet_quote_token_account: Address= get_associated_token_address_with_program_id(&ownpub, &quote_mint, &quote_pid);
        let assoc_buyback_reci: Address= get_associated_token_address_with_program_id(&buyback_reci, &quote_mint, &quote_pid);
 
        // buy_v2 never creates the user's token accounts, so they go in the same tx, before the buy
        let mut setup: Vec<message::Instruction>= vec![
            create_associated_token_account_idempotent(&ownpub, &ownpub, &base_mint, &base_pid)];
        // include sol transfer to Helius sender max tip account
        setup.push(transfer(&ownpub, &tip_account, HELIUS_SENDER_TIP));
        if quote_mint== SOL_MINT {
        // SOL has to be wrapped first: fund the wSOL account, then make the token account see it
            setup.push(create_associated_token_account_idempotent(&ownpub, &ownpub, &quote_mint, &quote_pid));
            setup.push(transfer(&ownpub, &wallet_quote_token_account, spend));
            setup.push(spl_token_interface::instruction::sync_native(&quote_pid, &wallet_quote_token_account)?);
        // exact quote in spends all of "spend", so there is no leftover wSOL to close afterwards
        } else {
        // USDC or a custom coin can't be wrapped, the wallet must already hold enough of it
            let wallet_quote_amount: u64= get_token_acc_with_handling(wallet_quote_token_account, gatekeeper).await
                                                .with_context(|| CustomError::AccountDataError(wallet_quote_token_account))?.amount;
            if wallet_quote_amount< spend {
                return Err(anyhow!("Wallet holds {} of {} but the buy needs {}", wallet_quote_amount, quote_mint, spend))
            }
        // the buyback account is never created by the trade, and it may not exist for a custom quote coin
            setup.push(create_associated_token_account_idempotent(&ownpub, &buyback_reci, &quote_mint, &quote_pid));
        }

 
    // Pump swap "buy_exact_quote_in_v2"/"buy_v2" account order: "https://github.com/pump-fun/pump-public-docs/blob/main/idl/pump_amm.json"
        let accounts_vec: Vec<AccountMeta>= vec![AccountMeta::new(pool, false),
                                             AccountMeta::new(ownpub, true),
                                             AccountMeta::new_readonly(PUMP_SWAP_GLOBAL_CONFIG, false),
                                             AccountMeta::new_readonly(base_mint, false),
                                             AccountMeta::new_readonly(quote_mint, false),
                                             AccountMeta::new(wallet_base_token_account, false),
                                             AccountMeta::new(wallet_quote_token_account, false),
                                             AccountMeta::new(pool_base_vault, false),
                                             AccountMeta::new(pool_quote_vault, false),
                                             AccountMeta::new_readonly(base_pid, false),
                                             AccountMeta::new_readonly(quote_pid, false),
                                             AccountMeta::new_readonly(PUMP_SWAP_SYSTEM_PROGRAM, false),
                                             AccountMeta::new(uva, false),
                                             AccountMeta::new_readonly(PUMP_SWAP_FEE_CONFIG, false),
                                             AccountMeta::new(assoc_buyback_reci, false),
                                             AccountMeta::new_readonly(event_auth, false),
                                             AccountMeta::new_readonly(PUMP_SWAP_PID, false)];
        let instr: message::Instruction= message::Instruction::new_with_bytes(PUMP_SWAP_PID, &buy_data, accounts_vec);
 
        let blockhash: Hash= gatekeeper.get_latest_blockhash_with_commitment(CommitmentConfig::confirmed()).await?.0;
        let mut sim_instrs: Vec<message::Instruction>= setup.clone();
        sim_instrs.push(instr.clone());
        let sim_trans: Transaction= Transaction::new_signed_with_payer(&sim_instrs, Some(&ownpub), &[payer], blockhash);
        info!("Simulating transaction to find compute unit price and limit...");
        let (cup, cul): (u64, u64)= get_cup_cul(api, gatekeeper, sim_trans).await?; 
        let cup: u64= cup.max(5000000000/ cul); // min priority fee of 5000 lamports for Sender max 
        let set_compute_limit: message::Instruction= ComputeBudgetInstruction::set_compute_unit_limit(cul as u32);
        let set_compute_price: message::Instruction= ComputeBudgetInstruction::set_compute_unit_price(cup);
        let mut act_instrs: Vec<message::Instruction>= vec![set_compute_limit, set_compute_price];
        act_instrs.extend(setup);
        act_instrs.push(instr);
        // get rid of "config", replace with json, serialize "act_trans", then put it into blocking_req_handling via "sender"
        // let config: RpcSendTransactionConfig= RpcSendTransactionConfig {skip_preflight: true, // "true" if less latency is needed...
        //                                                     preflight_commitment: CommitmentConfig::confirmed().commitment.into(),
        //                                                     encoding: UiTransactionEncoding::Base64.into(),
        //                                                     max_retries: Some(0), // so we rebroadcast ourselves below
        //                                                     min_context_slot: None};
        let act_trans: Transaction= Transaction::new_signed_with_payer(&act_instrs, Some(&ownpub), &[payer], blockhash);
        let act_tx64: String= STANDARD.encode(serialize(&act_trans).with_context(|| CustomError::SerializeError)?);
        let act_params: HashMap<&str, Value>= HashMap::from([("jsonrpc", json!("2.0")),
                                                          ("id", json!("1")),
                                                          ("method", json!("sendTransaction")),
                                                          ("params", json!([act_tx64, 
                                                                            {"encoding": "base64",
                                                                             "skipPreflight": true,
                                                                             "maxRetries": 0}]))]);
        let sig: Signature= act_trans.signatures[0];
        match nonblocking_req_handling(Some(sender), url.clone(), Method::POST, None, None,
                                    Some(act_params.clone())).await {
                                        Ok(x)=> {match x.get("error") {Some(y)=> {let code: String= y.get("code")
                                                                                                            .map(|val| val.to_string()).unwrap_or_else(|| "000".into());
                                                                                                        let msg: &str= y.get("message")
                                                                                                            .and_then(|val| val.as_str()).unwrap_or_else(|| "no message");
                                                                                                        return Err(CustomError::SenderTransError(code, msg.into()).into()) 
                                                                                                        },
                                                                                    None=> info!("Sender accepted the \"sendTransaction\" request with signature {}", sig)}},
                                        Err(e)=> {match e.downcast_ref::<CustomError>() {Some(CustomError::ClientError(_))=> return Err(e),
                                                                                                _=> ()};
                                                         error!("First send to Sender failed with error: {}. Let's try to send a bit more", e)}};
        let deadline: Instant= Instant::now()+ elapsed; // make sure that elapsed is shorter than the blockhash
        info!("Sent buy transaction {}", sig);
        loop {
            let status: Option<TransactionStatus>= match gatekeeper.get_signature_statuses(&[sig]).await {
                                                                        Ok(x)=> x.value.into_iter().next().flatten(),
                                                                        Err(e)=> {error!("Could not get the status for signature {}. Error: {}", sig, e);
                                                                                         None}};
            if let Some(s)= status {
                if let Some(e)= s.err {
                    return Err(CustomError::TransFailure(sig, e).into())
                }
                if s.satisfies_commitment(CommitmentConfig::confirmed()) {
                    info!("Buy transaction {} successful!", sig);
                    break
                }
            };
            if Instant::now()> deadline {
                return Err(CustomError::TransDeadlineError(sig).into())
            }
            let _= nonblocking_req_handling(Some(sender), url.clone(), Method::POST, None, None, Some(act_params.clone())).await;
            sleep(Duration::from_millis(400)).await;
        }
    };

    Ok(())

}

// think about replacing the req wrapper call (lines 944-962) with this:
// async fn sender_once(sender: &req_Client, url: &str, params: &HashMap<&str, Value>)-> Result<Value> {
//     Ok(sender.post(url).json(params).send().await?.error_for_status()?.json().await?)
// }
