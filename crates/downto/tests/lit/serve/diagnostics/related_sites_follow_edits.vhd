-- A note names its site in the current text of the other file: an edit of
-- b.vhd that moves the duplicate down a line without moving it in bytes
-- (a request between them keeps the open and the edit apart) republishes a.vhd with the note on the new line.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish a.vhd v1 none
-- CHECK-NEXT: publish a.vhd v1
-- CHECK-NEXT: 0:8-0:9 error DT0201
-- CHECK-NEXT: note b.vhd 1:8-1:9
-- CHECK-NEXT: publish b.vhd v1
-- CHECK-NEXT: 1:8-1:9 error DT0201
-- CHECK-NEXT: note a.vhd 0:8-0:9
-- CHECK-NEXT: reply 1 null
-- CHECK-NEXT: publish a.vhd v1
-- CHECK-NEXT: 0:8-0:9 error DT0201
-- CHECK-NEXT: note b.vhd 2:8-2:9
-- CHECK-NEXT: publish b.vhd v2
-- CHECK-NEXT: 2:8-2:9 error DT0201
-- CHECK-NEXT: note a.vhd 0:8-0:9
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize {"capabilities":{"textDocument":{"publishDiagnostics":{"relatedInformation":true}}}}
open a.vhd
open b.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/a.vhd"},"position":{"line":0,"character":0}}
edit b.vhd 0:3 0:4 "\n"
-- FILE: a.vhd
package p is end;
-- FILE: b.vhd
--ab
package p is end;
