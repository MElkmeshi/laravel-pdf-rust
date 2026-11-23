---
title: Requirements
weight: 3
---

The package requires Rust 1.89+ and uses edition 2024.

The additional requirements depend on which driver you use:

## DOMPDF driver

The DOMPDF driver uses [dompdf/dompdf](https://github.com/dompdf/dompdf) through the PHP bridge. Install PHP 8.2+ and `composer require dompdf/dompdf` in your application. Supply the absolute path to `vendor/autoload.php`.

## Browsershot driver (default)

The PHP package defaults to Browsershot. The Rust package requires an explicit driver. To use Browsershot, install PHP 8.2+, `composer require spatie/browsershot`, Puppeteer, and a Chrome/Chromium binary.

## Gotenberg driver

The Gotenberg driver uses [Gotenberg](https://gotenberg.dev), an open-source Docker-based API for PDF generation. You will need a running Gotenberg 8 instance.

## WeasyPrint driver

The WeasyPrint driver uses [WeasyPrint](https://doc.courtbouillon.org/weasyprint/stable/), a Python-based PDF generation tool with excellent CSS Paged Media support. Install the WeasyPrint binary. Tagged output requires a version supporting `--pdf-tags`.

## Cloudflare driver

This driver does not require Node.js or a Chrome binary on your server. You will need a Cloudflare account with the Browser Run API enabled, an API token with the appropriate permissions, and your Cloudflare account ID.

## Chrome driver

You will need a current Chrome or Chromium executable supporting the DevTools `Page.printToPDF` command. Keep the browser sandbox enabled. Only disable it inside an already isolated worker when your platform requires it.
