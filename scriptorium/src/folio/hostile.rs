//! PDFs made to break the program: objects that nest, chains of objects that need each other, trees
//! that meet themselves. Each opens on the 2 MiB stack the host gives it.

use super::tests::{b, pdf, stream};
use super::*;
use crate::ground::bus::{Bus, Command};
use crate::small_stack;

/// One page showing `content` with these resources, and `extra` objects from 5.
fn page(content: &[u8], res: &str, catalog: &str, extra: Vec<Vec<u8>>, trailer: &str) -> Vec<u8> {
    let mut bodies = vec![
        b(&format!("<< /Type /Catalog /Pages 2 0 R {catalog} >>")),
        b("<< /Type /Pages /Kids [3 0 R] /Count 1 /MediaBox [0 0 612 792] >>"),
        b(&format!("<< /Type /Page /Parent 2 0 R /Resources << {res} >> /Contents 4 0 R >>")),
        stream("", content),
    ];
    bodies.extend(extra);
    pdf(&bodies, trailer)
}

/// Opens it, reads it, edits it and saves it.
fn works(bytes: Vec<u8>, pages: usize) {
    let doc = FolioDoc::open(bytes.clone()).unwrap_or_else(|e| panic!("{e}"));
    assert_eq!(doc.page_count(), pages);
    assert_eq!(doc.save(), bytes);
    assert!(!doc.describe().to_string().is_empty());
    let mut bus = Bus::new(doc);
    bus.do_user(Command::new("folio.set_title", Json::obj().with("title", "New"))).unwrap();
    assert!(FolioDoc::open(bus.doc().save()).is_ok());
}

/// A file with a cross-reference stream: objects in the file (`None` for the numbers in `packed`),
/// and (number, the object stream it is in, its index there).
fn with_xref_stream(bodies: &[(u32, Vec<u8>)], packed: &[(u32, u32, u32)], size: u32) -> Vec<u8> {
    let mut out = b"%PDF-1.7\n".to_vec();
    let mut table = vec![[0u8; 9]; size as usize + 1];
    let mut row = |n: u32, t: u8, a: u32, c: u32| {
        table[n as usize][0] = t;
        table[n as usize][1..5].copy_from_slice(&a.to_be_bytes());
        table[n as usize][5..9].copy_from_slice(&c.to_be_bytes());
    };
    for (n, body) in bodies {
        row(*n, 1, out.len() as u32, 0);
        out.extend_from_slice(format!("{n} 0 obj\n").as_bytes());
        out.extend_from_slice(body);
        out.extend_from_slice(b"\nendobj\n");
    }
    for (n, stm, i) in packed {
        row(*n, 2, *stm, *i);
    }
    let at = out.len();
    row(size, 1, at as u32, 0);
    out.extend_from_slice(format!("{size} 0 obj\n").as_bytes());
    out.extend_from_slice(&stream(&format!("/Type /XRef /W [1 4 4] /Size {} /Root 1 0 R", size + 1), &table.concat()));
    out.extend_from_slice(format!("\nendobj\nstartxref\n{at}\n%%EOF\n").as_bytes());
    out
}

#[test]
fn objects_that_nest() {
    small_stack(|| {
        for n in [60, 1_000, 200_000] {
            for (open, close) in [("[", "]"), ("<< /A ", " >>"), ("[<< /Kids ", " >>]")] {
                let deep = format!("{}1{}", open.repeat(n), close.repeat(n));
                works(page(b"0 0 9 9 re f", "", &format!("/Odd 5 0 R /Outlines {deep}"), vec![b(&deep)], ""), 1);
                works(page(format!("{deep} 0 0 9 9 re f").as_bytes(), &format!("/Font {deep}"), "", vec![], &format!("/Info {deep}")), 1);
            }
            works(page(&[&b"q ".repeat(n)[..], b"0 0 9 9 re f"].concat(), "", "", vec![], ""), 1);
            works(page(&[&b"BT (".repeat(n)[..], b"0 0 9 9 re f"].concat(), "", "", vec![], ""), 1);
        }
    });
}

