use anyhow::Context;
use solana_sdk::message::Instruction;

use crate::*;

// use the sdks for everything besides trading logic (unless the it can't be used), where it is cheap to do so...
// TODO: potentially get rid of 'Box' statements to reduce overhead for recoverable errors...let's see if it matters...
// maybe implement backrun rebates? (https://www.helius.dev/docs/sending-transactions/backrun-rebates#rust)

// HTTP Backend codes for REGION:
// Tokyo--> "tyo"
// Singapore--> "sg"
// Amsterdam--> "ams"
// Frankfurt--> "fra"
// London--> "lon"
// Newark--> "ewr"
// Salt Lake City--> "slc"

pub const REGION: &str= "ewr"; 

pub const LOG_LEVEL: LevelFilter= LevelFilter::INFO;
pub const SOL_MINT: &str= "So11111111111111111111111111111111111111111";
pub const TRIES: u64= 10;
pub const ADMIN_URL: &str= "https://admin-api.helius.xyz";
pub const HELIUS_DEVNET: &str= "https://devnet.helius-rpc.com/";
pub const HELIUS_MAINNET: &str= "https://mainnet.helius-rpc.com/";
pub const HELIUS_SENDER: &str= "-sender.helius-rpc.com/fast?swqos_only=true&mev-protect=true";
pub const HELIUS_PING: &str= "-sender.helius-rpc.com/ping";
pub const HELIUS_PING_FREQUENCY: u64= 5;
pub const LAMPORTS: f64= 1000000000.0;
pub const MICROLAMPORTS: f64= 1000000.0;
pub const FALL_CUP: u64= 30000;
pub const FALL_CU: u64= 600000;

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
pub enum CustomError {
    HTTPBuildError,
    CloneError,
    SerializeError,
    ClientError(u16),
    HeaderNameError(String),
    HeaderValueError(String),
    NoRetriesLeftError(u64, String)
}

