---
title: Requirements
weight: 3
---

The package requires Rust 1.89+ and uses edition 2024.

The additional requirements depend on which driver you use:

## DOMPDF driver

The DOMPDF driver uses [dompdf/dompdf](https://github.com/dompdf/dompdf) for pure PHP PDF generation. No external rendering binaries are required. Install PHP 8.2+ and the package:

```bash
composer require dompdf/dompdf
```

Supply the absolute path to `vendor/autoload.php` to the PHP bridge.

## Browsershot driver (default)

The Browsershot driver uses [Browsershot](https://spatie.be/docs/browsershot) under the hood to generate PDFs. You can find the necessary requirements [here](https://spatie.be/docs/browsershot/v4/requirements). This includes Node.js and a Chrome/Chromium binary.

The PHP package defaults to Browsershot. The Rust package requires an explicit driver. To use Browsershot, also install PHP 8.2+ and `composer require spatie/browsershot`.

## Gotenberg driver

The Gotenberg driver uses [Gotenberg](https://gotenberg.dev), an open-source Docker-based API for PDF generation. You will need:

- A running Gotenberg instance (easily started with `docker run --rm -p 3000:3000 gotenberg/gotenberg:8`)

## WeasyPrint driver

The WeasyPrint driver uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/), a Python-based PDF generation tool with excellent CSS Paged Media support. You will need:

- The WeasyPrint binary installed on your system ([installation guide](https://doc.courtbouillon.org/weasyprint/stable/first_steps.html))

No PHP wrapper is needed. Tagged output requires a version supporting `--pdf-tags`.

## Cloudflare driver

The Cloudflare driver uses [Cloudflare's Browser Run API](https://developers.cloudflare.com/browser-run/). This driver does not require Node.js or a Chrome binary on your server. You will need:

- A [Cloudflare account](https://dash.cloudflare.com/sign-up) with the Browser Run API enabled
- A Cloudflare API token with the appropriate permissions
- Your Cloudflare account ID

## Chrome driver

The Chrome driver uses the DevTools protocol to talk directly to a local Chrome or Chromium binary from Rust. You will need:

- A current Chrome/Chromium executable supporting `Page.printToPDF`.

No PHP wrapper is needed. Keep the browser sandbox enabled. Only disable it inside an already isolated worker when your platform requires it.