#[test]
fn trees_and_chains_of_objects() {
    small_stack(|| {
        let n = 20_000;
        // Page tree nodes one below the other, and one that is its own child.
        let mut kids: Vec<Vec<u8>> = vec![b("<< /Type /Catalog /Pages 2 0 R >>")];
        kids.extend((0..n).map(|i| b(&format!("<< /Type /Pages /Kids [{} 0 R {} 0 R] >>", i + 3, i + 2))));
        kids.push(b("<< /Type /Page /MediaBox [0 0 100 100] >>"));
        FolioDoc::open(pdf(&kids, "")).unwrap();
        // Bookmarks below bookmarks, and beside each other in a ring.
        let marks: Vec<Vec<u8>> = (0..n).map(|i| b(&format!("<< /Title (t) /First {} 0 R /Next {} 0 R /Dest (x) >>", 5 + (i + 1) % n, 5 + (i + 2) % n))).collect();
        works(page(b"", "", "/Outlines 5 0 R", marks, ""), 1);
        // Form fields below form fields.
        let fields: Vec<Vec<u8>> = (0..n).map(|i| b(&format!("<< /T (f) /FT /Tx /Kids [{} 0 R] >>", 5 + (i + 1) % n))).collect();
        works(page(b"", "", "/AcroForm << /Fields [5 0 R] >>", fields, ""), 1);
        // A names tree whose every node has the next one ten times.
        let mut names: Vec<Vec<u8>> = vec![b("<< /First 6 0 R >>"), b("<< /Title (t) /Dest (nowhere) >>")];
        names.extend((0..40).map(|i| b(&format!("<< /Kids [{}] >>", format!("{} 0 R ", 8 + i).repeat(10)))));
        works(page(b"", "", "/Outlines 5 0 R /Names << /Dests 7 0 R >>", names, ""), 1);
        // References to references.
        let refs: Vec<Vec<u8>> = (0..n).map(|i| b(&format!("{} 0 R", 5 + (i + 1) % n))).collect();
        works(page(b"/G gs", "/ExtGState 5 0 R", "/Outlines 5 0 R", refs, ""), 1);
    });
}

#[test]
fn drawings_inside_drawings() {
    small_stack(|| {
        // Forms that show the next form, the last one the first.
        let n = 200;
        let forms: Vec<Vec<u8>> = (0..n).map(|i| stream(&format!("/Type /XObject /Subtype /Form /BBox [0 0 600 700] /Resources << /XObject << /X {} 0 R >> >>", 5 + (i + 1) % n), b"q 0 0 9 9 re W n /X Do Q")).collect();
        works(page(b"/X Do", "/XObject << /X 5 0 R >>", "", forms, ""), 1);
        // A Type 3 letter drawn with its own font.
        let font = b("<< /Type /Font /Subtype /Type3 /FontBBox [0 0 1 1] /FontMatrix [1 0 0 1 0 0] /FirstChar 97 /LastChar 97 /Widths [1] /Encoding << /Differences [97 /a] >> /CharProcs << /a 6 0 R >> /Resources << /Font << /F 5 0 R >> >> >>");
        works(page(b"BT /F 9 Tf (aa) Tj ET", "/Font << /F 5 0 R >>", "", vec![font, stream("", b"BT /F 9 Tf (aa) Tj ET")], ""), 1);
        // Colours of colours, soft masks of soft masks.
        let deep = (0..200).fold("/DeviceRGB".to_string(), |s, _| format!("[/Indexed {s} 1 (abcdef)]"));
        works(page(b"/C cs 1 sc 0 0 9 9 re f", &format!("/ColorSpace << /C {deep} >>"), "", vec![], ""), 1);
        let mask = stream("/Type /XObject /Subtype /Image /Width 1 /Height 1 /BitsPerComponent 8 /ColorSpace /DeviceGray /SMask 5 0 R", b"x");
        works(page(b"/I Do", "/XObject << /I 5 0 R >>", "", vec![mask], ""), 1);
    });
}

