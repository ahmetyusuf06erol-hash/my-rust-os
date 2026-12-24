use core::str::FromStr;

#[derive(Debug, PartialEq)]
enum MimeType {
    TextPlain,
    TextHtml,
    ApplicationJson,
    ImagePng,
    ApplicationXExecutable,
    ApplicationXMicrosoftExecutable,
    ApplicationPdf,
}

impl FromStr for MimeType {
    type Err = ();

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "txt" => Ok(MimeType::TextPlain),
            "html" => Ok(MimeType::TextHtml),
            "json" => Ok(MimeType::ApplicationJson),
            "png" => Ok(MimeType::ImagePng),
            "exe" => Ok(MimeType::ApplicationXExecutable),
            "dll" => Ok(MimeType::ApplicationXMicrosoftExecutable),
            "pdf" => Ok(MimeType::ApplicationPdf),
            _ => Err(()),
        }
    }
}

fn get_mime_type(extension: &str) -> Option<MimeType> {
    MimeType::from_str(extension).ok()
}

fn get_mime_type_from_path(path: &str) -> Option<MimeType> {
    path.split('.').last().and_then(get_mime_type)
}

fn main() {
    let mime_type = get_mime_type_from_path("example.txt");
    // No println in no_std, use debug macros or implement your own print function
}
