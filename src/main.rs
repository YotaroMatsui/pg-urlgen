use clap::Parser;
use percent_encoding::{utf8_percent_encode, NON_ALPHANUMERIC};

#[derive(Parser)]
#[command(author, version, about, long_about = None)]
struct Args {
    #[arg(short = 'U', long, default_value = "postgres")]
    user: String,
    #[arg(short = 'P', long, default_value = "postgres")]
    password: String,
    #[arg(short = 'H', long, default_value = "localhost")]
    host: String,
    #[arg(short = 'O', long, default_value = "5432")]
    port: String,
    #[arg(short = 'D', long, default_value = "postgres")]
    database: String,
}

fn main() {
    let args = Args::parse();
    let encoded_password = utf8_percent_encode(&args.password, NON_ALPHANUMERIC).to_string();
    let url = format!(
        "postgresql://{}:{}@{}:{}/{}",
        args.user, encoded_password, args.host, args.port, args.database
    );
    println!("{}", url);
}
