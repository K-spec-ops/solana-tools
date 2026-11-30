use rustls::RootCertStore;
use solana_tools::*;
use solana_tools::utils::*;

// CREDIT CONSUMPTION:
// get account balance (getBalance)--> 1 credit

#[tokio::main]
async fn main()-> Result<()> {
    let api: &str= &var("HELIUS_API_KEY").expect("Couldn't find \"HELIUS_API_KEY\" in your environment");
    let project_id: &str= &var("HELIUS_PROJECT_ID").expect("Couldn't find \"HELIUS_PROJECT_ID\" in your environment");
    
    let wss_url: String= format!("{}/?api-key={}", HELIUS_WSS, api);
    let rpc_client: RpcClient= RpcClient::new_with_commitment(
                                            format!("{}/?api-key={}", HELIUS_MAINNET, api), 
                                            CommitmentConfig::confirmed());
    let sender_client: req_Client= req_Client::builder().timeout(Duration::from_secs(10)).tcp_nodelay(true)
                                        .pool_idle_timeout(None) // never drop idle connections
                                        .build()?;
   // let mut fee_wrt: Option<Writer<File>>= Some(create_writer("fees.csv", true)?);
   // let mut unit_wrt: Option<Writer<File>>= Some(create_writer("units.csv", true)?);
   // let _helius: Helius= Helius::new(api, Cluster::MainnetBeta).expect("Couldn't create the Helius client");

    let now: Instant= Instant::now();
    let args: Vec<String>= args().collect();
    let time: &f64= &args[1].parse::<f64>()?; // the 0 index is usually just the child processes name; discard
    let sl: &f64= &args[2].parse::<f64>()?;
    let tp: &f64= &args[3].parse::<f64>()?;
    let cloud: &String= &args[4];
    let num: &usize= &args[5].parse::<usize>()?;
    let amount: &f64= &args[6].parse::<f64>()?;
    let id: &usize= &args[7].parse::<usize>()?;
    let log_path: &Path= &Path::new(&args[8]);
    let token_vec: &Vec<String>= &args[9..args.len()- 1].to_vec();
    let ttime: &f64= &args[args.len()- 1].parse::<f64>()?;

    let mut secret: String= String::new();
    stdin().read_line(&mut secret).expect("Could not read the key from stdin");
    let keypair: Keypair= Keypair::from_base58_string(trimnw(&secret));
    
    let dtime: jiff_Display<'_>= Zoned::now().strftime("%-m-%-d-%Y");
    let logname: String= format!("trader-w-{}-{}.log", id, dtime);
    create_logger(Some(&logname))?;
        
    let finish: Zoned= Zoned::now().checked_add(Duration::try_from_secs_f64(*ttime)?)?;
    tokio_spawn(async move {match pinger(&sender_client.clone(), finish).await {
        Ok(_)=> info!("Sender max connection warmed"),
        Err(e)=> error!("Pinger stopped due to error: {}. Connection may stale", e)}}); // Zoned isn't Copy
    // while Zoned::now()< finish {
    //     //...
    // }

    // info!("The account balance in sol is: {}", balance);
    
    let kyp_data: WalletAccountDataStruct= get_wall_acc_with_handling(keypair.pubkey(),
                                                                     &rpc_client).await?;
    
    debug!("Here is the time: {}", time);
    debug!("Here is the stop loss: {}", sl);
    debug!("Here is the take profit: {}", tp);
    debug!("Here is the log path: {:?}", log_path);
    debug!("Here is the token vector: {:?}", token_vec);
    debug!("Here is the number of workers: {}", num);
    debug!("Here is the secret key: {}", keypair.to_base58_string());
    debug!("Here is the balance of the wallet: {}", kyp_data.lamports);
    debug!("Here is the total time: {}", ttime);
    
    // can hold up to 100 unread messages in the buffer before panicking
    info!("Connecting to the Helius websocket...");
    let condur: Duration= Duration::from_secs(30);
    // TODO: get Helius gatekeeper TLS root certificate instead of webpki-roots to save a couple microseconds on the handshake
    let root_store: RootCertStore= RootCertStore {roots: webpki_roots::TLS_SERVER_ROOTS.to_vec()};
    let tls_config: ClientConfig= ClientConfig::builder_with_provider(aws_lc_rs::default_provider().into())
                                                                        .with_protocol_versions(&[&TLS13])?.with_root_certificates(root_store).with_no_client_auth();
    let wss_config: WebSocketConfig= WebSocketConfig::default();
    let (send, mut recv)= channel::<Bytes>(100); 
    let (sink, stream)= wss_connector(&wss_url, Some(condur), Some(wss_config), false, 
                                Some(Connector::Rustls(tls_config.into()))).await?;

    
    // let mint: Address= Address::from_str("ED5nyyWEzpPPiWimP8vYm7sD7TD3LAt3Q3gRTWHzPJBY")?; 
    // let pump_fees_pda: Address= Address::from_str("pfeeUxB6jkeY1Hxd7CsFCAjcbHA9rWtchMGdZ6VojVZ")?;


    // let pool_authority: Address = Address::find_program_address(&[b"pool-authority", mint.as_ref()], &PUMP_FUN_PID).0;
    // let pool: Address= Address::find_program_address(&[b"pool", &(0 as u16).to_le_bytes(), pool_authority.as_ref(), mint.as_ref(), SOL_MINT.as_ref()],
    //                                                                              &PUMP_SWAP_PID).0;
    // let global_config: Address= Address::find_program_address(&[b"global_config"], &PUMP_SWAP_PID).0;
    // let user_volume_accum: Address= Address::find_program_address(&[b"user_volume_accumulator", master_keypair.pubkey().as_ref()], &PUMP_SWAP_PID).0;
    // let fee_config: Address= Address::find_program_address(&[b"fee_config", PUMP_SWAP_PID.as_ref()], &pump_fees_pda).0;               
    // let event_authority: Address= Address::find_program_address(&[b"__event_authority"], &PUMP_SWAP_PID).0;   
    // let program: Account= rpc_client.get_account(&pool).await?;  

    // debug!("Here is the pool address: {}", pool);
    
    let elapsed: f64= now.elapsed().as_secs_f64();
    info!("This script executed in {} seconds", elapsed);
    if cloud== "true" {
        info!("This AWS instance cost ${}", InstanceStats::R6gLarge.cost(elapsed))
    };

    info!("You have used {} credits so far (Note: the Helius dashboard does not update in real time, so if you run this
           script for a short period of time, this number will be dated)", query_credits(api, project_id).await?);

    Ok(())

}
