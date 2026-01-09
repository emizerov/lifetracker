use super::models::{ApiItem, JsonData};
use crate::domain::price::Price;
use crate::domain::receipt::{Receipt, ReceiptItem};

pub struct ReceiptApiAdapter;

impl ReceiptApiAdapter {
    pub fn to_domain(json: JsonData) -> Receipt {
        let items = json
            .items
            .into_iter()
            .map(|item| Self::map_item_to_domain(item))
            .collect();

        Receipt::new(
            json.retail_place,
            json.date_time,
            items,
            json.fiscal_document_number.to_string(),
            json.fiscal_drive_number,
            json.fiscal_sign.to_string(),
        )
    }

    fn map_item_to_domain(item: ApiItem) -> ReceiptItem {
        let price = Price::from_kopecks(item.price);

        ReceiptItem::new(item.name, price, item.quantity)
    }
}
