use serde::{Deserialize, Serialize};

/// Товар в чеке
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReceiptItem {
    /// Название товара
    pub name: String,
    /// Цена за единицу (в рублях)
    pub price: f64,
    /// Количество
    pub quantity: f64,
    /// Итоговая сумма (в рублях)
    pub sum: f64,
}

/// Чек из магазина
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Receipt {
    /// Дата и время покупки
    pub date_time: String,
    /// Общая сумма чека (в рублях)
    pub total_sum: f64,
    /// Название магазина
    pub store_name: String,
    /// Список товаров
    pub items: Vec<ReceiptItem>,
}
