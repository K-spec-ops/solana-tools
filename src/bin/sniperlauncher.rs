use solana_tools::*;
use solana_tools::utils::*;

// cargo install --path /home/kabir/Dropbox/sniper-trader, to get 'sniper-trader' to run anywhere by just doing 'sniper-trader'
// cargo install --path /home/kabir/Dropbox/sniper-trader --force, IF you need to reinstall (new code, etc.)
// unwrap_or_else has a 0 arg closure on Option<T>, since 'None' doesn't have an error value to pass to it...

// TODO: need "sudo apt update && sudo apt install clang llvm pkg-config nettle-dev" for nettle and capnproto 
// for sequoia in AWS instance setup

const TARGET: &str= "execute-trades"; // could be used as the launcher for several scripts

fn allowed_decimals(bound: f64)-> impl Fn(&str)-> Result<f64, String>+ Clone {
    move |s: &str| {
        let num: f64= s.parse::<f64>().map_err(|_| format!("'{}' isn't a valid float", s))?;
        if 0.0< num && num< bound {
            Ok(num)
        } else {
            Err(format!("{} isn't within the bounds (0, {})", num, bound))
        }
    }
}

fn allowed_files(cat: &str)-> impl Fn(&str)-> Result<PathBuf, String>+ Clone{
    move |s: &str| {
        let path: PathBuf= PathBuf::from(s); // could also use the parse() method above but that is unwieldy
                                             // ::from() is reserved for lossless infallible conversions!
        if !path.try_exists().unwrap_or_else(|_| false) {
            Err("This file does not exist or could not be opened".to_string()) // should use into() IF there is variable assignment                                                                            // only use into() if you can tell the compiler the data type, for inference use to_string()
        } else {
            let ext: Option<&OsStr>= path.extension();
            if ext== Some(OsStr::new(cat)) {
                Ok(path)
            } else {
                Err(format!("You attached a .{} file, not a .{} file", ext.map(|x| x.to_string_lossy().to_string())
                                                                .unwrap_or_else(|| "<no extension>".into()), cat))
            }
        }
    }   
}

fn allowed_threads(s: &str)-> Result<usize, String> {
    let num: usize= s.parse::<usize>().map_err(|_| format!("{} is not a valid integer", s))?;
    let count: usize= available_parallelism().expect("Could not extract CPU count").get();
    if num<= count {
        Ok(num)
    } else if num!= 0 {
        Err(format!("You specified {} workers, but your machine only has {} cores", num, count))
    } else {
        return Err("You cannot specify 0 workers...".into())
    }
}
   // let count: usize= available_parallelism().map(|x| x.get())
                                                       // .map_err(|_| format!("Could not extract CPU count")).unwrap();

fn allowed_times(s: &str)-> Result<String, String> {
    s[0..s.len()-1].parse::<f64>().map_err(|_| format!("'{}' isn't a valid float", s))?;
    if !(s.ends_with('m') || s.ends_with('h')) {
        return Err(format!("'{}' is an invalid suffix, only 'm' or 'h' are permitted", &s[s.len()-1..]))
    };

    Ok(s.into()) 
}

fn get_user_input()-> String {
    let mut userinp: String= String::new();
    let n: usize= stdin().read_line(&mut userinp).expect("Could not read user input");
    if n== 0 {
        return "N".to_string(); // no terminal (e.g. EC2 cloud-init) so skip the prompt
    }
    trimnw(&userinp).to_string()
}

fn get_sensitive_user_input(prompt: &str, file_path: Option<&str>)-> Result<String> {
    let mut configy: ConfigBuilder= ConfigBuilder::new().password_feedback_mask('*');
    if let Some(path)= file_path {configy.output_file_path(path);};
    let password= prompt_password_with_config(prompt, configy.build())?;

    Ok(password)
}

fn count_bytes(s: String, num: usize)-> Result<String, String> {
    let decoded: Vec<u8>= decode(&s).into_vec()
                        .map_err(|_| "I couldn't convert the string into Base58.".to_string())?;
    
    if decoded.len()== num {
        Ok(s)
    } else {
        Err("I could not recognize the address.".to_string())
    }
}

