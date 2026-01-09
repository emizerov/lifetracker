use super::receipt::Receipt;

pub trait ReceiptRepository {
    fn save(&mut self, receipt: Receipt) -> Result<(), Box<dyn std::error::Error>>;
    fn find_by_fiscal_data(
        &self,
        fiscal_drive_number: &str,
        fiscal_document_number: &str,
        fiscal_sign: &str,
    ) -> Option<Receipt>;
}
