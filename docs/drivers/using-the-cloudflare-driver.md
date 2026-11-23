---
title: Using the Cloudflare driver
weight: 3
---

The Cloudflare driver uses [Cloudflare's Browser Run API](https://developers.cloudflare.com/browser-run/) to generate PDFs. Unlike the Browsershot driver, it does not require Node.js or a Chrome binary on your server. Instead, it makes a simple HTTP call to Cloudflare's API, which renders your HTML and returns a PDF.

This approach was inspired by this tweet by [Dries Vints](https://x.com/driesvints/status/2016131972477632850).

## Getting started

1. Make sure you have a [Cloudflare account](https://dash.cloudflare.com/sign-up).
2. In the Cloudflare dashboard, go to **Manage account > Account API tokens** in the sidebar.
3. Click **Create Token** and create a token with the **Account.Browser Run** permission (both read and edit/write).

![Cloudflare API tokens page](../images/cloudflare-api-tokens.jpg)

Read the account ID and API token from application configuration:

```rust,no_run
use spatie_pdf::{PdfBuilder, Format, Result, drivers::CloudflareDriver};

fn invoice(account: &str, token: &str) -> Result<()> {
    PdfBuilder::new(CloudflareDriver::new(account, token)?)
        .html("<h1>Invoice</h1>")
        .format(Format::A4)
        .save("invoice.pdf")
}
```

## Supported options

The Cloudflare driver supports format, custom paper dimensions, margins, tagged PDFs, document outlines, scale, page ranges, orientation, headers and footers. Custom paper size uses `@page` CSS and `preferCSSPageSize` rather than unsupported width and height fields.

## Using Cloudflare for specific PDFs only

Register a configured driver with `factory.register_driver("cloudflare", driver)`, then use `factory.driver("cloudflare")?`. Make sure you have the Cloudflare credentials configured, even if Cloudflare is not the default driver.

## Limits

Check the [Cloudflare Browser Run limits page](https://developers.cloudflare.com/browser-run/limits/) for the latest plan limits. The Rust adapter has a 60-second HTTP timeout and 64 MiB response limit by default; both are configurable fields.

## Limitations

- The Cloudflare driver only supports PDF output. Saving as PNG (screenshots) is not supported.
- Explicit readiness waiting is not supported by this adapter.
- JavaScript execution depends on Cloudflare's Browser Run API behavior. Complex scripts may behave differently than in a local Chromium instance.
- Redirects are not followed. HTTP errors contain the status, not potentially sensitive response bodies.
- The local test suite verifies the HTTP protocol against a fixture. A live credentialed render has not been claimed.