impl fmt_Display for CustomError {
    fn fmt(&self, f: &mut Formatter<'_>)-> fmt::Result {
       match self {
           CustomError::HTTPBuildError=> write!(f, "Could not create build HTTP client"),
           CustomError::CloneError=> write!(f, "Could not clone request"),
           CustomError::SerializeError=> write!(f, "Could not serialize or deserialize object"),
           CustomError::ClientError(status)=> write!(f, "Unrecoverable client side error (code {})", status),
           CustomError::HeaderNameError(key)=> write!(f, "Invalid header name \"{}\"", key),
           CustomError::HeaderValueError(val)=> write!(f, "Invalid header value \"{}\"", val),
           CustomError::NoRetriesLeftError(tries, url)=> write!(f, 
                            "Exhausted all {} retry attempts against \"{}\"", tries, url)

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

pub fn create_writer(name: &str)-> Result<Writer<File>> {
    let file: File= OpenOptions::new().write(true).create(true).append(true)
                                                        .open(name)?;
    Ok(csv::Writer::from_writer(file))
    
}

pub async fn req_wrapper(url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>)-> 
                                Result<req_Response> {

    let client: req_Client= req_Client::builder()
                                        .timeout(Duration::from_secs(30)).build().with_context(|| CustomError::HTTPBuildError)?; // HTTPError 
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
        info!("Submitting request to \"{}\", attempt {}", &url, i);
        let attempt: RequestBuilder= request.try_clone().with_context(|| CustomError::CloneError)?; // CloneError
        match attempt.send().await {
            Ok(resp)=> match resp.error_for_status() {
                                            Ok(resp)=> return Ok(resp),
                                            Err(e)=> {let status: u16= e.status().map(|s| s.as_u16()).unwrap_or_else(|| 0);
                                                             match status {
                                                                429=> {error!("API calls have been rate-limited (code {}). Retrying...", status);
                                                                       last_err= Some(e.into());
                                                                        sleep(Duration::from_secs(i.try_into().unwrap_or_else(|| 3))).await;
                                                                        continue},
                                                                400..=499=> return Err(e).with_context(|| CustomError::ClientError(status)),                      
                                                                _=> {error!("Internal server error (code {}). Retrying...", status);
                                                                     last_err= Some(e.into());
                                                                     sleep(Duration::from_secs(i.try_into().unwrap_or_else(|| 3))).await;
                                                                     continue},
                                                                }
                                                            }
                                                        },                         
            Err(e)=> {error!("Failed to send request: {}", e);
                             last_err= Some(e.into());
                             sleep(Duration::from_secs(i.try_into().unwrap_or_else(|| 3))).await;
                             continue
                             }
            };
        }
    
    Err(last_err.unwrap_or_else(|| anyhow!("No request attempts were made"))) 
        .with_context(|| CustomError::NoRetriesLeftError(TRIES, url))
}

pub async fn blocking_req_handling(url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>)-> 
                                Result<serde_json::Value> {
    match req_wrapper(url.into(), method, headers, form, json).await {
            Ok(x)=> match x.json().await {Ok(x)=> Ok(x),
                                                    Err(e)=> Err(e)
                                                        .with_context(|| CustomError::SerializeError)}
            Err(e)=> match e.downcast_ref::<CustomError>() {Some(CustomError::NoRetriesLeftError(tries, url ) |
                                                                        CustomError::ClientError(status))
                                                                        => panic!("{}. Killing program.", e),
                                                                   None=> panic!("Unknown error: {}", e),
                                                                   _=> Err(e)}
    }
}

pub async fn nonblocking_req_handling(url: String, method: Method, headers: Option<Vec<HashMap<String, String>>>,
                                form: Option<&[(&str, &str)]>, json: Option<HashMap<&str, Value>>)-> 
                                Result<serde_json::Value> {
    match req_wrapper(url.into(), method, headers, form, json).await {
        Ok(x)=> match x.json().await {Ok(x)=> Ok(x),
                                                Err(e)=> Err(e)
                                                    .with_context(|| CustomError::SerializeError)}
        Err(e)=> match e.downcast_ref::<CustomError>() {Some(_)=> Err(e),
                                                               None=> panic!("Unknown error: {}", e)}
    }
}

pub async fn query_credits(api: &str, project: &str)-> Result<f64> {
    let mut headers: HashMap<String, String>= HashMap::new();
    headers.insert("X-Api-Key".to_string(), api.to_string());

    let req_response: serde_json::Value= blocking_req_handling(format!("{}/v0/admin/projects/{}/usage", ADMIN_URL,
                                                            project), Method::GET, Some(vec![headers]),
                                                            None, None).await?;
    
    let credits: f64= req_response.get("creditsUsed").and_then(|x| x.as_f64()).unwrap_or_else(|| {
                                                                 error!("could not find \"creditsRemaining\" 
                                                                 in the json response. Credit estimate will 
                                                                 be inaccurate"); 0.0});
    
    // info!("You have {} credits...", credits);
    // sleep(Duration::from_secs(5)).await;
    Ok(credits)
}

pub async fn get_account_balance(account: Keypair, client: RpcClient)-> f64 {
    let balance: u64= match client.get_balance(&account.pubkey()).await {
        Ok(val)=> val,
        Err(e)=> panic!("Could not get account balance: {:?}", e),
    };

    (balance as f64)/ LAMPORTS
}

pub async fn get_priority_fee(client: RpcClient)-> Result<()> {
    // ceil(compute_unit_price * compute_unit_limit / 1,000,000)
    // simulate the transaction to get "unitsConsumed", log it to csv to determine a CU limit add 10% margin, 
    // do "fee"/"unitsConsumed" to get CU price and log it to determine an appropriate amount, 
    Ok(())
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

pub async fn token_transfer(mover: Keypair, taker: Keypair, mint: Keypair, client: RpcClient, amount: u64)-> 
                                                                Result<()> {
    // let mover_addy: Option<&Address>= 
        //Some(&get_associated_token_address(&mover.pubkey(), &mint.pubkey()));
    let account: Vec<u8>= client.get_account(&mint.pubkey()).await
                        .unwrap_or_else(|e| panic!("Could not retrieve account details for mint: {}", e)).data;
    let decimals: u8= Mint::unpack(&account)
                    .unwrap_or_else(|e| panic!("Could not retrieve decimals for mint: {}", e)).decimals;

    let instr: message::Instruction= transfer_checked(&token_program_id(), &mover.pubkey(), &mint.pubkey(),
                                &taker.pubkey(), &mover.pubkey(),
                                             &[], amount, decimals)
                        .unwrap_or_else(|e| panic!("Could not parse token transfer instruction: {}", e));
    // "transfer_checked" (or transferChecked) automatically checks the token's mint and decimal count for all transfers

    let blockhash: Hash= client.get_latest_blockhash().await
                                                .unwrap_or_else(|e| panic!("Could not get latest blockhash: {}", e));
    let transaction: Transaction= Transaction::new_signed_with_payer(&[instr], 
                                                                    Some(&mint.pubkey()),
                                                                    &[&mover],
                                                                    blockhash);
    
    client.send_and_confirm_transaction(&transaction).await?;
    Ok(())
}

pub async fn get_cup_cul(api: &str, client: RpcClient, trans: Transaction)-> Result<(u64, u64)> {
    let header: HashMap<String, String>= HashMap::from([("X-Api-Key".to_string(), api.to_string())]);
    // let tx= 
    let json_params: HashMap<&str, Value>= HashMap::from([("jsonrpc", json!("2.0")), 
                                                             ("id", json!("1")), 
                                                             ("method", json!("getPriorityFeeEstimate")),
                                                             ("params", json!([{"transaction": trans.message}]))]);
    
    let req_response: serde_json::Value= blocking_req_handling(HELIUS_MAINNET.into(), Method::POST, Some(vec![header]),
                                                    None, Some(json_params)).await?;

    let cup: u64= req_response.get("result").unwrap().get("priorityFeeEstimate").and_then(|x| x.as_f64())
                                            .map(|x| x.ceil() as u64).unwrap_or_else(|| {error!("Could not find compute unit price,
                                                                      defaulting to {} lamports", 
                                                                      FALL_CUP/MICROLAMPORTS as u64); 
                                                                      FALL_CUP});
    // change this if needed after logging

    let config= RpcSimulateTransactionConfig {commitment: CommitmentConfig::confirmed().into(),
                                                                        encoding: UiTransactionEncoding::Base64.into(),
                                                                        replace_recent_blockhash: true,
                                                                        sig_verify: false,
                                                                        min_context_slot: None,
                                                                        accounts: None,
                                                                        inner_instructions: false};
    let result: Response<RpcSimulateTransactionResult>= client.simulate_transaction_with_config(&trans, config).await?;
    let units: u64= result.value.units_consumed.unwrap_or_else(|| {error!("Could not get compute units consumed,
                                                                          defaulting to {} CUs", FALL_CU); FALL_CU});
    Ok((cup, ((units as f64)* 1.1).ceil() as u64))
    
}

pub async fn pinger(complete: Zoned)-> Result<()> {
    while Zoned::now()< complete {
        let url= format!("http://{}{}", REGION, HELIUS_PING);
        nonblocking_req_handling(url.clone(), Method::GET, None, None, None).await
                    .unwrap_or_else(|e| {error!("Could not send ping: {}", e); json!(null)});
        debug!("Sending a ping to {}...", url);
        sleep(Duration::from_secs(HELIUS_PING_FREQUENCY)).await;
    }

    Ok(())
}

pub async fn send_transaction(api: &str, client: RpcClient, mint: Keypair, amount: f64)-> Result<()> {
    let account: Vec<u8>= client.get_account(&mint.pubkey()).await
                        .unwrap_or_else(|e| panic!("Could not retrieve account details for mint: {}", e)).data;
    let decimals: u8= Mint::unpack(&account)
                    .unwrap_or_else(|e| panic!("Could not retrieve decimals for mint: {}", e)).decimals;
    
    let mut instr_in_bytes: Vec<[u8; 8]>= Vec::new();
    instr_in_bytes.push((amount* LAMPORTS).to_le_bytes());
    instr_in_bytes.push(())

    
    
    let instr: message::Instruction= message::Instruction::new_with_bytes(token_program_id(), data, accounts)
    let config: RpcSendTransactionConfig= RpcSendTransactionConfig {skip_preflight: true, // "true" if less latency is needed...
                                                                    preflight_commitment: CommitmentConfig::confirmed().commitment.into(),
                                                                    encoding: UiTransactionEncoding::Base64.into(),
                                                                    max_retries: Some(0), // this is recommended?
                                                                    min_context_slot: None
                                                                };

    info!("Simulating transaction to find compute unit price and limit...");
    
    message::Instruction::new_with_bytes(program_id, data, accounts)
    new_with_bincode(program_id, data, accounts)
    // let trans: Transaction= Transaction::new_signed_with_payer(instructions, payer, signing_keypairs, recent_blockhash)   
    let (cup, cul): (u64, u64)= get_cup_cul(api, client, trans)                          
                                                                        
    
    // client.simulate_transaction_with_config()
    // client.send_and_confirm_transaction_with_config(transaction, commitment, config)
    Ok(())
}