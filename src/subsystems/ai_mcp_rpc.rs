use core::str::FromStr;

#[derive(Debug, PartialEq)]
enum JsonRpcMethod {
    Initialize,
    ToolsList,
    ToolsCall,
    ResourcesRead,
    Unknown,
}

impl FromStr for JsonRpcMethod {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Initialize" => Ok(JsonRpcMethod::Initialize),
            "ToolsList" => Ok(JsonRpcMethod::ToolsList),
            "ToolsCall" => Ok(JsonRpcMethod::ToolsCall),
            "ResourcesRead" => Ok(JsonRpcMethod::ResourcesRead),
            _ => Ok(JsonRpcMethod::Unknown),
        }
    }
}

impl JsonRpcMethod {
    /// Returns true if the method is a known method.
    pub fn is_known(&self) -> bool {
        !matches!(self, JsonRpcMethod::Unknown)
    }

    /// Returns the method as a string slice.
    pub fn as_str(&self) -> &'static str {
        match self {
            JsonRpcMethod::Initialize => "Initialize",
            JsonRpcMethod::ToolsList => "ToolsList",
            JsonRpcMethod::ToolsCall => "ToolsCall",
            JsonRpcMethod::ResourcesRead => "ResourcesRead",
            JsonRpcMethod::Unknown => "Unknown",
        }
    }
}
