-- initialize answers the capabilities: full document sync unless the
-- client asks for incremental sync, UTF-16 positions, and definition.
-- After shutdown, requests are invalid and notifications are ignored.
-- exit then ends the session with status 0.
-- RUN: downto serve session | FileCheck %s
-- CHECK: reply "init" {"capabilities":{"declarationProvider":true,"definitionProvider":true,"documentHighlightProvider":true,"documentSymbolProvider":true,"hoverProvider":true,"positionEncoding":"utf-16","referencesProvider":true,"textDocumentSync":{"change":2,"openClose":true,"save":{"includeText":false}},"workspaceSymbolProvider":true}}
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: error 2 -32600 Invalid request
-- CHECK-NEXT: status 0
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
request 1 shutdown
send {"method":"textDocument/didOpen","params":{"textDocument":{"uri":"file:///work/a.vhd","languageId":"vhdl","version":1,"text":"entity e is end"}}}
request 2 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
send {"method":"exit"}
