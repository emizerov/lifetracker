use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct ApiResponse {
    pub code: i32,
    pub data: Option<ResponseData>,
}

#[derive(Debug, Deserialize)]
pub struct ResponseData {
    pub json: JsonData,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct JsonData {
    pub date_time: String,
    pub total_sum: i64,
    pub retail_place: String,
    pub items: Vec<ApiItem>,
    pub fiscal_document_number: i64,
    pub fiscal_drive_number: String,
    pub fiscal_sign: i64,
}

#[derive(Debug, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ApiItem {
    pub name: String,
    pub price: i64,
    pub quantity: f64,
    pub sum: i64,
}
