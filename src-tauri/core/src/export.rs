//! Exporting the file list (CSV for Excel, CSV, tab-separated text, HTML, XML) and reading a
//! table back from CSV/TXT/XLSX for the import.
// from: exportimport.pas

// from: TExportFormat (the order of 1.2's format radio)
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExportFormat {
    CsvSemicolon,
    CsvComma,
    Txt,
    Html,
    Xml,
}

impl ExportFormat {
    pub fn from_index(i: u32) -> Option<Self> {
        [Self::CsvSemicolon, Self::CsvComma, Self::Txt, Self::Html, Self::Xml].get(i as usize).copied()
    }
}

// from: CsvQuote
fn csv_quote(s: &str, sep: char) -> String {
    if s.contains(sep) || s.contains('"') || s.contains('\n') || s.contains('\r') || s.starts_with(' ') || s.ends_with(' ') {
        format!("\"{}\"", s.replace('"', "\"\""))
    } else {
        s.to_string()
    }
}

// from: XmlEscape
fn xml_escape(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;")
}

/// The file's bytes: CSV/TXT get a UTF-8 BOM (Excel needs it), HTML/XML do not.
// from: ExportFiles, SaveText
pub fn export_bytes(fmt: ExportFormat, headers: &[String], keys: &[String], rows: &[Vec<String>]) -> Vec<u8> {
    let cell = |row: &Vec<String>, j: usize| row.get(j).cloned().unwrap_or_default();
    let mut sb = String::new();
    let sep = match fmt {
        ExportFormat::CsvSemicolon => ';',
        ExportFormat::CsvComma => ',',
        _ => '\t',
    };
    match fmt {
        ExportFormat::CsvSemicolon | ExportFormat::CsvComma | ExportFormat::Txt => {
            let line = |cells: Vec<String>| cells.iter().map(|c| csv_quote(c, sep)).collect::<Vec<_>>().join(&sep.to_string()) + "\r\n";
            sb += &line(headers.to_vec());
            for row in rows {
                sb += &line((0..headers.len()).map(|j| {
                    let c = cell(row, j);
                    if fmt == ExportFormat::Txt { c.replace("\r\n", " / ").replace('\t', " ") } else { c }
                }).collect());
            }
            let mut out = b"\xEF\xBB\xBF".to_vec();
            out.extend_from_slice(sb.as_bytes());
            return out;
        }
        ExportFormat::Html => {
            sb += "<!DOCTYPE html>\r\n<html lang=\"da\"><head><meta charset=\"utf-8\">";
            sb += "<title>Musikfiler</title><style>body{font-family:Segoe UI,Arial,sans-serif;font-size:13px}";
            sb += "table{border-collapse:collapse}th,td{border:1px solid #ccc;padding:3px 6px;vertical-align:top}";
            sb += "th{background:#eee;text-align:left}tr:nth-child(even){background:#fafafa}</style></head><body>\r\n";
            sb += &format!("<h1>Musikfiler ({})</h1>\r\n<table>\r\n<tr>", rows.len());
            for h in headers {
                sb += &format!("<th>{}</th>", xml_escape(h));
            }
            sb += "</tr>\r\n";
            for row in rows {
                sb += "<tr>";
                for j in 0..headers.len() {
                    sb += &format!("<td>{}</td>", xml_escape(&cell(row, j)).replace("\r\n", "<br>"));
                }
                sb += "</tr>\r\n";
            }
            sb += "</table>\r\n</body></html>\r\n";
        }
        ExportFormat::Xml => {
            sb += "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<files>\r\n";
            for row in rows {
                sb += "  <file>\r\n";
                for (j, k) in keys.iter().enumerate() {
                    let c = cell(row, j);
                    if !c.is_empty() {
                        sb += &format!("    <{k}>{}</{k}>\r\n", xml_escape(&c));
                    }
                }
                sb += "  </file>\r\n";
            }
            sb += "</files>\r\n";
        }
    }
    sb.into_bytes()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(v: &[&str]) -> Vec<String> {
        v.iter().map(|x| x.to_string()).collect()
    }
    const BOM: &[u8] = b"\xEF\xBB\xBF";

    #[test]
    fn csv_bytes_are_1_2s() {
        let out = export_bytes(ExportFormat::CsvSemicolon, &s(&["Filnavn", "Titel"]), &s(&["filename", "title"]),
            &[s(&["a.mp3", "Semi;kolon \"citat\""]), s(&["b.flac", " mellemrum foran"]), s(&["c.mp3", "slut "])]);
        let mut want = BOM.to_vec();
        want.extend_from_slice("Filnavn;Titel\r\na.mp3;\"Semi;kolon \"\"citat\"\"\"\r\nb.flac;\" mellemrum foran\"\r\nc.mp3;\"slut \"\r\n".as_bytes());
        assert_eq!(String::from_utf8_lossy(&out), String::from_utf8_lossy(&want));
        assert_eq!(out, want);
    }

    #[test]
    fn txt_replaces_line_breaks_and_tabs() {
        let out = export_bytes(ExportFormat::Txt, &s(&["Titel", "Kunstner"]), &s(&["title", "artist"]), &[s(&["Linje 1\r\nLinje 2\tx", "Komma, her"])]);
        assert!(out.starts_with(BOM));
        assert_eq!(&out[3..], "Titel\tKunstner\r\nLinje 1 / Linje 2 x\tKomma, her\r\n".as_bytes());
    }

    #[test]
    fn html_is_1_2s() {
        let out = String::from_utf8(export_bytes(ExportFormat::Html, &s(&["Titel"]), &s(&["title"]),
            &[s(&["Linje 1\r\nLinje 2"]), s(&["<a&b>"])])).unwrap();
        assert!(out.starts_with("<!DOCTYPE html>\r\n<html lang=\"da\"><head><meta charset=\"utf-8\"><title>Musikfiler</title>"), "{out}");
        assert!(out.contains("<h1>Musikfiler (2)</h1>\r\n<table>\r\n<tr><th>Titel</th></tr>\r\n"), "{out}");
        assert!(out.contains("<tr><td>Linje 1<br>Linje 2</td></tr>\r\n"));
        assert!(out.contains("<td>&lt;a&amp;b&gt;</td>"));
        assert!(out.ends_with("</table>\r\n</body></html>\r\n"));
    }

    #[test]
    fn xml_skips_empty_cells() {
        let out = String::from_utf8(export_bytes(ExportFormat::Xml, &s(&["Titel", "Kunstner"]), &s(&["title", "artist"]),
            &[s(&["Semi;kolon \"citat\"", ""])])).unwrap();
        assert_eq!(out, "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\r\n<files>\r\n  <file>\r\n    <title>Semi;kolon &quot;citat&quot;</title>\r\n  </file>\r\n</files>\r\n");
    }

    #[test]
    fn format_indexes_are_1_2s() {
        assert_eq!(ExportFormat::from_index(0), Some(ExportFormat::CsvSemicolon));
        assert_eq!(ExportFormat::from_index(4), Some(ExportFormat::Xml));
        assert_eq!(ExportFormat::from_index(5), None);
    }
}