#[test]
fn functions_that_name_each_other() {
    small_stack(|| {
        let shade = |f: &str| format!("/Shading << /S << /ShadingType 2 /ColorSpace /DeviceRGB /Coords [0 0 9 9] /Function {f} >> >>");
        // Lists and stitchings of themselves, twenty times each.
        let me = "5 0 R ".repeat(20);
        works(page(b"/S sh", &shade("5 0 R"), "", vec![b(&format!("[{me}]"))], ""), 1);
        works(page(b"/S sh", &shade("5 0 R"), "", vec![b(&format!("<< /FunctionType 3 /Domain [0 1] /Bounds [0.5] /Encode [0 1 0 1] /Functions [{me}] >>"))], ""), 1);
        let tint = format!("/ColorSpace << /C [/Separation /X {} 5 0 R] >>", "[/Separation /Y /DeviceRGB 5 0 R]");
        works(page(b"/C cs 1 scn 0 0 9 9 re f", &tint, "", vec![b(&format!("[{me}]"))], ""), 1);
        // A table of samples with half a million outputs.
        let wide = stream(&format!("/FunctionType 0 /Domain [0 1] /Size [65536] /BitsPerSample 8 /Range [{}]", "0 1 ".repeat(500_000)), b"x");
        works(page(b"/S sh", &shade("5 0 R"), "", vec![wide], ""), 1);
    });
}

#[test]
fn objects_that_need_others_to_be_read() {
    small_stack(|| {
        let n = 5_000u32;
        let head = |outlines: u32| {
            vec![
                (1, b(&format!("<< /Type /Catalog /Pages 2 0 R /Outlines {outlines} 0 R >>"))),
                (2, b("<< /Type /Pages /Kids [3 0 R] /Count 1 >>")),
                (3, b("<< /Type /Page /MediaBox [0 0 100 100] >>")),
            ]
        };
        // Every object said to lie in an object stream that itself lies in the next one.
        let packed: Vec<(u32, u32, u32)> = (4..n).map(|i| (i, i + 1, 0)).collect();
        assert_eq!(FolioDoc::open(with_xref_stream(&head(4), &packed, n + 1)).unwrap().page_count(), 1);
        // Object streams whose /Filter lies in the next object stream.
        let mut bodies = head(4);
        let mut packed = vec![(4, 5, 0)];
        for i in 0..n {
            let (stm, name) = (5 + 2 * i, 6 + 2 * i);
            bodies.push((stm, stream(&format!("/Type /ObjStm /N 1 /First 8 /Filter {name} 0 R"), format!("{:<7} [] ", format!("{} 0", stm - 1)).as_bytes())));
            packed.push((name, stm + 2, 0));
        }
        assert_eq!(FolioDoc::open(with_xref_stream(&bodies, &packed, 7 + 2 * n)).unwrap().page_count(), 1);
        // Streams whose /Length is the next stream.
        let lengths: Vec<Vec<u8>> = (0..n).map(|i| b(&format!("<< /Length {} 0 R >>\nstream\nx\nendstream", 5 + (i + 1) % n))).collect();
        works(page(b"/X Do", "/XObject << /X 5 0 R >>", "", lengths, ""), 1);
    });
}

#[test]
fn numbers_no_pdf_has() {
    small_stack(|| {
        for v in ["4294967295", "9223372036854775807", "-9223372036854775808", "1e300"] {
            let image = stream(&format!("/Type /XObject /Subtype /Image /Width {v} /Height {v} /BitsPerComponent 8 /ColorSpace /DeviceRGB"), b"x");
            let flat = stream(&format!("/Type /XObject /Subtype /Image /Width 4 /Height 4 /BitsPerComponent 8 /ColorSpace [/Indexed /DeviceRGB {v} (abc)] /Filter /FlateDecode /DecodeParms << /Predictor 15 /Columns {v} /Colors {v} >>"), &crate::ground::flate::zlib_compress(b"xxxxxxxxxxxxxxxxxxxx", 6));
            let content = format!("{v} w {v} {v} {v} {v} re S /I Do /J Do BI /W {v} /H {v} /BPC 8 /CS /RGB ID x EI [{v} {v}] {v} d 0 0 m 9 9 l S");
            works(page(content.as_bytes(), "/XObject << /I 5 0 R /J 6 0 R >>", "", vec![image, flat], ""), 1);
            let boxed = format!("<< /Type /Page /MediaBox [{v} -{v} {v} {v}] /Rotate {v} >>");
            let _ = FolioDoc::open(pdf(&[b("<< /Type /Catalog /Pages 2 0 R >>"), b(&format!("<< /Type /Pages /Count {v} /Kids [3 0 R] >>")), b(&boxed)], &format!("/Prev {v}")));
        }
    });
}
