-- An edit of one buffer changes the diagnostics of another. c.vhd assigns
-- a constant of type bytes to one of type integer until b.vhd declares
-- that constant as an integer. After the edit, every open buffer is
-- published again. The request in between makes the server publish
-- before the edit; otherwise the open and the edit would be analysed
-- together.
-- RUN: downto serve session | FileCheck %s
-- CHECK: publish b.vhd v1 none
-- CHECK-NEXT: publish b.vhd v1 none
-- CHECK-NEXT: publish c.vhd v1
-- CHECK-NEXT: 0:48-0:49 error DT0302 expression of type bytes where type integer is required
-- CHECK-NEXT: reply 1 {"range":{"end":{"character":51,"line":0},"start":{"character":50,"line":0}},"uri":"file:///work/b.vhd"}
-- CHECK-NEXT: publish b.vhd v2 none
-- CHECK-NEXT: publish c.vhd v1 none
-- CHECK-NEXT: status 1
-- CHECK-NEXT: batch agrees
-- FILE: session
initialize
open b.vhd
open c.vhd
request 1 textDocument/definition {"textDocument":{"uri":"file:///work/c.vhd"},"position":{"line":0,"character":48}}
edit b.vhd 0:52 0:57 "integer"
-- FILE: b.vhd
package p is type Bytes is range 0 to 7; constant n:Bytes:=2; end;
-- FILE: c.vhd
use work.p.all; entity e is constant m:integer:=n; end;
