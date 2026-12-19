//! 車両の手続きの書類 (記入済みの帳票・車検証の写しなど) の PDF から、その書類が対象にしている車両の
//! 登録番号を Gemini で読む (`POST /extract/vehicle-document`。Refs ippoan/nuxt-vehicle-maintenance#16)。
//!
//! 呼び手 (auth-worker を経た alc-carins-worker) は、読めた番号を持つ車両にその PDF を付ける。番号は
//! 原文のまま返し、突き合わせのための正規化は呼び手がする。応答の text と番号はログに出さない (個数だけ)。

use crate::extract::ExtractError;
use crate::gemini::GeminiClient;

const PROMPT: &str = r#"この PDF は、自動車 (トラック・トレーラーなど) の手続きの書類をスキャンしたものです。
全部のページを見て、書類が対象にしている車両の自動車登録番号 (ナンバープレートの番号) を vehicle_numbers に入れてください。

## ルール

  - 登録番号は「地名 分類番号 かな 一連番号」の形 (例 "地名 100 か 1234")。この順に空白で区切り、数字は半角にする。一連番号のハイフンは除く。
  - 手書きの番号も読む。
  - 読めない文字があれば推測で埋めず、その番号を入れない。
  - 同じ番号は 1 回だけ入れる。違う車両の番号が複数あれば全部入れる。
  - 車台番号・電話番号・日付・書類の番号は登録番号ではないので入れない。
  - 登録番号が見つからなければ空の配列にする。
  - 出力はこの schema に厳密に従う JSON 1 個 (前後に余分なテキスト・markdown 装飾を一切付けない)。"#;

fn response_schema() -> serde_json::Value {
    serde_json::json!({
        "type": "OBJECT",
        "properties": {
            "vehicle_numbers": { "type": "ARRAY", "items": { "type": "STRING" } }
        },
        "required": ["vehicle_numbers"]
    })
}

#[derive(Debug, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub struct VehicleDocument {
    pub vehicle_numbers: Vec<String>,
}

impl GeminiClient {
    /// 書類が対象にしている車両の登録番号。見つからなければ空
    pub async fn extract_vehicle_document(
        &self,
        pdf: &[u8],
    ) -> Result<VehicleDocument, ExtractError> {
        let mut out: VehicleDocument = self
            .extract_from_pdf(pdf, PROMPT, response_schema(), 1024)
            .await?;
        out.vehicle_numbers.retain(|n| !n.trim().is_empty());
        tracing::info!(
            numbers = out.vehicle_numbers.len(),
            "vehicle_document_extracted"
        );
        Ok(out)
    }
}
