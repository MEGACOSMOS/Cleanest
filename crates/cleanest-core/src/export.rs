use crate::App;
use std::fmt::Write;

pub fn json(apps: &[App]) -> String {
    serde_json::to_string_pretty(apps).unwrap_or_default()
}

/// Comma-separated values, with a byte order mark so that Excel detects UTF-8.
pub fn csv(apps: &[App]) -> String {
    let mut text = String::from(
        "\u{feff}Name,Publisher,Version,Size,Installed,Source,Installer,Location,Uninstall\r\n",
    );
    for app in apps {
        let fields = [
            app.name.clone(),
            app.publisher.clone(),
            app.version.clone(),
            app.size.map(|size| size.to_string()).unwrap_or_default(),
            app.installed.map(|date| date.to_string()).unwrap_or_default(),
            format!("{:?}", app.source),
            app.installer.label().to_string(),
            app.location
                .as_ref()
                .map(|path| path.display().to_string())
                .unwrap_or_default(),
            app.uninstall
                .as_ref()
                .map(|command| command.display())
                .unwrap_or_default(),
        ];
        let line = fields.map(|field| quote(&field)).join(",");
        _ = write!(text, "{line}\r\n");
    }
    text
}

fn quote(field: &str) -> String {
    // A leading operator would make a spreadsheet run the text as a formula.
    let field = if field.starts_with(['=', '+', '@', '-']) {
        format!("'{field}")
    } else {
        field.to_string()
    };
    if field.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", field.replace('"', "\"\""))
    } else {
        field
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn quoting() {
        assert_eq!(quote("plain"), "plain");
        assert_eq!(quote("a, \"b\""), "\"a, \"\"b\"\"\"");
        assert_eq!(quote("=1+1"), "'=1+1");
    }
}
