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

// ---------- import: reading tables ----------

pub type Table = Vec<Vec<String>>;

const NO_FIRST_SHEET: &str = "Regnearket har intet første ark (xl/worksheets/sheet1.xml)";
const OLD_XLS: &str = "Det gamle .xls-format understøttes ikke. Gem regnearket som .xlsx eller .csv.";

/// The header line decides: tab when it has the most tabs, else ';' unless ',' is more common.
// from: DetectSeparator
fn detect_separator(text: &str) -> char {
    let (mut semi, mut comma, mut tab, mut in_q) = (0, 0, 0, false);
    for c in text.chars() {
        match c {
            '"' => in_q = !in_q,
            ';' if !in_q => semi += 1,
            ',' if !in_q => comma += 1,
            '\t' if !in_q => tab += 1,
            '\n' if !in_q => break,
            _ => {}
        }
    }
    if tab >= semi && tab >= comma && tab > 0 {
        '\t'
    } else if semi >= comma {
        ';'
    } else {
        ','
    }
}

/// CSV text with ; , or tab, quotes and line breaks in cells; empty lines are skipped and a
/// quoted line break comes back as CRLF, as the tags store it.
// from: ParseCsv
pub fn parse_csv(text: &str) -> Table {
    let t = text.strip_prefix('\u{FEFF}').unwrap_or(text);
    let sep = detect_separator(t);
    let (mut out, mut row, mut cell, mut in_q): (Table, Vec<String>, String, bool) = (Vec::new(), Vec::new(), String::new(), false);
    let end_row = |row: &mut Vec<String>, cell: &mut String, out: &mut Table| {
        row.push(std::mem::take(cell));
        if !(row.len() == 1 && row[0].is_empty()) {
            out.push(std::mem::take(row));
        }
        row.clear();
    };
    let mut chars = t.chars().peekable();
    while let Some(c) = chars.next() {
        if in_q {
            if c == '"' {
                if chars.peek() == Some(&'"') {
                    cell.push('"');
                    chars.next();
                } else {
                    in_q = false;
                }
            } else {
                cell.push(c);
            }
        } else {
            match c {
                '"' => in_q = true,
                '\r' => {}
                '\n' => end_row(&mut row, &mut cell, &mut out),
                c if c == sep => row.push(std::mem::take(&mut cell)),
                c => cell.push(c),
            }
        }
    }
    if !cell.is_empty() || !row.is_empty() {
        end_row(&mut row, &mut cell, &mut out);
    }
    for r in &mut out {
        for c in r.iter_mut() {
            *c = crlf(c);
        }
    }
    out
}

fn crlf(s: &str) -> String {
    s.replace("\r\n", "\n").replace('\n', "\r\n")
}

/// Text from a CSV file: a BOM is dropped; text that is not UTF-8 is cp1252 (older Excel).
// from: ReadTableFile, IsValidUTF8, Cp1252ToUTF8
pub fn decode_text(bytes: &[u8]) -> String {
    if let Some(b) = bytes.strip_prefix(b"\xEF\xBB\xBF") {
        return String::from_utf8_lossy(b).into_owned();
    }
    if let Ok(s) = std::str::from_utf8(bytes) {
        return s.to_string();
    }
    const HIGH: [u16; 32] = [
        0x20AC, 0x81, 0x201A, 0x0192, 0x201E, 0x2026, 0x2020, 0x2021, 0x02C6, 0x2030, 0x0160, 0x2039, 0x0152, 0x8D, 0x017D, 0x8F,
        0x90, 0x2018, 0x2019, 0x201C, 0x201D, 0x2022, 0x2013, 0x2014, 0x02DC, 0x2122, 0x0161, 0x203A, 0x0153, 0x9D, 0x017E, 0x0178,
    ];
    bytes
        .iter()
        .map(|&b| if (0x80..0xA0).contains(&b) { char::from_u32(HIGH[(b - 0x80) as usize] as u32).unwrap_or('?') } else { b as char })
        .collect()
}

