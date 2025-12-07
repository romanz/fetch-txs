use std::error::Error;

use bitcoin::{Block, VarInt, block::Header, consensus::{deserialize, serialize}};

fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<_> = std::env::args().collect();
    let start_height: usize = args[1].parse()?;
    let stop_height: usize = args[2].parse()?;
    let agent = ureq::Agent::new_with_defaults();
    for height in start_height..=stop_height {
        let res = agent.get(format!("http://localhost:8332/rest/blockhashbyheight/{height}.hex")).call()?;
        let hash = res.into_body().read_to_string()?.replace("\n", "");
        print!("{hash} ");

        let res = agent.get(format!("http://localhost:8332/rest/block/{hash}.bin")).call()?;
        let block_bytes = res.into_body().read_to_vec()?;

        let block: Block = deserialize(&block_bytes).expect("invalid block");
        let tx_count = block.txdata.len() as u64;
        let mut tx_offset = Header::SIZE + VarInt(tx_count).size();
        for (i, tx) in block.txdata.iter().enumerate() {
            let tx_bytes = serialize(tx);
            let tx_size = tx_bytes.len();
            let res = agent.get(format!("http://localhost:8332/rest/blockpart/{hash}.bin?offset={tx_offset}&size={tx_size}")).call()?;
            assert_eq!(tx_bytes, res.into_body().read_to_vec()?, "mismatch at block {hash}, tx #{i}");
            tx_offset += tx_size;
        }
        assert_eq!(tx_offset, block_bytes.len());
        println!("✅ {tx_offset} bytes, {tx_count} txs")
    }
    Ok(())
}