async fn add_policies(config: &SdkConfig, role: &str, trust_policy: &str)-> Result<()> {
    let pass_role_policy: String= format!("{{\"Version\": \"2012-10-17\",
                                             \"Statement\": [{{
                                                    \"Effect\": \"Allow\",
                                                    \"Action\": \"iam:PassRole\",
                                                    \"Resource\": \"arn:aws:iam::*:role/{}\"}}]}}", role);
    let client: iam_Client= iam_Client::new(config);
    let user: String= match client.get_user().send().await {
        Ok(x)=> x.user.expect("Could not extract user info").user_name,
        Err(_)=> panic!("IAM user object did not initialize (Are you using root credentials? / 
                                                        Don't do that. Please create an IAM user for this script)")
    };

    client.put_user_policy().user_name(user).policy_name("sniper-trader-IAMpassrole")
                                                   .policy_document(pass_role_policy).send().await?;
    // IAM PassRole policy needed for AWS services (e.g EC2, SSM) to perform actions on an IAM user's behalf

    if client.get_instance_profile().instance_profile_name(role).send().await.is_ok() {
        return Ok(()); // reuse roles that have been created from previous runs
    }

    let role_obj: CreateRoleOutput=client.create_role().role_name(role).assume_role_policy_document(trust_policy)
                                                                          .send().await?;
    info!("Created a role with the name {}", role_obj.role.expect("Could not extract role creation info").role_name); // verify

    client.attach_role_policy().role_name(role)
                               .policy_arn("arn:aws:iam::aws:policy/AmazonS3FullAccess")
                               .send().await?;
    info!("Attached the 'AmazonS3FullAccess' policy to the role {}", role);

    client.attach_role_policy().role_name(role)
                               .policy_arn("arn:aws:iam::aws:policy/IAMFullAccess")
                               .send().await?;
    info!("Attached the 'IAMFullAccess' policy to the role {}", role);

    client.attach_role_policy().role_name(role)
                               .policy_arn("arn:aws:iam::aws:policy/AmazonEC2FullAccess")
                               .send().await?;
    info!("Attached the 'AmazonEC2FullAccess' policy to the role {}", role);

    client.attach_role_policy().role_name(role)
                               .policy_arn("arn:aws:iam::aws:policy/AmazonSSMFullAccess")
                               .send().await?;
    info!("Attached the 'AmazonSSMFullAccess' policy to the role {}", role);

    client.create_instance_profile().instance_profile_name(role).send().await?;
    client.add_role_to_instance_profile().instance_profile_name(role).role_name(role).send().await?;

    info!("Waiting for IAM privileges to propagate...");
    sleep(Duration::from_secs(10)).await;
    Ok(())

}

async fn shared_cloud_setup(config: &SdkConfig)-> Result<()> {
    let api: String= var("HELIUS_API_KEY")?;
    let project_id: String= var("HELIUS_PROJECT_ID")?;
    add_policies(config, ROLE, TRUST_POLICY).await?;
    let ssm: ssm_Client= ssm_Client::new(config);
    ssm.put_parameter().name("Helius-API-key").value(api).overwrite(true).r#type(ParameterType::SecureString).send().await?;
    ssm.put_parameter().name("Helius-Project-ID").value(project_id).overwrite(true).r#type(ParameterType::SecureString).send().await?;
    Ok(())
}

//#[tokio::main]
async fn create_instance(imageid: &str, instancetype: InstanceType, keyp: &Keypair, 
                            a: &Args, token_vec: &Vec<String>, config: &SdkConfig)-> Result<()> { // Use Box<...> when the function can return mutliple error types
    // let api: &str= &var("HELIUS_API_KEY").expect("Couldn't find \"HELIUS_API_KEY\" in your environment");
    // let project_id: &str= &var("HELIUS_PROJECT_ID").expect("Couldn't find \"HELIUS_PROJECT_ID\" in your environment");
    let placement: Placement= Placement::builder().availability_zone("us-east-1a").build();

    match sts_Client::new(&config).get_caller_identity().send().await {
        Ok(x)=> {info!("AWS credentials successfully validated!\n   User ID: {}\n   Account ID: {}\n   ARN: {}", 
                                    x.user_id.as_ref().unwrap(), x.account.unwrap(), x.arn.as_ref().unwrap());
                                    x.arn.unwrap()},
        Err(_)=> panic!("Could not validate AWS credentials. Please check that they are in your environment")
    }; // println! consumes owned strings

    // add_policies(&config, role, trust_policy).await?;

    // add new stuff here 
    let ssm: ssm_Client= ssm_Client::new(config);
    let client: Client= Client::new(config);

    let key_param: String= format!("/sniper-trader/key-{}", Uuid::new_v4());
    let key_json: String= format!("[{}]", keyp.to_bytes().iter().map(|x| x.to_string()).collect::<Vec<String>>().join(","));
    // ssm.put_parameter().name("Helius-API-key").value(api).overwrite(true).r#type(ParameterType::SecureString).send().await?;
    // ssm.put_parameter().name("Helius-Project-ID").value(project_id).overwrite(true).r#type(ParameterType::SecureString).send().await?;

    let mut argstr: String= format!("sniper-trader -e {} -t {} -a {} -w 1 -k /root/key.json", a.tot, a.time, a.am);
    // if a.sl.is_some() || a.tp.is_some() {
    //     let _= write!(&mut argstr, " -s {} -p {}", a.sl.unwrap(), a.tp.unwrap());
    // }
    write!(&mut argstr, " -s {} -p {}", a.sl, a.tp)?;
    if a.lg {argstr.push_str(" -l")}; 
    
    let mut s3_line_1= String::new();
    let mut s3_line_2: String= String::new();
    if !token_vec.is_empty() && token_vec.first().unwrap()!= "None" {
        let s3: s3_Client= s3_Client::new(config);
        let pathstr: &str= "tokens.lst";
        let bucket: String= format!("snipertrader-tokens-{}", Uuid::new_v4().to_string());
        s3.create_bucket().bucket(&bucket).send().await?;
        let putobj: PutObjectOutput= s3.put_object()
                                       .bucket(&bucket)
                                       .key(pathstr)
                                       .body(ByteStream::from((token_vec.join("\n")+ "\n").into_bytes()))
                                       .send().await?;
        let expiry: String= putobj.expiration.unwrap_or_else(|| "None".into());
        info!("Adding '{}' to S3...\n   Expiration date: {}", pathstr, expiry);
        argstr.push_str(" -f /root/copy.lst");
        write!(&mut s3_line_1, "aws s3 cp s3://{}/{} /root/copy.lst\n", bucket, pathstr)?; 
        write!(&mut s3_line_2, "aws s3 rb s3://{} --force\n", bucket)?;
    } // use write! to change EXISTING mut strings that need formatting/aren't static, otherwise for EXISTING strings use push_str for performance
    // add '&' to things that aren't Option<T> since they don't have Copy. If you don't add &, it will compile BUT you won't be able to use it 

    // put after s3 block so if the block errors, then the keypair isn't stuck in SSM without code to remove it, the other ssm params are shared 
    ssm.put_parameter().name(&key_param).value(key_json).r#type(ParameterType::SecureString).send().await?; 
    let key_lines: String= format!("aws ssm get-parameter --region us-east-1 --name {p} --with-decryption --query Parameter.Value --output text > /root/key.json\n\
                                    chmod 600 /root/key.json\n\
                                    aws ssm delete-parameter --region us-east-1 --name {p}\n", p= key_param);
    let userdata: String= format!("#!/bin/bash\n\
                                   export HOME=/root\n\
                                   export HELIUS_API_KEY=$(aws ssm get-parameter --region us-east-1 --name Helius-API-key --with-decryption --query Parameter.Value --output text)\n\
                                   export HELIUS_PROJECT_ID=$(aws ssm get-parameter --region us-east-1 --name Helius-Project-ID --with-decryption --query Parameter.Value --output text)\n\
                                   {}\
                                   sudo dnf install git gcc -y\n\
                                   {}\
                                   curl --proto '=https' --tlsv1.2 https://sh.rustup.rs -sSf | sh -s -- -y\n\
                                   . \"$HOME/.cargo/env\"\n\
                                   git clone https://github.com/K-spec-ops/solana-tools.git\n\
                                   cd solana-tools\n\
                                   cargo install --path .\n\
                                   {}\n\
                                   shred -u /root/key.json\n\
                                   {}", key_lines, s3_line_1, argstr, s3_line_2); // shutdown now
    let info: RunInstancesOutput= match client.run_instances().image_id(imageid)
                          .max_count(1)
                          .min_count(1)
                          .placement(placement)
                          .instance_initiated_shutdown_behavior(ShutdownBehavior::Terminate)
                          .instance_type(instancetype)
                          .iam_instance_profile(IamInstanceProfileSpecification::builder().name(ROLE).build())
                          .user_data(STANDARD.encode(userdata)).send().await {Ok(x)=> x,
                                                                                           Err(e)=> 
                                                                                           {let _= ssm.delete_parameter().set_name(Some(key_param)).send().await; 
                                                                                            panic!("Unable to create instance due to error: {}. Removed keypair from SSM", e)}};

    let instance: &Instance= info.instances.as_ref().expect("Could not extract instance details").first().expect("No instance returned");                      
    let instanceid: &String= instance.instance_id.as_ref().unwrap_or_else(|| panic!("Could not extract instance id"));
    let platform: DescribeImagesOutput= client.describe_images().image_ids(imageid).send().await?;
    client.wait_until_instance_running().instance_ids(instanceid)
                                        .wait(Duration::from_mins(3)).await?; // remember, '?' automates error handling here
    let current: DescribeInstancesOutput= client.describe_instances().instance_ids(instanceid).send().await?; 
    info!("AWS instance partitioned.\n   Reservation ID: {}\n   Architecture: {}\n   State: {}\n   Platform: {}\n   Instance Type: {}\n   Availability Zone: {} 
                ", info.reservation_id.as_deref().unwrap_or_else(|| "None"), 
                   &instance.architecture.as_ref().map(|x| x.as_str()).unwrap_or_else(|| "None"),
                   match current.reservations.as_deref().unwrap_or_default().iter()
                                             .flat_map(|x| x.instances.as_deref().unwrap_or_default())
                                             .next().and_then(|x| x.state.as_ref()).and_then(|x| x.code) {
                                                Some(0)=> "pending",
                                                Some(16)=> "running",
                                                Some(32)=> "shutting down",
                                                Some(48)=> "terminated",
                                                _=> "None"},
                   platform.images.as_deref().unwrap_or_default().first()
                                    .map_or("None", |x| x.platform_details.as_deref().unwrap_or("None")),
                   instance.instance_type.as_ref().map(|x| x.as_str()).unwrap_or_else(|| "None"),
                   instance.placement.as_ref().and_then(|x| x.availability_zone.as_deref()).unwrap_or_else(|| "None"));
    
    Ok(())

}

async fn launcher(index: usize, a: &Args, token_vec: &Vec<String>, keyp: &Keypair, ttime: f64, config: &SdkConfig)-> () { // consider using enum here...
    if a.ec {
        let ami: &str= "ami-0eb45f74aa8a20238"; // Amazon Linux 2023 kernel-6.18 AMIA, until June 2029 (Arm64)
        let instance: InstanceType= InstanceType::R6gLarge; // Use 'X2gdLarge' once you get vCPU access
        create_instance(ami, instance, keyp, a, token_vec, config).await.unwrap()
    } else {
        let log_path: PathBuf= if a.num>1 || a.lg {
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        } else {
            PathBuf::new()};
        let trade_path: PathBuf= current_exe().expect("Couldn't extract current dir path")
                                                  .parent().unwrap().join(TARGET);
        // println!("{:?}", trade_path);
        // let trade_path: PathBuf= env::current_exe()
        //                 .expect("Couldn't extract current .exe path")
        //                 .parent().expect("Couldn't get parent dir from .exe path")
        //                 .join("execute-trades");
        let sl: String= a.sl.to_string();
        let tp: String= a.tp.to_string();
        let mut child= Command::new(trade_path.as_path()) // '&' is for borrowing
                                    .args([&a.time.to_string(), &sl, &tp, &a.ec.to_string(), &a.num.to_string(), &a.am.to_string()])
                                    .arg(index.to_string())
                                    .arg(log_path)
                                    .args(token_vec)
                                    .arg(ttime.to_string())
                                    .stdin(Stdio::piped())
                                    .stdout(Stdio::inherit())
                                    .spawn()
                                    .expect("Failed to execute child");
        child.stdin.take().expect("No stdin").write_all(keyp.to_base58_string().as_bytes())
                                                                            .expect("Could not send the key"); 
        // don't add the keyp base_58 string as an "arg" since it shows up on the cmd line  
        let status: ExitStatus= child.wait_with_output().expect("Failed to wait on child").status;
        match status.success() {true=> info!("Successfully created child process!"),
                                false=> panic!("Failed to create child process with code {} (00 means a code could not be found). Exiting...", 
                                    status.code().unwrap_or_else(|| 00))}
    }
}

#[derive(Parser, Debug)]
#[command(version, 
          about= "A Rust script to snipe recently graduated pump.fun coins \
                using an RPC and Solana on-chain data.",
          long_about= format!("A Rust script to snipe recently graduated pump.fun coins \
                        using an RPC and Solana on-chain data. You can switch to a strategy based solely on \
                        time duration by omitting the '-s' and '-p' flags. The \
                       '-t' flag will define the amount of time between trades. This script also \
                        has the capability to trade user-chosen tokens, either by inputting a single \
                        token address or compiling token addresses in a .lst file.\n\n\
                        You will need to add the \"HELIUS_API_KEY\" and \"HELIUS_PROJECT_ID\" environment variables to your .bashrc file. \
                        To launch an EC2 instance, you also need to add the 'AWS_ACCESS_KEY_ID' \
                        and 'AWS_SECRET_ACCESS_KEY' environment variables as well. Ctrl + Click \
                        {} for more details.\n\nNOTE: The AWS SDKs are very large crates, and compilation can be killed by the OS \
                        if there isn't enough memory (> than 8 GiB). If you have an older desktop or a laptop, it is recommended to \
                        either compile on another machine, add more swap memory, or build the program \
                        using an EC2 instance, create a \"target/release/\" directory in your cloned repo, then copy the binaries over to said directory.", 
                        "here".hyperlink("https://docs.aws.amazon.com/sdkref/latest/guide/environment-variables.html")),
          override_usage= "sniper-trader --stop <SL> --profit <TP> --time <TIME> --total <TOT> --file <LST> --key <KEY> --workers <NUM> --log --cloud"
        )]