/// The first sheet, with each cell in its own column; number cells as Excel stores them
/// (7, not 7.0). Rows with no text at all are left out, as 1.2 sees only stored rows.
// from: ReadXlsx
pub fn read_xlsx(path: &std::path::Path) -> Result<Table, String> {
    use calamine::{open_workbook_auto, Data, Reader};
    let mut wb = open_workbook_auto(path).map_err(|e| e.to_string())?;
    let range = wb.worksheet_range_at(0).ok_or(NO_FIRST_SHEET)?.map_err(|e| e.to_string())?;
    let first_col = range.start().map_or(0, |(_, c)| c as usize);
    let text = |d: &Data| match d {
        Data::Empty => String::new(),
        Data::String(s) => crlf(s),
        Data::Float(f) => format!("{f}"),
        Data::Int(i) => i.to_string(),
        Data::Bool(b) => if *b { "1".into() } else { "0".into() },
        Data::DateTime(dt) => format!("{}", dt.as_f64()),
        other => other.to_string(),
    };
    Ok(range
        .rows()
        .filter(|r| r.iter().any(|d| !matches!(d, Data::Empty)))
        .map(|r| std::iter::repeat_n(String::new(), first_col).chain(r.iter().map(text)).collect())
        .collect())
}

/// CSV/TXT/XLSX by extension.
// from: ReadTableFile
pub fn read_table_file(path: &std::path::Path) -> Result<Table, String> {
    let ext = path.extension().map(|e| e.to_string_lossy().to_lowercase()).unwrap_or_default();
    match ext.as_str() {
        "xlsx" | "xlsm" => read_xlsx(path),
        "xls" => Err(OLD_XLS.into()),
        _ => Ok(parse_csv(&decode_text(&std::fs::read(path).map_err(|e| e.to_string())?))),
    }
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

    fn tmp(name: &str) -> std::path::PathBuf {
        let d = std::env::temp_dir().join(format!("tidytag-exporttest-{}", std::process::id()));
        std::fs::create_dir_all(&d).unwrap();
        d.join(name)
    }

    // from: exporttest.lpr '-- CSV' (columns Filnavn, Sti, Mappe, Titel, Kunstner)
    #[test]
    fn csv_round_trip_as_exporttest() {
        let h = s(&["Filnavn", "Sti", "Mappe", "Titel", "Kunstner"]);
        let k = s(&["filename", "path", "folder", "title", "artist"]);
        let rows = vec![
            s(&["a.mp3", "C:\\Musik\\a.mp3", "C:\\Musik", "Semi;kolon \"citat\"", "Ærø Ålborg"]),
            s(&["b.flac", "C:\\Musik\\b.flac", "C:\\Musik", "Linje 1\r\nLinje 2", "漢字"]),
            s(&["a.mp3", "C:\\Andet\\a.mp3", "C:\\Andet", " mellemrum foran", "Komma, her"]),
        ];
        let f = tmp("eksport.csv");
        std::fs::write(&f, export_bytes(ExportFormat::CsvSemicolon, &h, &k, &rows)).unwrap();
        let t = read_table_file(&f).unwrap();
        assert_eq!(t.len(), 4);
        assert_eq!(t[0][0], "Filnavn");
        assert_eq!(t[1][4], "Ærø Ålborg");
        assert_eq!(t[1][3], "Semi;kolon \"citat\"");
        assert_eq!(t[2][3], "Linje 1\r\nLinje 2");
        assert_eq!(t[2][4], "漢字");
        assert_eq!(t[3][3], " mellemrum foran");
        let f = tmp("eksport.txt");
        std::fs::write(&f, export_bytes(ExportFormat::Txt, &h, &k, &rows)).unwrap();
        assert_eq!(read_table_file(&f).unwrap()[2][3], "Linje 1 / Linje 2");
    }

    #[test]
    fn separator_is_detected() {
        assert_eq!(parse_csv("a,b;c,d\nx,y;z,w")[0], s(&["a", "b;c", "d"]));
        assert_eq!(parse_csv("a,b\tc;d\n")[0], s(&["a,b", "c;d"]));
        assert_eq!(parse_csv("\"a;b\",c\n1,2")[0], s(&["a;b", "c"]));
        // empty lines are skipped; a lone LF in quotes becomes CRLF
        assert_eq!(parse_csv("x;y\r\n\r\n\"1\n2\";3\r\n"), vec![s(&["x", "y"]), s(&["1\r\n2", "3"])]);
    }

    #[test]
    fn cp1252_csv_is_decoded() {
        let t = parse_csv(&decode_text(b"Titel;Kunstner\r\n\xC6r\xF8;\x80\r\n"));
        assert_eq!(t[1], s(&["Ærø", "€"]));
        assert_eq!(decode_text(b"\xEF\xBB\xBFabc"), "abc");
        assert_eq!(decode_text("æ".as_bytes()), "æ");
    }

    fn write_xlsx(path: &std::path::Path) {
        use std::io::Write;
        let mut z = zip::ZipWriter::new(std::fs::File::create(path).unwrap());
        let o = zip::write::SimpleFileOptions::default();
        let parts = [
            ("[Content_Types].xml", r#"<?xml version="1.0" encoding="UTF-8"?><Types xmlns="http://schemas.openxmlformats.org/package/2006/content-types"><Default Extension="rels" ContentType="application/vnd.openxmlformats-package.relationships+xml"/><Default Extension="xml" ContentType="application/xml"/><Override PartName="/xl/workbook.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet.main+xml"/><Override PartName="/xl/worksheets/sheet1.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.worksheet+xml"/><Override PartName="/xl/sharedStrings.xml" ContentType="application/vnd.openxmlformats-officedocument.spreadsheetml.sharedStrings+xml"/></Types>"#),
            ("_rels/.rels", r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/officeDocument" Target="xl/workbook.xml"/></Relationships>"#),
            ("xl/workbook.xml", r#"<?xml version="1.0" encoding="UTF-8"?><workbook xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" xmlns:r="http://schemas.openxmlformats.org/officeDocument/2006/relationships"><sheets><sheet name="Ark1" sheetId="1" r:id="rId1"/></sheets></workbook>"#),
            ("xl/_rels/workbook.xml.rels", r#"<?xml version="1.0" encoding="UTF-8"?><Relationships xmlns="http://schemas.openxmlformats.org/package/2006/relationships"><Relationship Id="rId1" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/worksheet" Target="worksheets/sheet1.xml"/><Relationship Id="rId2" Type="http://schemas.openxmlformats.org/officeDocument/2006/relationships/sharedStrings" Target="sharedStrings.xml"/></Relationships>"#),
            ("xl/sharedStrings.xml", r#"<?xml version="1.0" encoding="UTF-8"?><sst xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main" count="6" uniqueCount="6"><si><t>Sti</t></si><si><t>Titel</t></si><si><t>Spor</t></si><si><t>C:\a.mp3</t></si><si><t>Titel æøå</t></si><si><r><t>Rich</t></r><r><t xml:space="preserve"> text</t></r></si><si><t>C:\b.mp3</t></si></sst>"#),
            ("xl/worksheets/sheet1.xml", r#"<?xml version="1.0" encoding="UTF-8"?><worksheet xmlns="http://schemas.openxmlformats.org/spreadsheetml/2006/main"><sheetData><row r="1"><c r="A1" t="s"><v>0</v></c><c r="B1" t="s"><v>1</v></c><c r="C1" t="s"><v>2</v></c></row><row r="2"><c r="A2" t="s"><v>3</v></c><c r="B2" t="s"><v>4</v></c><c r="C2"><v>7</v></c></row><row r="3"><c r="A3" t="s"><v>6</v></c><c r="B3" t="s"><v>5</v></c><c r="D3" t="inlineStr"><is><t>inline</t></is></c></row></sheetData></worksheet>"#),
        ];
        for (name, body) in parts {
            z.start_file(name, o).unwrap();
            z.write_all(body.as_bytes()).unwrap();
        }
        z.finish().unwrap();
    }

    // from: exporttest.lpr '-- XLSX'
    #[test]
    fn xlsx_cells_as_exporttest() {
        let f = tmp("test.xlsx");
        write_xlsx(&f);
        let t = read_table_file(&f).unwrap();
        assert_eq!(t.len(), 3, "{t:?}");
        assert_eq!(t[0][0], "Sti");
        assert_eq!(t[1][1], "Titel æøå");
        assert_eq!(t[1][2], "7");
        assert_eq!(t[2][1], "Rich text");
        assert_eq!(t[2][2], "");
        assert_eq!(t[2][3], "inline");
    }

    #[test]
    fn xls_is_refused() {
        let e = read_table_file(std::path::Path::new("x.xls")).unwrap_err();
        assert!(e.starts_with("Det gamle .xls-format"), "{e}");
    }

    #[test]
    fn format_indexes_are_1_2s() {
        assert_eq!(ExportFormat::from_index(0), Some(ExportFormat::CsvSemicolon));
        assert_eq!(ExportFormat::from_index(4), Some(ExportFormat::Xml));
        assert_eq!(ExportFormat::from_index(5), None);
    }
}
