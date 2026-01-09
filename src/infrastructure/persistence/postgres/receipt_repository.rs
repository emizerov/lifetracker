use crate::domain::price::Price;
use crate::domain::receipt::{Receipt, ReceiptItem};
use crate::domain::repository::ReceiptRepository;
use sqlx::{PgPool, Row};
use uuid::Uuid;

pub struct PostgresReceiptRepository {
    pool: PgPool,
}

impl PostgresReceiptRepository {
    pub fn new(pool: PgPool) -> Self {
        Self { pool }
    }
}

impl ReceiptRepository for PostgresReceiptRepository {
    fn save(&mut self, receipt: Receipt) -> Result<(), Box<dyn std::error::Error>> {
        // Используем tokio runtime для выполнения async кода
        tokio::runtime::Runtime::new()?.block_on(async { self.save_async(receipt).await })
    }

    fn find_by_fiscal_data(
        &self,
        fiscal_drive_number: &str,
        fiscal_document_number: &str,
        fiscal_sign: &str,
    ) -> Option<Receipt> {
        tokio::runtime::Runtime::new().ok()?.block_on(async {
            self.find_by_fiscal_data_async(fiscal_drive_number, fiscal_document_number, fiscal_sign)
                .await
                .ok()
        })
    }
}

impl PostgresReceiptRepository {
    async fn save_async(&self, receipt: Receipt) -> Result<(), Box<dyn std::error::Error>> {
        // Начинаем транзакцию
        let mut tx = self.pool.begin().await?;

        // Сохраняем чек
        sqlx::query(
            r#"
            INSERT INTO receipts (
                id, store_name, date_time, total_sum_kopecks,
                fiscal_document_number, fiscal_drive_number, fiscal_sign
            )
            VALUES ($1, $2, $3, $4, $5, $6, $7)
            ON CONFLICT (fiscal_drive_number, fiscal_document_number, fiscal_sign) 
            DO NOTHING
            "#,
        )
        .bind(receipt.id())
        .bind(receipt.store_name())
        .bind(receipt.date_time())
        .bind(receipt.total_sum().as_kopecks())
        .bind(receipt.fiscal_document_number())
        .bind(receipt.fiscal_drive_number())
        .bind(receipt.fiscal_sign())
        .execute(&mut *tx)
        .await?;

        // Сохраняем товары
        for item in receipt.items() {
            sqlx::query(
                r#"
                INSERT INTO receipt_items (
                    id, receipt_id, product_name, price_kopecks, quantity, total_kopecks
                )
                VALUES ($1, $2, $3, $4, $5, $6)
                "#,
            )
            .bind(item.id())
            .bind(item.receipt_id())
            .bind(item.product_name())
            .bind(item.price().as_kopecks())
            .bind(item.quantity())
            .bind(item.total().as_kopecks())
            .execute(&mut *tx)
            .await?;
        }

        // Коммитим транзакцию
        tx.commit().await?;
        Ok(())
    }

    async fn find_by_fiscal_data_async(
        &self,
        fiscal_drive_number: &str,
        fiscal_document_number: &str,
        fiscal_sign: &str,
    ) -> Result<Receipt, Box<dyn std::error::Error>> {
        let row = sqlx::query(
            r#"
            SELECT id, store_name, date_time, total_sum_kopecks,
                   fiscal_document_number, fiscal_drive_number, fiscal_sign
            FROM receipts
            WHERE fiscal_drive_number = $1 
              AND fiscal_document_number = $2 
              AND fiscal_sign = $3
            "#,
        )
        .bind(fiscal_drive_number)
        .bind(fiscal_document_number)
        .bind(fiscal_sign)
        .fetch_one(&self.pool)
        .await?;

        let receipt_id: Uuid = row.get("id");
        let items = self.fetch_items_for_receipt(receipt_id).await?;

        Ok(Receipt::with_id(
            receipt_id,
            row.get("store_name"),
            row.get("date_time"),
            items,
            row.get("fiscal_document_number"),
            row.get("fiscal_drive_number"),
            row.get("fiscal_sign"),
        ))
    }

    async fn fetch_items_for_receipt(
        &self,
        receipt_id: Uuid,
    ) -> Result<Vec<ReceiptItem>, Box<dyn std::error::Error>> {
        let rows = sqlx::query(
            r#"
            SELECT id, receipt_id, product_name, price_kopecks, quantity, total_kopecks
            FROM receipt_items
            WHERE receipt_id = $1
            ORDER BY id
            "#,
        )
        .bind(receipt_id)
        .fetch_all(&self.pool)
        .await?;

        let items = rows
            .into_iter()
            .map(|row| {
                ReceiptItem::with_id(
                    row.get("id"),
                    row.get("receipt_id"),
                    row.get("product_name"),
                    Price::from_kopecks(row.get("price_kopecks")),
                    row.get("quantity"),
                )
            })
            .collect();

        Ok(items)
    }
}
