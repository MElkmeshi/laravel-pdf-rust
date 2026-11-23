---
title: Setting defaults
weight: 8
---

You can set the default options for every PDF by configuring the default builder on your `PdfFactory`.

Typically, you would do this in the `boot` method of a service provider.

```rust
use spatie_pdf::{PdfBuilder, PdfFactory, Format, testing::FakeDriver};

let factory = PdfFactory::new(PdfBuilder::new(FakeDriver)
    .header_html("<div>My header</div>")
    .format(Format::A3));

let a3 = factory.html("<h1>Hello world</h1>");
let a4 = factory.html("<h1>Hello world</h1>").format(Format::A4);
assert_eq!(a3.document.options.format, Some(Format::A3));
assert_eq!(a4.document.options.format, Some(Format::A4));
```

With this code, every PDF generated through this factory will have the header and will be rendered in A3 format.

Of course, you can still override these defaults when generating a PDF. Each builder owns a clone of its defaults. Defaults are application-local, never process-global.