struct Args {
    // f64::MAX

    #[arg(short= 'a', long= "amount", default_value_t= 0.3, value_parser= allowed_decimals(f64::MAX))]
    /// The amount in SOL you want to trade as a float (e.g. 1.3 or 0.9)
    am: f64,

    #[arg(short= 'e', long= "total", default_value= "30m", value_parser= allowed_times)] 
    /// Number of minutes (if you append an "m") or hours (if you use "h") to run the bot (e.g. 15m or 24h)
    tot: String,

    #[arg(short= 't', long= "time", default_value_t= 30.0)] 
    /// Number of seconds after which to sell the token
    time: f64,

    #[arg(short= 'k', long= "key", value_parser= allowed_files("json"))]
    /// Attach a .json file containing a 64-byte secret key. If not specified, the script will prompt for the secret key in base58
    key: Option<PathBuf>,

    /// Stop-loss in decimal percentage
    #[arg(short= 's', long= "stop", requires= "tp", default_value_t= 0.25, value_parser= allowed_decimals(1.0))]
    sl: f64,

    /// Take-profit in decimal percentage
    #[arg(short= 'p', long= "profit", default_value_t= 0.4, requires= "sl")]
    tp: f64,

    /// Attach .lst file of token addresses to trade
    #[arg(short= 'f', long= "file", value_parser= allowed_files("lst"))]
    lst: Option<PathBuf>,
    
