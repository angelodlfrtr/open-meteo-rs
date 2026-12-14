use jiff::civil::date;

#[tokio::main]
async fn main() {
    let client = open_meteo_rs::Client::new();
    let options = open_meteo_rs::forecast::Options {
        hourly: vec!["temperature_2m".to_string()],
        start_date: Some(date(2023, 5, 1)),
        end_date: Some(date(2023, 5, 2)),
        ..Default::default()
    };

    let response = client.archive(options).await.unwrap();

    dbg!(response);
}
