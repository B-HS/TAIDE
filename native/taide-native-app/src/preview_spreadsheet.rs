pub use taide_native_ui::preview_spreadsheet::{
    Cell, MAX_DECODED_BYTES, MAX_EXCEL_COLUMNS, MAX_EXCEL_ROWS, MAX_PREVIEW_ROWS, MAX_SHEETS,
    Request, Sheet, Workbook, decode, decode_xlsx,
};

use crate::preview::Failure;

pub async fn read(
    services: &taide_runtime::AppServices,
    request: &Request,
    on_source_ready: impl FnOnce() + Send + 'static,
) -> Result<Workbook, Failure> {
    let result = crate::preview::read_approved(
        services,
        request.path.clone(),
        "native-spreadsheet-preview",
        move |source| {
            let bytes = taide_file::service::read_raw(source)?;
            on_source_ready();
            Ok(decode(&bytes))
        },
    )
    .await;
    match result {
        Ok(result) => result.map_err(Failure::Decode),
        Err(error) => Err(Failure::Read(error)),
    }
}
