# 0003 • A synchronous stdio language server

DT-01 needs a second host for the in-memory API. The first operations are open, edit, close, diagnostics and definition lookup. They can run serially against one Session.

Use serde_json in the binary adapter for JSON decoding and encoding. Handle Content-Length framing over standard streams and translate UTF-16 positions at this boundary. Keep URIs and client library assignments out of the compiler. No previous decision is superseded.

A full protocol framework would add lifecycle and scheduling dependencies before there is concurrent work to schedule. Handwritten JSON would duplicate escaping, validation and Unicode handling. The small adapter requires direct protocol tests and synchronous analysis can delay requests. Revisit scheduling when interactive latency measurements justify it.
