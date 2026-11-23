use spatie_pdf::{
    drivers::{ChromeConfig, ChromeDriver, PhpBridgeDriver, PhpEngine, WeasyPrintDriver},
    *,
};
use std::{path::PathBuf, time::Duration};

fn chrome() -> ChromeDriver {
    ChromeDriver::trusted_network(ChromeConfig {
        binary: std::env::var_os("CHROME_PATH")
            .map(PathBuf::from)
            .unwrap_or_else(|| "chromium".into()),
        no_sandbox: std::env::var_os("PDF_CHROME_NO_SANDBOX").is_some(),
        ..Default::default()
    })
}
fn text(bytes: &[u8]) -> String {
    let directory = tempfile::tempdir().unwrap();
    let path = directory.path().join("test.pdf");
    std::fs::write(&path, bytes).unwrap();
    let result = std::process::Command::new("pdftotext")
        .arg(path)
        .arg("-")
        .output()
        .unwrap();
    assert!(result.status.success());
    String::from_utf8(result.stdout).unwrap()
}

#[test]
#[ignore = "requires Chromium and pdftotext"]
fn native_chrome_executes_javascript_waits_and_renders_paginated_headers() -> Result<()> {
    let bytes = PdfBuilder::new(chrome()).html(format!("<html><body><h1>First invoice</h1><a href='https://example.com/invoice/391'>Invoice link</a>{PAGE_BREAK}<h1>Second invoice</h1><div id='async'></div><script>setTimeout(() => {{ document.getElementById('async').textContent = 'ASYNC READY 391'; window.pdfReady = true; }}, 150)</script></body></html>"))
        .header_html("<div style='font-size:12px'>Spatie header</div>")
        .footer_html(format!("<div style='font-size:12px'>Page {PAGE_NUMBER} of {TOTAL_PAGES}</div>"))
        .margins(20.0, 11.0, 22.0, 13.0, Unit::Millimeter).format(Format::A4).landscape().tagged().document_outline().wait_until_ready().generate_pdf_content()?;
    let document = lopdf::Document::load_mem(&bytes)?;
    assert_eq!(document.get_pages().len(), 2);
    let output = text(&bytes);
    for expected in [
        "First invoice",
        "Second invoice",
        "ASYNC READY 391",
        "Spatie header",
        "Page 1 of 2",
        "Page 2 of 2",
    ] {
        assert!(output.contains(expected), "missing {expected}: {output}");
    }
    let catalog = document.catalog()?;
    assert!(catalog.has(b"StructTreeRoot"));
    assert!(catalog.has(b"Outlines"));
    let page = document.get_dictionary(*document.get_pages().values().next().unwrap())?;
    let media = page.get(b"MediaBox")?.as_array()?;
    assert!(media[2].as_float()? > media[3].as_float()?);
    let encrypted = DefaultPdfEncrypter.encrypt(
        &bytes,
        &PdfEncryption {
            user_password: "document-reader".into(),
            owner_password: Some("document-owner".into()),
            permissions: Some(vec![Permission::Print]),
        },
    )?;
    let plain = decrypt(&encrypted, "document-reader")?;
    assert_eq!(text(&plain), output);
    let document = lopdf::Document::load_mem(&plain)?;
    assert!(document.catalog()?.has(b"StructTreeRoot"));
    assert!(document.catalog()?.has(b"Outlines"));
    let page = document.get_dictionary(*document.get_pages().values().next().unwrap())?;
    assert!(page.has(b"Annots"));
    Ok(())
}

#[test]
#[ignore = "requires Chromium"]
fn readiness_timeout_is_an_error_and_page_ranges_select_pages() -> Result<()> {
    assert!(matches!(
        PdfBuilder::new(chrome())
            .html("<h1>Never ready</h1>")
            .wait_for("false", Duration::from_millis(120))
            .generate_pdf_content(),
        Err(Error::Timeout)
    ));
    let bytes = PdfBuilder::new(chrome())
        .html(format!("one{PAGE_BREAK}two{PAGE_BREAK}three"))
        .paper_size(100.0, 180.0, Unit::Millimeter)
        .page_ranges("2-3")
        .scale(0.7)
        .generate_pdf_content()?;
    assert_eq!(lopdf::Document::load_mem(&bytes)?.get_pages().len(), 2);
    let output = text(&bytes);
    assert!(!output.contains("one"));
    assert!(output.contains("two"));
    assert!(output.contains("three"));
    Ok(())
}

#[test]
#[ignore = "requires WeasyPrint and pdftotext"]
fn weasyprint_renders_headers_footers_and_custom_paper() -> Result<()> {
    let bytes = PdfBuilder::new(WeasyPrintDriver::default())
        .html(format!("<h1>First</h1>{PAGE_BREAK}<h1>Second</h1>"))
        .header_html("Header 391")
        .footer_html(format!("Page {PAGE_NUMBER} of {TOTAL_PAGES}"))
        .paper_size(120.0, 200.0, Unit::Millimeter)
        .margins(20.0, 10.0, 20.0, 10.0, Unit::Millimeter)
        .generate_pdf_content()?;
    assert_eq!(lopdf::Document::load_mem(&bytes)?.get_pages().len(), 2);
    let output = text(&bytes);
    assert!(output.contains("Header 391"));
    assert!(output.contains("Page 2 of 2"));
    Ok(())
}

#[test]
#[ignore = "requires PHP, Composer engines, Puppeteer, Chromium and pdftotext"]
fn php_bridges_use_the_real_dompdf_and_browsershot_engines() -> Result<()> {
    let autoload = std::env::var("PDF_PHP_AUTOLOAD").expect("set PDF_PHP_AUTOLOAD");
    for engine in [PhpEngine::Dompdf, PhpEngine::Browsershot] {
        let mut driver = PhpBridgeDriver::new(engine, &autoload);
        if engine == PhpEngine::Browsershot {
            driver.config = serde_json::json!({"chrome_path": "/usr/bin/chromium", "no_sandbox": std::env::var_os("PDF_CHROME_NO_SANDBOX").is_some(), "node_modules_path": std::env::var("PDF_NODE_MODULES").expect("set PDF_NODE_MODULES")});
        }
        let bytes = PdfBuilder::new(driver)
            .html(format!(
                "<h1>Invoice 391</h1>{PAGE_BREAK}<h1>Second page</h1>"
            ))
            .format(Format::A5)
            .meta(PdfMetadata {
                title: Some("Bridge invoice".into()),
                ..Default::default()
            })
            .generate_pdf_content()?;
        assert_eq!(lopdf::Document::load_mem(&bytes)?.get_pages().len(), 2);
        let output = text(&bytes);
        assert!(output.contains("Invoice 391"));
        assert!(output.contains("Second page"));
    }
    Ok(())
}
