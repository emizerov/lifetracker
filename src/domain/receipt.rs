use super::price::Price;
use uuid::Uuid;

#[derive(Debug)]
pub struct Receipt {
    id: Uuid,
    store_name: String,
    date_time: String,
    items: Vec<ReceiptItem>,
    total_sum: Price,

    fiscal_document_number: String, // ФД - fiscal document
    fiscal_drive_number: String,    // ФН - fiscal drive
    fiscal_sign: String,            // ФП - fiscal sign
}

impl Receipt {
    pub fn new(
        store_name: String,
        date_time: String,
        mut items: Vec<ReceiptItem>,
        fiscal_document_number: String,
        fiscal_drive_number: String,
        fiscal_sign: String,
    ) -> Self {
        let id = Uuid::new_v4();

        for item in &mut items {
            item.set_receipt_id(id);
        }

        let total_sum = items
            .iter()
            .fold(Price::zero(), |acc, item| acc.add(item.total()));

        Self {
            id,
            store_name,
            date_time,
            items,
            total_sum,
            fiscal_document_number,
            fiscal_drive_number,
            fiscal_sign,
        }
    }

    pub fn with_id(
        id: Uuid,
        store_name: String,
        date_time: String,
        items: Vec<ReceiptItem>,
        fiscal_document_number: String,
        fiscal_drive_number: String,
        fiscal_sign: String,
    ) -> Self {
        let total_sum = items
            .iter()
            .fold(Price::zero(), |acc, item| acc.add(item.total()));

        Self {
            id,
            store_name,
            date_time,
            items,
            total_sum,
            fiscal_document_number,
            fiscal_drive_number,
            fiscal_sign,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn store_name(&self) -> &str {
        &self.store_name
    }

    pub fn date_time(&self) -> &str {
        &self.date_time
    }

    pub fn items(&self) -> &[ReceiptItem] {
        &self.items
    }

    pub fn total_sum(&self) -> &Price {
        &self.total_sum
    }

    pub fn items_count(&self) -> usize {
        self.items.len()
    }

    pub fn fiscal_document_number(&self) -> &str {
        &self.fiscal_document_number
    }

    pub fn fiscal_drive_number(&self) -> &str {
        &self.fiscal_drive_number
    }

    pub fn fiscal_sign(&self) -> &str {
        &self.fiscal_sign
    }
}

#[derive(Debug)]
pub struct ReceiptItem {
    id: Uuid,
    receipt_id: Uuid,
    product_name: String,
    price: Price,
    quantity: f64,
    total: Price,
}

impl ReceiptItem {
    pub fn new(product_name: String, price: Price, quantity: f64) -> Self {
        let total = price.multiply(quantity);
        Self {
            id: Uuid::new_v4(),
            receipt_id: Uuid::nil(),
            product_name,
            price,
            quantity,
            total,
        }
    }

    pub fn with_id(
        id: Uuid,
        receipt_id: Uuid,
        product_name: String,
        price: Price,
        quantity: f64,
    ) -> Self {
        let total = price.multiply(quantity);
        Self {
            id,
            receipt_id,
            product_name,
            price,
            quantity,
            total,
        }
    }

    pub fn id(&self) -> Uuid {
        self.id
    }

    pub fn receipt_id(&self) -> Uuid {
        self.receipt_id
    }

    pub fn product_name(&self) -> &str {
        &self.product_name
    }

    pub fn price(&self) -> &Price {
        &self.price
    }

    pub fn quantity(&self) -> f64 {
        self.quantity
    }

    pub fn total(&self) -> &Price {
        &self.total
    }

    pub(crate) fn set_receipt_id(&mut self, receipt_id: Uuid) {
        self.receipt_id = receipt_id;
    }
}
