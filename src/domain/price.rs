#[derive(Debug)]
pub struct Price {
    rubles: f64,
}

impl Price {
    pub fn new(rubles: f64) -> Result<Self, String> {
        if rubles < 0.0 {
            return Err("price is must be positive".to_string());
        }
        Ok(Self { rubles })
    }

    pub fn from_kopecks(kopecks: i64) -> Self {
        Self {
            rubles: kopecks as f64 / 100.0,
        }
    }

    pub fn zero() -> Self {
        Self { rubles: 0.0 }
    }

    pub fn as_rubles(&self) -> f64 {
        self.rubles
    }

    pub fn as_kopecks(&self) -> i64 {
        (self.rubles * 100.0).round() as i64
    }

    pub fn add(&self, other: &Price) -> Price {
        Price {
            rubles: self.rubles + other.rubles,
        }
    }

    pub fn multiply(&self, quantity: f64) -> Price {
        Price {
            rubles: self.rubles * quantity,
        }
    }
}
