use super::adapter::ReceiptApiAdapter;
use super::models::{ApiResponse, JsonData};
use crate::domain::receipt::Receipt;
use reqwest::blocking::{Client, multipart};

pub struct ProverkachekaClient {
    token: String,
    base_url: String,
    client: Client,
}

impl ProverkachekaClient {
    pub fn new(token: String, base_url: String) -> Self {
        Self {
            client: Client::new(),
            base_url,
            token,
        }
    }

    pub fn get_recipt(&self, qr_raw: &str) -> Result<Receipt, Box<dyn std::error::Error>> {
        let form = multipart::Form::new()
            .text("qrraw", qr_raw.to_string())
            .text("token", self.token.clone());

        let response = self
            .client
            .post(format!("{}/api/v1/check/get", self.base_url))
            .multipart(form)
            .send()?;

        let api_response: ApiResponse = response.json()?;

        if api_response.code != 1 {
            return Err(format!("API returned error code: {}", api_response.code).into());
        }

        let data = api_response.data.ok_or("No data in response")?;

        Ok(ReceiptApiAdapter::to_domain(data.json))
    }
}
