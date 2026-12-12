use crate::{
    error::AppError,
    models::order::{PaystackInitData, PaystackInitResponse},
    state::AppState,
};
use hmac::{Hmac, Mac};
use serde_json::json;
use sha2::Sha512;

type HmacSha512 = Hmac<Sha512>;

pub async fn initialize_transaction(
    state: &AppState,
    email: &str,
    amount_kobo: i64,
    reference: &str,
) -> Result<PaystackInitData, AppError> {
    let body = json!({
        "email": email,
        "amount": amount_kobo,
        "reference": reference,
        "currency": "NGN"
    });

    let res = state
        .http_client
        .post("https://paystack.co")
        .bearer_auth(&state.paystack_secret)
        .json(&body)
        .send()
        .await
        .map_err(|e| AppError::PaymentGateway(e.to_string()))?;

    let status_code = res.status();
    let payload: PaystackInitResponse = res
        .json()
        .await
        .map_err(|e| AppError::PaymentGateway(format!("Invalid Paystack JSON: {e}")))?;

    if !status_code.is_success() || !payload.status {
        return Err(AppError::PaymentGateway(payload.message));
    }

    payload
        .data
        .ok_or_else(|| AppError::PaymentGateway("Missing data field from Paystack".into()))
}

/// Cryptographically verifies `x-paystack-signature` against the raw webhook body
pub fn verify_webhook_signature(secret: &str, raw_body: &[u8], signature_hex: &str) -> bool {
    let Ok(mut mac) = HmacSha512::new_from_slice(secret.as_bytes()) else {
        return false;
    };
    mac.update(raw_body);

    let Ok(sig_bytes) = hex::decode(signature_hex) else {
        return false;
    };

    // Constant-time comparison prevents timing attacks
    mac.verify_slice(&sig_bytes).is_ok()
}

