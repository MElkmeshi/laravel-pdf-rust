# Changelog

## Unreleased

- Rename the Cargo package to `spatie-laravel-pdf`, retaining the `spatie_pdf` import.
- Register `service_provider(factory)` with package tools and environment-backed `PdfConfig` settings.
- Configure automatic caching, named stores, prefixes, lifetimes, and built-in driver selection through the framework's typed config.
- Select application-owned native generation jobs with their queue, retry, timeout, and failure options. Dispatch with `enqueue`, `on_queue`, and `on_connection`.
- Decrypt through the factory's custom encrypter for both bytes and files.
- Save browser screenshots as PNG files on local paths, storage disks, and queued jobs.
- Honor the builder's default Letter paper size in the DOMPDF bridge.
- HTTP renderer response limits accept `u64::MAX` without overflowing.
- Initial Rust package based on spatie/laravel-pdf v2's builder, drivers, output, caching, encryption, queue, and testing contracts.
- Native framework integration for view rendering, PDF responses, attachments, cache expiry, queues, and storage disks.
