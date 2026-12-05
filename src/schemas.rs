use serde::{Deserialize, Serialize};

/// The standard CliResponse contract format expected by `sov-cli` Harness system.
#[derive(Debug, Serialize, Deserialize)]
pub struct CliResponse<T> {
    pub success: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<T>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<String>,
}

impl<T> CliResponse<T> {
    pub fn success(data: T) -> Self {
        Self {
            success: true,
            data: Some(data),
            error: None,
        }
    }

    pub fn error(msg: impl Into<String>) -> Self {
        Self {
            success: false,
            data: None,
            error: Some(msg.into()),
        }
    }
}

/// Helper function to exit the process with a JSON formatted output
pub fn exit_with_response<T: Serialize>(response: CliResponse<T>) -> ! {
    let output = serde_json::to_string(&response).unwrap_or_else(|_| {
        "{\"success\":false,\"error\":\"Failed to serialize response JSON\"}".to_string()
    });
    
    // Harness contract requires outputting to stdout
    println!("{}", output);
    
    if response.success {
        std::process::exit(0);
    } else {
        std::process::exit(1);
    }
}
