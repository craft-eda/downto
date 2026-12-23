-- Positions count UTF-16 code units. The comment on line 1 holds a
-- character outside the Basic Multilingual Plane, which is two code units
-- but four bytes. A ranged change after it on the same line therefore lands
-- on the missing operand, and the diagnostic before the edit is reported
-- in code units.
-- RUN: downto serve session | FileCheck %s
-- CHECK: reply "init" {"capabilities":{"declarationProvider":true,"definitionProvider":true,"documentHighlightProvider":true,"documentSymbolProvider":true,"hoverProvider":true,"positionEncoding":"utf-16","referencesProvider":true,"textDocumentSync":{"change":2,"openClose":true,"save":{"includeText":false}},"workspaceSymbolProvider":true}}
-- CHECK-NEXT: publish a.vhd v1
-- CHECK-NEXT: 1:55-1:55 error DT0101 expected an expression
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v2 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize {"initializationOptions":{"sync":"incremental"}}
open a.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":1,"character":3}}
edit a.vhd 1:56 1:56 "2"
-- FILE: a.vhd
entity e is end;
/*💡*/ architecture a of e is signal s : integer := 1 + ; begin end;
