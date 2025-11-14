use serde_json::json;
use std::time::Instant;

// https://56.rpc.thirdweb.com/b8a1110d87060fa9ec12a6cea79730f1
// const BSC_RPC_URL: &str = "https://bsc-dataseed.binance.org";
const BSC_RPC_URL: &str = "https://56.rpc.thirdweb.com/b8a1110d87060fa9ec12a6cea79730f1";

pub async fn fetch_bsc_balance(address: &str) -> Result<f64, String> {
    let start = Instant::now();

    // 1) Build JSON-RPC body
    let body = json!({
        "jsonrpc": "2.0",
        "id": 1,
        "method": "eth_getBalance",
        "params": [address, "latest"],
    });

    // 2) Send POST request
    let client = reqwest::Client::new();
    let resp = client
        .post(BSC_RPC_URL)
        .json(&body)
        .send()
        .await
        .map_err(|e| format!("Request error: {}", e))?;

    // 3) Parse JSON response into a generic Value
    let value: serde_json::Value = resp
        .json()
        .await
        .map_err(|e| format!("Response parse error: {}", e))?;

    let elapsed = start.elapsed();
    println!(
        "BSC RPC call to {} for address {} took {:?}, response: {}",
        BSC_RPC_URL,
        address,
        elapsed,
        value
    );

    // 4) Extract result field (hex string)
    let balance_hex = value["result"]
        .as_str()
        .ok_or("Missing result in response")?;

    // 5) Convert hex string -> u128 (wei)
    let balance_wei = u128::from_str_radix(balance_hex.trim_start_matches("0x"), 16)
        .map_err(|e| format!("Hex parse error: {}", e))?;

    // 6) Convert wei -> BNB as f64
    let balance_bnb = balance_wei as f64 / 1e18_f64;

    Ok(balance_bnb)
}