    /// Number of concurrent workers
    #[arg(short= 'w', long= "workers", default_value_t= 1, value_parser= allowed_threads)]
    num: usize,

    /// Log messages to a file. Extraneous for '-w' > 1, since each worker will log its messages by default
    #[arg(short= 'l', long= "log", action= ArgAction::SetTrue)]
    lg: bool,

    /// Run the script on an EC2 instance
    #[arg(short= 'c', long= "cloud", action= ArgAction::SetTrue)]
    ec: bool

    
}

#[tokio::main]
async fn main()-> Result<()> {
    // env_logger::Builder::new()
    //        .filter_level(Warn).init();
    create_logger(None)?;
    let config: SdkConfig= load_defaults(BehaviorVersion::latest()).await;
    let args: Arc<Args>= Arc::new(Args::parse()); 
    let tot_num: f64= args.tot[0..args.tot.len()-1].parse::<f64>().unwrap();
    let tot_time: f64= if args.tot.ends_with('m') {tot_num* 60.0} else {tot_num* 3600.0};
    let token_res: Arc<Vec<String>>= if args.lst.is_none() { // 'Arc' this
            println!("I see that you haven't attached a .lst file. \
                      Would you like to trade a single address? Type 'Y' for Yes and 'N' for No.");
            loop {
                match get_user_input().to_uppercase().as_str() { // as_str() resolves type mismatch between &str and String
                "Y"=> {
                    println!("Please enter the token address.");
                    break loop {
                        let s: &String= &get_user_input();
                        match count_bytes(s.to_string(), 32) {
                            Ok(token)=> break Arc::new(Vec::from([token])),
                            Err(msg)=> {
                                println!("{} ({}) Solana addresses are fixed to be 32 bytes long. Please try again.", msg, s);
                                continue
                            }
                        }
                    };
                },
                "N"=> break Arc::new(Vec::new()),
                _=> {
                    println!("I can't understand your input. Please try again.");
                    continue
                }};
            }
        } else {
            let mut result: Vec<String>= Vec::new();
            let path: &PathBuf= args.lst.as_ref().unwrap(); // .as_ref() to reference content of args w/o moving it, which causes a problem in the thread
            for line in read_to_string(&path).
                        unwrap_or_else(|_| panic!("Unable to read {}", path.to_string_lossy())).lines() {
                                            match count_bytes(trimnw(line).to_string(), 32) {
                                                Ok(line)=> result.push(line),
                                                Err(msg)=> info!("{}: {} I'm not going to add it ({})", "WARNING".yellow(), msg, line)
                                            }
                                        }
            Arc::new(result)          
        };
    
    let secret_key: String= if args.key.is_none() {
        println!("I see you haven't attached a keypair .json file. Please write your secret key in Base58 below.");
        loop {
            match count_bytes(get_sensitive_user_input("", None)?, 64) {
                Ok(add)=> break add,
                Err(msg)=> {
                    println!("{msg} Solana addresses are fixed to be 32 bytes long. Please try again.");
                    continue
            }
        }
        }} else {
            let path: &PathBuf= args.key.as_ref().unwrap();
            let content: String= read_to_string(&path).unwrap_or_else(|_| panic!("Unable to read {}", path.to_string_lossy()));
            let trimmed: &str= trimnw(&content);
            let bytes: Vec<u8>= trimmed[1..trimmed.len()- 1].split(',')
                                                        .map(|line: &str| trimnw(line).parse::<u8>().expect("Keypair has a non-byte value"))
                                                        .collect();
            if bytes.len() != 64 {
                panic!("Expected a 64-byte keypair, got {} bytes from {}", bytes.len(), path.to_string_lossy());
            }
            encode(&bytes).into_string()
        };

    // println!("This is token: {:?}", token_res);
    let api: &str= &var("HELIUS_API_KEY").expect("Couldn't find \"HELIUS_API_KEY\" in your environment");
    let rpc_client: RpcClient= RpcClient::new_with_commitment(
                                            format!("{}/?api-key={}", HELIUS_MAINNET, api), 
                                            CommitmentConfig::confirmed());
    let master_keypair: Keypair= Keypair::from_base58_string(&secret_key);
    let mastpub: Address= master_keypair.pubkey();
    let mast_data: WalletAccountDataStruct= get_wall_acc_with_handling(mastpub, &rpc_client).await?;
    let mut keypairs: Vec<Keypair>= Vec::new();
    let mut sweep_keys: Vec<Keypair>= Vec::new();
    // let mut keypair_data: Vec<WalletAccountDataStruct>= Vec::new();
    let lamports: u64= mast_data.lamports;
    info!("You have lamports of: {}", lamports);
    let trade_lamps: u64= (args.am* LAMPORTS) as u64;
    if trade_lamps> lamports {panic!("The amount being traded is more than the total balance of the account")};
    if args.ec {shared_cloud_setup(&config).await?};
    // let mut keypair: Keypair= Keypair::new_from_array([0; 32]); // dummies 
    // let mut keypub: Address= Address::default();
    // let mut key_wrt: Writer<File>= create_writer("keypairs.csv", false)?;
    // let mut key_wrt: File= File::create_new("keypairs.txt")?; // consider using "OpenOptions" here
    if args.num> 1 {
        let acc_min: usize= rpc_client.get_minimum_balance_for_rent_exemption(mast_data.data.len()).await? as usize;
        let total_offset: u64= (acc_min+ HEADROOM +(5000*args.num)) as u64; // 5000 lamport transfer base fee
        let split: u64= lamports.checked_sub(total_offset as u64).map(|x| x/ (args.num as u64))
                                .expect("Balance is too low to cover transfer base fees and rent exemption");
        let min_for_split: u64= trade_lamps+ (HEADROOM as u64)+ HELIUS_SENDER_TIP;
        if split< min_for_split {
            return Err(anyhow!("Each wallet is being funded with {} lamports, but needs at least {}", split, min_for_split))
        };
        let cur_date: jiff_Display<'_>= Zoned::now().strftime("%-m-%-d-%Y-%H%M%S");
        let key_wrt_name: String= format!("keypair-{}.txt", cur_date);
        let prompt: String= format!("Please set a password for the {} file:", key_wrt_name);
        let mut key_wrt: File= OpenOptions::new().create(true).append(true).open(&key_wrt_name)?;
        let pswd: String= loop {
            let p1: String= get_sensitive_user_input(&prompt, None)?;
            let p2: String= get_sensitive_user_input("Please retype the password:", None)?;
            if p1.is_empty() {println!("The password cannot be empty. Please try again."); continue}
            if p1== p2 {break p1}
            println!("The passwords do not match. Please try again.")};
        let message: MsgGPG<'_>= Encryptor::with_passwords(MsgGPG::new(& mut key_wrt), Some(pswd)).build()?;
        let mut w: MsgGPG<'_>= LiteralWriter::new(message).build()?;
        info!("Each secret key will be written to \"{}\" in case of token transfer failure", key_wrt_name);
        let new_keys: Vec<Keypair>= (1..=args.num).map(|_| Keypair::new()).collect();
        for k in new_keys.iter() {
            writeln!(&mut w, "{}", k.to_base58_string())?;
        };
        w.finalize()?;
        key_wrt.sync_data()?; // ensure that data has been written to physical storage 
        for k in new_keys {
            token_transfer(&master_keypair, k.pubkey(), &rpc_client, split, None).await
            .with_context(|| format!("Funded {} of {} wallets before failing. All {} keys are in the encrypted file \"{}\"",
                                     keypairs.len(), args.num, args.num, key_wrt_name))?;
            sweep_keys.push(Keypair::from_base58_string(&k.to_base58_string())); // Keypair isn't Clone
            keypairs.push(k)
        };
    }
    else {
        let min_for_trade: u64= trade_lamps+ (HEADROOM as u64)+ HELIUS_SENDER_TIP;
        if args.num== 1 && lamports< min_for_trade {
            return Err(anyhow!("You have {} lamports, but need at least {}", lamports, min_for_trade))};
        keypairs.push(master_keypair)
    }
    
    let rt: tokio::runtime::Handle= tokio::runtime::Handle::current();
    let handles: Vec<_>= keypairs.into_iter().enumerate().map(|(i, keypair)| {
        let args: Arc<Args>= Arc::clone(&args);
        let token_res_clone: Arc<Vec<String>>= Arc::clone(&token_res);
        // let secret_key_clone: Arc<String>= Arc::clone(&secret_key);
        let rt: Handle= rt.clone();
        spawn(move || {info!("Starting worker {}...", i+ 1);
                rt.block_on(launcher(i+ 1, &args, &token_res_clone, &keypair, tot_time, &config))})}).collect();
                                         
    for h in handles {
        h.join().expect("Worker thread ran into an issue"); // use expect() instead of unwrap_or_else() when you want to panic without needing to format 
                                                             // Nice thing, unwrap_or_else() can use panics AND recoverable errors; expect() only panics
       // let pp: String= String::from_utf8_lossy(&output.stdout).lines().last().unwrap_or("").into();
       // println!("{pp}"); <-- to get last line from child
    };

    info!("All threads are finished!");

    // TODO: Add logic to sweep money back into the main wallet after trading

    Ok(())

}
    


